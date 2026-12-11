// 타이틀 전용 구도와 공용 일시정지 메뉴의 영역을 분리한다.
use raylib::prelude::*;

use crate::i18n::{self, Texts};
use crate::menu;
use crate::text::UiFont;
use crate::ui_theme;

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
    let enabled = [true, has_save, slots_enabled(has_save), true, true, true];
    let Some(i) = menu::pick_at(rl, cursor, &enabled, &|i: usize| title_row(sw, sh, i)) else {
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
pub fn draw_row(
    d: &mut RaylibDrawHandle<'_>,
    r: Rectangle,
    label: &str,
    selected: bool,
    enabled: bool,
    font: &UiFont,
    fs: i32,
) {
    // [v14] 글자 블록(표식과 글자)을 칸 가운데에 둔다. 블록 폭은 실제 글꼴로 잰다.
    let lw = ui_theme::serif_width(font, label, fs);
    let block = 8 + fs + lw;
    let x0 = r.x + (r.width - block as f32) / 2.0 - 4.0;
    let rr = Rectangle::new(x0, r.y, (lw + fs + 24) as f32, r.height);
    ui_theme::draw_item(d, font, rr, label, selected, enabled, fs);
}

// 복도 정지 장면 대신 천천히 전진하는 복도. 바닥과 천장의 띠가 소실점으로 모이고,
// 끝 문의 틈 빛이 숨 쉬듯 바뀐다. 검은 직사각형 대신 깊이와 빛으로 장면을 만든다.
fn draw_backdrop(
    d: &mut RaylibDrawHandle<'_>,
    sw: i32,
    sh: i32,
    t: f32,
    reduce_motion: bool,
    reduce_flicker: bool,
) {
    let t = if reduce_motion { 0.0 } else { t };
    d.clear_background(Color::BLACK);
    let horizon = sh * 52 / 100;
    d.draw_rectangle_gradient_v(
        0,
        0,
        sw,
        horizon,
        Color::new(20, 19, 18, 255),
        Color::new(44, 40, 35, 255),
    );
    d.draw_rectangle_gradient_v(
        0,
        horizon,
        sw,
        sh - horizon,
        Color::new(56, 50, 43, 255),
        Color::new(16, 15, 14, 255),
    );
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
    let breath = if reduce_flicker {
        0.5
    } else {
        0.5 + 0.5 * (t * 0.9).sin()
    };
    let gl = (26.0 + 36.0 * breath) as u8;
    d.draw_rectangle(door_x + dw - 3, door_y, 3, dh, Color::new(120, 104, 74, gl));
    d.draw_rectangle(door_x, horizon - 2, dw, 2, Color::new(90, 78, 56, gl / 2));
    // 천장 등 세 개: 가까운 것이 넓고 밝다. 셋째 것은 가끔 떨린다.
    for k in 0..3 {
        let w = sw / (5 + 4 * k);
        let y = (sh as f32 * (0.06 + 0.05 * k as f32)) as i32;
        let flick = if reduce_flicker || k != 2 {
            1.0
        } else {
            0.55 + 0.45 * (t * 7.0).sin()
        };
        let a = (16.0 * flick + 8.0) as u8;
        d.draw_rectangle((sw - w) / 2, y, w, 4, Color::new(200, 190, 160, a));
    }
    // 위아래 가장자리를 어둡게 눌러 화면 가장자리를 가린다.
    d.draw_rectangle_gradient_v(
        0,
        0,
        sw,
        sh / 5,
        Color::new(0, 0, 0, 110),
        Color::new(0, 0, 0, 0),
    );
    d.draw_rectangle_gradient_v(
        0,
        sh - sh / 4,
        sw,
        sh / 4,
        Color::new(0, 0, 0, 0),
        Color::new(0, 0, 0, 150),
    );
}

pub fn load(rl: &mut RaylibHandle, thread: &RaylibThread) -> Option<Shader> {
    let shader = rl.load_shader(thread, None, Some("assets/shaders/title_cup.fs"));
    (shader.get_shader_location("uTime") >= 0 && shader.get_shader_location("uResolution") >= 0)
        .then_some(shader)
}

fn slots_enabled(has_save: bool) -> bool {
    has_save || (1..crate::ux_slots::SLOT_COUNT).any(crate::ux_slots::slot_exists)
}

fn title_row(sw: i32, sh: i32, i: usize) -> Rectangle {
    let height = (sh as f32 * 0.065).clamp(25., 58.);
    Rectangle::new(
        sw as f32 * 0.082,
        sh as f32 * 0.396 + i as f32 * height,
        sw as f32 * 0.34,
        height,
    )
}

pub fn draw_intro(
    d: &mut RaylibDrawHandle<'_>,
    shader: Option<&mut Shader>,
    sw: i32,
    sh: i32,
    texts: &Texts,
    font: &UiFont,
    cursor: usize,
    has_save: bool,
    time: f32,
    age: f32,
    reduce_motion: bool,
    reduce_flicker: bool,
) {
    if let Some(shader) = shader {
        let res = shader.get_shader_location("uResolution");
        let now = shader.get_shader_location("uTime");
        shader.set_shader_value(res, Vector2::new(sw as f32, sh as f32));
        shader.set_shader_value(
            now,
            if reduce_motion || reduce_flicker {
                0.
            } else {
                time
            },
        );
        let mut layer = d.begin_shader_mode(shader);
        layer.draw_rectangle(0, 0, sw, sh, Color::WHITE);
    } else {
        draw_backdrop(d, sw, sh, time, reduce_motion, reduce_flicker);
    }
    let a = if reduce_motion {
        255
    } else {
        (255. * (age / 0.8).clamp(0.0, 1.0)) as u8
    };
    let x = (sw as f32 * 0.10) as i32;
    let title = i18n::t(texts, "title.name");
    let mut fs = (sh / 8).clamp(32, 134);
    let y = sh * 15 / 100;
    let sea = Color::new(143, 191, 182, a);
    let bone = Color::new(232, 234, 221, a);
    let face = font.logo.as_ref().or(font.serif.as_ref());
    if let Some(f) = face {
        let spacing = if title.is_ascii() {
            1.0
        } else {
            fs as f32 * 0.04
        };
        while fs > 14 && f.measure_text(&title, fs as f32, spacing).x > sw as f32 * 0.365 {
            fs -= 1;
        }
        d.draw_text_ex(
            f,
            &title,
            Vector2::new(x as f32, (y + sh / 16 - fs / 2) as f32),
            fs as f32,
            spacing,
            bone,
        );
    } else {
        crate::text::draw_serif(d, font, &title, x, y, fs, bone);
    }
    let small = (sh / 43).clamp(11, 24);
    let tagline = i18n::t(texts, "title.tagline");
    let mut sub = (sh / 36).clamp(11, 30);
    while sub > 10 && ui_theme::serif_width(font, &tagline, sub) > sw * 39 / 100 {
        sub -= 1;
    }
    crate::text::draw_serif(d, font, &tagline, x + 1, sh * 30 / 100, sub, sea);
    let size = (sh / 27).clamp(14, 36);
    for (i, key) in TITLE_KEYS.iter().enumerate() {
        let show = if reduce_motion {
            1.
        } else {
            ((age - 0.14 - i as f32 * 0.06) / 0.34).clamp(0., 1.)
        };
        let active = match i {
            T_CONTINUE => has_save,
            T_SLOTS => slots_enabled(has_save),
            _ => true,
        };
        let r = title_row(sw, sh, i);
        let y = (r.y + (r.height - size as f32) * 0.5) as i32;
        let alpha = (show * 255.) as u8;
        let c = if !active {
            Color::new(111, 121, 119, alpha)
        } else if cursor == i {
            Color::new(240, 242, 226, alpha)
        } else {
            Color::new(174, 190, 186, alpha)
        };
        if cursor == i && active {
            d.draw_rectangle(
                x - sw / 32,
                y + size / 2,
                sw / 48,
                2,
                Color::new(197, 90, 69, alpha),
            );
        }
        crate::text::draw_serif(d, font, &i18n::t(texts, key), x, y, size, c);
    }
    let hint = i18n::t(texts, "title.hint");
    crate::text::draw_mono(
        d,
        font,
        &hint,
        x,
        sh * 90 / 100,
        small,
        Color::new(139, 155, 150, a),
    );
}

#[cfg(test)]
fn title_block_bottom(sh: i32) -> i32 {
    sh * 30 / 100 + (sh / 36).clamp(11, 30)
}

#[cfg(test)]
mod layout_tests {
    use super::*;

    // 여섯 줄과 아래 안내가 세 창 크기 모두 가시 영역 안에 있어야 한다.
    #[test]
    fn title_rows_fit_window_at_all_sizes() {
        for (sw, sh) in [(640, 360), (1280, 720), (1920, 1080)] {
            for i in 0..TITLE_ROWS {
                let r = title_row(sw, sh, i);
                assert!(
                    r.x >= 0.0 && r.x + r.width <= sw as f32,
                    "x out of window {sw}x{sh} row {i}"
                );
                assert!(
                    r.y >= 0.0 && r.y + r.height <= sh as f32,
                    "y out of window {sw}x{sh} row {i}"
                );
            }
            let last = title_row(sw, sh, TITLE_ROWS - 1);
            assert!(
                last.y + last.height < (sh - 30) as f32,
                "hint overlaps rows at {sw}x{sh}"
            );
        }
    }

    // 제목 블록은 첫 메뉴 줄 위에서 끝난다(세 창 크기).
    #[test]
    fn title_block_ends_above_first_row() {
        for sh in [360, 720, 1080] {
            assert!(
                title_block_bottom(sh) <= title_row(1280, sh, 0).y as i32,
                "title overlaps menu at sh={sh}"
            );
        }
    }

    // 줄끼리 겹치지 않고, 글자는 줄 높이 안에 든다.
    #[test]
    fn title_rows_do_not_overlap_and_font_fits() {
        for sh in [360, 720, 1080] {
            let fs = row_font(sh);
            let a = title_row(1280, sh, 0);
            let b = title_row(1280, sh, 1);
            assert!(b.y >= a.y + a.height, "rows overlap at sh={sh}");
            assert!(a.height >= fs as f32, "row shorter than font at sh={sh}");
        }
    }
}
