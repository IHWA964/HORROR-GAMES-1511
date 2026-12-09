// [menus_ux v12] 타이틀과 일시정지에서 여는 겹침 화면: 슬롯 저장과 불러오기, 크레딧, 키 설정, 설정.
// 겹침 화면은 스택으로 쌓는다. 입력은 main.rs가 겹침 화면이 열려 있는 동안 다른 화면보다 먼저 step으로 보낸다.
// Esc는 맨 위 화면만 닫고 그 아래 화면(타이틀 또는 일시정지)으로 돌아간다.
use raylib::prelude::*;

use crate::config::{self, Config};
use crate::game::GameState;
use crate::i18n::{self, Texts};
use crate::keymap::{self, Keymap};
use crate::menu;
use crate::save;
use crate::text::{self, UiFont};
use crate::ux_credits;
use crate::ux_keys::{self, KeysState};
use crate::ux_options::{self, UxOptions};
use crate::ux_settings;
use crate::ux_slots;
use crate::ux_title;

pub const CREDITS_PATH: &str = "data/ux/credits.txt";

// 겹침 화면 하나. Slots는 save_mode가 true면 저장, false면 불러오기다.
pub enum Overlay {
    Slots {
        save_mode: bool,
        cursor: usize,
        confirm: Option<usize>, // 덮어쓰기 확인 대기 중인 칸
        msg_key: String,        // 아래 안내 문구 키(비어 있으면 기본 안내)
    },
    Credits {
        elapsed: f32,
        lines: Vec<ux_credits::Line>,
    },
    Keys {
        st: KeysState,
        km: Keymap,
    },
    Ux {
        cursor: usize,
        opts: UxOptions,
    },
    Confirm {
        cursor: usize,
    },
}

impl Overlay {
    pub fn slots(save_mode: bool) -> Overlay {
        Overlay::Slots { save_mode, cursor: 0, confirm: None, msg_key: String::new() }
    }
    pub fn credits() -> Overlay {
        Overlay::Credits { elapsed: 0.0, lines: ux_credits::load(CREDITS_PATH) }
    }
    pub fn keys() -> Overlay {
        Overlay::Keys { st: KeysState::new(), km: keymap::load(config::PATH) }
    }
    pub fn ux() -> Overlay {
        Overlay::Ux { cursor: 0, opts: ux_options::load(config::PATH) }
    }
    pub fn confirm_new() -> Overlay {
        Overlay::Confirm { cursor: 0 }
    }
}

// main이 입력 한 번 뒤에 처리할 일
pub enum Act {
    Stay,
    SaveSlot(usize),
    LoadSlot(usize),
    StartNew,               // 새 의뢰 확인에서 예: 저장을 옮기고 새 게임
    KeysDone(Keymap),       // 키 설정이 닫힘: 게임 상태의 키 배치를 바꾼다
    UxChanged(bool, bool),  // 설정 값이 바뀜: (레트로가 바뀜, 언어가 바뀜)
}

enum Step {
    Stay,
    Back,
    Push(Overlay),
    Act(Act),
}

// 맨 위 겹침 화면의 입력 한 번. 설정 값은 cfg에 바로 반영되고 settings.txt에도 쓰인다.
pub fn step(rl: &mut RaylibHandle, sw: i32, sh: i32, dt: f32, ov: &mut Vec<Overlay>, cfg: &mut Config) -> Act {
    let next = match ov.last_mut() {
        None => return Act::Stay,
        Some(top) => match top {
            Overlay::Slots { save_mode, cursor, confirm, msg_key } => {
                if rl.is_key_pressed(KeyboardKey::KEY_ESCAPE) {
                    if confirm.is_some() {
                        *confirm = None;
                        Step::Stay
                    } else {
                        Step::Back
                    }
                } else {
                    let enabled = ux_slots::enabled_for(*save_mode);
                    let chosen = menu::pick_at(rl, cursor, &enabled, &|i: usize| ux_title::row_rect(sw, sh, i));
                    match chosen {
                        Some(n) if n < ux_slots::SLOT_COUNT => {
                            msg_key.clear();
                            if *save_mode {
                                // 저장된 칸은 한 번 더 눌러야 덮어쓴다
                                if ux_slots::slot_exists(n) && *confirm != Some(n) {
                                    *confirm = Some(n);
                                    Step::Stay
                                } else {
                                    *confirm = None;
                                    Step::Act(Act::SaveSlot(n))
                                }
                            } else if ux_slots::slot_exists(n) {
                                Step::Act(Act::LoadSlot(n))
                            } else {
                                Step::Stay // 빈 칸은 불러올 수 없다
                            }
                        }
                        Some(_) => Step::Back,
                        None => Step::Stay,
                    }
                }
            }
            Overlay::Credits { elapsed, lines } => {
                *elapsed += dt;
                let click = rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT);
                let skip = click || rl.is_key_pressed(KeyboardKey::KEY_ESCAPE) || rl.is_key_pressed(KeyboardKey::KEY_ENTER);
                if skip || ux_credits::finished(sh, *elapsed, ux_credits::total_height(&lines[..])) {
                    Step::Back
                } else {
                    Step::Stay
                }
            }
            Overlay::Confirm { cursor } => {
                if rl.is_key_pressed(KeyboardKey::KEY_ESCAPE) {
                    Step::Back
                } else {
                    match menu::pick_at(rl, cursor, &[true; 2], &|i: usize| ux_title::row_rect(sw, sh, i)) {
                        Some(0) => Step::Act(Act::StartNew),
                        Some(_) => Step::Back,
                        None => Step::Stay,
                    }
                }
            }
            Overlay::Keys { st, km } => match ux_keys::update(rl, sw, sh, st, km) {
                ux_keys::Out::Back => Step::Back,
                _ => Step::Stay,
            },
            Overlay::Ux { cursor, opts, .. } => match ux_settings::update(rl, sw, sh, cursor, opts, cfg) {
                ux_settings::Out::Back => Step::Back,
                ux_settings::Out::Keys => Step::Push(Overlay::keys()),
                ux_settings::Out::Changed(f) => {
                    if f.display {
                        ux_settings::apply_display(rl, opts);
                    }
                    Step::Act(Act::UxChanged(f.retro, f.lang))
                }
                ux_settings::Out::Stay => Step::Stay,
            },
        },
    };
    match next {
        Step::Stay => Act::Stay,
        Step::Act(a) => a,
        Step::Push(o) => {
            ov.push(o);
            Act::Stay
        }
        Step::Back => match ov.pop() {
            Some(Overlay::Keys { km, .. }) => Act::KeysDone(km),
            _ => Act::Stay,
        },
    }
}

// 맨 위 겹침 화면 그리기. 설정 화면은 설정 값을 읽어 값 글자를 쓴다.
pub fn draw(d: &mut RaylibDrawHandle<'_>, sw: i32, sh: i32, texts: &Texts, font: &UiFont, top: &Overlay, cfg: &Config) {
    match top {
        Overlay::Slots { save_mode, cursor, confirm, msg_key } => {
            draw_slots(d, sw, sh, texts, font, *save_mode, *cursor, confirm.is_some(), msg_key)
        }
        Overlay::Credits { elapsed, lines } => ux_credits::draw(d, sw, sh, texts, font, &lines[..], *elapsed),
        Overlay::Confirm { cursor } => draw_confirm(d, sw, sh, texts, font, *cursor),
        Overlay::Keys { st, km } => ux_keys::draw(d, sw, sh, texts, font, st, km),
        Overlay::Ux { cursor, opts, .. } => ux_settings::draw(d, sw, sh, texts, font, *cursor, opts, cfg),
    }
}

// 새 의뢰 확인: 저장이 있을 때 새 의뢰를 시작하기 전에 묻는다.
fn draw_confirm(d: &mut RaylibDrawHandle<'_>, sw: i32, sh: i32, texts: &Texts, font: &UiFont, cursor: usize) {
    d.draw_rectangle(0, 0, sw, sh, Color::new(0, 0, 0, 200));
    let fs = ux_title::row_font(sh);
    let hs = (fs * 2 / 3).max(12);
    let msg = i18n::t(texts, "slots.new_warn");
    text::draw(d, font, &msg, menu::center_x(sw, &msg, hs), sh * 30 / 100, hs, Color::new(230, 225, 210, 255));
    let yes = i18n::t(texts, "confirm.new_yes");
    ux_title::draw_row(d, ux_title::row_rect(sw, sh, 0), &yes, cursor == 0, true, font, fs);
    let back = i18n::t(texts, "settings.back");
    ux_title::draw_row(d, ux_title::row_rect(sw, sh, 1), &back, cursor == 1, true, font, fs);
}

// 슬롯 줄 세 개와 뒤로 한 줄. 빈 칸은 불러오기에서 회색으로 막히고 "비어 있음"으로 표시한다.
fn draw_slots(
    d: &mut RaylibDrawHandle<'_>,
    sw: i32,
    sh: i32,
    texts: &Texts,
    font: &UiFont,
    save_mode: bool,
    cursor: usize,
    confirming: bool,
    msg_key: &str,
) {
    d.draw_rectangle(0, 0, sw, sh, Color::new(0, 0, 0, 200));
    let fs = ux_title::row_font(sh);
    let head = i18n::t(texts, if save_mode { "ux.pause.save_slot" } else { "title.load_slot" });
    text::draw(d, font, &head, menu::center_x(sw, &head, fs + 10), sh * 14 / 100, fs + 10, Color::new(230, 225, 210, 255));
    let enabled = ux_slots::enabled_for(save_mode);
    for n in 0..ux_slots::SLOT_COUNT {
        let status = i18n::t(texts, if ux_slots::slot_exists(n) { "slots.used" } else { "slots.empty" });
        let label = format!("{} {}    {}", i18n::t(texts, "slots.name"), n + 1, status);
        ux_title::draw_row(d, ux_title::row_rect(sw, sh, n), &label, cursor == n, enabled[n], font, fs);
    }
    let back = i18n::t(texts, "settings.back");
    ux_title::draw_row(d, ux_title::row_rect(sw, sh, ux_slots::SLOT_COUNT), &back, cursor == ux_slots::SLOT_COUNT, true, font, fs);
    let line = if confirming {
        i18n::t(texts, "slots.confirm")
    } else if !msg_key.is_empty() {
        i18n::t(texts, msg_key)
    } else {
        i18n::t(texts, "slots.hint")
    };
    let hs = (fs * 2 / 3).max(12);
    text::draw(d, font, &line, menu::center_x(sw, &line, hs), sh - hs - 10, hs, Color::new(200, 190, 170, 255));
}

// 저장 칸 n에 쓴다. 임시 파일을 거쳐 쓰므로 실패하면 예전 저장이 남는다. 다른 칸은 건드리지 않는다.
pub fn write_slot(s: &GameState, n: usize) -> Result<(), String> {
    save::write_to(&ux_slots::slot_path(n), s)
}

// 맨 위 슬롯 화면의 안내 문구를 바꾼다(저장 결과, 불러오기 실패 등).
pub fn set_msg(ov: &mut Vec<Overlay>, key: &str) {
    if let Some(Overlay::Slots { msg_key, confirm, .. }) = ov.last_mut() {
        *msg_key = key.to_string();
        *confirm = None;
    }
}

// 깨진 저장 파일을 지우지 않고 .bak으로 옮긴다(원본 보관). 옮기면 true.
pub fn quarantine(path: &str) -> bool {
    std::fs::rename(path, format!("{path}.bak")).is_ok()
}

// 영어 add 파일을 먼저 넣고, 한국어면 한국어 add 파일로 덮는다. 새 문구 키는 이 두 파일에만 있다.
pub fn merge_add(texts: &mut Texts, lang: &str) {
    merge_lines(texts, include_str!("../data/lang/en_v12_menus_add.txt"));
    if lang == "ko" {
        merge_lines(texts, include_str!("../data/lang/ko_v12_menus_add.txt"));
    }
}

fn merge_lines(texts: &mut Texts, src: &str) {
    for raw in src.lines() {
        let l = raw.trim();
        if l.is_empty() || l.starts_with(';') {
            continue;
        }
        if let Some((k, v)) = l.split_once('=') {
            texts.insert(k.trim().to_string(), v.trim().to_string());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EN_ADD: &str = include_str!("../data/lang/en_v12_menus_add.txt");
    const KO_ADD: &str = include_str!("../data/lang/ko_v12_menus_add.txt");
    const KEYS: [&str; 8] = [
        "slots.name",
        "slots.empty",
        "slots.used",
        "slots.confirm",
        "slots.saved",
        "slots.save_failed",
        "slots.corrupt",
        "slots.hint",
    ];

    // 이 화면이 쓰는 새 문구 키는 영어와 한국어 add 파일에 모두 있어야 한다.
    #[test]
    fn v12_menu_keys_exist_in_both_languages() {
        for k in KEYS.iter().chain(["ux.set.hint", "confirm.new_yes", "slots.new_warn"].iter()) {
            let p = format!("{k}=");
            assert!(EN_ADD.lines().any(|l| l.starts_with(p.as_str())), "en 키 없음: {k}");
            assert!(KO_ADD.lines().any(|l| l.starts_with(p.as_str())), "ko 키 없음: {k}");
        }
    }

    // 저장 모드는 모든 칸을 고를 수 있고, 슬롯 0은 save.txt다.
    #[test]
    fn save_mode_enables_every_slot_and_slot_zero_is_save_txt() {
        assert_eq!(ux_slots::slot_path(0), "save.txt");
        assert!(ux_slots::enabled_for(true).iter().all(|b| *b));
        assert_eq!(ux_slots::SLOT_COUNT + 1, ux_slots::enabled_for(false).len());
    }

    // 깨진 저장은 원본을 .bak으로 남기고 본파일 이름에서 치운다.
    #[test]
    fn quarantine_keeps_original_as_bak() {
        let p = std::env::temp_dir().join(format!("v12_quar_{}.txt", std::process::id()));
        let ps = p.to_string_lossy().to_string();
        std::fs::write(&ps, "broken").unwrap();
        assert!(quarantine(&ps));
        let bak = format!("{ps}.bak");
        assert!(std::path::Path::new(&bak).exists());
        assert!(!std::path::Path::new(&ps).exists());
        let _ = std::fs::remove_file(&bak);
    }

    // add 파일을 넣으면 새 키가 글로 나온다(빠진 키는 [키] 모양으로 남는다).
    #[test]
    fn merge_add_fills_new_keys() {
        let mut en: Texts = Texts::new();
        merge_add(&mut en, "en");
        assert!(en.get("slots.confirm").is_some());
        let mut ko: Texts = Texts::new();
        merge_add(&mut ko, "ko");
        assert!(ko.get("slots.saved").map(|s| s.contains('저')).unwrap_or(false));
    }
}
