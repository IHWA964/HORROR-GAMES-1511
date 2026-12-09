// 설정 화면: 카메라 흔들림, 레트로 효과, 마우스 감도, 점프스케어 약화, 깜빡임 줄이기, 언어.
// 바꾸면 settings.txt에 바로 저장한다.
use raylib::prelude::*;

use crate::config::{self, Config};
use crate::i18n::{self, Texts};
use crate::menu;
use crate::text::{self, UiFont};

pub const ROW_SHAKE: usize = 0;
pub const ROW_RETRO: usize = 1;
pub const ROW_SENS: usize = 2;
pub const ROW_SCARE: usize = 3; // v8: 점프스케어 약화
pub const ROW_FLICKER: usize = 4; // v8: 깜빡임 줄이기
pub const ROW_MOTION: usize = 5; // v9: 카메라 움직임 줄이기
pub const ROW_LETTER: usize = 6; // v9: 컷신 레터박스
pub const ROW_LANG: usize = 7;
pub const ROW_BACK: usize = 8;
const ROWS: usize = 9;

pub const SENS_MIN: f32 = 0.02;
pub const SENS_MAX: f32 = 0.40;
const SENS_STEP: f32 = 0.01;
const BAR_X_OFF: i32 = 330; // 항목 안에서 막대가 시작하는 x
const BAR_W: i32 = 200;
const VAL_X: i32 = 420; // 켜짐/꺼짐, 언어 글자가 시작하는 x

// 설정 줄 이름 키. 순서는 ROW_* 번호와 같다.
const ROW_KEYS: [&str; ROWS] = [
    "settings.camera_shake",
    "settings.retro_filter",
    "settings.mouse_sensitivity",
    "settings.reduce_scare",
    "settings.reduce_flicker",
    "settings.reduce_motion",
    "settings.cinema_letterbox",
    "settings.language",
    "settings.back",
];

// 설정 줄 위치. 줄이 아홉 개라 메뉴 화면보다 촘촘하게 놓는다(높이 44, 간격 52, 맨 위 230). v9.
const SET_TOP: i32 = 230;
const SET_STEP: i32 = 52;
const SET_H: f32 = 44.0;

pub fn settings_row(sw: i32, i: usize) -> Rectangle {
    let r = menu::item_rect(sw, i); // 가로 위치와 너비는 메뉴와 같다
    Rectangle::new(r.x, (SET_TOP + i as i32 * SET_STEP) as f32, r.width, SET_H)
}

#[derive(Clone, Copy, PartialEq)]
pub enum Outcome {
    Stay,
    Back,
    RetroChanged,
    LanguageChanged,
}

// 설정 화면의 입력 한 번. 값이 바뀌면 settings.txt에 바로 쓴다.
pub fn update(rl: &RaylibHandle, sw: i32, cursor: &mut usize, cfg: &mut Config) -> Outcome {
    if rl.is_key_pressed(KeyboardKey::KEY_ESCAPE) {
        return Outcome::Back;
    }
    let enabled = [true; ROWS];
    let chosen = menu::pick_at(rl, cursor, &enabled, &|i: usize| settings_row(sw, i));

    // 막대 클릭: 막대 위를 누르면 그 자리의 값으로 맞춘다
    if rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT) {
        let mp = rl.get_mouse_position();
        let r = settings_row(sw, ROW_SENS);
        let bx = r.x + BAR_X_OFF as f32;
        if mp.y >= r.y && mp.y <= r.y + r.height && mp.x >= bx && mp.x <= bx + BAR_W as f32 {
            let ratio = ((mp.x - bx) / BAR_W as f32).clamp(0.0, 1.0);
            cfg.mouse_sensitivity = SENS_MIN + ratio * (SENS_MAX - SENS_MIN);
            *cursor = ROW_SENS;
            save_value("mouse_sensitivity", &format!("{:.2}", cfg.mouse_sensitivity));
        }
    }

    // 감도 줄에서 좌우 방향키로 조절
    if *cursor == ROW_SENS {
        let mut delta = 0.0;
        if rl.is_key_pressed(KeyboardKey::KEY_LEFT) {
            delta -= SENS_STEP;
        }
        if rl.is_key_pressed(KeyboardKey::KEY_RIGHT) {
            delta += SENS_STEP;
        }
        if delta != 0.0 {
            cfg.mouse_sensitivity = (cfg.mouse_sensitivity + delta).clamp(SENS_MIN, SENS_MAX);
            save_value("mouse_sensitivity", &format!("{:.2}", cfg.mouse_sensitivity));
        }
    }

    let mut out = Outcome::Stay;
    match chosen {
        Some(ROW_SHAKE) => {
            cfg.camera_shake = !cfg.camera_shake;
            save_value("camera_shake", config::flag_str(cfg.camera_shake));
        }
        Some(ROW_RETRO) => {
            cfg.retro = !cfg.retro;
            save_value("retro", config::flag_str(cfg.retro));
            out = Outcome::RetroChanged;
        }
        Some(ROW_SCARE) => {
            cfg.reduce_scare = !cfg.reduce_scare;
            save_value("reduce_scare", config::flag_str(cfg.reduce_scare));
        }
        Some(ROW_FLICKER) => {
            cfg.reduce_flicker = !cfg.reduce_flicker;
            save_value("reduce_flicker", config::flag_str(cfg.reduce_flicker));
        }
        Some(ROW_MOTION) => {
            cfg.reduce_motion = !cfg.reduce_motion;
            save_value("reduce_motion", config::flag_str(cfg.reduce_motion));
        }
        Some(ROW_LETTER) => {
            cfg.cinema_letterbox = !cfg.cinema_letterbox;
            save_value("cinema_letterbox", config::flag_str(cfg.cinema_letterbox));
        }
        Some(ROW_LANG) => {
            cfg.language = if cfg.language == "ko" { "en".to_string() } else { "ko".to_string() };
            save_value("language", &cfg.language);
            out = Outcome::LanguageChanged;
        }
        Some(ROW_BACK) => return Outcome::Back,
        _ => {}
    }
    out
}

fn save_value(key: &str, value: &str) {
    config::save_setting(key, value);
}

pub fn draw(
    d: &mut RaylibDrawHandle<'_>,
    sw: i32,
    sh: i32,
    cfg: &Config,
    cursor: usize,
    texts: &Texts,
    font: &UiFont,
) {
    d.draw_rectangle(0, 0, sw, sh, Color::new(0, 0, 0, 200));
    let title = i18n::t(texts, "menu.settings");
    text::draw(d, font, &title, menu::center_x(sw, &title, 44), 160, 44, Color::new(230, 225, 210, 255));

    for row in 0..ROWS {
        let r = settings_row(sw, row);
        let label = i18n::t(texts, ROW_KEYS[row]);
        menu::draw_row(d, r, &label, row == cursor, true, font);
        let x = r.x as i32;
        let y = r.y as i32;
        let white = Color::new(240, 235, 225, 255);
        match row {
            ROW_SHAKE => {
                let v = i18n::t(texts, if cfg.camera_shake { "settings.on" } else { "settings.off" });
                text::draw(d, font, &v, x + VAL_X, y + 14, 26, white);
            }
            ROW_RETRO => {
                let v = i18n::t(texts, if cfg.retro { "settings.on" } else { "settings.off" });
                text::draw(d, font, &v, x + VAL_X, y + 14, 26, white);
            }
            ROW_SENS => {
                let bx = x + BAR_X_OFF;
                let by = y + 16;
                d.draw_rectangle(bx, by, BAR_W, 12, Color::new(60, 55, 50, 255));
                let ratio = ((cfg.mouse_sensitivity - SENS_MIN) / (SENS_MAX - SENS_MIN)).clamp(0.0, 1.0);
                d.draw_rectangle(bx, by, (BAR_W as f32 * ratio) as i32, 12, Color::new(200, 180, 150, 255));
                let v = format!("{:.2}", cfg.mouse_sensitivity);
                text::draw(d, font, &v, bx + BAR_W + 16, y + 14, 24, white);
            }
            ROW_SCARE => {
                let v = i18n::t(texts, if cfg.reduce_scare { "settings.on" } else { "settings.off" });
                text::draw(d, font, &v, x + VAL_X, y + 14, 26, white);
            }
            ROW_FLICKER => {
                let v = i18n::t(texts, if cfg.reduce_flicker { "settings.on" } else { "settings.off" });
                text::draw(d, font, &v, x + VAL_X, y + 14, 26, white);
            }
            ROW_MOTION => {
                let v = i18n::t(texts, if cfg.reduce_motion { "settings.on" } else { "settings.off" });
                text::draw(d, font, &v, x + VAL_X, y + 14, 26, white);
            }
            ROW_LETTER => {
                let v = i18n::t(texts, if cfg.cinema_letterbox { "settings.on" } else { "settings.off" });
                text::draw(d, font, &v, x + VAL_X, y + 14, 26, white);
            }
            ROW_LANG => {
                let key = if cfg.language == "ko" { "settings.lang.ko" } else { "settings.lang.en" };
                let v = i18n::t(texts, key);
                text::draw(d, font, &v, x + VAL_X, y + 14, 26, white);
            }
            _ => {}
        }
    }
}
