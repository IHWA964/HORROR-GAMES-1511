// 엔딩 루프 변화 모듈. 5호 인증 횟수(루프 수)에 따라 data/ending/loops.txt의 변화를 고른다.
// 변화는 누적이다. 루프 n이면 loop<=n 인 줄을 모두 적용한다.
// 엔딩의 핵심은 바꾸지 않는다. 바뀌는 것은 숫자, 소리, 조명, 문구뿐이다.
use std::sync::OnceLock;

// 데이터 파일 내용을 실행 파일에 넣는다.
pub const DATA: &str = include_str!("../data/ending/loops.txt");

// 물 단계 증가는 이 값까지만 쌓는다(설계서 4-3).
const WATER_CAP: u32 = 1;
// 조명 배수의 하한과 상한. 너무 어두우면 길을 잃으니 0.2보다 낮추지 않는다.
const LIGHT_MIN: f32 = 0.2;
const LIGHT_MAX: f32 = 1.0;

// 변화 종류
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Text,
    Water,
    Silence,
    Light,
}

// 변화 한 줄
#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    pub loop_no: u32,   // 몇 번째 루프부터 적용하는지
    pub kind: Kind,
    pub key: String,    // 문구 키(text일 때만 쓴다)
    pub value: f32,     // 수치(water: 단계, silence: 초, light: 배수)
}

// 한 줄을 읽는다. 빈 줄과 # 주석은 건너뛴다. 틀리면 이유를 돌려준다.
fn parse_line(line: &str) -> Result<Option<Change>, String> {
    let t = line.trim();
    if t.is_empty() || t.starts_with('#') {
        return Ok(None);
    }
    let mut loop_no: Option<u32> = None;
    let mut kind: Option<Kind> = None;
    let mut key = String::new();
    let mut value = 0.0_f32;
    for part in t.split_whitespace() {
        let (k, v) = part.split_once('=').ok_or_else(|| format!("값 없음: {part}"))?;
        match k {
            "loop" => loop_no = v.parse().ok(),
            "kind" => {
                kind = match v {
                    "text" => Some(Kind::Text),
                    "water" => Some(Kind::Water),
                    "silence" => Some(Kind::Silence),
                    "light" => Some(Kind::Light),
                    _ => return Err(format!("모르는 종류: {v}")),
                }
            }
            "key" => key = v.to_string(),
            "value" => value = v.parse().map_err(|_| format!("숫자 아님: {v}"))?,
            _ => return Err(format!("모르는 항목: {k}")),
        }
    }
    let loop_no = loop_no.ok_or("loop 없음")?;
    let kind = kind.ok_or("kind 없음")?;
    if kind == Kind::Text && key.is_empty() {
        return Err("text인데 key 없음".to_string());
    }
    Ok(Some(Change { loop_no, kind, key, value }))
}

// 글 전체를 읽는다. 잘못된 줄은 오류 목록에 남기고 나머지는 그대로 쓴다.
pub fn load_text(text: &str) -> (Vec<Change>, Vec<String>) {
    let mut list = Vec::new();
    let mut errs = Vec::new();
    for (i, line) in text.lines().enumerate() {
        match parse_line(line) {
            Ok(Some(c)) => list.push(c),
            Ok(None) => {}
            Err(e) => errs.push(format!("{}줄: {e}", i + 1)),
        }
    }
    (list, errs)
}

// 실행 중 한 번만 읽는 전체 목록.
pub fn all() -> &'static [Change] {
    static LIST: OnceLock<Vec<Change>> = OnceLock::new();
    LIST.get_or_init(|| {
        let (list, errs) = load_text(DATA);
        for e in &errs {
            eprintln!("경고: 엔딩 변화 줄 오류: {e}");
        }
        list
    })
}

// 이번 루프까지 적용되는 변화만 고른다.
pub fn applied(list: &[Change], loops: u32) -> Vec<&Change> {
    list.iter().filter(|c| c.loop_no <= loops).collect()
}

// 이번 루프에 보여줄 문구 키들(text 종류)
pub fn text_keys(list: &[Change], loops: u32) -> Vec<String> {
    applied(list, loops)
        .into_iter()
        .filter(|c| c.kind == Kind::Text)
        .map(|c| c.key.clone())
        .collect()
}

// 물 단계 추가량. 상한(WATER_CAP)을 넘지 않는다.
pub fn water_extra(list: &[Change], loops: u32) -> u32 {
    let sum: f32 = applied(list, loops)
        .iter()
        .filter(|c| c.kind == Kind::Water)
        .map(|c| c.value)
        .sum();
    (sum.max(0.0) as u32).min(WATER_CAP)
}

// 무음 구간을 늘리는 초. 여러 줄이면 더한다.
pub fn silence_extra(list: &[Change], loops: u32) -> f32 {
    applied(list, loops)
        .iter()
        .filter(|c| c.kind == Kind::Silence)
        .map(|c| c.value)
        .sum()
}

// 조명 배수. 적용된 배수를 곱하고 하한과 상한 사이로 자른다. 적용된 것이 없으면 1.0.
pub fn light_mul(list: &[Change], loops: u32) -> f32 {
    let mut m = 1.0_f32;
    for c in applied(list, loops) {
        if c.kind == Kind::Light {
            m *= c.value;
        }
    }
    m.clamp(LIGHT_MIN, LIGHT_MAX)
}

// 5호(다섯 번째 집)에서는 물 얼룩을 닦을 수 없다(설계서 2장). 물은 신문지 위에서 그대로 번진다.
// house는 집 번호(1~5). true면 닦기를 막는다. props.rs 얼룩 닦기가 이 값을 본다.
pub fn wipe_blocked(house: usize) -> bool {
    let _ = house; // v12_p0: 5호의 일반 얼룩도 1~4호와 같이 닦는다
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    // 데이터 파일 전체가 읽히고 오류가 없어야 한다.
    #[test]
    fn data_file_parses_without_errors() {
        let (list, errs) = load_text(DATA);
        assert!(errs.is_empty(), "오류: {errs:?}");
        assert!(list.len() >= 10);
    }

    // 1회 루프에는 물과 소리 변화가 없어야 한다.
    #[test]
    fn loop_one_has_no_number_or_sound_change() {
        let (list, _) = load_text(DATA);
        assert_eq!(water_extra(&list, 1), 0);
        assert_eq!(silence_extra(&list, 1), 0.0);
        assert_eq!(light_mul(&list, 1), 1.0);
    }

    // 물 단계는 루프가 많아도 1단계까지만 늘어난다.
    #[test]
    fn water_extra_is_capped() {
        let (list, _) = load_text(DATA);
        assert_eq!(water_extra(&list, 4), 1);
        assert_eq!(water_extra(&list, 9), 1);
    }

    // 조명 배수는 범위 안에 있어야 한다.
    #[test]
    fn light_mul_stays_in_range() {
        let list = vec![Change { loop_no: 1, kind: Kind::Light, key: String::new(), value: 0.01 }];
        assert_eq!(light_mul(&list, 1), LIGHT_MIN);
        assert!((light_mul(&all().to_vec(), 4) - 0.95).abs() < 0.001);
    }

    // 잘못된 줄은 오류로 남고 나머지는 읽힌다.
    #[test]
    fn bad_line_is_reported_and_others_kept() {
        let (list, errs) = load_text("loop=2 kind=text key=ending.loop2.line
loop=x kind=bogus
");
        assert_eq!(list.len(), 1);
        assert_eq!(errs.len(), 1);
    }

    // 문구 키는 en과 ko에 모두 있어야 한다.
    #[test]
    fn text_keys_exist_in_both_languages() {
        let en = include_str!("../data/lang/en.txt");
        let ko = include_str!("../data/lang/ko.txt");
        let en_add = include_str!("../data/lang/en_ending_add.txt");
        let ko_add = include_str!("../data/lang/ko_ending_add.txt");
        let (list, _) = load_text(DATA);
        for c in list.iter().filter(|c| c.kind == Kind::Text) {
            let pre = format!("{}=", c.key);
            let in_en = en.lines().chain(en_add.lines()).any(|l| l.starts_with(&pre));
            let in_ko = ko.lines().chain(ko_add.lines()).any(|l| l.starts_with(&pre));
            assert!(in_en, "en 키 없음: {}", c.key);
            assert!(in_ko, "ko 키 없음: {}", c.key);
        }
    }
}
