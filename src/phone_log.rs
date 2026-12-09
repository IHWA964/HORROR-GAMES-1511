// 폰 앱 '근무 기록': 루프 횟수, 닦은 얼룩 수, 누적 머리카락 수, 청소한 집 수를 보여 준다.
// 여기서는 키와 숫자만 만든다. 글자 그리기는 phone_apps.rs(hooks 참고)가 맡는다.
// 근무 종료 선택: 루프 4회 이후 폰에 '근무 종료'와 '계속하기'가 나온다(엔딩 설계서 기준).
#![allow(dead_code)]

use crate::stats::Stats;

pub const END_LOOP_MIN: u32 = 4; // 이 루프 횟수부터 근무 종료 선택이 나온다
pub const HOUSE_TOTAL: u32 = 5; // 한 복도의 집 수(5호 포함)

// 근무 기록 한 줄: 글 키와 값
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LogRow {
    pub key: &'static str,
    pub value: u32,
}

// 근무 기록 앱의 앱 이름 키
pub fn title_key() -> &'static str {
    "app.list.log"
}

// 근무 기록 줄(항목 순서대로)
pub fn rows(st: &Stats) -> Vec<LogRow> {
    let cleaned = st.houses_cleaned.min(HOUSE_TOTAL);
    vec![
        LogRow { key: "log.loops", value: st.loops },
        LogRow { key: "log.wipes", value: st.wipes },
        LogRow { key: "log.hair", value: st.hair_picked },
        LogRow { key: "log.houses_left", value: HOUSE_TOTAL - cleaned },
    ]
}

// 근무 종료 선택이 나오는지
pub fn end_offered(loops: u32) -> bool {
    loops >= END_LOOP_MIN
}

// 선택 칸의 글 키 목록. 선택이 없으면 빈 목록이다.
pub fn choice_keys(loops: u32) -> Vec<&'static str> {
    if end_offered(loops) {
        vec!["phone.choice.continue", "phone.choice.end"]
    } else {
        Vec::new()
    }
}

// 근무 종료를 골랐을 때 재생할 시퀀스 이름(sequence.rs의 credits())
pub fn end_sequence_name() -> &'static str {
    "credits"
}
