// 타이틀 화면. 복도 끝 문 쪽으로 천천히 움직이는 복도 장면 위에 제목과 메뉴 여섯 줄을 보여준다.
// 마우스와 키보드(방향키, Enter, Esc) 모두 된다. 메뉴 고르기는 menu::pick_at을 쓴다.
// 줄 글자는 칸 가운데에 맞춘다. 줄 높이와 글자 크기는 창 높이에서 정한다(640x360, 1280x720, 1920x1080).
// 카메라 움직임 줄이기를 켜면 배경이 움직이지 않고, 깜빡임 줄이기를 켜면 등이 깜빡이지 않는다.
use raylib::prelude::*;

use crate::i18n::{self, Texts};
use crate::menu;
use crate::text::{self, UiFont};

// 타이틀 줄 번호. 순서는 TITLE_KEYS와 같다.
pub const T_NEW: usize = 0;
pub const T_CONTINUE: usize = 1;
pub const T_SLOTS: usize = 2;
pub const T_SETTINGS: usize = 3;
pub const T_CREDITS: usize = 4;
pub const T_QUIT: usize = 5;
pub const TITLE_ROWS: usize = 6;

pub const TITLE_KEYS: [&str; TITLE_ROWS] = [
    "title.new_game",
    "title.continue",
    "title.load_slot",
    "title.settings",
    "title.credits",
    "title.quit",
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum TitleOut {
    Stay,
    NewGame,
    Continue,
    Slots,
    Settings,
    Credits,
    Quit,
}

// 글자 크기: 창 높이의 1/24, 14~34픽셀. 줄 높이보다 작게 쓴다.
pub fn row_font(sh: i32) -> i32 {
    (sh / 24).clamp(14, 34)
}

// 줄 위치. 세로는 창 높이의 36%에서 시작하고, 가로는 창 너비의 42%(260~520픽셀)다.
// 640x360에서도 여섯 줄과 아래 안내가 창 안에 들어간다.
pub fn row_rect(sw: i32, sh: i32, i: usize) -> Rectangle {
    let fs = row_font(sh) as f32;
    let w = (sw as f32 * 0.42).clamp(260.0, 520.0);
    let h = fs + 12.0;
    let gap = 4.0;
    let top = sh as f32 * 0.36;
    Rectangle::new((sw as f32 - w) / 2.0, top + i as f32 * (h + gap), w, h)
}

// 입력 한 번. has_save가 false면 이어하기 줄은 고를 수 없다. 슬롯 줄은 화면에서 고른다.
pub fn update(rl: &RaylibHandle, sw: i32, sh: i32, cursor: &mut usize, has_save: bool) -> TitleOut {
    let enabled = [true, has_save, true, true, true, true];
    let Some(i) = menu::pick_at(rl, cursor, &enabled, &|i: usize| row_rect(sw, sh, i)) else {
        return TitleOut::Stay;
    };
    match i {
        T_NEW => TitleOut::NewGame,
        T_CONTINUE => TitleOut::Continue,
        T_SLOTS => TitleOut::Slots,
        T_SETTINGS => TitleOut::Settings,
        T_CREDITS => TitleOut::Credits,
        T_QUIT => TitleOut::Quit,
        _ => TitleOut::Stay,
    }
}

// 줄 한 칸 그리기. 글자는 칸 가운데에 맞춘다(menu::draw_row는 칸 아래로 내려 그려서 쓰지 않는다).
// 설정, 슬롯, 키 설정, 일시정지 화면이 함께 쓴다.
pub fn draw_row(d: &mut RaylibDrawHandle<'_>, r: Rectangle, label: &str, selected: bool, enabled: bool, font: &UiFont, fs: i32) {
    let (x, y, w, h) = (r.x as i32, r.y as i32, r.width as i32, r.height as i32);
    let fill = if selected { Color::new(95, 72, 55, 200) } else { Color::new(16, 15, 14, 150) };
    d.draw_rectangle(x, y, w, h, fill);
    d.draw_rectangle_lines(x, y, w, h, Color::new(200, 180, 150, if selected { 200 } else { 70 }));
    let col = if enabled { Color::new(240, 235, 225, 255) } else { Color::new(110, 110, 110, 255) };
    text::draw(d, font, label, x + 16, y + (h - fs) / 2, fs, col);
}

// 복도 정지 장면 대신 천천히 전진하는 복도. 바닥과 천장의 띠가 소실점으로 모이고,
// 끝 문의 틈 빛이 숨 쉬듯 바뀐다. 검은 직사각형 대신 깊이와 빛으로 장면을 만든다.
fn draw_backdrop(d: &mut RaylibDrawHandle<'_>, sw: i32, sh: i32, t: f32, reduce_motion: bool, reduce_flicker: bool) {
    let t = if reduce_motion { 0.0 } else { t };
    d.clear_background(Color::BLACK);
    let horizon = sh * 52 / 100;
    d.draw_rectangle_gradient_v(0, 0, sw, horizon, Color::new(8, 8, 9, 255), Color::new(22, 20, 18, 255));
    d.draw_rectangle_gradient_v(0, horizon, sw, sh - horizon, Color::new(30, 27, 23, 255), Color::new(7, 7, 7, 255));
    // 바닥과 천장의 띠: 가까울수록 넓고 밝고, 소실점 쪽으로 천천히 밀려온다.
    let phase = (t * 0.06).fract();
    for k in 0..9 {
        let f = (k as f32 + phase) / 9.0;
        let depth = f * f;
        let y_floor = horizon + ((sh - horizon) as f32 * depth) as i32;
        let y_ceil = horizon - (horizon as f32 * depth) as i32;
        let a = (14.0 + 26.0 * depth) as u8;
        d.draw_rectangle(0, y_floor, sw, 2, Color::new(60, 55, 46, a));
        d.draw_rectangle(0, y_ceil, sw, 1, Color::new(50, 46, 40, a / 2 + 4));
    }
    // 벽 이음매: 양쪽 가장자리에서 가운데로 모인다.
    for k in 0..5 {
        let f = (k as f32 + phase) / 5.0;
        let x_off = ((sw as f32 / 2.0) * (1.0 - f)) as i32;
        let a = (8.0 + 18.0 * f) as u8;
        d.draw_rectangle(x_off, 0, 2, sh, Color::new(40, 37, 32, a));
        d.draw_rectangle(sw - x_off, 0, 2, sh, Color::new(40, 37, 32, a));
    }
    // 끝 문: 어두운 문짝에 틈 빛 한 줄. 아주 느리게 좌우로 흔들리고 숨 쉰다.
    let dw = sw / 9;
    let dh = sh * 40 / 100;
    let sway = ((t * 0.11).sin() * sw as f32 * 0.004) as i32;
    let door_x = (sw - dw) / 2 + sway;
    let door_y = horizon - dh;
    d.draw_rectangle(door_x, door_y, dw, dh, Color::new(18, 16, 15, 255));
    let breath = if reduce_flicker { 0.5 } else { 0.5 + 0.5 * (t * 0.9).sin() };
    let gl = (26.0 + 36.0 * breath) as u8;
    d.draw_rectangle(door_x + dw - 3, door_y, 3, dh, Color::new(120, 104, 74, gl));
    d.draw_rectangle(door_x, horizon - 2, dw, 2, Color::new(90, 78, 56, gl / 2));
    // 천장 등 세 개: 가까운 것이 넓고 밝다. 셋째 것은 가끔 떨린다.
    for k in 0..3 {
        let w = sw / (5 + 4 * k);
        let y = (sh as f32 * (0.06 + 0.05 * k as f32)) as i32;
        let flick = if reduce_flicker || k != 2 { 1.0 } else { 0.55 + 0.45 * (t * 7.0).sin() };
        let a = (16.0 * flick + 8.0) as u8;
        d.draw_rectangle((sw - w) / 2, y, w, 4, Color::new(200, 190, 160, a));
    }
    // 위아래 가장자리를 어둡게 눌러 화면 가장자리를 가린다.
    d.draw_rectangle_gradient_v(0, 0, sw, sh / 5, Color::new(0, 0, 0, 210), Color::new(0, 0, 0, 0));
    d.draw_rectangle_gradient_v(0, sh - sh / 4, sw, sh / 4, Color::new(0, 0, 0, 0), Color::new(0, 0, 0, 230));
}

// 제목과 줄을 그린다. 연출 시각은 메뉴에서도 흐른다(main의 ui_time).
pub fn draw(
    d: &mut RaylibDrawHandle<'_>,
    sw: i32,
    sh: i32,
    texts: &Texts,
    font: &UiFont,
    cursor: usize,
    has_save: bool,
    time: f32,
    fade_in: f32,
) {
    draw_with(d, sw, sh, texts, font, cursor, has_save, time, fade_in, false, false);
}

// 설정 값을 받는 그리기. main이 쓴다. reduce_motion은 배경 움직임을, reduce_flicker는 등 깜빡임을 멈춘다.
pub fn draw_with(
    d: &mut RaylibDrawHandle<'_>,
    sw: i32,
    sh: i32,
    texts: &Texts,
    font: &UiFont,
    cursor: usize,
    has_save: bool,
    time: f32,
    fade_in: f32,
    reduce_motion: bool,
    reduce_flicker: bool,
) {
    draw_backdrop(d, sw, sh, time, reduce_motion, reduce_flicker);
    let a = (255.0 * fade_in.clamp(0.0, 1.0)) as u8;
    let fs = row_font(sh);
    let title = i18n::t(texts, "window.title");
    let title_chars = title.chars().count().max(1) as f32;
    let fit = ((sw as f32 * 0.9) / (title_chars * 0.8)) as i32;
    let tsize = (fs * 2).min(fit).max(12);
    let ty = sh * 14 / 100;
    text::draw(d, font, &title, menu::center_x(sw, &title, tsize), ty, tsize, Color::new(230, 225, 210, a));
    let tag = i18n::t(texts, "title.tagline");
    text::draw(d, font, &tag, menu::center_x(sw, &tag, fs), ty + tsize + 8, fs, Color::new(150, 146, 135, a));
    for i in 0..TITLE_ROWS {
        let label = i18n::t(texts, TITLE_KEYS[i]);
        let enabled = (i != T_CONTINUE && i != T_SLOTS) || has_save;
        draw_row(d, row_rect(sw, sh, i), &label, cursor == i, enabled, font, fs);
    }
    let hint = i18n::t(texts, "title.hint");
    let hs = (fs * 2 / 3).max(12);
    text::draw(d, font, &hint, menu::center_x(sw, &hint, hs), sh - hs - 10, hs, Color::new(120, 118, 110, 255));
}

#[cfg(test)]
mod layout_tests {
    use super::*;

    // 여섯 줄과 아래 안내가 세 창 크기 모두 가시 영역 안에 있어야 한다.
    #[test]
    fn title_rows_fit_window_at_all_sizes() {
        for (sw, sh) in [(640, 360), (1280, 720), (1920, 1080)] {
            for i in 0..TITLE_ROWS {
                let r = row_rect(sw, sh, i);
                assert!(r.x >= 0.0 && r.x + r.width <= sw as f32, "x out of window {sw}x{sh} row {i}");
                assert!(r.y >= 0.0 && r.y + r.height <= sh as f32, "y out of window {sw}x{sh} row {i}");
            }
            let last = row_rect(sw, sh, TITLE_ROWS - 1);
            assert!(last.y + last.height < (sh - 30) as f32, "hint overlaps rows at {sw}x{sh}");
        }
    }

    // 줄끼리 겹치지 않고, 글자는 줄 높이 안에 든다.
    #[test]
    fn title_rows_do_not_overlap_and_font_fits() {
        for sh in [360, 720, 1080] {
            let fs = row_font(sh);
            let a = row_rect(1280, sh, 0);
            let b = row_rect(1280, sh, 1);
            assert!(b.y >= a.y + a.height, "rows overlap at sh={sh}");
            assert!(a.height >= fs as f32, "row shorter than font at sh={sh}");
        }
    }
}
