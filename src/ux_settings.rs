// 사용성 설정 화면(타이틀과 일시정지의 설정). 소리, 화면, 자막, 접근성, 카메라, 언어, 키 설정으로 들어간다.
// 줄이 많아 창 높이에 맞춰 아홉 줄씩 보이고, 고른 줄이 화면 밖이면 목록이 따라 움직인다.
// 값을 바꾸면 설정 파일에 바로 쓴다. 화면을 닫을 때 main이 설정을 다시 읽는다(overlay의 Reload).
use raylib::prelude::*;

use crate::config::{self, Config};
use crate::i18n::{self, Texts};
use crate::menu;
use crate::text::{self, UiFont};
use crate::ux_options::{self, UxOptions};
use crate::ux_title;

pub const R_MASTER: usize = 0;
pub const R_SFX: usize = 1;
pub const R_AMBIENCE: usize = 2;
pub const R_RES: usize = 3;
pub const R_FULL: usize = 4;
pub const R_FOV: usize = 5;
pub const R_SUBS: usize = 6;
pub const R_SUBSIZE: usize = 7;
pub const R_LOUD: usize = 8;
pub const R_SCARE: usize = 9;
pub const R_FLICKER: usize = 10;
pub const R_MOTION: usize = 11;
pub const R_LETTER: usize = 12;
pub const R_SHAKE: usize = 13;
pub const R_RETRO: usize = 14;
pub const R_LANG: usize = 15;
pub const R_KEYS: usize = 16;
pub const R_BACK: usize = 17;
pub const ROWS: usize = 18;
pub const VISIBLE: usize = 9;

const ROW_KEYS: [&str; ROWS] = [
    "ux.set.master",
    "ux.set.sfx",
    "ux.set.ambience",
    "ux.set.resolution",
    "ux.set.fullscreen",
    "ux.set.fov",
    "ux.set.subtitles",
    "ux.set.subtitle_size",
    "ux.set.loud_limit",
    "settings.reduce_scare",
    "settings.reduce_flicker",
    "settings.reduce_motion",
    "settings.cinema_letterbox",
    "settings.camera_shake",
    "settings.retro_filter",
    "settings.language",
    "ux.set.keys",
    "settings.back",
];

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Flags {
    pub display: bool, // 창 크기나 전체화면이 바뀌었다
    pub retro: bool,   // 레트로 효과가 바뀌었다
    pub lang: bool,    // 언어가 바뀌었다
}

// 화면 밖으로 보낼 결과. Changed는 값이 바뀌었다는 뜻이고, 무엇이 바뀌었는지는 Flags로 안다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Out {
    Stay,
    Back,
    Keys,
    Changed(Flags),
}

// 맨 위 줄 번호. 고른 줄이 보이는 범위를 정한다.
pub fn scroll_top(cursor: usize) -> usize {
    if cursor < VISIBLE {
        0
    } else {
        cursor + 1 - VISIBLE
    }
}

// 줄 i의 사각형. top부터 VISIBLE줄만 화면에 놓고, 그 밖의 줄은 화면 밖(고를 수 없음)이다.
pub fn row_rect(sw: i32, sh: i32, top: usize, i: usize) -> Rectangle {
    if i < top || i >= top + VISIBLE {
        return Rectangle::new(-10000.0, -10000.0, 0.0, 0.0);
    }
    let slot = (i - top) as f32;
    let step = sh as f32 * 0.68 / VISIBLE as f32;
    let w = (sw as f32 * 0.6).clamp(320.0, 720.0);
    Rectangle::new((sw as f32 - w) / 2.0, sh as f32 * 0.20 + slot * step, w, step * 0.86)
}

// 한 입력 처리. 좌우 방향키는 고른 줄의 값을 바꾸고, Enter와 클릭은 한 칸 바꾼다.
pub fn update(rl: &RaylibHandle, sw: i32, sh: i32, cursor: &mut usize, o: &mut UxOptions, cfg: &mut Config) -> Out {
    if rl.is_key_pressed(KeyboardKey::KEY_ESCAPE) {
        return Out::Back;
    }
    let top = scroll_top(*cursor);
    let enabled = [true; ROWS];
    let chosen = menu::pick_at(rl, cursor, &enabled, &|i: usize| row_rect(sw, sh, top, i));
    let mut dir = 0;
    if rl.is_key_pressed(KeyboardKey::KEY_LEFT) {
        dir = -1;
    }
    if rl.is_key_pressed(KeyboardKey::KEY_RIGHT) {
        dir = 1;
    }
    if dir != 0 {
        let row = *cursor;
        return adjust(o, cfg, row, dir);
    }
    match chosen {
        Some(i) => adjust(o, cfg, i, 1),
        None => Out::Stay,
    }
}

// 줄 row의 값을 dir 방향으로 바꾸고 설정 파일에 쓴다.
fn adjust(o: &mut UxOptions, cfg: &mut Config, row: usize, dir: i32) -> Out {
    match row {
        R_MASTER => {
            o.master = ux_options::step_volume(o.master, dir);
            ux_options::save("master_volume", &fmt2(o.master));
        }
        R_SFX => {
            o.sfx = ux_options::step_volume(o.sfx, dir);
            ux_options::save("sfx_volume", &fmt2(o.sfx));
        }
        R_AMBIENCE => {
            o.ambience = ux_options::step_volume(o.ambience, dir);
            ux_options::save("ambience_volume", &fmt2(o.ambience));
        }
        R_RES => {
            let (w, h) = ux_options::next_resolution(o.width, o.height, dir);
            o.width = w;
            o.height = h;
            cfg.width = w;
            cfg.height = h;
            ux_options::save("width", &w.to_string());
            ux_options::save("height", &h.to_string());
            return Out::Changed(Flags { display: true, retro: false, lang: false });
        }
        R_FULL => {
            o.fullscreen = !o.fullscreen;
            ux_options::save("fullscreen", config::flag_str(o.fullscreen));
            return Out::Changed(Flags { display: true, retro: false, lang: false });
        }
        R_FOV => {
            o.fov = ux_options::step_fov(o.fov, dir);
            ux_options::save("fov", &format!("{}", o.fov));
        }
        R_SUBS => {
            o.subtitles = !o.subtitles;
            ux_options::save("subtitles", config::flag_str(o.subtitles));
        }
        R_SUBSIZE => {
            o.subtitle_size = ux_options::subtitle_next(o.subtitle_size, dir);
            ux_options::save("subtitle_size", &o.subtitle_size.to_string());
        }
        R_LOUD => {
            o.loud_limit = !o.loud_limit;
            ux_options::save("loud_limit", config::flag_str(o.loud_limit));
        }
        R_SCARE => {
            cfg.reduce_scare = !cfg.reduce_scare;
            config::save_setting("reduce_scare", config::flag_str(cfg.reduce_scare));
        }
        R_FLICKER => {
            cfg.reduce_flicker = !cfg.reduce_flicker;
            config::save_setting("reduce_flicker", config::flag_str(cfg.reduce_flicker));
        }
        R_MOTION => {
            cfg.reduce_motion = !cfg.reduce_motion;
            config::save_setting("reduce_motion", config::flag_str(cfg.reduce_motion));
        }
        R_LETTER => {
            cfg.cinema_letterbox = !cfg.cinema_letterbox;
            config::save_setting("cinema_letterbox", config::flag_str(cfg.cinema_letterbox));
        }
        R_SHAKE => {
            cfg.camera_shake = !cfg.camera_shake;
            config::save_setting("camera_shake", config::flag_str(cfg.camera_shake));
        }
        R_RETRO => {
            cfg.retro = !cfg.retro;
            config::save_setting("retro", config::flag_str(cfg.retro));
        }
        R_LANG => {
            cfg.language = if cfg.language == "ko" { "en".to_string() } else { "ko".to_string() };
            config::save_setting("language", &cfg.language);
            return Out::Changed(Flags { display: false, retro: false, lang: true });
        }
        R_KEYS => return Out::Keys,
        R_BACK => return Out::Back,
        _ => {}
    }
    Out::Changed(Flags { display: false, retro: row == R_RETRO, lang: false })
}

fn fmt2(v: f32) -> String {
    format!("{:.2}", v)
}

// 창 크기와 전체화면을 실제 창에 반영한다. Changed(true)를 받은 쪽이 부른다.
pub fn apply_display(rl: &mut RaylibHandle, o: &UxOptions) {
    if rl.is_window_fullscreen() != o.fullscreen {
        rl.toggle_fullscreen();
    }
    rl.set_window_size(o.width, o.height);
}

fn pct(v: f32) -> String {
    format!("{}%", (v * 100.0).round() as i32)
}

// 값 글자. 켜짐과 꺼짐, 해상도, 음량 퍼센트 등.
fn value_text(texts: &Texts, o: &UxOptions, cfg: &Config, row: usize) -> String {
    let onoff = |b: bool| {
        if b {
            i18n::t(texts, "settings.on")
        } else {
            i18n::t(texts, "settings.off")
        }
    };
    match row {
        R_MASTER => pct(o.master),
        R_SFX => pct(o.sfx),
        R_AMBIENCE => pct(o.ambience),
        R_RES => format!("{}x{}", o.width, o.height),
        R_FULL => onoff(o.fullscreen),
        R_FOV => format!("{}", o.fov.round() as i32),
        R_SUBS => onoff(o.subtitles),
        R_SUBSIZE => {
            let key = match o.subtitle_size {
                0 => "ux.sub.size.0",
                1 => "ux.sub.size.1",
                _ => "ux.sub.size.2",
            };
            i18n::t(texts, key)
        }
        R_LOUD => onoff(o.loud_limit),
        R_SCARE => onoff(cfg.reduce_scare),
        R_FLICKER => onoff(cfg.reduce_flicker),
        R_MOTION => onoff(cfg.reduce_motion),
        R_LETTER => onoff(cfg.cinema_letterbox),
        R_SHAKE => onoff(cfg.camera_shake),
        R_RETRO => onoff(cfg.retro),
        R_LANG => {
            let key = if cfg.language == "ko" { "settings.lang.ko" } else { "settings.lang.en" };
            i18n::t(texts, key)
        }
        _ => String::new(),
    }
}

// 글이 칸을 넘지 않게 줄인다. 글자 폭은 글자 크기의 0.8배로 어림한다.
fn fit(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let head: String = s.chars().take(max.saturating_sub(2)).collect();
    format!("{head}..")
}

// 이름과 값을 한 줄로. 값은 그대로 두고 이름을 줄인다.
fn fit_line(label: &str, value: &str, w: i32, fs: i32) -> String {
    let max = ((w - 32).max(0) as f32 / (fs as f32 * 0.8)).max(8.0) as usize;
    if value.is_empty() {
        return fit(label, max);
    }
    let room = max.saturating_sub(value.chars().count() + 4).max(4);
    format!("{}    {}", fit(label, room), value)
}

// 화면 그리기. 줄 이름과 값을 한 줄에 쓴다.
pub fn draw(d: &mut RaylibDrawHandle<'_>, sw: i32, sh: i32, texts: &Texts, font: &UiFont, cursor: usize, o: &UxOptions, cfg: &Config) {
    d.draw_rectangle(0, 0, sw, sh, Color::new(0, 0, 0, 200));
    let fs = ux_title::row_font(sh);
    let title = i18n::t(texts, "ux.set.title");
    text::draw(d, font, &title, menu::center_x(sw, &title, fs + 10), sh * 8 / 100, fs + 10, Color::new(230, 225, 210, 255));
    let top = scroll_top(cursor);
    for i in top..(top + VISIBLE).min(ROWS) {
        let r = row_rect(sw, sh, top, i);
        let label = i18n::t(texts, ROW_KEYS[i]);
        let value = value_text(texts, o, cfg, i);
        let line = fit_line(&label, &value, r.width as i32, fs);
        ux_title::draw_row(d, r, &line, cursor == i, true, font, fs);
    }
    let hint = i18n::t(texts, "ux.set.hint");
    let hs = (fs * 2 / 3).max(12);
    text::draw(d, font, &hint, menu::center_x(sw, &hint, hs), sh - hs - 10, hs, Color::new(120, 118, 110, 255));
}

#[cfg(test)]
mod tests {
    use super::*;

    // 아홉 줄이 세 창 크기 모두 화면 안에 있어야 한다.
    #[test]
    fn rows_fit_window_at_all_sizes() {
        for (sw, sh) in [(640, 360), (1280, 720), (1920, 1080)] {
            for i in 0..VISIBLE {
                let r = row_rect(sw, sh, 0, i);
                assert!(r.x >= 0.0 && r.x + r.width <= sw as f32, "x {sw}x{sh} row {i}");
                assert!(r.y >= 0.0 && r.y + r.height <= sh as f32, "y {sw}x{sh} row {i}");
            }
        }
    }

    // 고른 줄은 항상 보이는 범위 안에 있다. 목록 끝까지 내려가도 마찬가지다.
    #[test]
    fn scroll_keeps_cursor_visible() {
        for c in 0..ROWS {
            let t = scroll_top(c);
            assert!(c >= t && c < t + VISIBLE, "cursor {c} top {t}");
            assert!(t + VISIBLE <= ROWS.max(VISIBLE));
        }
    }

    // 긴 이름은 줄여서 칸 안에 든다.
    #[test]
    fn long_label_is_shortened_to_fit() {
        let s = fit_line("Softer jump scares (dimmer flashes and silhouettes)", "On", 300, 20);
        assert!(s.chars().count() <= 40, "{s}");
        assert!(s.ends_with("On"));
    }
}
