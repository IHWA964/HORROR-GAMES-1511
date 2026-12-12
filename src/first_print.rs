//! First contract. The photograph in the album is also the proof sent to the client.
use crate::{
    checklist,
    game::GameState,
    i18n::{self, Texts},
    keymap, phone,
    text::{self, UiFont},
    witness::Paper,
};
use raylib::prelude::*;

const DEVELOP: f32 = 0.75;
const MESSAGE: f32 = 1.85;

// The old save format has no paper choice. A collected trash tile or a
// completed checklist must still allow the job to finish after an upgrade.
pub fn ready(s: &GameState) -> bool {
    s.progress.verified[0]
        || s.witness.paper != Paper::Missing
        || s.progress.checks[0][checklist::TRASH]
        || s.map.cells.get(5).and_then(|r| r.get(5)) != Some(&'t')
}

pub fn framing(s: &GameState) -> Option<&'static str> {
    let cup = s
        .map
        .props
        .iter()
        .find(|p| p.kind == crate::map::PropKind::Water && p.house() == 1)?;
    let (x, z) = crate::setpiece::cell_center(cup.cx, cup.cy);
    let (dx, dz) = (x - s.player.x, z - s.player.z);
    let (fx, fz) = crate::player::forward(s.player.yaw);
    let (sn, cs) = s.player.pitch.sin_cos();
    let down = crate::player::EYE_H - 0.09;
    let ahead = fx * dx + fz * dz;
    let depth = ahead * cs - down * sn;
    let vertical = (s.fov + s.cin.out_fov).clamp(40., 100.).to_radians() * 0.5;
    let margin = depth * vertical.tan() * 0.85;
    if (down * cs + ahead * sn).abs() > margin {
        return Some("phone.shot.pitch");
    }
    if (fx * dz - fz * dx).abs() > margin * s.screen_w as f32 / s.screen_h.max(1) as f32 {
        return Some("phone.shot.side");
    }
    None
}

struct Layout {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    size: i32,
}
fn layout(sw: i32, sh: i32) -> Layout {
    let size = (sh / 38).clamp(13, 27);
    let h = (sh - size * 10).min((sw - size * 3) * 3 / 5).max(1);
    let w = h * 5 / 3;
    Layout {
        x: (sw - w) / 2,
        y: (sh - h - size * 4) / 2,
        w,
        h,
        size,
    }
}

pub fn update(s: &mut GameState, rl: &RaylibHandle, dt: f32) {
    let Some(t) = s.phone.roll.review else { return };
    let l = layout(s.screen_w, s.screen_h);
    let mouse = rl.get_mouse_position();
    let over = |rect| phone::hit(mouse.x as i32, mouse.y as i32, rect);
    let next = (l.x + l.w / 2, l.y + l.h + l.size * 4, l.w / 2, l.size * 3);
    if rl.is_key_pressed(KeyboardKey::KEY_ENTER)
        || rl.is_key_pressed(KeyboardKey::KEY_BACKSPACE)
        || keymap::pressed(rl, &s.keys, keymap::Action::Phone)
        || (rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT) && over(next))
    {
        s.phone.open = false;
        phone::close_app(s);
        return;
    }
    if t < MESSAGE
        && t + dt >= MESSAGE
        && let Some(audio) = s.audio.as_mut()
    {
        audio.play_notify();
    }
    s.phone.roll.review = Some(t + dt);
    // Holding the original shutter click must not count as investigating the print.
    let press = rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT);
    let on_print =
        over((l.x, l.y, l.w, l.h)) || over((l.x, l.y + l.h + l.size * 4, l.w / 2, l.size * 3));
    s.phone.roll.compare = rl.is_key_down(KeyboardKey::KEY_SPACE)
        || (rl.is_mouse_button_down(MouseButton::MOUSE_BUTTON_LEFT)
            && ((press && on_print) || s.phone.roll.compare));
    if s.phone.roll.compare && !s.witness.toy_at_door {
        s.witness.toy_at_door = true;
        if !s.access.reduce_scare
            && let Some(audio) = s.audio.as_mut()
        {
            audio.play_mat_step();
        }
    }
}

pub fn draw(
    d: &mut RaylibDrawHandle<'_>,
    thread: &RaylibThread,
    s: &GameState,
    tx: &Texts,
    font: &UiFont,
    t: f32,
) {
    let Layout { x, y, w, h, size } = layout(s.screen_w, s.screen_h);
    let ink = Color::new(230, 228, 212, 255);
    let dim = Color::new(147, 160, 153, 255);
    let green = Color::new(157, 220, 197, 255);
    let amber = Color::new(236, 190, 123, 255);
    let tr = |k| i18n::t(tx, k);
    let draw = |d: &mut RaylibDrawHandle<'_>, text: &str, x, y, px, col| {
        text::draw_mono(d, font, text, x, y, px, col)
    };
    d.clear_background(Color::new(9, 13, 14, 255));
    let compare = s.phone.roll.compare;
    let early = t < DEVELOP && !compare;
    let original = compare || early;
    let label = tr(if compare {
        "first.original"
    } else if early {
        "first.wait"
    } else {
        "first.sent"
    });
    let hue = if original { amber } else { green };
    let clock = s.phone.shots.last().map_or("", |shot| &shot.clock);
    let prefix = format!("{}     {}", tr("first.title"), clock);
    draw(d, &prefix, x, y - 2 * size, size, dim);
    let sx = x + w - text::width_mono(font, &label, size);
    d.draw_circle(sx - size, y - size - size / 2, (size / 5) as f32, hue);
    draw(d, &label, sx, y - 2 * size, size, hue);

    d.draw_rectangle(x - 1, y - 1, w + 2, h + 2, Color::new(62, 73, 66, 255));
    let r = Rectangle::new(x as f32, y as f32, w as f32, h as f32);
    let idx = s.phone.shots.len().saturating_sub(1);
    if !crate::album::print(d, thread, s, idx, r, original) {
        draw(d, &tr("film.missing"), x + size, y + h / 2, size, ink);
    }
    if early {
        d.draw_rectangle(x, y + h - 2, (w as f32 * t / DEVELOP) as i32, 2, hue);
    }
    let bottom = y + h;
    let px = (size * 4 / 5).max(12);
    draw(d, &tr("first.client"), x, bottom + size, px, dim);
    if t < MESSAGE {
        for i in 0..3 {
            let dot = if !s.cin.reduce_motion && (t * 4.) as i32 % 3 == i {
                green
            } else {
                dim
            };
            d.draw_circle(
                x + size / 3 + i * size,
                bottom + size * 3,
                (size / 6) as f32,
                dot,
            );
        }
    } else {
        draw(
            d,
            &tr("first.sender"),
            x,
            bottom + size * 2 + size / 4,
            size,
            ink,
        );
    }
    let next = tr("first.exit");
    let controls = bottom + size * 5;
    d.draw_line(
        x,
        controls - size,
        w + x,
        controls - size,
        Color::new(45, 57, 54, 255),
    );
    draw(
        d,
        &tr(if compare { "first.back" } else { "first.show" }),
        x,
        controls,
        px,
        green,
    );
    draw(
        d,
        &next,
        x + w - text::width_mono(font, &next, px),
        controls,
        px,
        ink,
    );
}

#[cfg(test)]
mod tests {
    #[test]
    fn print_stays_inside_supported_windows() {
        for (w, h) in [
            (640, 360),
            (800, 600),
            (1280, 720),
            (1920, 1080),
            (2560, 1440),
        ] {
            let l = super::layout(w, h);
            assert!(l.x >= 0 && l.x + l.w <= w && l.y > 2 * l.size);
            assert!(l.y + l.h + 6 * l.size <= h);
        }
    }
}
