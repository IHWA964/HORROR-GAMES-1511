// 연출 값 파일(data/cinema/params.txt) 읽기. 값은 이름으로 부른다.
// 파일이 없거나 이름이 없으면 함수에 준 기본값을 쓴다.
use std::collections::HashMap;

pub const PATH: &str = "data/cinema/params.txt";

pub struct Params {
    vals: HashMap<String, f32>,
}

impl Params {
    // 파일에서 읽는다. 파일이 없으면 빈 값(모두 기본값)이 된다.
    pub fn load(path: &str) -> Params {
        let text = std::fs::read_to_string(path).unwrap_or_default();
        Params::from_text(&text)
    }

    // 글자에서 만든다 (테스트에서도 쓴다)
    pub fn from_text(text: &str) -> Params {
        Params { vals: parse(text) }
    }

    // 이름의 값. 없으면 default.
    pub fn get(&self, name: &str, default: f32) -> f32 {
        self.vals.get(name).copied().unwrap_or(default)
    }
}

// 한 줄에 이름=값. ; 나 # 으로 시작하면 주석. 잘못된 줄은 건너뛴다.
pub fn parse(text: &str) -> HashMap<String, f32> {
    let mut m = HashMap::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let key = k.trim();
        if key.is_empty() {
            continue;
        }
        if let Ok(x) = v.trim().parse::<f32>() {
            if x.is_finite() {
                m.insert(key.to_string(), x);
            }
        }
    }
    m
}

// 접근성 배수. 흔들림 줄이기가 켜져 있으면 access.reduce_scale, 꺼져 있으면 1.0.
// 모든 흔들림, 기울기, FOV 호흡 값에 곱한다.
pub fn motion_mul(p: &Params, reduce_motion: bool) -> f32 {
    if reduce_motion {
        p.get("access.reduce_scale", 0.3).clamp(0.0, 1.0)
    } else {
        1.0
    }
}
