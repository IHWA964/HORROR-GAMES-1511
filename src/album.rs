//! Hold space or the print to compare the live negative with the saved photograph.
use crate::{
    game::GameState,
    i18n::{self, Texts},
    phone,
    phone_rules::App,
    phone_skin::{self, pt},
    phone_wrap,
    text::{self, UiFont},
};
use raylib::prelude::*;

fn print_box(x: i32, y: i32, h: i32) -> (i32, i32, i32, i32) {
    let ph = (h - 185).clamp(94, 188);
    let pw = ph * 5 / 3;
    (x + (phone::PHONE_W - pw) / 2, y + 74, pw, ph)
}

fn nav(x: i32, y: i32, h: i32, older: bool) -> (i32, i32, i32, i32) {
    (x + if older { 114 } else { 236 }, y + h - 44, 112, 32)
}

fn focus(x: i32, h: i32, sw: i32, sh: i32) -> Option<(i32, i32, i32, i32)> {
    let w = (x - 116).min(sh * 5 / 4).min(sw / 2);
    (w >= 370 && h > 430).then(|| ((x - w) / 2, (sh - w * 3 / 5) / 2, w, w * 3 / 5))
}

pub fn input(s: &mut GameState, rl: &RaylibHandle, wheel: f32) {
    let (x, y, _, h) = phone::panel_rect(s.screen_w, s.screen_h, Some(App::Album));
    let m = rl.get_mouse_position();
    let over = |rect| phone::hit(m.x as i32, m.y as i32, rect);
    let held = rl.is_mouse_button_down(MouseButton::MOUSE_BUTTON_LEFT);
    let click = rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT);
    let older =
        wheel < 0. || rl.is_key_pressed(KeyboardKey::KEY_LEFT) || click && over(nav(x, y, h, true));
    let newer = wheel > 0.
        || rl.is_key_pressed(KeyboardKey::KEY_RIGHT)
        || click && over(nav(x, y, h, false));
    s.phone
        .roll
        .shift(older as i32 - newer as i32, s.phone.shots.len());
    let count = s.phone.shots.len();
    if h >= 506 && click && count > 0 {
        let start = (count - 1 - s.phone.roll.older)
            .saturating_sub(2)
            .min(count.saturating_sub(5));
        for (i, idx) in (start..count).take(5).enumerate() {
            if over((x + 22 + 64 * i as i32, y + 310, 58, 35)) {
                s.phone.roll.older = count - 1 - idx;
            }
        }
    }
    s.phone.roll.compare = rl.is_key_down(KeyboardKey::KEY_SPACE)
        || (held
            && (over(print_box(x, y, h))
                || focus(x, h, s.screen_w, s.screen_h).is_some_and(over)));
}

pub fn print(
    d: &mut RaylibDrawHandle<'_>,
    thread: &RaylibThread,
    s: &GameState,
    idx: usize,
    dest: Rectangle,
    before: bool,
) -> bool {
    let Some(shot) = s.phone.shots.get(idx) else {
        return false;
    };
    let Some(tex) = s
        .phone
        .roll
        .photo(d, thread, idx, shot.house, before, s.access.reduce_scare)
    else {
        return false;
    };
    let src = Rectangle::new(0., 0., tex.width() as f32, tex.height() as f32);
    d.draw_texture_pro(tex, src, dest, Vector2::zero(), 0., Color::WHITE);
    true
}

pub fn draw(
    d: &mut RaylibDrawHandle<'_>,
    thread: &RaylibThread,
    s: &GameState,
    texts: &Texts,
    font: &UiFont,
    x: i32,
    y: i32,
    h: i32,
) {
    let ink = phone_skin::INK;
    let dim = phone_skin::INK_DIM;
    let tr = |k| i18n::t(texts, k);
    let n = s.phone.shots.len();
    pt::draw(d, font, &tr("app.album.title"), x + 22, y + 40, 20, ink);
    if n == 0 {
        pt::draw(d, font, &tr("app.album.empty"), x + 22, y + 92, 15, ink);
        return;
    }
    let index = n - 1 - s.phone.roll.older.min(n - 1);
    let shot = &s.phone.shots[index];
    let negative = s.phone.roll.compare;
    let stamp = format!(
        "{}    {}    {:02}/{:02}",
        tr("phone.camera.unit").replace("{n}", &shot.house.to_string()),
        shot.clock,
        index + 1,
        n
    );
    pt::draw(
        d,
        font,
        &stamp,
        x + 338 - text::width_mono(font, &stamp, 15),
        y + 43,
        15,
        ink,
    );
    let (px, py, pw, ph) = print_box(x, y, h);
    let rect =
        |a: i32, b: i32, w: i32, k: i32| Rectangle::new(a as f32, b as f32, w as f32, k as f32);
    let present = print(d, thread, s, index, rect(px, py, pw, ph), negative);
    d.draw_rectangle_lines(px - 1, py - 1, pw + 2, ph + 2, dim);
    let label = tr(if !present {
        "film.missing"
    } else if negative {
        "film.before"
    } else {
        "film.saved"
    });
    pt::draw(d, font, &label, x + 22, py + ph + 12, 15, ink);
    if present {
        let help = tr("film.hold");
        pt::draw(
            d,
            font,
            &help,
            x + 338 - text::width_mono(font, &help, 14),
            py + ph + 13,
            14,
            ink,
        );
        if let Some((a, b, w, k)) = focus(x, h, s.screen_w, s.screen_h) {
            d.draw_rectangle(a - 9, b - 9, w + 18, k + 18, Color::new(29, 34, 31, 255));
            d.draw_rectangle_lines(a - 9, b - 9, w + 18, k + 18, dim);
            print(d, thread, s, index, rect(a, b, w, k), negative);
            text::draw_mono(d, font, &label, a, b - 38, 18, ink);
            text::draw_mono(
                d,
                font,
                &stamp,
                a + w - text::width_mono(font, &stamp, 18),
                b - 38,
                18,
                ink,
            );
        }
    }
    let mut top = py + ph + 48;
    if h >= 506 {
        let start = index.saturating_sub(2).min(n.saturating_sub(5));
        for (i, idx) in (start..n).take(5).enumerate() {
            let tx = x + 22 + i as i32 * 64;
            print(d, thread, s, idx, rect(tx, top, 58, 35), false);
            let c = if idx == index { ink } else { dim };
            d.draw_rectangle_lines(tx - 1, top - 1, 60, 37, c);
            if idx == index {
                d.draw_rectangle(tx, top + 39, 58, 2, c);
            }
        }
        top += 61;
    }
    let mut notes = Vec::new();
    if s.phone.roll.has_echo(index) {
        notes.push(match shot.house {
            1 => "film.memory1",
            2 => "film.memory2",
            3 => "film.memory3",
            4 => "film.memory4",
            _ => "film.memory5",
        });
    }
    let houses: Vec<_> = s
        .phone
        .shots
        .iter()
        .filter(|p| p.house == shot.house)
        .map(|p| p.house)
        .collect();
    notes.extend(crate::phone_rules::album_note_keys(
        &houses,
        phone::day_of(s),
    ));
    for key in notes {
        for line in phone_wrap::wrap(font, &tr(key), 15, 314) {
            if top + 20 > y + h - 62 {
                break;
            }
            pt::draw(d, font, &line, x + 22, top, 15, ink);
            top += 20;
        }
        top += 8;
    }
    for older in [true, false] {
        let (bx, by, bw, bh) = nav(x, y, h, older);
        let active = if older { index > 0 } else { index + 1 < n };
        let c = if active { ink } else { dim };
        d.draw_rectangle_lines(bx, by, bw, bh, c);
        let msg = tr(if older { "film.older" } else { "film.newer" });
        pt::draw(
            d,
            font,
            &msg,
            bx + (bw - text::width_mono(font, &msg, 15)) / 2,
            by + 8,
            15,
            c,
        );
    }
}
