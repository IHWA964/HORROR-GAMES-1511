//! The phone photographs the last rendered scene, before the shutter shake.
//! A contact print is 180 × 108 monochrome samples. The optional v3 save field
//! needs no side files, so slots and backups carry their own negatives.
use crate::{
    game::GameState,
    map::{self, CELL, PropKind},
    phone,
    postfx::PostFx,
};
use raylib::prelude::*;
use std::cell::OnceCell;

const W: i32 = 180;
const H: i32 = 108;
const PRINTS: usize = 8;
pub const HISTORY: usize = 64;
const SYMBOLS: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz-_";

#[derive(Clone, Copy)]
pub struct Finder {
    pub rect: Rectangle, // scene coordinates, top to bottom
    house: Option<usize>,
    evidence: Option<usize>,
}

pub fn frame(rl: &RaylibHandle, cam: Camera3D, s: &GameState, w: i32, h: i32) -> Finder {
    let center = Vector2::new(w as f32 * 0.5, h as f32 * 0.5);
    let mut pos = center;
    let mut house = None;
    let width = (h as f32 * 0.40).min(w as f32).floor().max(1.);
    let height = (width * 0.6).floor().max(1.);
    // The player needn't centre the cup to the pixel. Keep the actual cup in
    // the phone crop throughout the valid range, never through a wall.
    if s.map_id == crate::world::MapId::House
        && let Some(n) = map::house_at_pos(s.player.x, s.player.z)
        && phone::cup_reason(&s.map, &s.player, n).is_none()
        && let Some(cup) = s
            .map
            .props
            .iter()
            .find(|p| p.kind == PropKind::Water && p.house() == n)
    {
        let point = Vector3::new(
            (cup.cx as f32 + 0.5) * CELL,
            0.09,
            (cup.cy as f32 + 0.5) * CELL,
        );
        let p = rl.get_world_to_screen_ex(point, cam, w, h);
        if p.x >= width * 0.5
            && p.x <= w as f32 - width * 0.5
            && p.y >= height * 0.5
            && p.y <= h as f32 - height * 0.5
        {
            pos = p;
            house = Some(n);
        } else if p.x >= 0. && p.y >= 0. && p.x < w as f32 && p.y < h as f32 {
            pos.x = p.x.clamp(width * 0.5, w as f32 - width * 0.5);
            pos.y = p.y.clamp(height * 0.5, h as f32 - height * 0.5);
            // The first print must also develop when the cup is visible at the edge.
            if n == 1 { house = Some(1); }
        }
    }
    Finder {
        rect: Rectangle::new(
            (pos.x - width * 0.5).floor(),
            (pos.y - height * 0.5).floor(),
            width,
            height,
        ),
        house,
        evidence: crate::echo::framed(s),
    }
}

impl Finder {
    pub fn preview(self, h: i32) -> Rectangle {
        let r = self.rect;
        Rectangle::new(r.x, h as f32 - r.y - r.height, r.width, -r.height)
    }
}

struct Print {
    index: usize,
    echo: bool,
    pixels: String,
    // Lazily uploaded on the render thread. A new game drops this entire roll.
    images: [OnceCell<Option<Texture2D>>; 3],
}

#[derive(Default)]
pub struct Roll {
    prints: Vec<Print>,
    pub pending: Option<bool>,
    pub until: f32,
    pub older: usize,
    pub compare: bool,
    pub first_shutter: bool,
    pub review: Option<f32>,
}

impl Roll {
    pub fn evidence_mask(&self) -> u8 {
        self.prints
            .iter()
            .filter(|p| p.index < 3)
            .fold(0, |m, p| m | (1 << p.index))
    }

    pub fn has_echo(&self, index: usize) -> bool {
        self.prints.iter().any(|p| p.index == index && p.echo)
    }

    pub fn reset_view(&mut self) {
        self.older = 0;
        self.review = None;
        self.first_shutter = false;
        self.compare = false;
        self.until = 0.;
    }

    pub fn shift(&mut self, delta: i32, count: usize) {
        self.older = (self.older as i32 + delta).clamp(0, count.saturating_sub(1) as i32) as usize;
    }

    pub fn evict_oldest(&mut self) {
        self.prints.retain_mut(|p| {
            if p.index == 0 {
                return false;
            }
            p.index -= 1;
            true
        });
    }

    pub fn serialize(&self) -> String {
        self.prints
            .iter()
            .map(|p| format!("{}:{}:{}", p.index, p.echo as u8, p.pixels))
            .collect::<Vec<_>>()
            .join(";")
    }

    pub fn restore(data: &str, count: usize) -> Self {
        let mut roll = Roll::default();
        // A missing print or a damaged optional cell must never strand a save.
        for record in data.split(';').take(PRINTS) {
            let Some((i, rest)) = record.split_once(':') else {
                continue;
            };
            let Ok(index) = i.parse::<usize>() else {
                continue;
            };
            let Some((echo, pixels)) = rest.split_once(':') else {
                continue;
            };
            if index >= count
                || !matches!(echo, "0" | "1")
                || pixels.len() != (W * H) as usize
                || !pixels
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
                || roll.prints.iter().any(|p| p.index == index)
            {
                continue;
            }
            roll.prints.push(Print {
                index,
                echo: echo == "1",
                pixels: pixels.into(),
                images: Default::default(),
            });
        }
        roll
    }

    pub fn photo(
        &self,
        rl: &mut RaylibHandle,
        thread: &RaylibThread,
        index: usize,
        house: usize,
        before: bool,
        calm: bool,
    ) -> Option<&Texture2D> {
        let p = self.prints.iter().find(|p| p.index == index)?;
        let echo = p.echo && !before;
        p.images[echo as usize + (echo && calm) as usize]
            .get_or_init(|| {
                let mut lut = [0u8; 256];
                for (n, b) in SYMBOLS.iter().enumerate() {
                    lut[*b as usize] = n as u8 * 4;
                }
                let mut pixels: Vec<u8> = p.pixels.bytes().map(|b| lut[b as usize]).collect();
                if echo {
                    expose(&mut pixels, house, calm);
                }
                let mut rgba = Vec::with_capacity(pixels.len() * 4);
                for l in pixels {
                    rgba.extend([l.saturating_sub(l / 10), l, l.saturating_sub(l / 14), 255]);
                }
                let image = Image::gen_image_color(W, H, Color::BLACK);
                let mut tex = rl.load_texture_from_image(thread, &image).ok()?;
                tex.update_texture(&rgba).ok()?;
                Some(tex)
            })
            .as_ref()
    }
}

// Readback happens only on shutter release. No HUD, desktop or OS camera data.
pub fn collect(s: &mut GameState, fx: &PostFx) {
    let job = s.phone.roll.pending.take();
    let first = std::mem::take(&mut s.phone.roll.first_shutter);
    let evidence = s.call.photo.take();
    if job.is_none() && evidence.is_none() {
        return;
    }
    let Some(finder) = fx.finder else { return };
    // Require a match on the actual exposure frame as well as on the shutter frame.
    if evidence.is_some() && finder.evidence != evidence {
        s.phone.status.push("call.aim", 1.2);
        return;
    }
    let Ok(mut img) = fx.target.texture().load_image() else {
        return;
    };
    let src = finder.preview(fx.th);
    img.crop(Rectangle::new(src.x, src.y, src.width, -src.height));
    img.flip_vertical();
    img.resize(W, H);
    let colors = img.get_image_data();
    let pixels = colors
        .iter()
        .map(|c| {
            let v = (c.r as f32 * 0.24 + c.g as f32 * 0.66 + c.b as f32 * 0.10) / 255.;
            let ink = (v.powf(0.76) * 78.).round().min(63.) as usize;
            SYMBOLS[ink] as char
        })
        .collect();
    if let Some(index) = evidence {
        s.call.negatives.prints.retain(|p| p.index != index);
        s.call.negatives.prints.push(Print {
            index,
            echo: false,
            pixels,
            images: Default::default(),
        });
        s.call.evidence = s.call.negatives.evidence_mask();
        s.call.negatives.until = s.clock_s + 2.2;
        s.phone
            .status
            .push(["call.frame1", "call.frame2", "call.frame3"][index], 4.0);
        return;
    }
    let Some(shot) = s.phone.shots.last() else {
        return;
    };
    let verified = job.unwrap_or(false);
    let index = s.phone.shots.len() - 1;
    let roll = &mut s.phone.roll;
    if roll.prints.len() >= PRINTS {
        roll.prints.remove(0);
    }
    roll.prints.push(Print {
        index,
        echo: verified && finder.house == Some(shot.house),
        pixels,
        images: Default::default(),
    });
    roll.until = s.clock_s + 2.2;
    if first && verified && finder.house == Some(1) && shot.house == 1 && s.phone.open {
        roll.review = Some(0.);
        roll.compare = false;
    }
}

// Local to the developed image. A tapered wrist and separately bent fingers
// reach farther into the frame with each job. Never painted on the live feed.
fn expose(data: &mut [u8], house: usize, calm: bool) {
    let house = house.clamp(1, 5);
    let reach = [34., 39., 45., 50., 55.][house - 1];
    let strength = [0.79, 0.82, 0.86, 0.90, 0.94][house - 1] * if calm { 0.5 } else { 1. };
    // Coordinates relative to the wrist, fingers pointing left towards water.
    let bones = [
        (78., 23., 17., 25., 6., 10.),
        (25., 6., 10., -2., 0., 7.7),
        (-1., 0., 7.7, -13., -2., 10.),
        (-12., -2., 9.8, -19., -2., 8.6),
        (-8., -6., 5., -17., -14., 3.),
        (-17., -14., 3., -26., -16., 2.1),
        (-17., -8., 3.4, -31., -10., 2.6),
        (-31., -10., 2.6, -41., -7., 1.6),
        (-19., -3., 3.5, -34., -3., 2.6),
        (-34., -3., 2.6, -46., 0., 1.6),
        (-19., 2., 3.2, -32., 4., 2.2),
        (-32., 4., 2.2, -41., 9., 1.6),
        (-16., 6., 2.6, -27., 10., 1.9),
        (-27., 10., 1.9, -33., 15., 1.3),
    ];
    for (i, grey) in data.iter_mut().enumerate() {
        let x = (i as i32 % W) as f32 - (207. - reach);
        let y = (i as i32 / W) as f32 - (34. + reach * 0.38);
        if x < -53. || !(-23.0..37.0).contains(&y) {
            continue;
        }
        let mut edge = 200f32;
        let mut light = 0f32;
        for (a, b, r, c, d, s) in bones {
            let vx: f32 = c - a;
            let vy: f32 = d - b;
            let t = (((x - a) * vx + (y - b) * vy) / (vx * vx + vy * vy)).clamp(0., 1.);
            let radius = r + (s - r) * t;
            let u = x - a - vx * t;
            let v = y - b - vy * t;
            let sd = u.hypot(v) - radius;
            if sd < edge {
                edge = sd;
                light = (0.55 - 0.38 * v / radius + 0.16 * u / radius).clamp(0., 1.);
            }
        }
        let hash = (i as u32).wrapping_mul(0x9e37_79b9);
        let hash = (hash ^ (hash >> 15)).wrapping_mul(0x85eb_ca6b);
        let grain = ((hash >> 24) as f32 - 127.) * 0.075;
        let old = *grey as f32;
        let coverage = (0.6 - edge * 0.53).clamp(0., 1.);
        let rim = (1. - (edge + 0.9).abs() * 0.7).max(0.);
        let skin = 26. + 112. * light + rim * 34. + grain + old * 0.13;
        let dark = old * (1. - 0.42 * strength * (1. - edge.max(0.) / 4.).max(0.));
        *grey = (dark + (skin - dark) * strength * coverage).clamp(0., 255.) as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn print_validation_is_independent_of_save_progress() {
        let photo = format!("2:1:{}", "a".repeat((W * H) as usize));
        let mut roll = Roll::restore(&format!("4:1:x;{photo};{photo}"), 3);
        assert_eq!(roll.serialize(), photo);
        roll.evict_oldest();
        assert!(roll.serialize().starts_with("1:1:"));
        assert!(Roll::restore("1:0:corrupt", 3).prints.is_empty());
        assert!(Roll::restore(&photo, 2).prints.is_empty());
    }
    #[test]
    fn an_exposure_advances_only_in_the_developed_copy() {
        let mut last = 0;
        for house in 1..=5 {
            let original = vec![42; (W * H) as usize];
            let mut a = original.clone();
            let mut calm = original.clone();
            expose(&mut a, house, false);
            expose(&mut calm, house, true);
            let diff = |v: &[u8]| v.iter().map(|l| l.abs_diff(42) as usize).sum::<usize>();
            assert!(diff(&a) > last && diff(&a) > diff(&calm));
            assert_eq!(a[(H * W / 2 + W / 2) as usize], 42);
            last = diff(&a);
        }
    }
}
