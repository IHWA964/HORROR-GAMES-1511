// v14 폰 스킨: 구형 단색 LCD 폰 화면. 수치는 ui_spec.md 2절과 공통 규칙을 따른다.
// 폰 안은 녹회색 LCD 색을 쓴다(연출 기획 지정). 글꼴은 text::draw_mono(모노스페이스)를 쓴다.
// phone_apps.rs가 그리고, 글자는 pt::draw(그림자 1px 포함)로 그린다.
#![allow(dead_code)]

use raylib::prelude::*;

use crate::phone_rules::App;
use crate::text::{self, UiFont};

pub const LCD_BG: Color = Color::new(16, 20, 17, 255); // 어두운 녹회색 바탕
pub const INK: Color = Color::new(170, 190, 160, 255); // 연한 연녹색 글자
pub const INK_DIM: Color = Color::new(96, 112, 92, 255); // 비활성 글자
const SHADOW: Color = Color::new(14, 13, 12, 180); // 글자 뒤 그림자(명세 0절)
const SCAN_A: u8 = 20; // 스캔라인 알파(명세 0.08)
const SCREEN_DIM_A: u8 = 217; // 화면 전체 어둠 알파(명세 0.85)
pub const POWER_ON_S: f32 = 0.25; // 화면 켜짐 효과 시간
pub const TYPE_CHAR_S: f32 = 0.03; // 타자기: 한 글자당 시간(명세 6절)
pub const STATUS_H: i32 = 22; // 상단 상태줄 높이
pub const ROW_H: i32 = 36; // 목록 한 줄 높이

// 폰 글자 한 줄: 1px 그림자를 깔고 밝은 글은 INK, 어두운 글은 INK_DIM으로 그린다.
pub fn draw_text(d: &mut RaylibDrawHandle<'_>, font: &UiFont, s: &str, x: i32, y: i32, size: i32, color: Color) {
    let lum = (color.r as u32 + color.g as u32 + color.b as u32) / 3;
    let ink = if lum < 120 { INK_DIM } else { INK };
    text::draw_mono(d, font, s, x + 1, y + 1, size, SHADOW);
    text::draw_mono(d, font, s, x, y, size, ink);
}

// phone_apps.rs가 text::draw 대신 쓰는 이름(같은 인자 순서).
pub mod pt {
    use crate::text::UiFont;
    use raylib::prelude::*;

    pub fn draw(d: &mut RaylibDrawHandle<'_>, font: &UiFont, s: &str, x: i32, y: i32, size: i32, color: Color) {
        super::draw_text(d, font, s, x, y, size, color);
    }
}

// 배터리 20% 아래에서 화면이 어두워진다(0.7~1.0 배율).
pub fn battery_dim(battery: f32) -> f32 {
    let b = battery.clamp(0.0, 1.0);
    if b >= 0.2 { 1.0 } else { 0.7 + 0.3 * (b / 0.2) }
}

// 깜빡임 세기 0~1. reduce_flicker이면 0(정지).
pub fn flicker(t: f32, reduce_flicker: bool) -> f32 {
    if reduce_flicker { 0.0 } else { ((t * 13.7).sin() * (t * 3.1).cos()).max(0.0) }
}

// 타자기: 지금까지 보일 글자 수. reduce_motion이면 전부 보인다.
pub fn type_budget(age: f32, reduce_motion: bool) -> usize {
    if reduce_motion {
        usize::MAX
    } else if age < 0.0 {
        0
    } else {
        (age / TYPE_CHAR_S) as usize
    }
}

// 줄의 앞부분 글자만 남기고 budget에서 쓴 만큼 줄인다.
pub fn typed_prefix(line: &str, budget: &mut usize) -> String {
    let n = line.chars().count();
    let take = n.min(*budget);
    *budget -= take;
    line.chars().take(take).collect()
}

// 인증샷의 뷰파인더는 게임 장면 자체다. LCD 감광과 스캔라인은 패널 안에서만 쓴다.
fn backdrop_alpha(app: Option<App>) -> u8 {
    if app == Some(App::Camera) { 0 } else { SCREEN_DIM_A }
}

pub fn draw_backdrop(d: &mut RaylibDrawHandle<'_>, sw: i32, sh: i32, app: Option<App>) {
    let alpha = backdrop_alpha(app);
    if alpha != 0 {
        d.draw_rectangle(0, 0, sw, sh, Color::new(LCD_BG.r, LCD_BG.g, LCD_BG.b, alpha));
        return;
    }
    // 컵과 신문지를 가리지 않도록 네 모서리만 표시한다.
    let half = (sh / 10).clamp(36, 96);
    let len = half / 5;
    for sx in [-1, 1] {
        for sy in [-1, 1] {
            let x = sw / 2 + sx * half;
            let y = sh / 2 + sy * half;
            let left = x.min(x - sx * len);
            let top = y.min(y - sy * len);
            d.draw_rectangle(left - 1, y - 1, len + 4, 4, SHADOW);
            d.draw_rectangle(x - 1, top - 1, 4, len + 4, SHADOW);
            d.draw_rectangle(left, y, len + 2, 2, INK);
            d.draw_rectangle(x, top, 2, len + 2, INK);
        }
    }
}

// 사각 패널 바탕, 1px 바깥선과 2px 안쪽선(명세 2-1).
pub fn draw_frame(d: &mut RaylibDrawHandle<'_>, x0: i32, y0: i32, w: i32, h: i32) {
    d.draw_rectangle(x0, y0, w, h, LCD_BG);
    d.draw_rectangle_lines(x0, y0, w, h, Color::new(INK.r, INK.g, INK.b, 90));
    d.draw_rectangle_lines(x0 + 3, y0 + 3, w - 6, h - 6, INK_DIM);
    d.draw_rectangle_lines(x0 + 4, y0 + 4, w - 8, h - 8, INK_DIM);
}

// 상단 상태줄(높이 22): 신호 3칸, 배터리 4칸과 퍼센트. 시간 표시는 없다.
pub fn draw_status(d: &mut RaylibDrawHandle<'_>, font: &UiFont, x0: i32, y0: i32, w: i32, battery: f32) {
    let top = y0 + 6;
    for i in 0..3i32 {
        let h = 4 + 3 * i;
        let col = if i < 2 { INK } else { INK_DIM };
        d.draw_rectangle(x0 + 16 + i * 6, top + 10 - h, 4, h, col);
    }
    let b = battery.clamp(0.0, 1.0);
    let cells = (b * 4.0).ceil() as i32;
    let bx = x0 + w - 96;
    for i in 0..4i32 {
        let cx = bx + i * 9;
        if i < cells {
            d.draw_rectangle(cx, top + 2, 7, 10, INK);
        } else {
            d.draw_rectangle_lines(cx, top + 2, 7, 10, INK_DIM);
        }
    }
    let pct = (b * 100.0).round() as i32;
    draw_text(d, font, &format!("{pct}%"), x0 + w - 56, top + 1, 12, INK);
    d.draw_rectangle(x0 + 8, y0 + STATUS_H, w - 16, 1, INK_DIM);
}

// 켜짐 효과(가운데 밝은 가로선이 0.25초 동안 벌어짐), 스캔라인, 배터리 어둠과 깜빡임.
pub fn draw_overlays(d: &mut RaylibDrawHandle<'_>, x0: i32, y0: i32, w: i32, h: i32, battery: f32, age: f32, reduce_motion: bool, reduce_flicker: bool, t: f32) {
    if !reduce_motion && age >= 0.0 && age < POWER_ON_S {
        let k = age / POWER_ON_S;
        let band = 2 + ((h - 2) as f32 * k) as i32;
        let top = (h - band) / 2;
        d.draw_rectangle(x0, y0, w, top, LCD_BG);
        d.draw_rectangle(x0, y0 + top + band, w, h - top - band, LCD_BG);
        d.draw_rectangle(x0, y0 + h / 2 - 1, w, 2, INK);
    }
    let mut y = 0;
    while y < h {
        d.draw_rectangle(x0, y0 + y, w, 1, Color::new(0, 0, 0, SCAN_A));
        y += 2;
    }
    let dark = (1.0 - battery_dim(battery)) * 120.0 + flicker(t, reduce_flicker) * 14.0;
    let a = dark.clamp(0.0, 255.0) as u8;
    if a > 0 {
        d.draw_rectangle(x0, y0, w, h, Color::new(0, 0, 0, a));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::phone::{back_rect, frame_origin, list_row_rect, panel_rect, PHONE_H, PHONE_W};
    use crate::phone_wrap::wrap_with;

    #[test]
    fn typed_prefix_cuts_by_chars() {
        let mut b = 3;
        assert_eq!(typed_prefix("안녕하세요", &mut b), "안녕하");
        assert_eq!(b, 0);
        assert_eq!(typed_prefix("abc", &mut b), "");
    }

    #[test]
    fn type_budget_grows_and_reduce_shows_all() {
        assert_eq!(type_budget(-1.0, false), 0);
        assert_eq!(type_budget(0.1, false), 3);
        assert_eq!(type_budget(0.0, true), usize::MAX);
    }

    #[test]
    fn battery_dim_only_below_twenty_percent() {
        assert_eq!(battery_dim(1.0), 1.0);
        assert_eq!(battery_dim(0.2), 1.0);
        assert!((battery_dim(0.0) - 0.7).abs() < 1e-6);
        assert!(battery_dim(0.1) < battery_dim(0.15));
    }

    #[test]
    fn flicker_stops_when_reduced() {
        for i in 0..50 {
            assert_eq!(flicker(i as f32 * 0.37, true), 0.0);
            let f = flicker(i as f32 * 0.37, false);
            assert!((0.0..=1.0).contains(&f));
        }
    }

    #[test]
    fn wrapped_lines_fit_panel_width_at_small_size() {
        // 글자 15px 기준 근사: ASCII 0.55칸, 그 밖 1칸(모노 한글 폭)
        let width = |s: &str| s.chars().map(|c| if c.is_ascii() { 8.25 } else { 15.0 }).sum::<f32>();
        let max = (PHONE_W - 48) as f32;
        let text = "의뢰 확인: 302호 청소 의뢰가 도착했습니다. 1호 문을 열고 쓰레기, 얼룩, 창문을 확인한 뒤 컵 사진을 찍으세요. Check the window and the cup, then take the photo.";
        for line in wrap_with(text, max, &width) {
            assert!(width(&line) <= max, "넘친 줄: {line}");
        }
    }

    #[test]
    fn panel_and_rows_stay_in_safe_area() {
        for (sw, sh) in [(1280, 720), (1920, 1080)] {
            let (x0, y0) = frame_origin(sw, sh);
            assert!(x0 >= 64 && y0 >= 36, "안전영역 밖 {sw}x{sh}");
            assert!(x0 + PHONE_W <= sw - 64 && y0 + PHONE_H <= sh - 36);
            let (_, ry, _, rh) = list_row_rect(x0, y0, 7);
            let (_, by, _, _) = back_rect(x0, y0, PHONE_H);
            assert!(ry + rh < by, "마지막 목록 칸이 뒤로 칸과 겹침");
            assert_eq!(rh, ROW_H);
        }
    }

    #[test]
    fn only_camera_preserves_scene_exposure() {
        assert_eq!(backdrop_alpha(None), 217);
        for app in crate::phone_rules::APPS {
            let expected = if app == App::Camera { 0 } else { 217 };
            assert_eq!(backdrop_alpha(Some(app)), expected);
        }
    }

    #[test]
    fn camera_keeps_center_and_back_button_clear() {
        for (sw, sh) in crate::ux_options::RESOLUTIONS.into_iter().chain([(640, 360), (1024, 768)]) {
            let (x, y, w, h) = panel_rect(sw, sh, Some(App::Camera));
            let half = (sh / 10).clamp(36, 96);
            assert!(x > sw / 2 + half || y > sh / 2 + half);
            let (bx, by, bw, bh) = back_rect(x, y, h);
            assert!(bx >= x && by >= y && bx + bw <= x + w && by + bh <= y + h);
            assert!(x >= 0 && y >= 0 && x + w <= sw && y + h <= sh);
        }
    }

    #[test]
    fn phone_strings_have_keys_in_both_languages() {
        let en = include_str!("../data/lang/en.txt");
        let ko = include_str!("../data/lang/ko.txt");
        for k in [["phone", "chat", "me="].join("."), ["phone", "chat", "them="].join(".")] {
            let k = k.as_str();
            assert!(en.contains(k), "en 빠짐 {k}");
            assert!(ko.contains(k), "ko 빠짐 {k}");
        }
    }
}
