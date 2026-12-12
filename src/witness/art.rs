//! 실내 소품. 한 벌의 크레용 선을 바닥과 유리창, 손에 든 종이에 같이 쓴다.
use super::{Paper, Visitor, can_jog};
use crate::{
    game::GameState,
    i18n::{self, Texts},
    text::{self, UiFont},
    world::MapId,
};
use raylib::prelude::*;
use std::f32::consts::TAU;
#[path = "room.rs"]
mod room;

fn rgb(c: u32) -> Color {
    Color::new((c >> 16) as u8, (c >> 8) as u8, c as u8, 255)
}
type Point = (f32, f32);

fn sketch(visitor: bool, mut mark: impl FnMut(Point, Point, f32, Color)) {
    let mut line = |a, b, w, c| mark(a, b, w, rgb(c));
    let yellow = 0xef9c15;
    let ink = 0x332e36;
    let blue = 0x35769d;
    for i in 0..14 {
        let a = i as f32 * TAU / 14.;
        let at = |r: f32, t: f32| (245. + r * t.cos(), 42. + r * t.sin());
        line(at(20., a), at(20., a + TAU / 14.), 3.5, yellow);
        line(
            at(23., a),
            at(30. + (i % 3) as f32 * 3., a + 0.04),
            2.5,
            yellow,
        );
    }
    for i in -5..=5 {
        let u = i as f32 * 3.4;
        let e = (375. - u * u).sqrt();
        line((245. - e, 42. + u), (245. + e, 41. + u), 3.4, 0xffc336);
    }
    for i in 0..5 {
        let f = i as f32;
        line(
            (12. + f * 3., 153. + f * 2.),
            (286. - f * 5., 151. + f * 3.),
            2.1,
            if i % 2 == 0 { 0x619865 } else { 0x89a550 },
        );
    }
    for (a, b) in [
        ((30., 150.), (29., 80.)),
        ((30., 80.), (130., 82.)),
        ((128., 82.), (130., 151.)),
        ((84., 152.), (83., 112.)),
        ((83., 112.), (108., 113.)),
        ((109., 113.), (108., 151.)),
        ((44., 97.), (65., 98.)),
        ((65., 98.), (64., 117.)),
        ((64., 117.), (44., 116.)),
        ((44., 116.), (44., 97.)),
        ((54., 99.), (54., 117.)),
        ((44., 107.), (64., 107.)),
    ] {
        line(a, b, 3.1, blue);
    }
    for i in 0..5 {
        let f = i as f32 * 1.6;
        line((17. + f, 82. + f * 0.4), (77., 31. + f), 3., 0xca5141);
        line((77., 31. + f), (144. - f, 84. + f * 0.5), 3., 0xca5141);
    }
    for (x, scale, c) in [(162., 0.69, 0xd65944), (206., 1., blue), (99., 1.31, ink)] {
        let shadow = x == 99.;
        if shadow && !visitor {
            continue;
        }
        let p = |u: f32, v: f32| (x + u * scale, 153. - v * scale);
        let h = |a: f32| p(a.sin() * 12., 74. + a.cos() * 12.);
        for j in 0..12 {
            let a = j as f32 * TAU / 12.;
            line(h(a), h(a + TAU / 12.), 2.8, ink);
        }
        for side in [-1., 1.] {
            line(p(side * 4., 76.), p(side * 4., 74.), 2.6, ink);
            line(p(0., 29.), p(13. * side, 0.), 3., ink);
            line(
                p(0., 53.),
                p(
                    26. * side,
                    if shadow {
                        23.
                    } else if x == 162. {
                        59.
                    } else {
                        41.
                    },
                ),
                3.,
                c,
            );
            line(p(0., 62.), p(side * 12., 29.), 3.5, c);
        }
        line(p(-12., 29.), p(12., 29.), 3., c);
        if shadow {
            for j in -3..=3 {
                line(p(j as f32 * 2.5, 80.), p(j as f32 * 2., 26.), 3.5, ink);
            }
        } else {
            line(p(-4., 69.), p(3., 70.), 1.6, ink);
        }
    }
}

// 300 × 195 종이. 동일한 도형을 바닥에 눕히거나 창문에 세운다.
fn paper<D: RaylibDraw3D>(d: &mut D, base: Vector3, vertical: bool, torn: bool, extra: bool) {
    let scale = if vertical { 0.00168 } else { 0.002 };
    let pt = |u: f32, v: f32, h: f32| {
        let (x, y) = ((u - 150.) * scale, (v - 97.5) * scale);
        base + if vertical {
            Vector3::new(x, -y, h)
        } else {
            Vector3::new(x, h, y)
        }
    };
    let rect = |d: &mut D, u, v, h, w: f32, l: f32, c| {
        let (w, l) = (w * scale, l * scale);
        let sz = if vertical {
            Vector3::new(w, l, 0.003)
        } else {
            Vector3::new(w, 0.003, l)
        };
        d.draw_cube_v(pt(u, v, h), sz, rgb(c));
    };
    rect(d, 150., 97.5, -0.004, 307., 201., 0x433927);
    rect(d, 150., 97.5, 0., 300., 195., 0xece0ba);
    rect(d, 150., 97.5, 0.002, 2.2, 195., 0xc1b68f);
    rect(d, 150., 170., 0.002, 280., 1., 0xb4a580);
    sketch(extra, |(u, v), (x, y), w, c| {
        d.draw_cylinder_ex(
            pt(u, v, 0.004),
            pt(x, y, 0.004),
            w * scale * 0.53,
            w * scale * 0.53,
            5,
            c,
        );
    });
    if torn {
        for j in 0..13 {
            let u = 146. + (j as f32 * 4.2).sin() * 4.;
            rect(d, u, j as f32 * 15. + 7., 0.009, 5., 16., 0x4a4036);
        }
        for v in [35., 138.] {
            rect(d, 148., v, 0.011, 66., 16., 0xc3af87);
        }
    }
    if vertical {
        for u in [33., 267.] {
            rect(d, u, 1., 0.012, 51., 19., 0xd8c598);
        }
    } else {
        for (i, c) in [0xb73527, 0xe0a32e, 0x355879].into_iter().enumerate() {
            let v = 17. + 19. * i as f32;
            d.draw_cylinder_ex(
                pt(-31., v, 0.006),
                pt(-78., v + i as f32 * 10., 0.006),
                0.011,
                0.011,
                8,
                rgb(c),
            );
        }
    }
}
pub fn floor_picture<D: RaylibDraw3D>(d: &mut D) {
    paper(d, Vector3::new(crate::props::DRAWING.0, 0.014, crate::props::DRAWING.1), false, false, false)
}

fn tracks<D: RaylibDraw3D>(d: &mut D, x: f32, z: f32, n: usize) {
    for i in 0..n {
        let side = if i % 2 == 0 { 1. } else { -1. };
        let col = rgb(if i < 2 { 0x332d28 } else { 0x4a4035 });
        let center = Vector3::new(x + side * 0.11, 0.011, z - i as f32 * 0.52);
        for k in 0..9 {
            if k == 3 {
                continue;
            }
            let width = if k >= 7 { 0.076 } else { 0.106 };
            d.draw_cube(
                center + Vector3::new((k as f32 - 3.) * side * 0.002, 0., 0.118 - 0.031 * k as f32),
                width,
                0.004,
                0.023,
                col,
            );
        }
    }
}
// 소파 왼쪽의 관절식 독서등. 아래 테두리와 스위치는 손전등에만 번뜩인다.
fn reading_lamp<D: RaylibDraw3D>(d: &mut D) {
    let p = |x, y, z| Vector3::new(8.22 + x, y, 4.95 + z);
    let tube = |d: &mut D, a, b, r, t, c| d.draw_cylinder_ex(a, b, r, t, 20, rgb(c));
    let base = p(0., 0., 0.);
    tube(d, base, p(0., 0.018, 0.), 0.16, 0.158, 0x251b17);
    tube(
        d,
        p(0., 0.018, 0.),
        p(0., 0.041, 0.),
        0.152,
        0.131,
        0x75624d,
    );
    tube(
        d,
        p(0., 0.041, 0.),
        p(0., 0.057, 0.),
        0.130,
        0.082,
        0x463939,
    );
    tube(d, p(0., 0.04, 0.), p(0., 0.865, 0.), 0.017, 0.012, 0x8f795b);
    for (x, y, z) in [(0., 0.865, 0.), (0.17, 0.96, -0.16)] {
        tube(
            d,
            p(x, y, z - 0.032),
            p(x, y, z + 0.032),
            0.029,
            0.029,
            0x35251c,
        );
        tube(
            d,
            p(x, y, z + 0.032),
            p(x, y, z + 0.035),
            0.015,
            0.014,
            0xb69762,
        );
    }
    tube(
        d,
        p(0., 0.865, 0.),
        p(0.17, 0.96, -0.16),
        0.012,
        0.012,
        0xa37e4d,
    );
    let axis = |t: f32| p(0.17 + 0.4 * t, 0.96 - t, -0.16 + 0.12 * t);
    for (a, b, r, t, c) in [
        (0., 0.054, 0.032, 0.038, 0x46392f),
        (0.054, 0.075, 0.04, 0.068, 0xb27c4d),
        (0.075, 0.175, 0.068, 0.137, 0x904637),
        (0.175, 0.188, 0.139, 0.141, 0xe1a36e),
        (0.188, 0.192, 0.134, 0.128, 0xffe2a4),
    ] {
        tube(d, axis(a), axis(b), r, t, c);
    }
    d.draw_sphere_ex(axis(0.192), 0.048, 8, 12, rgb(0xffedaf));
    for i in 0..8 {
        let end = |j: i32| p(-0.015 * j as f32, 0.008, 0.1 + j as f32 * 0.09);
        tube(d, end(i), end(i + 1), 0.005, 0.005, 0x1d1c1b);
    }
}
pub fn scene<D: RaylibDraw3D>(d: &mut D, s: &GameState) {
    if s.map_id == MapId::House && (s.player.x - 8.22).hypot(s.player.z - 4.95) < 11. {
        reading_lamp(d);
        room::draw(d, s);
    }
    let w = &s.witness;
    if w.footsteps > 0.14 && (s.player.x - 25.).abs() < 8. {
        tracks(d, 25., 9.28, if w.footsteps > 0.88 { 2 } else { 1 });
    }
    if s.player.x > 56.
        && let Some(z) = super::bed_z(s)
    {
        let pos = |x, y, dz| Vector3::new(x, y, z + dz);
        d.draw_cube(pos(63.976, 1.91, -0.40), 0.043, 0.236, 0.146, rgb(0x684e36));
        d.draw_cylinder_ex(
            pos(63.95, 1.98, -0.40),
            pos(63.795, 1.98, -0.40),
            0.022,
            0.022,
            10,
            rgb(0xa3865d),
        );
        d.draw_cylinder_ex(
            pos(63.795, 2.00, -0.40),
            pos(63.795, 1.83, -0.40),
            0.045,
            0.132,
            16,
            rgb(0xb99673),
        );
        d.draw_cylinder_ex(
            pos(63.795, 1.829, -0.40),
            pos(63.795, 1.814, -0.40),
            0.125,
            0.12,
            16,
            rgb(0xffdda1),
        );
    }
    if s.player.x < 64. {
        return;
    }
    if w.glass >= 0. && w.paper != Paper::Missing && s.player.z > 4. {
        let t = if s.cin.reduce_motion {
            1.
        } else {
            (w.glass * 2.5).min(1.)
        };
        // 5호의 유리 오른쪽, 잠금쇠를 덮지 않는다.
        paper(
            d,
            Vector3::new(79.423, 1.61 - (1. - t).powi(2) * 0.34, 4.097),
            true,
            w.paper == Paper::Torn,
            w.visitor != Visitor::ShutOut,
        );
    }
    if w.visitor == Visitor::Inside {
        tracks(d, 73.16, 13.7, 8);
    } else if w.knock > 0.6
        && w.visitor == Visitor::Outside
        && s.player.z < 14.
        && s.map.doors[4].open > 0.25
    {
        let t = if s.cin.reduce_motion || s.access.reduce_scare {
            0.28
        } else {
            ((w.knock - 0.6) / 4.4).min(1.)
        };
        let bob = (t * TAU * 3.).sin();
        crate::echo::visitor(d, s, 0, 73.1 + 0.045 * bob, 19.2 - 3.38 * t);
    }
}

pub fn attachment(d: &mut RaylibDrawHandle<'_>, s: &GameState, rect: Rectangle) {
    if s.witness.paper == Paper::Missing {
        return;
    }
    let k = rect.width * 0.307 / 300.;
    let at = |x: f32, y: f32| {
        Vector2::new(
            rect.x + rect.width - (315. - x) * k,
            rect.y + rect.height - (211. - y) * k,
        )
    };
    d.draw_rectangle_v(
        at(4., 6.),
        Vector2::new(300., 190.) * k,
        Color::new(0, 0, 0, 168),
    );
    d.draw_rectangle_v(at(0., 0.), Vector2::new(300., 190.) * k, rgb(0xefe3be));
    d.draw_rectangle_v(at(115., -9.), Vector2::new(70., 24.) * k, rgb(0xb7ad8b));
    sketch(
        s.witness.visitor == Visitor::Inside,
        |(x, y), (u, v), r, c| d.draw_line_ex(at(x, y), at(u, v), (r * k).max(1.), c),
    );
    if s.witness.paper == Paper::Torn {
        for j in 0..12 {
            let pos = |i: i32| at(149. + (i as f32 * 4.4).sin() * 6., 15.8 * i as f32);
            d.draw_line_ex(pos(j), pos(j + 1), 5. * k, rgb(0x392820));
        }
    }
}

pub fn overlay(d: &mut RaylibDrawHandle<'_>, s: &GameState, tx: &Texts, font: &UiFont) {
    if s.phone.open
        || s.inspect_win.open_key.is_some()
        || crate::world::is_busy(&s.world)
        || s.call.mode != crate::last_call::Modal::None
    {
        return;
    }
    let h = s.screen_h;
    let w = s.screen_w;
    let size = (h / 42).clamp(13, 26);
    if can_jog(s) && !s.call.step.complete() && s.call.step != crate::last_call::Step::Escape {
        let txt = i18n::t(tx, "witness.jog");
        let x = w - text::width_mono(font, &txt, size) - size * 2;
        text::draw_mono(d, font, &txt, x + 1, h - 3 * size + 1, size, Color::BLACK);
        text::draw_mono(d, font, &txt, x, h - 3 * size, size, rgb(0xb1c1b7));
    }
    if s.witness.card <= 0. || s.map_id != MapId::House {
        return;
    }
    let torn = s.witness.paper == Paper::Torn;
    let scale = (h as f32 / 625.).min(w as f32 / 1050.).max(0.54);
    let remain = s.witness.card;
    let shift = if s.cin.reduce_motion {
        0.
    } else {
        1. - ((4.6 - remain).min(remain) * 4.).min(1.)
    };
    let offset = Vector2::new(
        w as f32 - 331. * scale + shift.powi(2) * 340. * scale,
        h as f32 * 0.19,
    );
    let at = |x: f32, y: f32| offset + Vector2::new(x * scale, y * scale);
    let rect = |d: &mut RaylibDrawHandle<'_>, x: f32, y: f32, a: f32, b: f32, c: Color| {
        d.draw_rectangle_v(at(x, y), Vector2::new(a * scale, b * scale), c)
    };
    rect(d, 6., 7., 302., 222., Color::new(0, 0, 0, 145));
    rect(d, 0., 0., 300., 222., rgb(0xf0e5c4));
    for j in 0..26 {
        rect(
            d,
            2.,
            6. + 8. * j as f32,
            295.,
            0.5,
            Color::new(119, 100, 46, 30),
        );
    }
    rect(d, 149., 0., 2., 221., rgb(0xdccdab));
    sketch(false, |(x, y), (u, v), r, c| {
        d.draw_line_ex(at(x, y), at(u, v), r * scale, c);
        d.draw_line_ex(
            at(x - 0.6, y + 1.2),
            at(u + 1.4, v - 1.4),
            scale,
            Color::new(c.r, c.g, c.b, 121),
        );
    });
    let caption = i18n::t(tx, "witness.note");
    let sz = (17. * scale) as i32;
    let sz = sz.min((280. * scale) as i32 * sz / text::width_serif(font, &caption, sz).max(1));
    text::draw_serif(
        d,
        font,
        &caption,
        at(150., 0.).x as i32 - text::width_serif(font, &caption, sz) / 2,
        at(0., 182.).y as i32,
        sz,
        rgb(0x46352a),
    );
    if torn {
        for j in 0..16 {
            let pos = |i: i32| at(154. + (i as f32 * 3.68).sin() * 5., 14. * i as f32);
            d.draw_line_ex(pos(j), pos(j + 1), 5. * scale, rgb(0x392820));
        }
    }
    rect(d, 0., 222., 300., 35., Color::new(11, 17, 20, 229));
    let line = i18n::t(tx, if torn { "witness.torn" } else { "witness.kept" });
    text::draw_mono(
        d,
        font,
        &line,
        at(150., 0.).x as i32 - text::width_mono(font, &line, size) / 2,
        at(0., 231.).y as i32,
        size,
        rgb(0xf2e2bf),
    );
}

// 통짜 칸의 싱크대 본체 위에 오목한 스테인리스 수조와 수전을 맞춘다.
pub fn sink<D: RaylibDraw3D>(
    d: &mut D,
    s: &GameState,
    x: f32,
    z: f32,
    reverse: bool,
    shade: impl Fn(Color) -> Color,
) {
    let p = |u, y, v| Vector3::new(x + u, y, z + v);
    let cube = |d: &mut D, u, y, v, w, h, b, c| d.draw_cube(p(u, y, v), w, h, b, shade(rgb(c)));
    let tube = |d: &mut D, a, b, r, c| d.draw_cylinder_ex(a, b, r, r, 12, shade(rgb(c)));
    cube(d, 0., 0.4, 0., 1.45, 0.78, 0.94, 0x999784);
    if (s.player.x - x).hypot(s.player.z - z) > 7.5 {
        return;
    }
    cube(d, 0., 0.079, 0.46, 1.43, 0.16, 0.045, 0x4c483f);
    for side in [-1., 1.] {
        cube(d, 0.36 * side, 0.47, 0.48, 0.711, 0.62, 0.038, 0xd7d4bf);
        cube(d, 0.20 * side, 0.71, 0.507, 0.18, 0.035, 0.05, 0x454337);
        cube(d, 0.20 * side, 0.72, 0.535, 0.18, 0.009, 0.016, 0xb8bab0);
        cube(d, side * 0.53, 0.84, 0., 0.45, 0.12, 1.02, 0xc0c2b7);
        cube(d, 0., 0.84, side * 0.376, 0.61, 0.12, 0.267, 0xc0c2b7);
        cube(d, 0.305 * side, 0.85, 0., 0.012, 0.116, 0.49, 0x737d7b);
        cube(d, 0., 0.85, 0.244 * side, 0.61, 0.116, 0.012, 0x657277);
    }
    cube(d, 0., 0.79, 0., 0.61, 0.024, 0.49, 0x879497);
    tube(d, p(0., 0.802, 0.), p(0., 0.805, 0.), 0.071, 0xc3c5b9);
    tube(d, p(0., 0.805, 0.), p(0., 0.808, 0.), 0.055, 0x272e2e);
    for n in 0..6 {
        let u = 0.36 + n as f32 * 0.056;
        cube(d, u, 0.903, 0., 0.013, 0.007, 0.68, 0x8a948d);
    }
    for i in 0..=11 {
        let a = i as f32 * 0.571;
        let r = 0.105 + 0.004 * a.sin();
        tube(
            d,
            p(-0.552 + r * a.sin(), 0.902, 0.26 + r * a.cos()),
            p(
                -0.552 + r * (a + 0.53).sin(),
                0.902,
                0.26 + r * (a + 0.53).cos(),
            ),
            0.003,
            0x937e5c,
        );
    }
    let tap = if reverse { s.witness.tap } else { -1. };
    tube(d, p(0., 0.899, -0.37), p(0., 0.94, -0.37), 0.071, 0x4b5757);
    tube(d, p(0., 0.94, -0.37), p(0., 1.189, -0.37), 0.045, 0x99a7aa);
    for i in 0..14 {
        let pt = |k: f32| {
            let a = k * std::f32::consts::PI / 14.;
            p(0., 1.183 + 0.185 * a.sin(), -0.185 - 0.185 * a.cos())
        };
        tube(
            d,
            pt(i as f32),
            pt(i as f32 + 1.03),
            0.022,
            if i < 5 { 0xd2d7da } else { 0x909b9b },
        );
    }
    tube(d, p(0., 1.19, 0.), p(0., 1.145, 0.), 0.033, 0x3c474b);
    tube(d, p(0., 1.145, 0.), p(0., 1.124, 0.), 0.034, 0xdde0dc);
    tube(d, p(0., 1.05, -0.37), p(0.14, 1.05, -0.37), 0.034, 0x465359);
    tube(
        d,
        p(0.132, 1.05, -0.37),
        p(0.132, if tap >= 0. { 1.06 } else { 1.18 }, -0.23),
        0.019,
        0xc6d0c9,
    );
    if reverse {
        cube(d, 0., 1.39, -0.656, 0.76, 0.027, 0.064, 0xd1e6e0);
        let t = if tap >= 0. { tap } else { s.clock_s };
        let count = if tap >= 0. { 9 } else { 1 };
        for i in 0..count {
            let u = if tap >= 0. {
                (t * 1.36 + i as f32 * 0.11).fract()
            } else {
                1. - (t * 0.606).fract().powi(6)
            };
            let y = 0.819 + 0.285 * u;
            let pt = p((u * 9.).sin() * 0.009, y, 0.);
            let r = if tap >= 0. {
                0.009 + 0.016 * (1. - u)
            } else {
                0.012
            };
            d.draw_sphere_ex(pt, r, 7, 9, shade(rgb(0x80b8c6)));
            d.draw_sphere_ex(
                pt + Vector3::new(0.003, r * 0.34, r * 0.75),
                r * 0.38,
                5,
                7,
                shade(rgb(0xeaf8f1)),
            );
        }
        if tap >= 0. {
            for i in 0..3 {
                let r = 0.207 - 0.17 * (t * 0.87 + i as f32 / 3.).fract();
                for j in 0..22 {
                    let a = j as f32 * TAU / 22.;
                    let at = |a: f32| p(a.sin() * r, 0.811, a.cos() * r * 0.89);
                    tube(
                        d,
                        at(a),
                        at(a + 0.29),
                        0.0028,
                        if j % 7 < 3 { 0xd1ece5 } else { 0x5695a1 },
                    );
                }
            }
        }
    }
}
