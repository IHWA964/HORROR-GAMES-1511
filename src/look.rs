// v12_look: 화면 톤 맞추기. 큐브, 텍스처 벽, 장식 색을 한 곳에서 탈색하고, 탁한 회녹색 쪽으로 누르고, 대비와 밝기를 맞춘다.
// 값은 data/look.txt 에 있다. 파일이 없거나 값이 틀리면 기본값을 쓴다.
use std::sync::OnceLock;

use raylib::prelude::*;

pub const DATA_PATH: &str = "data/look.txt";

pub struct Look {
    pub desat: f32,
    pub contrast: f32,
    pub gain: f32,
    pub tone_r: f32,
    pub tone_g: f32,
    pub tone_b: f32,
    pub lerp: f32,
    pub accent: f32,
    pub pal_r: f32,
    pub pal_g: f32,
    pub pal_b: f32,
}

static LOOK: OnceLock<Look> = OnceLock::new();

fn look() -> &'static Look {
    LOOK.get_or_init(|| parse(&std::fs::read_to_string(DATA_PATH).unwrap_or_default()))
}

fn parse(text: &str) -> Look {
    Look {
        desat: get(text, "desat", 0.35).clamp(0.0, 1.0),
        contrast: get(text, "contrast", 0.9).clamp(0.5, 1.5),
        gain: get(text, "gain", 0.86).clamp(0.3, 1.2),
        tone_r: get(text, "tone_r", 0.92).clamp(0.5, 1.2),
        tone_g: get(text, "tone_g", 0.98).clamp(0.5, 1.2),
        tone_b: get(text, "tone_b", 1.05).clamp(0.5, 1.2),
        lerp: get(text, "lerp", 0.7).clamp(0.0, 1.0),
        accent: get(text, "accent", 0.6).clamp(0.0, 1.0),
        pal_r: get(text, "pal_r", 70.0).clamp(0.0, 255.0),
        pal_g: get(text, "pal_g", 82.0).clamp(0.0, 255.0),
        pal_b: get(text, "pal_b", 74.0).clamp(0.0, 255.0),
    }
}

// "이름 값" 줄을 찾는다. 없거나 틀리면 기본값.
fn get(text: &str, key: &str, def: f32) -> f32 {
    for line in text.lines() {
        let body = line.split(';').next().unwrap_or("").trim();
        let mut it = body.split_whitespace();
        if it.next() == Some(key) {
            if let Some(v) = it.next().and_then(|x| x.parse::<f32>().ok()) {
                return v;
            }
        }
    }
    def
}

// 채도 감소(고채도 강조는 더 강하게), 톤, 밝기, 대비, 그리고 집별 어두운 회녹색 팔레트 쪽 보간. 알파는 그대로 둔다.
pub fn grade(c: Color) -> Color {
    let k = look();
    let (r0, g0, b0) = (c.r as f32, c.g as f32, c.b as f32);
    let mx = r0.max(g0).max(b0);
    let mn = r0.min(g0).min(b0);
    let sat = if mx > 0.0 { (mx - mn) / mx } else { 0.0 };
    let lum = 0.3 * r0 + 0.59 * g0 + 0.11 * b0;
    // 고채도 점(소화기 빨강, 공지 파랑 등)은 accent 값으로 더 강하게 누른다
    let d = if sat > 0.35 { k.accent } else { k.desat };
    let (r, g, b) = (lum + (r0 - lum) * (1.0 - d), lum + (g0 - lum) * (1.0 - d), lum + (b0 - lum) * (1.0 - d));
    let m = |v: f32, tone: f32, pal: f32| {
        let t = v * tone * k.gain;
        let s = ((t - 128.0) * k.contrast + 128.0).clamp(0.0, 255.0);
        (s + (pal - s) * k.lerp).clamp(0.0, 255.0) as u8
    };
    Color::new(m(r, k.tone_r, k.pal_r), m(g, k.tone_g, k.pal_g), m(b, k.tone_b, k.pal_b), c.a)
}
