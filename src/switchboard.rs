//! 관리실 통화 녹음기. 녹음을 반복 재생해도 등록 순서는 바뀌지 않는다.
use crate::{
    game::GameState,
    i18n::Texts,
    text::{self, UiFont},
};
use KeyboardKey::*;
use raylib::prelude::*;

const ORDER: [u8; 3] = [2, 3, 1];
const UNIT: [u8; 3] = [3, 0, 2];
const NUM: [KeyboardKey; 10] =
    [KEY_ZERO, KEY_ONE, KEY_TWO, KEY_THREE, KEY_FOUR, KEY_FIVE, KEY_SIX, KEY_SEVEN, KEY_EIGHT, KEY_NINE];
const PAD: [KeyboardKey; 10] =
    [KEY_KP_0, KEY_KP_1, KEY_KP_2, KEY_KP_3, KEY_KP_4, KEY_KP_5, KEY_KP_6, KEY_KP_7, KEY_KP_8, KEY_KP_9];
const DURATION: f32 = 6.0;
const CLIP: f32 = 3.8;

#[derive(Default)]
pub struct Deck {
    tape: Option<u8>,
    seen: u8,
    order: Vec<u8>,
    digits: Vec<u8>,
    elapsed: f32,
    auto: bool,
    notice: Option<&'static str>,
    solved: bool,
}

impl Deck {
    fn dialing(&self) -> bool {
        self.order.len() == 3
    }

    // 세대 녹음은 1~3, 실제 수신 대기는 0. 같은 릴이 여러 프레임 이어질 수 있다.
    pub fn playing(&self) -> Option<u8> {
        if self.solved {
            None
        } else if self.auto && self.dialing() {
            Some(0)
        } else if !self.dialing() && self.elapsed < DURATION {
            self.tape
        } else {
            None
        }
    }

    fn select(&mut self, n: u8) {
        self.tape = Some(n);
        self.seen |= 1 << n;
    }

    fn advance(&mut self, dt: f32) {
        if self.tape.is_some() && !self.dialing() {
            self.elapsed += dt.max(0.);
            if !self.auto {
                self.elapsed = self.elapsed.min(DURATION);
            }
        }
        if self.auto && !self.dialing() {
            // 프레임이 밀려도 직전 테이프의 남은 시간을 다음 릴에 넘긴다.
            while self.elapsed + 0.00001 >= CLIP && !self.dialing() {
                self.elapsed = (self.elapsed - CLIP).max(0.);
                let i = self.order.len();
                self.order.push(ORDER[i]);
                self.digits.push(UNIT[i]);
                if self.dialing() {
                    self.tape = None;
                } else {
                    self.select(ORDER[i + 1]);
                }
            }
        }
    }

    pub fn input(&mut self, rl: &RaylibHandle, dt: f32) -> bool {
        self.advance(dt);
        let keys = [KEY_R, KEY_LEFT, KEY_SPACE, KEY_ENTER, KEY_KP_ENTER].into_iter().chain(NUM).chain(PAD);
        keys.into_iter().find(|&k| rl.is_key_pressed(k)).is_some_and(|k| self.key(k))
    }

    pub(crate) fn key(&mut self, k: KeyboardKey) -> bool {
        if self.solved {
            return false;
        }
        self.notice = None;
        if k == KEY_R {
            *self = Self::default();
            return false;
        }
        if self.auto {
            if self.dialing() && k == KEY_SPACE {
                self.solved = true;
                return true;
            }
            // 재생 중 스페이스를 다시 눌러도 녹음이 누락되거나 중복 등록되지 않는다.
            return false;
        }
        match k {
            KEY_LEFT => {
                if self.digits.pop().is_none() {
                    self.order.pop();
                }
            }
            KEY_SPACE if !self.dialing() => {
                if let Some(n) = self.tape {
                    if self.order.contains(&n) {
                        self.notice = Some("deck.same");
                    } else {
                        self.order.push(n);
                        if !self.dialing() {
                            self.notice = Some("deck.booked");
                        } else if self.order != ORDER {
                            self.order.clear();
                            self.notice = Some("deck.wrong");
                        }
                    }
                } else {
                    self.auto = true;
                    self.select(ORDER[0]);
                }
            }
            KEY_ENTER | KEY_KP_ENTER if self.dialing() => {
                if self.digits.len() < 3 {
                    self.notice = Some("deck.short");
                } else if self.digits != UNIT {
                    self.digits.clear();
                    self.notice = Some("deck.bad");
                } else {
                    self.solved = true;
                    return true;
                }
            }
            _ => {
                if let Some(n) = NUM.iter().zip(PAD).position(|(&a, b)| a == k || b == k).map(|v| v as u8) {
                    if self.dialing() {
                        if self.digits.len() < 3 {
                            self.digits.push(n);
                        }
                    } else if (1..=3).contains(&n) {
                        self.select(n);
                        self.elapsed = 0.;
                    }
                }
            }
        }
        false
    }
}

const INK: u32 = 0x322e26;
const BRASS: u32 = 0xb8a681;
const IVORY: u32 = 0xede3c7;
const RED: u32 = 0x943c27;
const GREEN: u32 = 0xb6eca4;
const MUTED: u32 = 0x78af84;
const BLACK: u32 = 0x171914;
fn rgb(c: u32) -> Color {
    Color::new((c >> 16) as u8, (c >> 8) as u8, c as u8, 255)
}

// 레이아웃은 1120×640 기준이다. 글꼴은 최종 해상도에서 직접 그린다.
struct Face<'a, 'b> {
    d: &'a mut RaylibDrawHandle<'b>,
    font: &'a UiFont,
    corner: Vector2,
    scale: f32,
}
impl Face<'_, '_> {
    fn point(&self, x: f32, y: f32) -> Vector2 {
        self.corner + Vector2::new(x, y) * self.scale
    }
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, r: f32, c: u32) {
        let p = self.point(x as f32, y as f32);
        let area = Rectangle::new(p.x, p.y, (w as f32 * self.scale).max(1.), (h as f32 * self.scale).max(1.));
        if r > 0. {
            self.d.draw_rectangle_rounded(area, r, 6, rgb(c));
        } else {
            self.d.draw_rectangle_rec(area, rgb(c));
        }
    }
    fn disc(&mut self, x: i32, y: i32, r: f32, c: u32) {
        let p = self.point(x as f32, y as f32);
        self.d.draw_circle(p.x.round() as i32, p.y.round() as i32, (r * self.scale).max(1.), rgb(c));
    }
    fn spoke(&mut self, x: i32, y: i32, start: f32, end: f32, angle: f32, thick: f32, c: u32) {
        let (s, co) = angle.sin_cos();
        let v = |r| self.point(x as f32 + co * r, y as f32 + s * r);
        self.d.draw_line_ex(v(start), v(end), (self.scale * thick).max(1.), rgb(c));
    }
    fn label(&mut self, s: &str, x: i32, y: i32, max: i32, size: i32, c: u32) {
        let p = self.point(x as f32, y as f32);
        let mut h = (size as f32 * self.scale).round() as i32;
        while h > 6 && text::width_mono(self.font, s, h) > (max as f32 * self.scale) as i32 {
            h -= 1;
        }
        text::draw_mono(self.d, self.font, s, p.x.round() as i32, p.y.round() as i32, h.max(1), rgb(c));
    }
    fn screw(&mut self, x: i32, y: i32) {
        self.disc(x, y + 1, 7., 0x453f31);
        self.disc(x, y - 1, 6., 0x9e937a);
        self.spoke(x, y - 1, -5., 5., (x + y) as f32 * 0.16, 2., INK);
    }

    fn recorder(&mut self, t: f32, playing: bool) {
        self.rect(35, 79, 345, 323, 0.06, 0x6b604d);
        self.rect(38, 82, 339, 318, 0.05, INK);
        // 압착 철망과 알루미늄 창
        for i in 0..10 {
            for j in 0..12 {
                let (x, y) = (54 + 25 * j + 4 * (i % 2), 96 + 8 * i);
                self.rect(x, y + 1, 21, 5, 0.0, 0x73684e);
                self.rect(x, y - 1, 21, 5, 0.0, 0x0f100c);
            }
        }
        self.rect(51, 188, 313, 200, 0.08, BLACK);
        self.rect(56, 192, 303, 191, 0.07, 0x49463c);
        self.rect(65, 201, 285, 138, 0.08, 0xddd0ae);
        self.rect(65, 229, 285, 8, 0., RED);
        self.rect(65, 239, 285, 4, 0., 0xc37e36);
        self.label("A   /   C-60              NORMAL  EQ", 78, 205, 259, 16, INK);
        self.rect(78, 250, 258, 80, 0.95, 0x27241f);
        self.rect(165, 266, 84, 47, 0.18, 0x130f0d);
        self.rect(174, 271, 66, 37, 0.06, 0x766852);
        for j in 0..9 {
            self.rect(177 + 7 * j, 274, 2, if j % 4 == 0 { 13 } else { 6 }, 0., INK);
        }
        self.rect(176 + (t * 56.) as i32, 291, 5, 14, 0., 0xf4b457);
        for (x, fill) in [(121, 1. - t), (294, t)] {
            self.disc(x, 290, 38., 0x100f0d);
            self.disc(x, 290, 23. + fill * 13., 0x694636);
            self.disc(x, 290, 22., BRASS);
            self.disc(x, 290, 16., BLACK);
            for n in 0..6 {
                self.spoke(x, 290, 10., 17., t * 9. + n as f32 * std::f32::consts::TAU / 6., 5., IVORY);
            }
        }
        for x in [78, 337] {
            self.screw(x, 361);
        }
        self.rect(110, 348, 195, 30, 0.22, 0x37342b);
        for x in [134, 281] {
            self.disc(x, 363, 7., BLACK);
        }
        self.rect(162, 354, 91, 16, 0.3, BLACK);
        self.rect(168, 361, 79, 4, 0., 0x90694b);
        self.disc(335, 213, 5., if playing { 0xd04a22 } else { 0x64513b });
    }
}

impl Deck {
    pub fn draw(&self, d: &mut RaylibDrawHandle<'_>, s: &GameState, texts: &Texts, font: &UiFont) {
        let (w, h) = (s.screen_w, s.screen_h);
        d.draw_rectangle(0, 0, w, h, Color::new(8, 9, 6, 212));
        let scale = (w as f32 / 1160.).min(h as f32 / 672.).max(0.01);
        let corner = Vector2::new((w as f32 - 1120. * scale) * 0.5, (h as f32 - 640. * scale) * 0.5);
        let mut ui = Face { d, font, corner, scale };
        let tr = |k: &str| texts.get(k).map(String::as_str).unwrap_or("?");
        let dialing = self.dialing();
        let incoming = self.playing() == Some(0);
        let playing = self.playing().is_some_and(|n| n > 0);
        let duration = if self.auto { CLIP } else { DURATION };
        let t = if dialing { 1. } else { self.elapsed / duration };
        ui.rect(4, 10, 1116, 632, 0.07, 0x080804);
        ui.rect(0, 0, 1120, 633, 0.06, 0x716653);
        ui.rect(0, 0, 1120, 625, 0.06, 0xe0d7bd);
        ui.rect(5, 6, 1110, 614, 0.05, 0xcabfa4);
        for i in 1..95 {
            ui.rect(21 + (i * 173) % 1040, 13 + (i * 127) % 595, 2 + (i * 27) % 11, 1, 0., 0xafa58a);
        }
        for x in [20, 1100] {
            for y in [21, 604] {
                ui.screw(x, y);
            }
        }
        ui.rect(36, 27, 11, 30, 0., RED);
        ui.label(tr("deck.title"), 58, 25, 283, 30, INK);
        ui.label(tr("deck.subtitle"), 356, 32, 372, 19, INK);
        ui.disc(765, 42, 9., INK);
        ui.disc(765, 41, 6., if incoming { 0x81c875 } else { 0xe05c31 });
        ui.label(tr("deck.speaker"), 783, 32, 75, 18, INK);
        ui.label(tr("deck.exit"), 884, 32, 196, 17, INK);
        ui.recorder(if s.access.reduce_flicker { 0.5 } else { t }, playing);
        for i in 1..=3u8 {
            let y = 414 + 52 * (i as i32 - 1);
            let active = self.tape == Some(i) && !dialing;
            let offset = if active { 4 } else { 0 };
            ui.rect(35, y, 345, 48, 0.18, INK);
            ui.rect(39, y + 3 + offset, 337, 38, 0.12, if active { 0xe9b661 } else { IVORY });
            ui.rect(42, y + 4 + offset, 330, 2, 0., 0xfaf2cd);
            ui.rect(50, y + 9 + offset, 36, 26, 0.12, INK);
            ui.label(&i.to_string(), 62, y + 10 + offset, 18, 20, IVORY);
            ui.label(tr(&format!("deck.{i}")), 100, y + 10 + offset, 233, 20, INK);
            ui.disc(352, y + 22 + offset, 7., INK);
            ui.disc(352, y + 21 + offset, 4., if self.seen & (1 << i) != 0 { 0x75c96a } else { 0x625b49 });
        }
        // 광택이 남은 녹색 수신창과 레벨 미터
        ui.rect(399, 79, 686, 249, 0.09, 0x645946);
        ui.rect(402, 82, 680, 243, 0.08, BLACK);
        ui.rect(417, 96, 650, 214, 0.1, 0x112c23);
        for i in 0..48 {
            ui.rect(426, 106 + i * 4, 632, 1, 0., 0x143226);
        }
        let source = match self.tape {
            _ if incoming || self.solved => tr("deck.linked"),
            _ if dialing => tr("deck.dial"),
            Some(1) => tr("deck.1"),
            Some(2) => tr("deck.2"),
            Some(3) => tr("deck.3"),
            _ => tr("deck.ready"),
        };
        ui.label(source, 442, 112, 340, 21, GREEN);
        let stamp = match self.tape {
            _ if incoming => "TEL    302    LIVE",
            _ if dialing => "TEL    ---",
            Some(1) => "TAPE  01     00:07",
            Some(2) => "TAPE  02     23:51",
            Some(3) => "TAPE  03     00:00",
            _ => "AUTO    /    03",
        };
        ui.label(stamp, 837, 113, 202, 17, MUTED);
        ui.rect(443, 145, 594, 1, 0., 0x406247);
        let (a, b) = if incoming {
            (tr("deck.live1"), tr("deck.live2"))
        } else if dialing {
            (tr("deck.route"), tr("deck.connect"))
        } else if let Some(i) = self.tape {
            (tr(&format!("deck.{i}a")), tr(&format!("deck.{i}b")))
        } else {
            (tr("deck.intro"), tr("deck.goal"))
        };
        ui.label(a, 441, 163, 605, 24, GREEN);
        ui.label(b, 441, 204, 605, 23, 0xe0f5c4);
        for j in 0..61 {
            let level = if incoming && !s.access.reduce_flicker {
                ((s.clock_s * 6. + j as f32 * 0.39).sin() * (j as f32 * 0.89).cos() * 16.).abs() as i32
            } else if playing && !s.access.reduce_flicker {
                ((t * 25. + j as f32 * 1.27).sin() * (j as f32 * 0.47).cos() * 19.).abs() as i32
            } else if playing {
                5 + j % 7
            } else {
                0
            };
            ui.rect(444 + j * 10, 271 - level, 5, 3 + 2 * level, 0., if j > 54 { 0xc49255 } else { 0x6cad74 });
        }
        ui.rect(399, 341, 686, 220, 0.06, 0x897c66);
        ui.rect(402, 343, 680, 214, 0.04, 0xefe6ca);
        let trace = dialing || self.auto;
        ui.label(tr(if trace { "deck.trace" } else { "deck.seq" }), 422, 358, 242, 22, INK);
        ui.label(
            tr(if incoming {
                "deck.ringing"
            } else if trace {
                "deck.press"
            } else if self.tape.is_some() {
                "deck.tune"
            } else {
                "deck.listen"
            }),
            803,
            361,
            254,
            17,
            RED,
        );
        for i in 0..3 {
            let x = 421 + i as i32 * 216;
            let reveal = self.auto && !dialing && i == self.order.len() && self.elapsed >= CLIP * 0.45;
            let value = if reveal {
                UNIT.get(i)
            } else if trace {
                self.digits.get(i)
            } else {
                self.order.get(i)
            };
            ui.rect(x, 392, 205, 84, 0.10, 0x978a70);
            ui.rect(x + 2, 394, 201, 78, 0.09, 0x24251e);
            let mark = match value {
                Some(n) => format!("{n}"),
                None => "_".into(),
            };
            ui.label(&mark, x + 91, 395, 40, 39, if trace { GREEN } else { 0xffc675 });
            let tape = if reveal { ORDER.get(i) } else { self.order.get(i) };
            if let Some(n) = tape {
                ui.label(tr(&format!("deck.{n}{}", if trace { "n" } else { "" })), x + 15, 445, 176, 16, IVORY);
            } else {
                ui.label(&format!("0{}", i + 1), x + 13, 405, 35, 15, BRASS);
            }
        }
        let status = self.notice.unwrap_or(if self.solved {
            "deck.done"
        } else if incoming {
            "deck.answer"
        } else if self.auto {
            "deck.running"
        } else if dialing {
            "deck.dial"
        } else if self.tape.is_none() {
            "deck.empty"
        } else if self.order.is_empty() && !playing {
            "deck.review"
        } else {
            "deck.steps"
        });
        let action = incoming || self.tape.is_none();
        ui.label(
            tr(status),
            422,
            if action { 499 } else { 504 },
            636,
            if action { 25 } else { 19 },
            if self.notice.is_some() || action { RED } else { INK },
        );
        ui.rect(45, 575, 1030, 1, 0., 0x96886b);
        let hint = if self.auto {
            "deck.stop"
        } else if self.tape.is_none() {
            "deck.manual"
        } else if dialing {
            "deck.numbers"
        } else {
            "deck.keys"
        };
        ui.label(tr(hint), 53, 587, 1015, 19, INK);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_space_presses_link_the_calls() {
        let mut d = Deck::default();
        assert_eq!(d.playing(), None);
        assert!(!d.key(KEY_SPACE));
        for n in ORDER {
            assert_eq!(d.playing(), Some(n));
            assert!(!d.key(KEY_SPACE));
            assert!(!d.key(KEY_THREE));
            d.advance(CLIP);
        }
        assert_eq!(d.order, ORDER);
        assert_eq!(d.digits, UNIT);
        assert_eq!(d.playing(), Some(0));
        d.advance(20.);
        assert!(d.key(KEY_SPACE));
        assert_eq!(d.playing(), None);
        assert!(!d.key(KEY_SPACE));
    }

    #[test]
    fn elapsed_time_carries_over_and_reset_restores_manual_play() {
        let mut d = Deck::default();
        d.key(KEY_SPACE);
        d.advance(11.4);
        assert_eq!(d.playing(), Some(0));
        assert!(!d.key(KEY_R));
        assert_eq!(d.playing(), None);
        assert!(d.order.is_empty() && d.digits.is_empty());
        d.key(KEY_ONE);
        d.advance(DURATION);
        assert_eq!(d.playing(), None);
        assert!(!d.key(KEY_SPACE));
        assert_eq!(d.order, [1]);
    }

    #[test]
    fn order_required_and_success_only_once() {
        let mut d = Deck::default();
        for k in [KEY_THREE, KEY_ZERO, KEY_TWO, KEY_ENTER, KEY_TWO, KEY_SPACE, KEY_SPACE] {
            assert!(!d.key(k));
        }
        assert_eq!(d.order, [2]);
        for k in [KEY_THREE, KEY_SPACE, KEY_ONE, KEY_SPACE, KEY_THREE, KEY_ZERO, KEY_TWO] {
            assert!(!d.key(k));
        }
        assert!(d.key(KEY_ENTER));
        assert!(!d.key(KEY_ENTER));
    }
    #[test]
    fn wrong_order_and_number_can_be_corrected() {
        let mut d = Deck::default();
        for k in [KEY_ONE, KEY_SPACE, KEY_TWO, KEY_SPACE, KEY_THREE, KEY_SPACE] {
            d.key(k);
        }
        assert_eq!(d.notice, Some("deck.wrong"));
        assert!(d.order.is_empty());
        for k in [KEY_TWO, KEY_SPACE, KEY_THREE, KEY_SPACE, KEY_ONE, KEY_SPACE, KEY_ONE, KEY_TWO, KEY_THREE, KEY_ENTER]
        {
            assert!(!d.key(k));
        }
        assert_eq!(d.notice, Some("deck.bad"));
        for k in [KEY_KP_3, KEY_KP_0, KEY_KP_1, KEY_LEFT, KEY_KP_2] {
            assert!(!d.key(k));
        }
        assert!(d.key(KEY_KP_ENTER));
    }

    #[test]
    fn exactly_one_sequence_opens_the_dialer() {
        let mut accepted = Vec::new();
        for a in 1..=3 {
            for b in 1..=3 {
                for c in 1..=3 {
                    let mut d = Deck::default();
                    for clip in [a, b, c] {
                        d.key(NUM[clip]);
                        d.key(KEY_SPACE);
                    }
                    if d.dialing() {
                        accepted.push([a, b, c]);
                    }
                }
            }
        }
        assert_eq!(accepted, [[2, 3, 1]]);
    }

    #[test]
    fn replay_does_not_change_order_and_reset_allows_retry() {
        let mut d = Deck::default();
        for k in [KEY_TWO, KEY_SPACE, KEY_ONE, KEY_TWO, KEY_ONE] {
            d.key(k);
        }
        assert_eq!(d.order, [2]);
        d.key(KEY_R);
        assert!(d.tape.is_none() && d.order.is_empty() && d.seen == 0);
        for k in [KEY_TWO, KEY_SPACE, KEY_THREE, KEY_SPACE, KEY_ONE, KEY_SPACE, KEY_ENTER] {
            assert!(!d.key(k));
        }
        assert_eq!(d.notice, Some("deck.short"));
        d.key(KEY_LEFT);
        assert!(!d.dialing());
        assert_eq!(d.order, [2, 3]);
    }
}
