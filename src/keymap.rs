// 키 재설정. 동작마다 키 이름 하나를 정하고, 저장은 settings.txt의 key.* 줄로 한다.
// 키 이름은 글자로 저장한다(예: "E", "TAB"). 실제 raylib 키는 key_from_name에서 고른다.
// 메뉴의 방향키와 Enter, Esc는 menu.rs가 그대로 읽는다. 여기서는 게임 안 동작만 다룬다.
use raylib::prelude::*;

use crate::config;

// 게임 안에서 쓰는 동작. 순서는 ALL과 같아야 한다.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    MoveForward,
    MoveBack,
    MoveLeft,
    MoveRight,
    Interact,
    Phone,
    Flashlight,
    Skip,
    Pause,
}

pub const ALL: [Action; 9] = [
    Action::MoveForward,
    Action::MoveBack,
    Action::MoveLeft,
    Action::MoveRight,
    Action::Interact,
    Action::Phone,
    Action::Flashlight,
    Action::Skip,
    Action::Pause,
];

// 동작마다 settings.txt의 줄 이름
pub fn cfg_key(a: Action) -> &'static str {
    match a {
        Action::MoveForward => "key.move_forward",
        Action::MoveBack => "key.move_back",
        Action::MoveLeft => "key.move_left",
        Action::MoveRight => "key.move_right",
        Action::Interact => "key.interact",
        Action::Phone => "key.phone",
        Action::Flashlight => "key.flashlight",
        Action::Skip => "key.skip",
        Action::Pause => "key.pause",
    }
}

// 동작마다 기본 키. 지금 코드가 직접 쓰는 키와 같다(WASD, E, Tab, F, Space, Esc).
pub fn default_name(a: Action) -> &'static str {
    match a {
        Action::MoveForward => "W",
        Action::MoveBack => "S",
        Action::MoveLeft => "A",
        Action::MoveRight => "D",
        Action::Interact => "E",
        Action::Phone => "TAB",
        Action::Flashlight => "F",
        Action::Skip => "SPACE",
        Action::Pause => "ESC",
    }
}

// 동작 순서대로 키 이름을 담는다. names[동작 번호]가 그 동작의 키다.
#[derive(Clone, Debug, PartialEq)]
pub struct Keymap {
    pub names: Vec<String>,
}

pub fn defaults() -> Keymap {
    Keymap {
        names: ALL.iter().map(|a| default_name(*a).to_string()).collect(),
    }
}

// 키 이름을 raylib 키로 바꾼다. 모르는 이름이면 None.
pub fn key_from_name(name: &str) -> Option<KeyboardKey> {
    let up = name.trim().to_ascii_uppercase();
    let k = match up.as_str() {
        "A" => KeyboardKey::KEY_A,
        "B" => KeyboardKey::KEY_B,
        "C" => KeyboardKey::KEY_C,
        "D" => KeyboardKey::KEY_D,
        "E" => KeyboardKey::KEY_E,
        "F" => KeyboardKey::KEY_F,
        "G" => KeyboardKey::KEY_G,
        "H" => KeyboardKey::KEY_H,
        "I" => KeyboardKey::KEY_I,
        "J" => KeyboardKey::KEY_J,
        "K" => KeyboardKey::KEY_K,
        "L" => KeyboardKey::KEY_L,
        "M" => KeyboardKey::KEY_M,
        "N" => KeyboardKey::KEY_N,
        "O" => KeyboardKey::KEY_O,
        "P" => KeyboardKey::KEY_P,
        "Q" => KeyboardKey::KEY_Q,
        "R" => KeyboardKey::KEY_R,
        "S" => KeyboardKey::KEY_S,
        "T" => KeyboardKey::KEY_T,
        "U" => KeyboardKey::KEY_U,
        "V" => KeyboardKey::KEY_V,
        "W" => KeyboardKey::KEY_W,
        "X" => KeyboardKey::KEY_X,
        "Y" => KeyboardKey::KEY_Y,
        "Z" => KeyboardKey::KEY_Z,
        "0" => KeyboardKey::KEY_ZERO,
        "1" => KeyboardKey::KEY_ONE,
        "2" => KeyboardKey::KEY_TWO,
        "3" => KeyboardKey::KEY_THREE,
        "4" => KeyboardKey::KEY_FOUR,
        "5" => KeyboardKey::KEY_FIVE,
        "6" => KeyboardKey::KEY_SIX,
        "7" => KeyboardKey::KEY_SEVEN,
        "8" => KeyboardKey::KEY_EIGHT,
        "9" => KeyboardKey::KEY_NINE,
        "F1" => KeyboardKey::KEY_F1,
        "F2" => KeyboardKey::KEY_F2,
        "F3" => KeyboardKey::KEY_F3,
        "F4" => KeyboardKey::KEY_F4,
        "F5" => KeyboardKey::KEY_F5,
        "F6" => KeyboardKey::KEY_F6,
        "F7" => KeyboardKey::KEY_F7,
        "F8" => KeyboardKey::KEY_F8,
        "F9" => KeyboardKey::KEY_F9,
        "F10" => KeyboardKey::KEY_F10,
        "F11" => KeyboardKey::KEY_F11,
        "F12" => KeyboardKey::KEY_F12,
        "TAB" => KeyboardKey::KEY_TAB,
        "SPACE" => KeyboardKey::KEY_SPACE,
        "ENTER" => KeyboardKey::KEY_ENTER,
        "ESC" => KeyboardKey::KEY_ESCAPE,
        "BACKSPACE" => KeyboardKey::KEY_BACKSPACE,
        "SHIFT" => KeyboardKey::KEY_LEFT_SHIFT,
        "CTRL" => KeyboardKey::KEY_LEFT_CONTROL,
        "UP" => KeyboardKey::KEY_UP,
        "DOWN" => KeyboardKey::KEY_DOWN,
        "LEFT" => KeyboardKey::KEY_LEFT,
        "RIGHT" => KeyboardKey::KEY_RIGHT,
        _ => return None,
    };
    Some(k)
}

// 키 이름을 저장 모양(대문자, 앞뒤 공백 없음)으로 고친다. 모르는 이름이면 None.
pub fn canonical(name: &str) -> Option<String> {
    let up = name.trim().to_ascii_uppercase();
    key_from_name(&up).map(|_| up)
}

// 동작의 키가 이번 프레임에 눌렸는지(한 번만)
pub fn pressed(rl: &RaylibHandle, km: &Keymap, a: Action) -> bool {
    match key_from_name(&km.names[a as usize]) {
        Some(k) => rl.is_key_pressed(k),
        None => false,
    }
}

// 동작의 키가 지금 눌려 있는지(계속)
pub fn down(rl: &RaylibHandle, km: &Keymap, a: Action) -> bool {
    match key_from_name(&km.names[a as usize]) {
        Some(k) => rl.is_key_down(k),
        None => false,
    }
}

// 한 줄을 읽어 (동작, 키 이름)을 돌려준다. 형식: key.move_forward=W
pub fn parse_line(line: &str) -> Option<(Action, String)> {
    let l = line.trim();
    if l.is_empty() || l.starts_with(';') {
        return None;
    }
    let (k, v) = l.split_once('=')?;
    let a = ALL.iter().copied().find(|a| cfg_key(*a) == k.trim())?;
    let name = canonical(v)?;
    Some((a, name))
}

// 같은 키가 두 동작에 들어 있으면 그 키 이름을 돌려준다.
pub fn conflicts(km: &Keymap) -> Option<String> {
    for i in 0..km.names.len() {
        for j in (i + 1)..km.names.len() {
            if km.names[i] == km.names[j] {
                return Some(km.names[i].clone());
            }
        }
    }
    None
}

// 설정 글자에서 키 배치를 만든다. 겹치는 키가 생기면 기본값으로 되돌린다.
pub fn load_from_text(text: &str) -> Keymap {
    let mut km = defaults();
    for line in text.lines() {
        if let Some((a, name)) = parse_line(line) {
            km.names[a as usize] = name;
        }
    }
    if conflicts(&km).is_some() {
        return defaults();
    }
    km
}

// 설정 파일에서 읽는다. 파일이 없으면 기본값.
pub fn load(path: &str) -> Keymap {
    load_from_text(&std::fs::read_to_string(path).unwrap_or_default())
}

// 동작 a의 키를 바꾸고 settings.txt에 저장한다.
// 다른 동작이 쓰는 키이거나 모르는 이름이면 아무것도 바꾸지 않고 Err를 돌려준다.
pub fn set(km: &mut Keymap, a: Action, name: &str) -> Result<(), String> {
    let n = canonical(name).ok_or_else(|| format!("모르는 키 이름: {name}"))?;
    let idx = a as usize;
    if km.names.iter().enumerate().any(|(i, x)| i != idx && *x == n) {
        return Err(format!("이미 다른 동작이 쓰는 키: {n}"));
    }
    km.names[idx] = n.clone();
    config::save_setting(cfg_key(a), &n);
    Ok(())
}


// 키 입력 대기(키 재설정 화면)에서 쓴다. 이번 프레임에 눌린 첫 키 이름을 돌려준다.
pub const CAPTURE_NAMES: [&str; 59] = [
    "A",
    "B",
    "C",
    "D",
    "E",
    "F",
    "G",
    "H",
    "I",
    "J",
    "K",
    "L",
    "M",
    "N",
    "O",
    "P",
    "Q",
    "R",
    "S",
    "T",
    "U",
    "V",
    "W",
    "X",
    "Y",
    "Z",
    "0",
    "1",
    "2",
    "3",
    "4",
    "5",
    "6",
    "7",
    "8",
    "9",
    "F1",
    "F2",
    "F3",
    "F4",
    "F5",
    "F6",
    "F7",
    "F8",
    "F9",
    "F10",
    "F11",
    "F12",
    "TAB",
    "SPACE",
    "ENTER",
    "ESC",
    "BACKSPACE",
    "SHIFT",
    "CTRL",
    "UP",
    "DOWN",
    "LEFT",
    "RIGHT",
];

pub fn pressed_name(rl: &RaylibHandle) -> Option<String> {
    for n in CAPTURE_NAMES.iter() {
        if let Some(k) = key_from_name(n) {
            if rl.is_key_pressed(k) {
                return Some(n.to_string());
            }
        }
    }
    None
}

// 기본값으로 되돌리고 settings.txt의 key 줄도 기본값으로 쓴다.
pub fn reset(km: &mut Keymap) {
    *km = defaults();
    for a in ALL {
        config::save_setting(cfg_key(a), default_name(a));
    }
}
