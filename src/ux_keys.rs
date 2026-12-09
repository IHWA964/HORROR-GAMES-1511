// 키 재설정 화면. 동작 줄을 고른 뒤 Enter를 누르면 다음에 누르는 키가 그 동작의 키가 된다.
// Esc는 대기를 취소한다. 다른 동작이 쓰는 키면 바꾸지 않고 안내 문구를 띄운다.
use raylib::prelude::*;

use crate::i18n::{self, Texts};
use crate::keymap::{self, Action, Keymap, ALL};
use crate::menu;
use crate::text::{self, UiFont};

// 줄 번호: 동작 9줄, 그 다음 기본값 되돌리기, 뒤로
pub const ROW_RESET: usize = ALL.len();
pub const ROW_BACK: usize = ALL.len() + 1;
pub const ROWS: usize = ALL.len() + 2;

#[derive(Clone, Debug, PartialEq)]
pub struct KeysState {
    pub cursor: usize,
    pub capturing: Option<usize>, // 키를 기다리는 동작 줄 번호
    pub msg: String,              // 화면 아래 안내(예: 이미 쓰는 키)
    pub msg_key: String,          // 안내 문구 키. 비어 있으면 안내 없음
}

impl KeysState {
    pub fn new() -> KeysState {
        KeysState { cursor: 0, capturing: None, msg: String::new(), msg_key: String::new() }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Out {
    Stay,
    Back,
}

// 줄 i의 사각형
pub fn row_rect(sw: i32, i: usize) -> Rectangle {
    let r = menu::item_rect(sw, 0);
    Rectangle::new(r.x, (100 + i as i32 * 44) as f32, r.width, 40.0)
}

// 동작 번호 줄의 문구 키
pub fn action_label_key(a: Action) -> &'static str {
    match a {
        Action::MoveForward => "ux.key.move_forward",
        Action::MoveBack => "ux.key.move_back",
        Action::MoveLeft => "ux.key.move_left",
        Action::MoveRight => "ux.key.move_right",
        Action::Interact => "ux.key.interact",
        Action::Phone => "ux.key.phone",
        Action::Flashlight => "ux.key.flashlight",
        Action::Skip => "ux.key.skip",
        Action::Pause => "ux.key.pause",
    }
}

// 한 프레임 입력 처리. km는 바뀐 키 배치를 담고, 저장은 keymap::set이 한다.
pub fn update(rl: &RaylibHandle, sw: i32, st: &mut KeysState, km: &mut Keymap) -> Out {
    // 키 대기 중이면 다른 입력은 받지 않는다
    if let Some(idx) = st.capturing {
        if rl.is_key_pressed(KeyboardKey::KEY_ESCAPE) {
            st.capturing = None;
            return Out::Stay;
        }
        if let Some(name) = keymap::pressed_name(rl) {
            let a = ALL[idx];
            match keymap::set(km, a, &name) {
                Ok(()) => {
                    st.msg_key.clear();
                    st.msg.clear();
                }
                Err(_) => st.msg_key = "ux.key.in_use".to_string(),
            }
            st.capturing = None;
        }
        return Out::Stay;
    }
    if rl.is_key_pressed(KeyboardKey::KEY_ESCAPE) {
        return Out::Back;
    }
    let enabled = [true; ROWS];
    let chosen = menu::pick_at(rl, &mut st.cursor, &enabled, &|i: usize| row_rect(sw, i));
    match chosen {
        Some(ROW_BACK) => Out::Back,
        Some(ROW_RESET) => {
            keymap::reset(km);
            st.msg_key.clear();
            Out::Stay
        }
        Some(i) if i < ALL.len() => {
            st.capturing = Some(i);
            st.msg_key.clear();
            Out::Stay
        }
        _ => Out::Stay,
    }
}

// 화면 그리기. 줄마다 동작 이름과 지금 키를 쓴다.
pub fn draw(d: &mut RaylibDrawHandle<'_>, sw: i32, sh: i32, texts: &Texts, font: &UiFont, st: &KeysState, km: &Keymap) {
    d.draw_rectangle(0, 0, sw, sh, Color::new(0, 0, 0, 200));
    let title = i18n::t(texts, "ux.key.title");
    text::draw(d, font, &title, menu::center_x(sw, &title, 40), 30, 40, Color::new(230, 225, 210, 255));
    for (i, a) in ALL.iter().enumerate() {
        let label = i18n::t(texts, action_label_key(*a));
        let shown = if st.capturing == Some(i) {
            i18n::t(texts, "ux.key.waiting")
        } else {
            km.names[*a as usize].clone()
        };
        let line = format!("{}    {}", label, shown);
        menu::draw_row(d, row_rect(sw, i), &line, st.cursor == i, true, font);
    }
    menu::draw_row(d, row_rect(sw, ROW_RESET), &i18n::t(texts, "ux.key.reset"), st.cursor == ROW_RESET, true, font);
    menu::draw_row(d, row_rect(sw, ROW_BACK), &i18n::t(texts, "settings.back"), st.cursor == ROW_BACK, true, font);
    if !st.msg_key.is_empty() {
        let m = i18n::t(texts, &st.msg_key);
        text::draw(d, font, &m, menu::center_x(sw, &m, 24), sh - 80, 24, Color::new(220, 150, 130, 255));
    }
}
