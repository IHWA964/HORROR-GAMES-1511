// 사용성 설정 화면. 줄을 고르고 Enter나 좌우 방향키로 값을 바꾼다. 바꾸면 settings.txt에 바로 쓴다.
// 줄 위치는 이 파일에서만 정한다. 키 재설정은 ux_keys.rs로 넘긴다.
use raylib::prelude::*;

use crate::config;
use crate::i18n::{self, Texts};
use crate::menu;
use crate::text::{self, UiFont};
use crate::ux_options::{self, UxOptions};

pub const R_MASTER: usize = 0;
pub const R_SFX: usize = 1;
pub const R_AMBIENCE: usize = 2;
pub const R_RES: usize = 3;
pub const R_FULL: usize = 4;
pub const R_FOV: usize = 5;
pub const R_SUBS: usize = 6;
pub const R_SUBSIZE: usize = 7;
pub const R_LOUD: usize = 8;
pub const R_KEYS: usize = 9;
pub const R_BACK: usize = 10;
pub const ROWS: usize = 11;

// 줄 이름 키. 순서는 R_* 번호와 같다.
pub const ROW_KEYS: [&str; ROWS] = [
    "ux.set.master",
    "ux.set.sfx",
    "ux.set.ambience",
    "ux.set.resolution",
    "ux.set.fullscreen",
    "ux.set.fov",
    "ux.set.subtitles",
    "ux.set.subtitle_size",
    "ux.set.loud_limit",
    "ux.set.keys",
    "settings.back",
];

// 화면 밖으로 보낼 결과
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Out {
    Stay,
    Back,
    Keys,    // 키 재설정 화면으로
    Display, // 해상도나 전체화면이 바뀜: apply_display로 창에 반영한다
}

// 줄 i의 사각형. 메뉴와 가로 위치는 같고, 줄 간격은 촘촘하다.
pub fn row_rect(sw: i32, i: usize) -> Rectangle {
    let r = menu::item_rect(sw, 0);
    Rectangle::new(r.x, (110 + i as i32 * 46) as f32, r.width, 40.0)
}

// 한 번 입력을 처리한다. 좌우 방향키는 고른 줄의 값을 바꾸고, Enter와 클릭은 한 칸 바꾼다.
pub fn update(rl: &RaylibHandle, sw: i32, cursor: &mut usize, o: &mut UxOptions) -> Out {
    if rl.is_key_pressed(KeyboardKey::KEY_ESCAPE) {
        return Out::Back;
    }
    let enabled = [true; ROWS];
    let chosen = menu::pick_at(rl, cursor, &enabled, &|i: usize| row_rect(sw, i));
    let mut dir = 0;
    if rl.is_key_pressed(KeyboardKey::KEY_LEFT) {
        dir = -1;
    }
    if rl.is_key_pressed(KeyboardKey::KEY_RIGHT) {
        dir = 1;
    }
    if dir != 0 {
        return adjust(o, *cursor, dir);
    }
    match chosen {
        Some(R_KEYS) => Out::Keys,
        Some(R_BACK) => Out::Back,
        Some(i) => adjust(o, i, 1),
        None => Out::Stay,
    }
}

// 줄 row의 값을 dir 방향으로 바꾸고 settings.txt에 쓴다.
fn adjust(o: &mut UxOptions, row: usize, dir: i32) -> Out {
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
            ux_options::save("width", &w.to_string());
            ux_options::save("height", &h.to_string());
            return Out::Display;
        }
        R_FULL => {
            o.fullscreen = !o.fullscreen;
            ux_options::save("fullscreen", config::flag_str(o.fullscreen));
            return Out::Display;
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
        _ => {}
    }
    Out::Stay
}

fn fmt2(v: f32) -> String {
    format!("{:.2}", v)
}

// 창 크기와 전체화면을 실제 창에 반영한다. Out::Display를 받은 쪽이 부른다.
pub fn apply_display(rl: &mut RaylibHandle, o: &UxOptions) {
    if rl.is_window_fullscreen() != o.fullscreen {
        rl.toggle_fullscreen();
    }
    rl.set_window_size(o.width, o.height);
}

// 값 글자. 켜짐과 꺼짐, 해상도, 음량 퍼센트 등.
fn value_text(texts: &Texts, o: &UxOptions, row: usize) -> String {
    let onoff = |b: bool| {
        if b {
            i18n::t(texts, "settings.on")
        } else {
            i18n::t(texts, "settings.off")
        }
    };
    match row {
        R_MASTER => format!("{}%", (o.master * 100.0).round() as i32),
        R_SFX => format!("{}%", (o.sfx * 100.0).round() as i32),
        R_AMBIENCE => format!("{}%", (o.ambience * 100.0).round() as i32),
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
        _ => String::new(),
    }
}

// 화면 그리기. 줄 이름과 값을 한 줄에 쓴다.
pub fn draw(d: &mut RaylibDrawHandle<'_>, sw: i32, sh: i32, texts: &Texts, font: &UiFont, cursor: usize, o: &UxOptions) {
    d.draw_rectangle(0, 0, sw, sh, Color::new(0, 0, 0, 200));
    let title = i18n::t(texts, "ux.set.title");
    text::draw(d, font, &title, menu::center_x(sw, &title, 40), 40, 40, Color::new(230, 225, 210, 255));
    for i in 0..ROWS {
        let label = i18n::t(texts, ROW_KEYS[i]);
        let value = value_text(texts, o, i);
        let line = if value.is_empty() { label } else { format!("{}    {}", label, value) };
        menu::draw_row(d, row_rect(sw, i), &line, cursor == i, true, font);
    }
}
