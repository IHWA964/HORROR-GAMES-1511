//! 청록색 이중선은 이동 지점, 깜박이지 않는 거리계와 화살표는 다음 갈림길이다.
use crate::{
    game::GameState,
    i18n::{Texts, t},
    last_call::{self as call, Modal, Step::*},
    map,
    text::{self, UiFont},
    world::{self, MapId::*},
};
use raylib::prelude::*;

const MINT: Color = Color::new(119, 231, 205, 255);
const IVORY: Color = Color::new(242, 234, 211, 255);
const RUST: Color = Color::new(255, 132, 95, 255);
const SHADE: Color = Color::new(7, 15, 18, 218);

pub fn beacons<D: RaylibDraw3D>(d: &mut D, s: &GameState) {
    if !call::enabled(s) {
        return;
    }
    crate::echo::draw(d, s);
    for link in call::exits(s) {
        let (x, z) = world::spawn_at(link.x, link.y);
        let next =
            link.to == call::next_map(s) && (call::active(s).is_none() || s.call.step.complete());
        let edge = if next {
            Color::new(53, 255, 222, 255)
        } else {
            Color::new(128, 135, 130, 255)
        };
        for i in [-1., 1.] {
            d.draw_cube(
                Vector3::new(x + i * 0.79, 0.018, z),
                0.044,
                0.025,
                1.6,
                edge,
            );
            d.draw_cube(
                Vector3::new(x, 0.018, z + i * 0.79),
                1.6,
                0.025,
                0.044,
                edge,
            );
        }
        // 반사 테이프. 충돌 경계와 겹치지 않도록 표지판은 가장자리 한쪽에만 둔다.
        let side = if link.x < 10 { -1. } else { 1. };
        let px = x + side * 0.89;
        d.draw_cube(
            Vector3::new(px, 0.7, z),
            0.105,
            1.4,
            0.105,
            Color::new(38, 50, 51, 255),
        );
        for y in [0.23, 1.21, 1.31] {
            d.draw_cube(Vector3::new(px, y, z), 0.12, 0.046, 0.12, edge);
        }
        for i in -2..=2 {
            d.draw_cube(
                Vector3::new(x, 0.024, z + 0.17 * i as f32),
                0.54,
                0.018,
                0.028,
                edge,
            );
        }
    }
}

type Tile = (usize, usize);
fn goal(s: &GameState) -> Option<(Tile, &'static str)> {
    let (tile, title) = match (s.map_id, s.call.step) {
        (Lobby, Office) => ((4, 2), "call.office"),
        (Basement, Reel) => ((12, 2), "call.storage"),
        (Basement, Valves) => ((30, 2), "call.fix"),
        (Rooftop, Tower) => ((4, 3), "call.roof"),
        _ => {
            let next = call::next_map(s);
            let link = call::exits(s).find(|l| l.to == next)?;
            let key = match (s.map_id, next) {
                (House, _) => "call.start",
                (Basement, _) if s.call.step == Escape => "call.escape",
                (_, Basement) => "call.lift",
                (_, Rooftop) => "call.stairs",
                (_, House) => "call.return",
                _ => "call.back",
            };
            ((link.x, link.y), key)
        }
    };
    Some((tile, title))
}

// 복도에서 벽 너머 장비를 바로 가리키지 않도록 출입구를 경유한다.
fn waypoint(s: &GameState, goal: Tile) -> Tile {
    let Some((x, y)) = map::cell_of(s.player.x, s.player.z) else {
        return goal;
    };
    match s.map_id {
        Lobby if y <= 5 && x < 7 && goal.1 >= 5 => (3, 6),
        Lobby if y >= 6 && goal == (36, 5) && x != 36 => (36, 6),
        Lobby if y <= 5 && x >= 34 && goal != (36, 5) => (36, 6),
        Lobby if y >= 6 && goal.1 < 5 => (3, 5),
        Basement if y <= 4 && x < 20 && goal.0 != 12 => (13, 5),
        Basement if y <= 4 && x > 20 && goal.0 != 30 => (29, 5),
        Basement if y >= 5 && goal.1 < 4 => {
            if goal.0 == 12 {
                (13, 4)
            } else {
                (29, 4)
            }
        }
        Rooftop if x >= 31 => (30, 2),
        _ => goal,
    }
}

fn sized(font: &UiFont, txt: &str, max_w: i32, size: i32) -> i32 {
    let width = text::width_mono(font, txt, size).max(1);
    size.min(size * max_w / width).max(10)
}

fn navigation(d: &mut RaylibDrawHandle<'_>, s: &GameState, tx: &Texts, f: &UiFont) {
    let Some((dst, k)) = goal(s) else { return };
    let (x, z) = world::spawn_at(dst.0, dst.1);
    let dist = ((x - s.player.x).hypot(z - s.player.z)).round() as i32;
    let (a, b) = waypoint(s, dst);
    let (wx, wz) = world::spawn_at(a, b);
    let dir = (wx - s.player.x).atan2(s.player.z - wz) - s.player.yaw;
    let size = (s.screen_h / 41).clamp(13, 24);
    let pad = size;
    let title = t(tx, k);
    let head = format!("{}    /    {} m", t(tx, "call.chapter"), dist);
    let w = (text::width_mono(f, &title, size).max(text::width_mono(f, &head, size - 2))
        + size * 5)
        .min(s.screen_w * 3 / 5);
    let h = size * 7 / 2;
    d.draw_rectangle(pad, pad, w, h, SHADE);
    d.draw_rectangle(pad, pad, 2, h, MINT);
    let xx = pad + size * 7 / 2;
    text::draw_mono(
        d,
        f,
        &head,
        xx,
        pad + size / 2,
        sized(f, &head, w - size * 4, size - 2),
        MINT,
    );
    text::draw_mono(
        d,
        f,
        &title,
        xx,
        pad + size * 17 / 10,
        sized(f, &title, w - size * 4, size),
        IVORY,
    );
    let r = size as f32;
    let cx = (pad + size * 7 / 4) as f32;
    let cy = (pad + h / 2) as f32;
    let point = |a: f32, len: f32| Vector2::new(cx + a.sin() * len * r, cy - a.cos() * len * r);
    d.draw_circle_lines(
        cx as i32,
        cy as i32,
        1.12 * r,
        Color::new(90, 145, 139, 170),
    );
    if dist <= 2 && call::prompt(s).is_some() {
        d.draw_circle(cx as i32, cy as i32, 0.42 * r, MINT);
    } else {
        for a in [2.5, -2.5] {
            d.draw_line_ex(point(dir, 0.85), point(dir + a, 0.72), 2.4, MINT);
            d.draw_line_ex(point(dir, -0.23), point(dir + a, 0.72), 2., MINT);
        }
    }
}

fn pursuit(d: &mut RaylibDrawHandle<'_>, s: &GameState, tx: &Texts, f: &UiFont) {
    let (w, h) = (s.screen_w, s.screen_h);
    let c = &s.call;
    let beat = c.chase % call::CYCLE;
    let (key, col, left) = if beat >= call::HUSH {
        (
            "call.stop",
            RUST,
            (call::CYCLE - beat) / (call::CYCLE - call::HUSH),
        )
    } else if beat >= call::WARN {
        (
            "call.warn",
            Color::new(255, 202, 119, 255),
            (call::HUSH - beat) / (call::HUSH - call::WARN),
        )
    } else {
        ("call.walk", MINT, 1. - beat / call::WARN)
    };
    let size = (h / 36).clamp(14, 26);
    let label = t(tx, key);
    let width = (size * 22).min(w * 3 / 4);
    let x = (w - width) / 2;
    let y = h / 5;
    d.draw_rectangle(x, y, width, size * 5 / 2, SHADE);
    let fs = sized(f, &label, width - 20, size);
    text::draw_mono(
        d,
        f,
        &label,
        (w - text::width_mono(f, &label, fs)) / 2,
        y + size * 2 / 3,
        fs,
        col,
    );
    d.draw_rectangle(x, y + size * 5 / 2, (width as f32 * left) as i32, 3, col);

    // 소음이 커지면 가장자리부터 가려진다. 놀람 완화에서는 움직임을 없앤다.
    if !s.access.reduce_scare && !s.cin.reduce_motion && (c.noise > 0. || c.caught > 0.) {
        let amount = if c.caught > 0. {
            1.
        } else {
            (c.noise / 0.55).min(1.)
        };
        for side in [-1., 1.] {
            for i in 0..5 {
                let reach = [0.21, 0.35, 0.39, 0.34, 0.26][i];
                let r = h as f32 * 0.018;
                let u = (i as f32 - 2.) * 0.094;
                let mut prev =
                    Vector2::new(w as f32 * (0.5 + side * 0.56), h as f32 * (0.51 + u * 0.68));
                for j in 1..=8 {
                    let t = j as f32 / 8.;
                    let p = Vector2::new(
                        w as f32 * (0.5 + side * (0.56 - amount * t * reach)),
                        h as f32 * (0.52 + u * (0.72 + t * 0.78) - 0.06 * (t * 3.14).sin()),
                    );
                    let rad = r * (2.3 - 1.7 * t);
                    let ink = Color::new(4, 7, 10, 255);
                    d.draw_line_ex(prev, p, rad * 2., ink);
                    d.draw_circle_v(p, rad, ink);
                    prev = p;
                }
            }
        }
    }
    if c.caught > 0. {
        d.draw_rectangle(0, 0, w, h, Color::new(7, 9, 12, 231));
        let line = t(tx, "call.caught");
        text::draw_serif(
            d,
            f,
            &line,
            (w - text::width_serif(f, &line, 2 * size)) / 2,
            h / 2 - size * 2,
            2 * size,
            IVORY,
        );
        let sub = t(tx, "call.retry");
        text::draw_mono(
            d,
            f,
            &sub,
            (w - text::width_mono(f, &sub, size)) / 2,
            h / 2 + size * 2,
            size,
            RUST,
        );
    }
}

fn relay(
    d: &mut RaylibDrawHandle<'_>,
    thread: &RaylibThread,
    s: &GameState,
    tx: &Texts,
    f: &UiFont,
) {
    let (w, h) = (s.screen_w, s.screen_h);
    let c = &s.call;
    let done = c.mode == Modal::Ending;
    let erase = if done { c.step == Erased } else { c.erase };
    let col = if erase { RUST } else { MINT };
    let unit = (h / 39).clamp(9, 48);
    let width = (h * 7 / 5).min(w - 2 * unit);
    let x = (w - width) / 2;
    let base = h / 12;
    d.draw_rectangle(0, 0, w, h, Color::new(2, 8, 11, 215));
    d.draw_rectangle(x, base, width, h - 2 * base, Color::new(12, 23, 25, 254));
    d.draw_rectangle(x, base, width, 2, col);
    d.draw_rectangle(x, base + unit * 3, width, 1, Color::new(55, 75, 78, 255));
    let truth = c.evidence == 7 && if done { c.step != Warned } else { !c.originals };
    let title = match (done, erase) {
        (true, false) if c.step == Confessed => "call.confessed",
        (false, _) => "call.terminal",
        (true, false) => "call.saved",
        (true, true) => "call.lost",
    };
    text::draw_mono(d, f, &t(tx, title), x + unit * 2, base + unit, unit, col);
    if !done && c.evidence == 7 {
        let label = t(tx, "call.toggle");
        let size = sized(f, &label, width * 2 / 5, unit);
        text::draw_mono(d, f, &label, x + width / 2, base + unit, size, IVORY);
    }
    for i in 0..18 {
        let amplitude = if done && erase {
            0.1
        } else {
            0.3 + 0.7
                * (i as f32 * 2.85
                    + if s.cin.reduce_motion {
                        0.
                    } else {
                        s.clock_s * 3.
                    })
                .sin()
                .abs()
        };
        let bar = (amplitude * unit as f32) as i32;
        d.draw_rectangle(
            x + width - 2 * unit - i * unit / 3,
            base + unit * 3 / 2 - bar / 2,
            3,
            bar,
            col,
        );
    }
    let pw = (width - 5 * unit) / 2;
    let count = if truth { 3 } else { 2 };
    let photo_w = (width - (3 + count) * unit) / count;
    let ph = (pw * 3 / 5).min(unit * 15);
    let py = base + 4 * unit;
    for i in 0..count {
        let pw = photo_w;
        let ph = (pw * 3 / 5).min(unit * 15);
        let py = if truth { py + unit * 2 } else { py };
        let px = x + 2 * unit + i * (pw + unit);
        d.draw_rectangle(
            px - 3,
            py - 3,
            pw + 6,
            ph + 6,
            Color::new(104, 111, 104, 255),
        );
        let obscured = done && erase && c.end_time > 0.6 + i as f32 * 0.45;
        let shot = s
            .phone
            .shots
            .iter()
            .rposition(|shot| shot.house == if i == 0 { 1 } else { 5 })
            .or_else(|| s.phone.shots.len().checked_sub(1));
        let dest = Rectangle::new(px as f32, py as f32, pw as f32, ph as f32);
        if obscured
            || !(if truth {
                crate::echo::print(d, thread, s, i as usize, dest)
            } else {
                shot.is_some_and(|idx| crate::album::print(d, thread, s, idx, dest, true))
            })
        {
            d.draw_rectangle(px, py, pw, ph, Color::new(11, 15, 17, 255));
            let name = if obscured {
                "- - -".into()
            } else {
                t(tx, "call.noimage")
            };
            text::draw_mono(
                d,
                f,
                &name,
                px + (pw - text::width_mono(f, &name, unit)) / 2,
                py + (ph - unit) / 2,
                unit,
                col,
            );
        }
        if !truth && i == 1 && !obscured {
            crate::witness::attachment(d, s, dest);
        }
        if truth {
            let stamp = t(tx, ["call.lobby1", "call.base1", "call.roof1"][i as usize]);
            text::draw_mono(d, f, &stamp, px, py + ph + unit / 3, unit, col);
        } else if let Some(idx) = shot {
            let shot = &s.phone.shots[idx];
            let stamp = format!(" 0{}   /   {} ", shot.house, shot.clock);
            d.draw_rectangle(px, py, text::width_mono(f, &stamp, unit), unit + 5, SHADE);
            text::draw_mono(d, f, &stamp, px, py + 2, unit, col);
        }
        if !s.cin.reduce_motion && !obscured {
            d.draw_rectangle(
                px,
                py + ((s.clock_s * 0.33).fract() * ph as f32) as i32,
                pw,
                2,
                Color::new(col.r, col.g, col.b, 85),
            );
        }
    }
    let text_y = py + ph + unit;
    let center =
        |d: &mut RaylibDrawHandle<'_>, key: &str, y: i32, size: i32, serif: bool, color| {
            let line = t(tx, key);
            if serif {
                let fs =
                    size.min(size * (width - 3 * unit) / text::width_serif(f, &line, size).max(1));
                text::draw_serif(
                    d,
                    f,
                    &line,
                    (w - text::width_serif(f, &line, fs)) / 2,
                    y,
                    fs,
                    color,
                );
            } else {
                let fs = sized(f, &line, width - 3 * unit, size);
                text::draw_mono(
                    d,
                    f,
                    &line,
                    (w - text::width_mono(f, &line, fs)) / 2,
                    y,
                    fs,
                    color,
                );
            }
        };
    if done {
        let lines = if c.step == Confessed {
            ["call.true1", "call.true2", "call.true3"]
        } else if erase {
            ["call.bad1", "call.bad2", "call.bad3"]
        } else {
            ["call.good1", crate::witness::reply(s), "call.good3"]
        };
        for (i, k) in lines.iter().enumerate() {
            if c.end_time >= [0., 1.65, 3.3][i] {
                center(
                    d,
                    k,
                    text_y + unit * (1 + 3 * i as i32),
                    unit * 3 / 2,
                    true,
                    if i == 2 { col } else { IVORY },
                );
            }
        }
        if c.end_time >= 4.5 {
            center(d, "call.resume", h - base - unit * 3, unit, false, IVORY);
        }
    } else {
        center(d, "call.question", text_y, unit * 8 / 5, true, IVORY);
        center(
            d,
            if truth { "call.reveal" } else { "call.detail" },
            text_y + unit * 2,
            unit,
            false,
            IVORY,
        );
        let by = text_y + 4 * unit;
        for (i, key) in [
            if truth { "call.confess" } else { "call.alert" },
            "call.erase",
        ]
        .iter()
        .enumerate()
        {
            let px = x + 2 * unit + i as i32 * (pw + unit);
            let chosen = erase == (i == 1);
            if chosen {
                d.draw_rectangle(px, by, pw, unit * 3, col);
                d.draw_rectangle(
                    px,
                    by + unit * 3 + 3,
                    (pw as f32 * c.hold / call::HOLD) as i32,
                    3,
                    IVORY,
                );
            } else {
                d.draw_rectangle_lines(px, by, pw, unit * 3, Color::new(88, 111, 113, 255));
            }
            let label = t(tx, key);
            let size = sized(f, &label, pw - unit, unit * 6 / 5);
            text::draw_mono(
                d,
                f,
                &label,
                px + (pw - text::width_mono(f, &label, size)) / 2,
                by + unit,
                size,
                if chosen { Color::BLACK } else { IVORY },
            );
        }
        center(
            d,
            if erase {
                "call.hint2"
            } else if truth {
                "call.hint3"
            } else {
                "call.hint1"
            },
            text_y + 8 * unit,
            unit,
            false,
            col,
        );
        center(d, "call.controls", h - base - unit * 2, unit, false, IVORY);
    }
}

pub fn draw(
    d: &mut RaylibDrawHandle<'_>,
    thread: &RaylibThread,
    s: &GameState,
    tx: &Texts,
    f: &UiFont,
) {
    match s.call.mode {
        Modal::Deck => s.call.deck.draw(d, s, tx, f),
        Modal::Panel => s.call.panel.draw(d, s, tx, f),
        Modal::Choice | Modal::Ending => relay(d, thread, s, tx, f),
        Modal::None => {
            if !call::guide(s)
                || world::is_busy(&s.world)
                || s.seq.as_ref().is_some_and(crate::sequence::input_locked)
            {
                return;
            }
            if !s.phone.open && s.inspect_win.open_key.is_none() {
                navigation(d, s, tx, f);
                crate::echo::prompt(d, s, tx, f);
            }
            if s.call.step == Escape && s.map_id == Basement {
                pursuit(d, s, tx, f);
            }
        }
    }
}
