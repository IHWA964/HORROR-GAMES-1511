// 타이틀 화면. 어두운 복도를 정지 화면처럼 그리고, 제목과 메뉴 여섯 줄을 보여준다.
// 마우스와 키보드(방향키, Enter, Esc) 모두 된다. 메뉴 고르기는 menu::pick_at을 그대로 쓴다.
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

// 줄 위치. 메뉴 화면과 같은 가로 위치, 세로는 아래쪽에 둔다.
pub fn row_rect(sw: i32, i: usize) -> Rectangle {
    let r = menu::item_rect(sw, 0);
    Rectangle::new(r.x, (360 + i as i32 * 50) as f32, r.width, 42.0)
}

// 입력 한 번. has_save가 false면 이어하기와 슬롯 줄은 고를 수 없다.
pub fn update(rl: &RaylibHandle, sw: i32, cursor: &mut usize, has_save: bool) -> TitleOut {
    let enabled = [true, has_save, true, true, true, true];
    let Some(i) = menu::pick_at(rl, cursor, &enabled, &|i: usize| row_rect(sw, i)) else {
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

// 어두운 복도 정지 화면. 바닥과 벽의 띠, 가운데 희미한 빛 한 줄만 쓴다(움직임 없음).
// seed_t는 시간 값으로, 빛이 아주 천천히 흔들리게 하는 데만 쓴다.
fn draw_backdrop(d: &mut RaylibDrawHandle<'_>, sw: i32, sh: i32, seed_t: f32) {
    d.clear_background(Color::BLACK);
    let horizon = sh * 58 / 100;
    d.draw_rectangle_gradient_v(0, 0, sw, horizon, Color::new(6, 6, 7, 255), Color::new(20, 19, 17, 255));
    d.draw_rectangle_gradient_v(0, horizon, sw, sh - horizon, Color::new(28, 26, 22, 255), Color::new(8, 8, 8, 255));
    // 복도 끝 문 자리: 가운데 좁고 어두운 직사각형
    let dw = sw / 9;
    let dh = sh / 3;
    d.draw_rectangle((sw - dw) / 2, horizon - dh, dw, dh, Color::new(3, 3, 3, 255));
    // 천장 등 한 줄. 아주 희미하게 떨린다.
    let flick = 0.5 + 0.5 * (seed_t * 0.7).sin();
    let a = (18.0 + 10.0 * flick) as u8;
    d.draw_rectangle(sw / 2 - sw / 6, 30, sw / 3, 6, Color::new(200, 190, 160, a));
}

// 제목과 줄을 그린다. 제목은 천천히 나타난다(fade_in은 0~1).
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
    draw_backdrop(d, sw, sh, time);
    let a = (255.0 * fade_in.clamp(0.0, 1.0)) as u8;
    let title = i18n::t(texts, "window.title");
    text::draw(d, font, &title, menu::center_x(sw, &title, 48), 170, 48, Color::new(230, 225, 210, a));
    let tag = i18n::t(texts, "title.tagline");
    text::draw(d, font, &tag, menu::center_x(sw, &tag, 22), 240, 22, Color::new(150, 146, 135, a));
    for i in 0..TITLE_ROWS {
        let label = i18n::t(texts, TITLE_KEYS[i]);
        let enabled = (i != T_CONTINUE && i != T_SLOTS) || has_save;
        menu::draw_row(d, row_rect(sw, i), &label, cursor == i, enabled, font);
    }
    let hint = i18n::t(texts, "title.hint");
    text::draw(d, font, &hint, menu::center_x(sw, &hint, 20), sh - 50, 20, Color::new(120, 118, 110, 255));
}
