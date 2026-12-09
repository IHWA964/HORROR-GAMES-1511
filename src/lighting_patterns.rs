// 조명 깜빡임 패턴 데이터 읽기 (data/lighting/patterns.txt).
// 줄 형식: 이름 속도(Hz) 밝기목록. 밝기는 쉼표로 잇고 0~1.5 안으로 자른다. ; 뒤는 주석.
// 순수 계산만 한다. 틀린 줄은 건너뛰고 이유를 모아 돌려준다. 알 수 없는 이름은 None이다.

use std::fs;

pub const PATTERN_PATH: &str = "data/lighting/patterns.txt";
pub const VALUE_MIN: f32 = 0.0;
pub const VALUE_MAX: f32 = 1.5;
pub const MAX_SAMPLES: usize = 32; // 한 패턴의 밝기 개수 상한
pub const MAX_SPEED: f32 = 30.0; // 초당 바뀌는 횟수 상한

#[derive(Clone, Debug, PartialEq)]
pub struct Pattern {
    pub name: String,
    pub speed: f32,       // 초당 바뀌는 횟수(Hz). 0이면 첫 값으로 고정
    pub values: Vec<f32>, // 밝기 배열(0~1.5)
}

// 밝기 값 한 개를 허용 범위로 자른다. NaN이면 0으로 본다.
pub fn clamp_value(v: f32) -> f32 {
    if v.is_nan() {
        VALUE_MIN
    } else {
        v.clamp(VALUE_MIN, VALUE_MAX)
    }
}

// 줄 하나를 읽는다. 빈 줄이나 주석이면 None, 틀리면 Err(이유).
pub fn parse_line(line: &str) -> Result<Option<Pattern>, String> {
    let body = line.split(';').next().unwrap_or("").trim();
    if body.is_empty() {
        return Ok(None);
    }
    let parts: Vec<&str> = body.split_whitespace().collect();
    if parts.len() != 3 {
        return Err(format!("칸 수가 3이 아님: {}", body));
    }
    let name = parts[0].to_string();
    let speed: f32 = parts[1]
        .parse()
        .map_err(|_| format!("속도가 숫자가 아님: {}", parts[1]))?;
    if !speed.is_finite() || speed < 0.0 || speed > MAX_SPEED {
        return Err(format!("속도 범위 밖: {}", parts[1]));
    }
    let mut values = Vec::new();
    for item in parts[2].split(',') {
        let v: f32 = item
            .trim()
            .parse()
            .map_err(|_| format!("밝기가 숫자가 아님: {}", item))?;
        if !v.is_finite() {
            return Err(format!("밝기가 유한하지 않음: {}", item));
        }
        values.push(clamp_value(v));
    }
    if values.is_empty() || values.len() > MAX_SAMPLES {
        return Err(format!("밝기 개수 범위 밖: {}", name));
    }
    Ok(Some(Pattern {
        name,
        speed,
        values,
    }))
}

// 텍스트 전체를 읽는다. (패턴 목록, 오류 목록)을 돌려준다. 같은 이름은 뒤의 것을 버린다.
pub fn parse(text: &str) -> (Vec<Pattern>, Vec<String>) {
    let mut items: Vec<Pattern> = Vec::new();
    let mut errors: Vec<String> = Vec::new();
    for (no, line) in text.lines().enumerate() {
        match parse_line(line) {
            Ok(Some(p)) => {
                if items.iter().any(|x| x.name == p.name) {
                    errors.push(format!("{}줄: 이름 중복 {}", no + 1, p.name));
                } else {
                    items.push(p);
                }
            }
            Ok(None) => {}
            Err(e) => errors.push(format!("{}줄: {}", no + 1, e)),
        }
    }
    (items, errors)
}

// 파일을 읽어 파싱한다. 파일을 못 읽으면 Err(이유).
pub fn load(path: &str) -> Result<(Vec<Pattern>, Vec<String>), String> {
    let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
    Ok(parse(&text))
}

// 이름으로 패턴을 찾는다. 없는 이름이면 None이다.
pub fn find<'a>(items: &'a [Pattern], name: &str) -> Option<&'a Pattern> {
    items.iter().find(|p| p.name == name)
}

// 시간 t(초)의 밝기. 속도에 따라 칸을 고르고, 배열 끝에서 처음으로 돈다.
pub fn sample(p: &Pattern, t: f32) -> f32 {
    let n = p.values.len();
    if n == 0 {
        return 1.0;
    }
    if p.speed <= 0.0 || !t.is_finite() {
        return p.values[0];
    }
    let slot = (t.max(0.0) * p.speed).floor() as usize;
    p.values[slot % n]
}

// 이름과 시간으로 밝기를 바로 구한다. 알 수 없는 이름이면 None이다.
pub fn value_at(items: &[Pattern], name: &str, t: f32) -> Option<f32> {
    find(items, name).map(|p| sample(p, t))
}
