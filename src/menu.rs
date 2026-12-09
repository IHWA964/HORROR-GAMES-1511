// 메뉴 화면과 일시정지 화면. 화면 종류(enum Screen)와 항목 선택(방향키, Enter, 마우스)을 모은다.
// 항목 위치는 item_rect 한 곳에서만 정한다. 설정 화면도 같은 줄 위치를 쓴다.
use raylib::prelude::*;

use crate::i18n::{self, Texts};
use crate::text::{self, UiFont};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Screen {
    Menu,
    Playing,
    Paused,
    Settings,
}

pub const MAIN_START: usize = 0;
pub const MAIN_CONTINUE: usize = 1;
pub const MAIN_SETTINGS: usize = 2;
pub const PAUSE_RESUME: usize = 0;
pub const PAUSE_SETTINGS: usize = 1;
pub const PAUSE_TO_MENU: usize = 2;

pub const MAIN_ITEMS: [&str; 4] = ["menu.start", "menu.continue", "menu.settings", "menu.quit"];
pub const PAUSE_ITEMS: [&str; 4] = [
    "menu.pause.resume",
    "menu.settings",
    "menu.pause.to_menu",
    "menu.quit",
];

const ITEM_W: i32 = 640;
const ITEM_H: i32 = 56;
const ITEM_GAP: i32 = 14;
const TOP: i32 = 300;

// 항목 i의 사각형. 화면 가운데 세로로 쌓는다.
pub fn item_rect(sw: i32, i: usize) -> Rectangle {
    Rectangle::new(
        ((sw - ITEM_W) / 2) as f32,
        (TOP + i as i32 * (ITEM_H + ITEM_GAP)) as f32,
        ITEM_W as f32,
        ITEM_H as f32,
    )
}

fn inside(r: &Rectangle, p: Vector2) -> bool {
    p.x >= r.x && p.x <= r.x + r.width && p.y >= r.y && p.y <= r.y + r.height
}

// 방향키 위아래, Enter, 마우스 클릭과 호버로 항목을 고른다.
// 고른 항목 번호를 돌려준다. enabled가 false인 항목은 건너뛰고 고르지 않는다.
pub fn pick(rl: &RaylibHandle, sw: i32, cursor: &mut usize, enabled: &[bool]) -> Option<usize> {
    pick_at(rl, cursor, enabled, &|i: usize| item_rect(sw, i))
}

// 항목 위치를 호출하는 쪽이 정하는 선택 함수. 설정 화면처럼 줄 위치가 다른 곳에서 쓴다(v9).
pub fn pick_at(rl: &RaylibHandle, cursor: &mut usize, enabled: &[bool], rect: &dyn Fn(usize) -> Rectangle) -> Option<usize> {
    if rl.is_key_pressed(KeyboardKey::KEY_DOWN) {
        *cursor = next_enabled(enabled, *cursor, 1);
    }
    if rl.is_key_pressed(KeyboardKey::KEY_UP) {
        *cursor = next_enabled(enabled, *cursor, -1);
    }
    let mp = rl.get_mouse_position();
    let md = rl.get_mouse_delta();
    let hit = (0..enabled.len()).find(|&i| enabled[i] && inside(&rect(i), mp));
    // 마우스가 실제로 움직였을 때만 호버로 커서를 옮긴다(키보드 커서를 가만히 두기 위해)
    if md.x != 0.0 || md.y != 0.0 {
        if let Some(i) = hit {
            *cursor = i;
        }
    }
    if rl.is_key_pressed(KeyboardKey::KEY_ENTER) && enabled.get(*cursor).copied().unwrap_or(false) {
        return Some(*cursor);
    }
    if rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT) {
        if let Some(i) = hit {
            *cursor = i;
            return Some(i);
        }
    }
    None
}

fn next_enabled(enabled: &[bool], from: usize, dir: i32) -> usize {
    let n = enabled.len() as i32;
    let mut i = from as i32;
    for _ in 0..n {
        i = (i + dir).rem_euclid(n);
        if enabled[i as usize] {
            return i as usize;
        }
    }
    from
}

// 글자 수 기준으로 가운데 x를 구한다(폰트 폭을 재지 않는 근사값)
pub fn center_x(sw: i32, s: &str, size: i32) -> i32 {
    (sw - s.chars().count() as i32 * size * 8 / 10) / 2
}

// 항목 한 줄 그리기: 선택된 줄은 밝게, 못 고르는 줄은 회색
pub fn draw_row(
    d: &mut RaylibDrawHandle<'_>,
    r: Rectangle,
    label: &str,
    selected: bool,
    enabled: bool,
    font: &UiFont,
) {
    let (x, y, w, h) = (r.x as i32, r.y as i32, r.width as i32, r.height as i32);
    let fill = if selected {
        Color::new(95, 72, 55, 235)
    } else {
        Color::new(22, 20, 18, 205)
    };
    d.draw_rectangle(x, y, w, h, fill);
    d.draw_rectangle_lines(x, y, w, h, Color::new(200, 180, 150, if selected { 220 } else { 90 }));
    let col = if enabled {
        Color::new(240, 235, 225, 255)
    } else {
        Color::new(110, 110, 110, 255)
    };
    text::draw(d, font, label, x + 24, y + 14, 28, col);
}

fn draw_list(
    d: &mut RaylibDrawHandle<'_>,
    sw: i32,
    labels: &[String],
    enabled: &[bool],
    cursor: usize,
    font: &UiFont,
) {
    for (i, label) in labels.iter().enumerate() {
        draw_row(d, item_rect(sw, i), label, cursor == i, enabled[i], font);
    }
}

pub fn draw_main(
    d: &mut RaylibDrawHandle<'_>,
    sw: i32,
    texts: &Texts,
    font: &UiFont,
    cursor: usize,
    has_save: bool,
) {
    d.clear_background(Color::BLACK);
    let title = i18n::t(texts, "window.title");
    text::draw(d, font, &title, center_x(sw, &title, 48), 160, 48, Color::new(230, 225, 210, 255));
    let labels: Vec<String> = MAIN_ITEMS.iter().map(|k| i18n::t(texts, *k)).collect();
    let enabled = [true, has_save, true, true];
    draw_list(d, sw, &labels, &enabled, cursor, font);
}

pub fn draw_pause(
    d: &mut RaylibDrawHandle<'_>,
    sw: i32,
    sh: i32,
    texts: &Texts,
    font: &UiFont,
    cursor: usize,
) {
    d.draw_rectangle(0, 0, sw, sh, Color::new(0, 0, 0, 170));
    let title = i18n::t(texts, "menu.pause.title");
    text::draw(d, font, &title, center_x(sw, &title, 44), 160, 44, Color::new(230, 225, 210, 255));
    let labels: Vec<String> = PAUSE_ITEMS.iter().map(|k| i18n::t(texts, *k)).collect();
    draw_list(d, sw, &labels, &[true; 4], cursor, font);
}

// 첫 실행 헤드폰 안내 오버레이
pub fn draw_notice(d: &mut RaylibDrawHandle<'_>, sw: i32, sh: i32, texts: &Texts, font: &UiFont) {
    d.draw_rectangle(0, 0, sw, sh, Color::new(0, 0, 0, 215));
    let msg = i18n::t(texts, "settings.headphone_notice");
    text::draw(d, font, &msg, center_x(sw, &msg, 30), sh / 2 - 40, 30, Color::new(240, 235, 225, 255));
    let hint = i18n::t(texts, "menu.notice.continue");
    text::draw(d, font, &hint, center_x(sw, &hint, 22), sh / 2 + 20, 22, Color::new(170, 165, 150, 255));
}