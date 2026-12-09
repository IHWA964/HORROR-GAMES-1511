use std::collections::HashMap;

pub type Texts = HashMap<String, String>;

// 영어를 먼저 읽고, 선택한 언어로 덮어쓴다. 언어에 키가 없으면 영어가 남는다.
// 키 규칙: hud.* (화면 문구), house{번호}.note.{물건} (집별 메모)
pub fn load(lang: &str) -> Texts {
    let mut texts = parse_file("data/lang/en.txt");
    if lang != "en" {
        for (k, v) in parse_file(&format!("data/lang/{lang}.txt")) {
            texts.insert(k, v);
        }
    }
    texts
}

pub(crate) fn parse_file(path: &str) -> Texts {
    let mut map = Texts::new();
    let Ok(s) = std::fs::read_to_string(path) else {
        return map;
    };
    for line in s.lines() {
        let l = line.trim();
        if l.is_empty() || l.starts_with(';') {
            continue;
        }
        if let Some((k, v)) = l.split_once('=') {
            map.insert(k.trim().to_string(), v.trim().to_string());
        }
    }
    map
}

// 키가 없으면 [키이름]을 보여줘서 빠진 문구를 바로 알아볼 수 있게 한다.
pub fn t(texts: &Texts, key: &str) -> String {
    texts
        .get(key)
        .cloned()
        .unwrap_or_else(|| format!("[{key}]"))
}

// 개발용: en.txt에 있는데 ko.txt에 없는 키를 콘솔에 출력한다. 빠진 키 개수를 돌려준다.
pub fn check_missing_keys() -> usize {
    let en = parse_file("data/lang/en.txt");
    let ko = parse_file("data/lang/ko.txt");
    let mut missing: Vec<&String> = en.keys().filter(|k| !ko.contains_key(*k)).collect();
    missing.sort();
    for k in &missing {
        eprintln!("[i18n] ko 누락 키: {k} (영어로 대체됨)");
    }
    missing.len()
}