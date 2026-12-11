// 글자 그리기는 이 파일에만 둔다. 나중에 SDL_ttf나 cosmic-text로 바꿀 때 이 파일만 고친다.
use raylib::core::text::RaylibFont;
use raylib::prelude::*;

use crate::i18n::Texts;

pub const FONT_PATH: &str = "assets/fonts/NotoSansKR-Regular.ttf"; // 기본 글꼴(폴백)
pub const SERIF_PATH: &str = "assets/fonts/NanumMyeongjo-Regular.ttf"; // [v14] 제목, 대사용 세리프
pub const MONO_PATH: &str = "assets/fonts/NanumGothicCoding-Regular.ttf"; // [v14] 목표 줄, 키 안내, 값용 모노스페이스
const FONT_SIZE: i32 = 32;

// 이름을 Text가 아닌 UiFont로 둔다(raylib 이름과 겹치지 않게).
pub struct UiFont {
    pub logo: Option<Font>,
    pub font: Option<Font>, // 폰트 파일이 없으면 None (기본 글자로 대신 그림)
    pub serif: Option<Font>, // [v14] 세리프. 없으면 font를 쓴다
    pub mono: Option<Font>,  // [v14] 모노스페이스. 없으면 font를 쓴다
}

// 화면에 실제로 쓰는 글자만 모은다: ASCII + 불러온 언어 문구에 나온 글자 + 자주 쓰는 문장부호.
// 한글 11,172자를 전부 올리면 폰트 아틀라스가 너무 커져서 실패할 수 있기 때문이다.
fn glyph_string(texts: &Texts) -> String {
    let mut set: std::collections::BTreeSet<char> = std::collections::BTreeSet::new();
    for c in ' '..='~' {
        set.insert(c);
    }
    for v in texts.values() {
        for c in v.chars() {
            if !c.is_control() {
                set.insert(c);
            }
        }
    }
    for c in ['·', '…', '“', '”', '‘', '’', '—', '→', '※', '›'] {
        set.insert(c);
    }
    set.into_iter().collect()
}

// main에서 창을 만든 뒤 한 번 호출한다. load_font_ex는 글자 목록을 &str로 받는다(raylib-rs 6.0.0 소스 확인).
pub fn load(rl: &mut RaylibHandle, thread: &RaylibThread, texts: &Texts) -> UiFont {
    let glyphs = glyph_string(texts);
    let font = rl
        .load_font_ex(thread, FONT_PATH, FONT_SIZE, Some(glyphs.as_str()))
        .ok();
    if font.is_none() {
        eprintln!("경고: 한글 폰트를 못 찾았습니다({FONT_PATH}). 한글이 깨질 수 있습니다.");
    }
    // [v14] 세리프와 모노는 같은 글자 목록으로 읽는다. 없으면 None이고 기본 글꼴로 대신 그린다.
    let serif = rl.load_font_ex(thread, SERIF_PATH, FONT_SIZE, Some(glyphs.as_str())).ok();
    let mono = rl.load_font_ex(thread, MONO_PATH, FONT_SIZE, Some(glyphs.as_str())).ok();
    // 제목용 아틀라스는 큰 글자 몇 자만 읽어 확대 시 획이 무너지지 않게 한다.
    let name = crate::i18n::t(texts, "title.name");
    let logo = rl.load_font_ex(thread, SERIF_PATH, 112, Some(name.as_str())).ok();
    UiFont { font, serif, mono, logo }
}

// 글자 한 줄을 그린다. 폰트가 없으면 기본 글자(ASCII만 가능)로 그린다.
// 2D 그리기 블록 안, 3D 블록 밖에서만 쓴다.
pub fn draw(
    d: &mut RaylibDrawHandle<'_>,
    t: &UiFont,
    s: &str,
    x: i32,
    y: i32,
    size: i32,
    color: Color,
) {
    match &t.font {
        Some(f) => {
            d.draw_text_ex(f, s, Vector2::new(x as f32, y as f32), size as f32, 1.0, color);
        }
        None => d.draw_text(s, x, y, size, color),
    }
}

/// [v14] 세리프 글자(제목, 대사). 세리프가 없으면 기본 글꼴로 그린다. 2D 블록 안에서만 쓴다.
pub fn draw_serif(d: &mut RaylibDrawHandle<'_>, t: &UiFont, s: &str, x: i32, y: i32, size: i32, color: Color) {
    match t.serif.as_ref().or(t.font.as_ref()) {
        Some(f) => {
            d.draw_text_ex(f, s, Vector2::new(x as f32, y as f32), size as f32, 1.0, color);
        }
        None => d.draw_text(s, x, y, size, color),
    }
}

/// [v14] 세리프 글자 폭(실제 글꼴로 잰 픽셀). 글꼴이 없으면 글자 크기로 어림한다. 가운데 정렬에 쓴다.
pub fn width_serif(t: &UiFont, s: &str, size: i32) -> i32 {
    match t.serif.as_ref().or(t.font.as_ref()) {
        Some(f) => f.measure_text(s, size as f32, 1.0).x as i32,
        None => s.chars().count() as i32 * size * 6 / 10,
    }
}

// 한글과 숫자의 폭이 다른 모노 글꼴에서도 우측 알림을 화면 안에 맞춘다.
pub fn width_mono(t: &UiFont, s: &str, size: i32) -> i32 {
    crate::phone_wrap::measure(t, s, size).ceil() as i32
}

/// [v14] 모노스페이스 글자(목표 줄, 키 안내, 값). 없으면 기본 글꼴로 그린다. 2D 블록 안에서만 쓴다.
pub fn draw_mono(d: &mut RaylibDrawHandle<'_>, t: &UiFont, s: &str, x: i32, y: i32, size: i32, color: Color) {
    match t.mono.as_ref().or(t.font.as_ref()) {
        Some(f) => {
            d.draw_text_ex(f, s, Vector2::new(x as f32, y as f32), size as f32, 1.0, color);
        }
        None => d.draw_text(s, x, y, size, color),
    }
}
