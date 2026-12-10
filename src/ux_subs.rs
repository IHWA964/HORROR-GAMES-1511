// 소리 설명 자막. 소리가 났다는 짧은 글을 화면 아래에 잠깐 띄운다.
// 어떤 소리에 어떤 글을 붙일지는 data/ux/subtitles.txt(소리 이름=문구 키)에서 읽는다.
// 소리가 멀리서 나면 글 옆에 방향 표시(좌, 우, 뒤)를 붙인다.
use raylib::prelude::*;

use crate::i18n::{self, Texts};
use crate::text::UiFont;
use crate::ux_options::{self, UxOptions};

const SHOW_SECS: f32 = 2.2; // 한 줄이 떠 있는 시간
const MAX_LINES: usize = 3;

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub key: String,   // 문구 키(예: sub.door_far)
    pub dir: u8,       // 0 없음, 1 왼쪽, 2 오른쪽, 3 뒤쪽
    pub left: f32,     // 남은 시간(초)
}

#[derive(Default)]
pub struct Subs {
    pub lines: Vec<Line>,
}

// 소리 이름과 문구 키를 짝지은 표. 파일이 없으면 비어 있다.
pub fn parse_table(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for raw in text.lines() {
        let l = raw.trim();
        if l.is_empty() || l.starts_with(';') {
            continue;
        }
        if let Some((k, v)) = l.split_once('=') {
            out.push((k.trim().to_string(), v.trim().to_string()));
        }
    }
    out
}

// 소리 이름으로 문구 키를 찾는다.
pub fn key_for(table: &[(String, String)], sound: &str) -> Option<String> {
    table.iter().find(|(k, _)| k == sound).map(|(_, v)| v.clone())
}

impl Subs {
    // 새 자막을 넣는다. 자막이 꺼져 있으면 아무 일도 없다.
    pub fn push(&mut self, o: &UxOptions, key: String, dir: u8) {
        if !o.subtitles {
            return;
        }
        // 같은 글이 이미 떠 있으면 시간만 새로 채운다
        if let Some(l) = self.lines.iter_mut().find(|l| l.key == key) {
            l.left = SHOW_SECS;
            l.dir = dir;
            return;
        }
        self.lines.push(Line { key, dir, left: SHOW_SECS });
        while self.lines.len() > MAX_LINES {
            self.lines.remove(0);
        }
    }

    // 시간을 줄이고 다 된 줄을 뗀다.
    pub fn tick(&mut self, dt: f32) {
        for l in self.lines.iter_mut() {
            l.left -= dt;
        }
        self.lines.retain(|l| l.left > 0.0);
    }
}

// 방향 글자 키
fn dir_key(dir: u8) -> &'static str {
    match dir {
        1 => "ux.sub.dir.left",
        2 => "ux.sub.dir.right",
        3 => "ux.sub.dir.behind",
        _ => "",
    }
}

// 화면 아래쪽에 자막 줄을 쓴다. 가장 새 줄이 맨 아래.
pub fn draw(d: &mut RaylibDrawHandle<'_>, sw: i32, sh: i32, texts: &Texts, font: &UiFont, o: &UxOptions, subs: &Subs) {
    if !o.subtitles {
        return;
    }
    let px = ux_options::subtitle_px(o.subtitle_size);
    let gap = px + 10;
    let n = subs.lines.len() as i32;
    for (i, l) in subs.lines.iter().enumerate() {
        let mut s = i18n::t(texts, &l.key);
        let dk = dir_key(l.dir);
        if !dk.is_empty() {
            s = format!("{} {}", i18n::t(texts, dk), s);
        }
        // 오래된 줄일수록 조금 흐리게
        let alpha = (255.0 * (l.left / SHOW_SECS).clamp(0.2, 1.0)) as u8;
        let y = sh * 640 / 720 - (n - 1 - i as i32) * gap; // v14: 하단 y=640(720p 기준), 가장 새 줄이 맨 아래
        crate::ui_hud::subtitle_line(d, font, &s, sw, y, px, alpha); // v14: 세리프, 그림자, 최대 폭 60%
    }
}
