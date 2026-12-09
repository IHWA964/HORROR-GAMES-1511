// 업적 조건 판정과 로컬 업적 저장.
// 판정은 순수 함수다. 게임 상태에서 필요한 값만 뽑은 Snap을 받아 업적 id 목록을 돌려준다.
// raylib과 steam에 기대지 않으므로 steam 기능을 끈 빌드에서도 테스트된다.
// 실제 해금(steam::unlock)은 main.rs 쪽 hook이 맡는다.
#![allow(dead_code)]

// 사용자 폴더(실행 폴더)에 두는 로컬 업적 기록 파일
pub const FILE: &str = "achievements.txt";

// 업적 id 9개. 이름과 설명은 data/achievements.txt에 있다.
pub const ALL: [&str; 9] = [
    "ACH_FIRST_VERIFY",
    "ACH_WIPE_STOP",
    "ACH_PAID",
    "ACH_DAY_3",
    "ACH_MIRROR",
    "ACH_EMPTY_SHOT",
    "ACH_HAIR_ALL",
    "ACH_LOOP_3",
    "ACH_FIFTH_DOOR",
];

// 게임 상태에서 뽑은 값. main.rs가 매 프레임 채운다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Snap {
    pub verified_house1: bool, // 1호 인증 완료
    pub paid: bool,            // 정산 완료(4호 인증)
    pub day: u8,               // 지금 날짜(1~5)
    pub wipe_attempts: u32,    // 물 컵 닦기 시도 횟수
    pub mirror_scare: bool,    // 3호 욕실 거울 스케어가 나왔다
    pub empty_shot: bool,      // 컵이 없는 사진을 찍었다(한 번이라도)
    pub hair_left_1_4: i32,    // 1~4호에 남은 머리카락 합
    pub loops: u32,            // 다섯 번째 집 인증 횟수
    pub in_house5: bool,       // 지금 5호 안에 있다
}

// 조건이 맞는 업적 id를 돌려준다. 같은 id가 여러 번 나오지 않는다.
pub fn check(s: &Snap) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    if s.verified_house1 {
        out.push("ACH_FIRST_VERIFY");
    }
    if s.wipe_attempts >= 2 {
        out.push("ACH_WIPE_STOP");
    }
    if s.paid {
        out.push("ACH_PAID");
    }
    if s.day >= 3 {
        out.push("ACH_DAY_3");
    }
    if s.mirror_scare {
        out.push("ACH_MIRROR");
    }
    if s.empty_shot {
        out.push("ACH_EMPTY_SHOT");
    }
    if s.hair_left_1_4 <= 0 {
        out.push("ACH_HAIR_ALL");
    }
    if s.loops >= 3 {
        out.push("ACH_LOOP_3");
    }
    if s.in_house5 {
        out.push("ACH_FIFTH_DOOR");
    }
    out
}

// 알려진 업적 id인지
pub fn is_known(id: &str) -> bool {
    ALL.iter().any(|a| *a == id)
}

// 찾은 업적을 저장 목록에 넣는다. 새로 생긴 id만 돌려준다(이미 있던 것은 다시 돌려주지 않는다).
pub fn apply(unlocked: &mut Vec<String>, found: &[&str]) -> Vec<String> {
    let mut fresh: Vec<String> = Vec::new();
    for id in found.iter() {
        let id: &str = id;
        if !is_known(id) {
            continue;
        }
        if unlocked.iter().any(|u| u.as_str() == id) {
            continue;
        }
        unlocked.push(id.to_string());
        fresh.push(id.to_string());
    }
    fresh
}

// 저장 글을 읽는다. 한 줄은 "ID=1"이다. ';'로 시작하는 줄은 설명이고, 모르는 id는 버린다.
pub fn parse(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with(';') {
            continue;
        }
        let Some((id, val)) = line.split_once('=') else {
            continue;
        };
        let id = id.trim();
        if val.trim() == "1" && is_known(id) && !out.iter().any(|o| o.as_str() == id) {
            out.push(id.to_string());
        }
    }
    out
}

// 저장 글을 만든다. 9개 전부 한 줄씩 적는다(해금 1, 잠김 0).
pub fn to_text(unlocked: &[String]) -> String {
    let mut s = String::from("; 로컬 업적 기록. 한 줄에 업적 이름과 해금 여부(1 또는 0)를 적는다.\n");
    for id in ALL.iter() {
        let on = unlocked.iter().any(|u| u.as_str() == *id);
        let v = if on { "1" } else { "0" };
        s.push_str(&format!("{}={}\n", id, v));
    }
    s
}

// 해금 개수
pub fn count(unlocked: &[String]) -> usize {
    ALL.iter().filter(|a| unlocked.iter().any(|u| u.as_str() == **a)).count()
}

// 사용자 폴더의 파일을 읽는다. 없거나 깨졌으면 빈 목록이다.
pub fn load_file() -> Vec<String> {
    match std::fs::read_to_string(FILE) {
        Ok(text) => parse(&text),
        Err(_) => Vec::new(),
    }
}

// 사용자 폴더의 파일에 쓴다. 실패하면 이유를 돌려준다(게임은 계속 간다).
pub fn save_file(unlocked: &[String]) -> Result<(), String> {
    std::fs::write(FILE, to_text(unlocked)).map_err(|e| e.to_string())
}
