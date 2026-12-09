// 연출 조명: 방별 색온도, 한 구간만 어두워지는 순서, 물 주변 반사 하이라이트.
// 순수 계산만 한다. light.rs의 cell_factor 결과에 곱해서 쓴다(연결 줄은 보고서 참고).
// 데이터 파일: data/lighting/tints.txt (줄 형식: house=집번호 rgb=RRGGBB).

use std::fs;

pub const TINT_PATH: &str = "data/lighting/tints.txt";
pub const TINT_STRENGTH: f32 = 0.6; // 색온도 세기(0이면 색 없음, 1이면 원색 그대로)
pub const CUT_DIM: f32 = 0.35; // 구간이 어두워졌을 때 밝기 배수
pub const GLINT_MAX: f32 = 0.08; // 물 주변 하이라이트로 더하는 밝기 최대

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tint {
    pub house: usize, // 0은 복도, 1~5는 집 번호
    pub rgb: [f32; 3], // 채널 0~1
}

// RRGGBB 여섯 글자를 0~1 채널로 바꾼다. 형식이 틀리면 None.
pub fn parse_hex(s: &str) -> Option<[f32; 3]> {
    if s.len() != 6 || !s.is_ascii() {
        return None;
    }
    let r = u8::from_str_radix(&s[0..2], 16).ok()?;
    let g = u8::from_str_radix(&s[2..4], 16).ok()?;
    let b = u8::from_str_radix(&s[4..6], 16).ok()?;
    Some([r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0])
}

// 색온도 데이터를 읽는다. (목록, 오류 목록)을 돌려준다.
pub fn parse_tints(text: &str) -> (Vec<Tint>, Vec<String>) {
    let mut items: Vec<Tint> = Vec::new();
    let mut errors: Vec<String> = Vec::new();
    for (no, line) in text.lines().enumerate() {
        let body = line.split(';').next().unwrap_or("").trim();
        if body.is_empty() {
            continue;
        }
        let mut house: Option<usize> = None;
        let mut rgb: Option<[f32; 3]> = None;
        for tok in body.split_whitespace() {
            if let Some(v) = tok.strip_prefix("house=") {
                house = v.parse::<usize>().ok().filter(|h| *h <= 5);
            } else if let Some(v) = tok.strip_prefix("rgb=") {
                rgb = parse_hex(v);
            }
        }
        match (house, rgb) {
            (Some(h), Some(c)) => items.push(Tint { house: h, rgb: c }),
            _ => errors.push(format!("{}줄: 색온도 형식 오류", no + 1)),
        }
    }
    (items, errors)
}

// 파일을 읽어 파싱한다.
pub fn load_tints(path: &str) -> Result<(Vec<Tint>, Vec<String>), String> {
    let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
    Ok(parse_tints(&text))
}

// 집 번호의 색. 목록에 없으면 흰색(1,1,1)이다.
pub fn tint_for(list: &[Tint], house: usize) -> [f32; 3] {
    list.iter()
        .find(|t| t.house == house)
        .map(|t| t.rgb)
        .unwrap_or([1.0, 1.0, 1.0])
}

// 색을 곱셈 배수로 바꾼다. 1 + (채널 - 1) * 세기. 결과는 1 - 세기 ~ 1 사이다.
pub fn tint_mul(c: [f32; 3]) -> [f32; 3] {
    [
        1.0 + (c[0] - 1.0) * TINT_STRENGTH,
        1.0 + (c[1] - 1.0) * TINT_STRENGTH,
        1.0 + (c[2] - 1.0) * TINT_STRENGTH,
    ]
}

// 한 구간만 어두워지는 연출. x_from에서 x_to까지 칸이 차례로 어두워진다.
// start는 첫 칸이 어두워지는 시각(초), run_s는 구간 전체에 걸리는 시간(초).
// 한 번 어두워진 칸은 계속 어둡다. 구간 밖이면 1.0이다.
pub fn cut_dim(cx: usize, t: f32, start: f32, run_s: f32, x_from: usize, x_to: usize) -> f32 {
    if x_to <= x_from || cx < x_from || cx > x_to || run_s <= 0.0 {
        return 1.0;
    }
    let span = (x_to - x_from) as f32;
    let at = start + (cx - x_from) as f32 / span * run_s;
    if t >= at {
        CUT_DIM
    } else {
        1.0
    }
}

// 광원 웅덩이 감쇠: 광원 중심 거리 d, 반경 r. 가까울수록 1에 가깝고 r 밖은 0이다.
#[allow(dead_code)]
pub fn pool_mul(d: f32, r: f32) -> f32 {
    if r <= 0.0 {
        return 0.0;
    }
    let t = (1.0 - d / r).clamp(0.0, 1.0);
    t * t
}

// 물 칸 주변(바로 옆 칸 포함)의 반사 하이라이트. 0~GLINT_MAX 사이를 천천히 출렁인다.
// water 목록은 작게(40칸 안쪽) 유지한다. 맵 읽을 때 한 번만 만든다.
pub fn water_glint(cx: usize, cy: usize, water: &[(usize, usize)], t: f32) -> f32 {
    let near = water
        .iter()
        .any(|&(wx, wy)| wx.abs_diff(cx) <= 1 && wy.abs_diff(cy) <= 1);
    if !near {
        return 0.0;
    }
    let wave = 0.5 + 0.5 * (t * 2.1 + cx as f32 * 0.7 + cy as f32 * 0.4).sin();
    GLINT_MAX * wave
}
