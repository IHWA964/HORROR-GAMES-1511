// 크레딧 화면. data/ux/credits.txt를 읽어 줄 목록을 만들고, 천천히 위로 흘려 보여준다.
// 줄 형식: 종류|내용  (종류: h=제목, t=본문, g=빈 줄, n=이름 한 줄)
use raylib::prelude::*;

use crate::i18n::{self, Texts};
use crate::menu;
use crate::text::{self, UiFont};

const SPEED: f32 = 36.0; // 초당 픽셀

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub kind: char,
    pub text: String, // 문구 키이거나 그대로 쓸 글
}

// 파일 글을 줄 목록으로 바꾼다. 모르는 종류는 본문으로 본다.
pub fn parse(text: &str) -> Vec<Line> {
    let mut out = Vec::new();
    for raw in text.lines() {
        let l = raw.trim();
        if l.is_empty() || l.starts_with(';') {
            continue;
        }
        let (k, v) = l.split_once('|').unwrap_or(("t", l));
        let kind = match k.trim() {
            "h" => 'h',
            "g" => 'g',
            "n" => 'n',
            _ => 't',
        };
        out.push(Line { kind, text: v.trim().to_string() });
    }
    out
}

pub fn load(path: &str) -> Vec<Line> {
    parse(&std::fs::read_to_string(path).unwrap_or_default())
}

// 흘러가는 위치. 화면 아래에서 시작해 줄 전체 높이만큼 올라가면 끝이다.
pub fn scroll_y(sh: i32, elapsed: f32) -> f32 {
    sh as f32 - elapsed.max(0.0) * SPEED
}

// 끝났는지: 마지막 줄이 화면 위로 나간 뒤
pub fn finished(sh: i32, elapsed: f32, total_h: f32) -> bool {
    scroll_y(sh, elapsed) + total_h < 0.0
}

// 그리기. 줄 높이는 제목 44, 본문 26, 이름 30, 빈 줄 60으로 고정한다.
pub fn draw(d: &mut RaylibDrawHandle<'_>, sw: i32, sh: i32, texts: &Texts, font: &UiFont, lines: &[Line], elapsed: f32) {
    d.clear_background(Color::BLACK);
    let mut y = scroll_y(sh, elapsed);
    for l in lines {
        let (size, h) = match l.kind {
            'h' => (44, 64.0),
            'n' => (30, 40.0),
            'g' => (0, 60.0),
            _ => (26, 36.0),
        };
        if size > 0 {
            let s = if l.text.contains('.') && !l.text.contains(' ') { i18n::t(texts, &l.text) } else { l.text.clone() };
            let col = if l.kind == 'h' { Color::new(230, 225, 210, 255) } else { Color::new(190, 186, 176, 255) };
            text::draw(d, font, &s, menu::center_x(sw, &s, size), y as i32, size, col);
        }
        y += h;
    }
}

// 줄 전체 높이
pub fn total_height(lines: &[Line]) -> f32 {
    lines.iter().map(|l| match l.kind { 'h' => 64.0, 'n' => 40.0, 'g' => 60.0, _ => 36.0 }).sum()
}
