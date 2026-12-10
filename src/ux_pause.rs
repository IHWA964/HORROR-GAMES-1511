// 일시정지 메뉴의 줄 목록과 그리기. 재개, 설정, 키 설정, 슬롯 저장, 타이틀로, 종료.
// 줄 위치는 타이틀과 같은 창 높이 기준(ux_title::row_rect)을 쓴다. 입력은 menu::pick_at으로 받는다.
use raylib::prelude::*;

use crate::i18n::{self, Texts};
use crate::menu;
use crate::text::UiFont;
use crate::ui_theme;
use crate::ux_title;

pub const P_RESUME: usize = 0;
pub const P_SETTINGS: usize = 1;
pub const P_KEYS: usize = 2;
pub const P_SLOT_SAVE: usize = 3;
pub const P_TO_TITLE: usize = 4;
pub const P_QUIT: usize = 5;
pub const PAUSE_ROWS: usize = 6;

pub const PAUSE_KEYS: [&str; PAUSE_ROWS] = [
    "ux.pause.resume",
    "ux.set.title",
    "ux.pause.keys",
    "ux.pause.save_slot",
    "menu.pause.to_menu",
    "menu.quit",
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum PauseOut {
    Stay,
    Resume,
    Settings,
    Keys,
    SaveSlot,
    ToTitle,
    Quit,
}

// 고른 줄 번호를 결과로 바꾼다. 아직 고른 것이 없으면 Stay.
pub fn outcome_of(chosen: Option<usize>) -> PauseOut {
    match chosen {
        Some(P_RESUME) => PauseOut::Resume,
        Some(P_SETTINGS) => PauseOut::Settings,
        Some(P_KEYS) => PauseOut::Keys,
        Some(P_SLOT_SAVE) => PauseOut::SaveSlot,
        Some(P_TO_TITLE) => PauseOut::ToTitle,
        Some(P_QUIT) => PauseOut::Quit,
        _ => PauseOut::Stay,
    }
}

// Esc는 재개다(일시정지 안에서 Esc를 누르면 게임으로 돌아간다).
pub fn wants_resume(rl: &RaylibHandle) -> bool {
    rl.is_key_pressed(KeyboardKey::KEY_ESCAPE)
}

// 그리기. 뒤의 장면 위에 어둡게 덮고 줄을 쓴다.
pub fn draw(d: &mut RaylibDrawHandle<'_>, sw: i32, sh: i32, texts: &Texts, font: &UiFont, cursor: usize) {
    // [v14] 화면 전체 박스 대신 어두운 비네트. 제목은 가운데 세리프.
    ui_theme::vignette(d, sw, sh, 1.0);
    let fs = ux_title::row_font(sh);
    let title = i18n::t(texts, "menu.pause.title");
    ui_theme::draw_centered(d, font, &title, sw, sh * 14 / 100, fs + 10, ui_theme::bone(255));
    for i in 0..PAUSE_ROWS {
        let label = i18n::t(texts, PAUSE_KEYS[i]);
        ux_title::draw_row(d, ux_title::row_rect(sw, sh, i), &label, cursor == i, true, font, fs);
    }
}
