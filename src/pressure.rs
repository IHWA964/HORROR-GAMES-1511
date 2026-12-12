//! 302호 비상 급수반. 비상 레버와 세 개의 수동 밸브가 같은 배관을 연다.
use crate::{
    game::GameState,
    i18n::{self, Texts},
    text::{self, UiFont},
};
use raylib::prelude::*;
use std::f32::consts::TAU;

const SOLUTION: [i32; 3] = [1, 4, 2];
const TARGET: i32 = 10;
const PRIME_SECS: f32 = 1.4;
const RELEASE_GRACE: f32 = 0.38;
const NAMES: [&str; 3] = ["A", "B", "C"];

fn pressure(v: [i32; 3]) -> [i32; 3] {
    std::array::from_fn(|i| [4, 0, 5][i] + 2 * v[i] + v[(i + 1) % 3])
}

#[derive(Default)]
pub struct Panel {
    levels: [i32; 3],
    selected: usize,
    hint: bool,
    opened: bool,
    notice: Option<&'static str>,
    offset: [f32; 3],
    turn: f32,
    manual: bool,
    held: bool,
    charge: f32,
    grace: f32,
}

impl Panel {
    pub fn priming(&self) -> f32 {
        self.charge
    }

    // 물은 A관에서 C관 순으로 밀려온다. 3D 계기판과 확대 화면의 압력은 같다.
    fn flow(&self, i: usize) -> f32 {
        (self.priming() * 1.62 - i as f32 * 0.31).clamp(0., 1.)
    }

    fn needles(&self) -> [f32; 3] {
        let base = pressure(self.levels);
        std::array::from_fn(|i| base[i] as f32 + self.flow(i) * (TARGET - base[i]) as f32)
    }

    pub fn readings(&self) -> [i32; 3] {
        self.needles().map(|v| v.round() as i32)
    }

    fn pump(&mut self, held: bool, dt: f32) -> bool {
        if self.opened {
            return false;
        }
        let dt = dt.max(0.);
        self.held = held;
        if held {
            self.manual = false;
            self.grace = RELEASE_GRACE;
            self.charge += dt / PRIME_SECS;
            if self.charge >= 1. - 0.00001 {
                self.charge = 1.;
                self.opened = true;
                return true;
            }
        } else {
            let loss = (dt - self.grace).max(0.);
            self.grace = (self.grace - dt).max(0.);
            self.charge = (self.charge - loss * 0.42).max(0.);
        }
        false
    }

    fn rotate(&mut self, delta: i32) {
        let before = pressure(self.levels);
        let v = &mut self.levels[self.selected];
        let next = (*v + delta).clamp(0, 4);
        if *v == next {
            self.notice = Some("pipe.stop");
            return;
        }
        *v = next;
        self.turn -= delta as f32;
        self.notice = None;
        let after = pressure(self.levels);
        for i in 0..3 {
            self.offset[i] += (before[i] - after[i]) as f32;
        }
    }

    fn confirm(&mut self) -> bool {
        if self.opened {
            return false;
        }
        if pressure(self.levels) == [TARGET; 3] {
            self.opened = true;
            return true;
        }
        self.notice = Some("pipe.reject");
        false
    }

    pub fn input(&mut self, rl: &RaylibHandle, dt: f32) -> bool {
        use KeyboardKey::*;
        if self.opened {
            return false;
        }
        let decay = (-14.0 * dt.max(0.)).exp();
        for offset in &mut self.offset {
            *offset *= decay;
        }
        self.turn *= decay;
        let held = rl.is_key_down(KEY_SPACE);
        let opened = self.pump(held, dt);
        if held {
            return opened;
        }
        [KEY_R, KEY_H, KEY_LEFT, KEY_RIGHT, KEY_UP, KEY_DOWN, KEY_ENTER, KEY_KP_ENTER]
            .into_iter()
            .find(|&k| rl.is_key_pressed(k))
            .is_some_and(|k| self.key(k))
    }

    pub(crate) fn key(&mut self, key: KeyboardKey) -> bool {
        use KeyboardKey::*;
        if self.opened {
            return false;
        }
        // 수동 조작으로 돌아가도 이전 밸브 위치는 보존한다.
        let before = self.needles();
        self.charge = 0.;
        self.held = false;
        self.manual = true;
        let after = self.needles();
        for i in 0..3 {
            self.offset[i] += before[i] - after[i];
        }
        match key {
            KEY_R => {
                *self = Self::default();
                self.manual = true;
                self.notice = Some("pipe.reset");
            }
            KEY_H => {
                self.notice = None;
                self.hint = !self.hint;
            }
            KEY_LEFT | KEY_RIGHT => {
                self.selected = (self.selected + if key == KEY_LEFT { 2 } else { 1 }) % 3;
                self.turn = 0.;
                self.notice = None;
            }
            KEY_UP | KEY_DOWN => self.rotate(if key == KEY_UP { 1 } else { -1 }),
            KEY_ENTER | KEY_KP_ENTER => return self.confirm(),
            _ => {}
        }
        false
    }

    fn status(&self, texts: &Texts) -> String {
        let t = |k| i18n::t(texts, k);
        if self.opened {
            return t("pipe.open");
        }
        if !self.manual {
            return t(if self.charge > 0. && !self.held {
                "pipe.resume"
            } else if self.charge >= 0.68 {
                "pipe.knock"
            } else if self.charge > 0. {
                "pipe.rattle"
            } else {
                "pipe.lure"
            });
        }
        let Some(i) = (0..3).find(|&i| self.levels[i] != SOLUTION[i]) else {
            return t("pipe.ready");
        };
        if let Some(key) = self.notice {
            return t(key);
        }
        if self.hint {
            let diff = SOLUTION[i] - self.levels[i];
            return t(if diff > 0 { "pipe.more" } else { "pipe.less" })
                .replace("{v}", NAMES[i])
                .replace("{n}", &diff.abs().to_string());
        }
        t("pipe.flow").replace("{v}", NAMES[self.selected]).replace("{w}", NAMES[(self.selected + 2) % 3])
    }

    pub fn draw(&self, d: &mut RaylibDrawHandle<'_>, s: &GameState, texts: &Texts, font: &UiFont) {
        let (sw, sh) = (s.screen_w, s.screen_h);
        let scale = (sw as f32 / 1280.).min(sh as f32 / 720.);
        let p = |x: f32, y: f32| Vector2::new(sw as f32 * 0.5 + (x - 640.) * scale, sh as f32 * 0.5 + (y - 360.) * scale);
        let rect = |x, y, w: f32, h: f32| {
            let q = p(x, y);
            Rectangle::new(q.x, q.y, w * scale, h * scale)
        };
        let c = |hex: u32| Color::new((hex >> 16) as u8, (hex >> 8) as u8, hex as u8, 255);
        let t = |key| i18n::t(texts, key);
        let label = |d: &mut RaylibDrawHandle<'_>, x, y, size: f32, width: f32, name: &str, col| {
            let mut sz = (size * scale).round().max(9.) as i32;
            let mut w = text::width_mono(font, name, sz);
            while sz > 7 && w as f32 > width * scale {
                sz -= 1;
                w = text::width_mono(font, name, sz);
            }
            let q = p(x, y);
            text::draw_mono(d, font, name, q.x.round() as i32 - w / 2, q.y.round() as i32 - sz / 2, sz, col);
        };
        let ink = c(0x121a19);
        let warm = c(0xffca78);
        let paper = c(0xede6cf);
        let green = c(0x8cf1c2);
        let dark = c(0x090f10);
        d.draw_rectangle(0, 0, sw, sh, Color::new(3, 8, 8, 238));
        d.draw_rectangle_rec(rect(52., 24., 1176., 678.), c(0x080c0c));
        d.draw_rectangle_rec(rect(56., 17., 1168., 676.), c(0x766651));
        d.draw_rectangle_rec(rect(59., 20., 1162., 670.), c(0x253331));
        let light = p(625., 70.);
        d.draw_circle_gradient(
            light.x as i32,
            light.y as i32,
            595. * scale,
            Color::new(185, 162, 107, 53),
            Color::new(60, 68, 54, 0),
        );
        // 점녹과 긁힌 도장은 프레임마다 같은 위치에 둔다.
        for i in 0..540 {
            let x = 67. + ((i * 347) % 1143) as f32;
            let y = 28. + ((i * 193 + i * i * 19) % 652) as f32;
            let size = if x < 120. || x > 1160. { 3.2 } else { 1.4 };
            d.draw_circle_v(p(x, y), size * scale, Color::new(153, 85, 46, 95));
        }
        for x in [82., 1198.] {
            for y in [44., 337., 666.] {
                d.draw_circle_v(p(x, y + 2.), 10. * scale, dark);
                d.draw_circle_v(p(x, y), 8. * scale, c(0x918876));
                d.draw_line_ex(p(x - 5., y + 3.), p(x + 5., y - 3.), 3. * scale, ink);
            }
        }
        label(d, 640., 54., 31., 970., &t(if self.manual { "pipe.title" } else { "pipe.emergency" }), paper);
        let values = self.readings();
        let hits = values.iter().filter(|&&v| v == TARGET).count();
        let caption = if self.manual { t("pipe.goal").replace("{n}", &hits.to_string()) } else { t("pipe.voice") };
        label(d, 640., 94., 22., 1000., &caption, if self.manual && hits == 3 { green } else { warm });
        d.draw_rectangle_rec(rect(103., 118., 1074., 436.), dark);
        d.draw_rectangle_rec(rect(106., 121., 1068., 430.), c(0x1b2422));
        // 계기판 안쪽의 얕은 홈과 상단 작업등.
        for i in 0..24 {
            let x = 118. + i as f32 * 45.;
            d.draw_rectangle_rec(rect(x, 122., 3., 428.), c(0x151d1c));
            d.draw_rectangle_rec(rect(x + 3., 122., 1., 428.), c(0x37423c));
        }
        let glow = p(if self.manual { 296. + self.selected as f32 * 344. } else { 640. }, 286.);
        d.draw_circle_gradient(
            glow.x as i32,
            glow.y as i32,
            if self.manual { 165. } else { 310. } * scale,
            Color::new(250, 193, 91, 103),
            Color::new(250, 193, 91, 0),
        );
        for (dy, h, col) in
            [(0., 39., 0x070b0b), (2., 30., 0x6a4532), (4., 20., 0x8b6546), (8., 6., 0xbe9569), (24., 7., 0x432d26)]
        {
            d.draw_rectangle_rec(rect(106., 413. + dy, 1068., h), c(col));
        }
        for i in 0..195 {
            let x = 110. + ((i * 127) % 1057) as f32;
            let y = 416. + ((i * 129 + i * i * 7) % 28) as f32;
            d.draw_rectangle_rec(rect(x, y, (2 + i % 7) as f32, 1.6), Color::new(81, 40, 21, 132));
        }
        if self.charge > 0. {
            // 배관에 차오르는 청록빛, 연결부마다 번지는 반사광.
            let head = 106. + 1068. * self.charge;
            d.draw_rectangle_rec(rect(106., 416., head - 106., 27.), Color::new(31, 147, 145, 155));
            d.draw_rectangle_rec(rect(106., 421., head - 106., 5.), green);
            let tip = p(head, 425.);
            d.draw_circle_gradient(
                tip.x as i32,
                tip.y as i32,
                67. * scale,
                Color::new(157, 255, 216, 158),
                Color::new(22, 128, 130, 0),
            );
        }
        for x in [143., 468., 812., 1137.] {
            for (dx, w, col) in [(-15., 31., 0x261d19), (-11., 21., 0x82694b), (-8., 5., 0xb6a78a), (3., 4., 0x5c4b37)] {
                d.draw_rectangle_rec(rect(x + dx, 407., w, 48.), c(col));
            }
            for y in [414., 448.] {
                d.draw_circle_v(p(x, y), 4.5 * scale, ink);
                d.draw_circle_v(p(x, y - 1.), 3. * scale, c(0xe0d4aa));
            }
        }
        for (i, value) in values.into_iter().enumerate() {
            let x = 296. + i as f32 * 344.;
            let flow = self.flow(i);
            let selected = if self.manual { i == self.selected } else { flow > 0. && flow < 1. };
            let ok = if self.manual { value == TARGET } else { flow >= 1. };
            let lamp = if ok {
                green
            } else if value > TARGET {
                c(0xf47a54)
            } else {
                warm
            };
            let at = |r: f32, a: f32, y: f32| p(x + r * a.cos(), y + r * a.sin());
            let gauge = |r, v: f32| at(r, (145. + v * 12.5).to_radians(), 250.);
            // 주철 T관과 조임쇠, 황동 계기판
            for (dx, w, col) in [(-23., 46., 0x382621), (-19., 37., 0x8e5c39), (-13., 10., 0xc79662), (11., 7., 0x503d31)] {
                d.draw_rectangle_rec(rect(x + dx, 300., w, 250.), c(col));
            }
            for y in [359., 374., 492.] {
                d.draw_rectangle_rec(rect(x - 30., y, 60., 12.), c(0x3d2b22));
                d.draw_rectangle_rec(rect(x - 30., y, 60., 5.), c(0xba8966));
            }
            for (r, dy, col) in
                [(114., 7., dark), (111., 0., c(0x998769)), (108., 2., c(0x443d32)), (101., 0., ink), (95., 0., c(0xd9ceac))]
            {
                d.draw_circle_v(p(x, 250. + dy), r * scale, col);
            }
            for j in 0..8 {
                let bolt = at(105., TAU * j as f32 / 8., 250.);
                d.draw_circle_v(bolt, 4. * scale, ink);
                d.draw_circle_v(bolt, 2.2 * scale, c(0xab9c79));
            }
            let center = p(x, 250.);
            d.draw_circle_gradient(
                center.x as i32,
                center.y as i32,
                94. * scale,
                Color::new(255, 255, 235, 119),
                Color::new(135, 98, 50, 73),
            );
            d.draw_ring(p(x, 250.), 74. * scale, 91. * scale, 260., 280., 12, c(0x73ba96));
            d.draw_ring(p(x, 250.), 80. * scale, 91. * scale, 345., 395., 16, c(0xc36b4d));
            for j in 0..=40 {
                let v = j as f32 * 0.5;
                let big = j % 10 == 0;
                d.draw_line_ex(
                    gauge(89., v),
                    gauge(if big { 74. } else { 82. }, v),
                    if big { 3. * scale } else { 1.4 * scale },
                    ink,
                );
                if big {
                    let a = (145. + v * 12.5).to_radians();
                    label(d, x + 62. * a.cos(), 250. + 62. * a.sin(), 19., 38., &(j / 2).to_string(), ink);
                }
            }
            let kick =
                if !self.held || s.cin.reduce_motion { 0. } else { (flow * TAU * 3.).sin() * flow * (1. - flow) * 2. };
            let needle = self.needles()[i] + self.offset[i] + kick;
            let shadow = Vector2::new(3. * scale, 4. * scale);
            d.draw_line_ex(
                gauge(-15., needle) + shadow,
                gauge(79., needle) + shadow,
                4. * scale,
                Color::new(49, 34, 23, 80),
            );
            d.draw_line_ex(gauge(-15., needle), gauge(79., needle), 4. * scale, c(0xb22e21));
            d.draw_circle_v(p(x, 250.), 9. * scale, ink);
            d.draw_circle_v(p(x, 250.), 4. * scale, c(0xd6af72));
            d.draw_rectangle_rec(rect(x - 37., 283., 74., 35.), ink);
            label(d, x, 300., 28., 64., &format!("{value:02}"), lamp);
            // 점검등은 목표 도달 시에만 켜진다. 수치와 상단 합계에서도 확인 가능하다.
            let led = p(x, 330.);
            d.draw_circle_v(led, 7. * scale, ink);
            d.draw_circle_v(led, 5. * scale, if ok { green } else { c(0x535b44) });
            if ok {
                d.draw_circle_gradient(
                    led.x as i32,
                    led.y as i32,
                    19. * scale,
                    Color::new(113, 255, 144, 150),
                    Color::new(113, 255, 144, 0),
                );
            }
            d.draw_ring(p(x, 250.), 91. * scale, 94. * scale, 195., 303., 24, Color::new(255, 255, 240, 158));
            // 선택한 밸브에만 점검등이 켜진다.
            let wheel = |r, a| at(r, a, 430.);
            let enamel = if selected { c(0xc75336) } else { c(0x697570) };
            if selected {
                d.draw_ring(p(x, 430.), 66. * scale, 69. * scale, 0., 360., 60, warm);
            }
            for spoke in 0..5 {
                let twist = if self.manual {
                    self.levels[i] as f32 + if selected { self.turn } else { 0. }
                } else if s.cin.reduce_motion {
                    0.
                } else {
                    4. * flow
                };
                let a = TAU * spoke as f32 / 5. + twist * 0.72;
                d.draw_line_ex(wheel(0., a), wheel(52., a), 15. * scale, c(0x292320));
                d.draw_line_ex(wheel(0., a), wheel(52., a), 10. * scale, enamel);
            }
            for (inner, outer, col) in
                [(43., 61., dark), (45., 59., enamel), (55., 57., if selected { c(0xe98957) } else { c(0x8f9890) })]
            {
                d.draw_ring(p(x, 430.), inner * scale, outer * scale, 0., 360., 48, col);
            }
            d.draw_circle_v(p(x, 430.), 24. * scale, c(0xa58b61));
            d.draw_circle_v(p(x, 430.), 21. * scale, ink);
            label(d, x, 430., 26., 37., NAMES[i], if selected { warm } else { paper });
            d.draw_rectangle_rec(rect(x - 102., 505., 204., 38.), dark);
            if !self.manual {
                let name = if ok {
                    "pipe.live"
                } else if flow > 0. {
                    "pipe.filling"
                } else {
                    "pipe.idle"
                };
                label(
                    d,
                    x,
                    521.,
                    19.,
                    182.,
                    &t(name),
                    if ok {
                        green
                    } else if flow > 0. {
                        warm
                    } else {
                        c(0xb7bba9)
                    },
                );
                d.draw_rectangle_rec(rect(x - 97., 536., 194., 4.), c(0x38413c));
                if flow > 0. {
                    d.draw_rectangle_rec(rect(x - 97., 536., 194. * flow, 4.), green);
                }
                continue;
            }
            label(d, x - 66., 524., 22., 62., &format!("{}/4", self.levels[i]), paper);
            for k in 0..4 {
                d.draw_rectangle_rec(
                    rect(x - 27. + 30. * k as f32, 517., 23., 14.),
                    if k < self.levels[i] { lamp } else { c(0x38413c) },
                );
            }
        }
        if !self.manual {
            label(d, 640., 575., 22., 1050., &self.status(texts), paper);
            let inset = if self.held { 4. } else { 0. };
            d.draw_rectangle_rec(rect(388., 597., 504., 52.), dark);
            d.draw_rectangle_rec(rect(392., 598. + inset, 496., 42.), if self.held { c(0x713727) } else { c(0x9d3c29) });
            if self.charge > 0. {
                d.draw_rectangle_rec(rect(392., 598. + inset, 496. * self.charge, 42.), c(0x23645f));
            }
            d.draw_rectangle_rec(rect(392., 598. + inset, 496., 2.), if self.held { green } else { warm });
            label(d, 640., 618. + inset, 25., 474., &t("pipe.hold"), Color::WHITE);
            label(d, 640., 668., 18., 1020., &t("pipe.alt"), c(0xc3c6b9));
            return;
        }
        label(d, 640., 583., 24., 1030., &self.status(texts), if hits == 3 { green } else { warm });
        label(d, 640., 626., 21., 1010., &t("pipe.keys"), paper);
        label(d, 640., 659., 19., 1010., &t("pipe.help"), c(0xb9c4b6));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_half_pressure_setting() {
        let mut solutions = Vec::new();
        for a in 0..=4 {
            for b in 0..=4 {
                for c in 0..=4 {
                    let v = [a, b, c];
                    if pressure(v) == [TARGET; 3] {
                        solutions.push(v);
                    }
                }
            }
        }
        assert_eq!(solutions, [SOLUTION]);
    }

    #[test]
    fn emergency_flow_charges_in_order_and_fires_once() {
        let mut panel = Panel::default();
        assert_eq!(panel.readings(), [4, 0, 5]);
        assert!(!panel.pump(true, 0.2));
        assert_eq!(panel.readings(), [5, 0, 5]);
        for _ in 0..11 {
            assert!(!panel.pump(true, 0.1));
        }
        assert!(panel.pump(true, 0.1));
        assert_eq!(panel.readings(), [10; 3]);
        assert_eq!(panel.priming(), 1.);
        assert!(!panel.pump(true, 0.1));
    }

    #[test]
    fn emergency_release_can_resume_or_return_to_manual() {
        use KeyboardKey::*;
        let mut panel = Panel::default();
        assert!(!panel.pump(true, 0.7));
        let half = panel.priming();
        assert!(!panel.pump(false, 0.3));
        assert_eq!(panel.priming(), half);
        assert!(!panel.pump(false, 0.3));
        assert!(panel.priming() > 0. && panel.priming() < half);
        assert!(!panel.pump(true, 0.3));
        assert!(panel.priming() > half);
        assert!(!panel.key(KEY_UP));
        assert!(panel.manual);
        assert_eq!(panel.readings(), [6, 0, 6]);
        assert_eq!(panel.priming(), 0.);
        assert!(panel.pump(true, PRIME_SECS));
        assert_eq!(panel.readings(), [10; 3]);
    }

    #[test]
    fn practice_reversible_and_open_once() {
        use KeyboardKey::*;
        let mut panel = Panel::default();
        panel.key(KEY_DOWN);
        assert_eq!(panel.levels, [0; 3]);
        panel.key(KEY_UP);
        assert_eq!(pressure(panel.levels), [6, 0, 6]);
        assert!(!panel.key(KEY_ENTER));
        panel.key(KEY_DOWN);
        assert_eq!(panel.levels, [0; 3]);
        panel.key(KEY_LEFT);
        assert_eq!(panel.selected, 2);
        panel.key(KEY_UP);
        panel.key(KEY_H);
        assert!(panel.hint);
        panel.key(KEY_R);
        assert_eq!(panel.selected, 0);
        assert_eq!(panel.levels, [0; 3]);
        assert!(!panel.hint);
        for k in [KEY_UP, KEY_RIGHT, KEY_UP, KEY_UP, KEY_UP, KEY_UP, KEY_RIGHT, KEY_UP, KEY_UP] {
            assert!(!panel.key(k));
        }
        assert!(panel.key(KEY_ENTER));
        assert!(!panel.key(KEY_ENTER));
    }
}
