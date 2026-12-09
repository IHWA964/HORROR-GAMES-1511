// 폰 앱 목록과 표시 규칙.
// 날짜(day, 1~5)와 루프 횟수(loops, 0~)로 앱과 항목이 보이는지 정한다.
// 여기에는 글을 두지 않는다. 글은 키로만 적고, 실제 글자는 data/lang/en.txt, ko.txt에 있다.
// 규칙을 사람이 읽는 표는 phone_apps_rules.md에 있다.
#![allow(dead_code)]

// 폰 앱 목록. 숫자키 1~7은 이 순서대로 연다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum App {
    Client,    // 의뢰 메시지 이력(날짜별)
    Review,    // 다른 청소 알바생 후기(집 번호별)
    Notice,    // 건물 공지(관리실)
    Chat,      // 302호 윤서 채팅
    Album,     // 사진첩(인증샷 목록과 자동 메모)
    Checklist, // 체크리스트(지금 집 기준)
    Log,       // 근무 기록(루프, 얼룩, 머리카락, 남은 집)
    Camera,    // 인증샷 찍기(기존 폰 화면)
}

pub const APPS: [App; 8] = [
    App::Client,
    App::Review,
    App::Notice,
    App::Chat,
    App::Album,
    App::Checklist,
    App::Log,
    App::Camera,
];

impl App {
    // 목록에서의 자리(0부터). 숫자키 번호는 이 값 + 1이다.
    pub fn index(self) -> usize {
        APPS.iter().position(|a| *a == self).unwrap_or(0)
    }

    // 앱 이름 키(목록 칸과 제목에 쓴다)
    pub fn name_key(self) -> &'static str {
        match self {
            App::Client => "app.list.client",
            App::Review => "app.list.review",
            App::Notice => "app.list.notice",
            App::Chat => "app.list.chat",
            App::Album => "app.list.album",
            App::Checklist => "chk.title",
            App::Log => "app.list.log",
            App::Camera => "phone.button.photo",
        }
    }
}

// 숫자 번호(1부터)에 맞는 앱. 범위 밖이면 None.
pub fn app_from_digit(n: usize) -> Option<App> {
    if n >= 1 && n <= APPS.len() {
        Some(APPS[n - 1])
    } else {
        None
    }
}

// 남은 필수 청소 항목 하나의 문구 키(쓰레기, 얼룩, 창문 순). 다 끝났으면 None.
pub fn missing_required(list: &crate::checklist::Checklist) -> Option<&'static str> {
    use crate::checklist::{FLOOR, TRASH, WINDOW};
    if !list[TRASH] {
        Some("chk.need.trash")
    } else if !list[FLOOR] {
        Some("chk.need.floor")
    } else if !list[WINDOW] {
        Some("chk.need.window")
    } else {
        None
    }
}

// 앱이 목록에 나오는 날. 후기는 2일차부터, 주민 채팅은 3일차부터다. 나머지는 1일차부터.
pub fn app_visible(app: App, day: usize) -> bool {
    match app {
        App::Review => day >= 2,
        App::Chat => day >= 3,
        _ => true,
    }
}

// 항목 하나의 조건.
// day: 이 날에 처음 나오는 항목이면 그 날(섹션 머리글 아래에 나온다).
// loop_min: 0이면 날짜로만 정한다. 1 이상이면 루프 횟수가 이 값 이상일 때만 보이고, 날짜 섹션 밖에 붙는다.
#[derive(Clone, Copy)]
pub struct Rule {
    pub key: &'static str,
    pub day: usize,
    pub loop_min: u32,
}

pub const fn rule(key: &'static str, day: usize, loop_min: u32) -> Rule {
    Rule { key, day, loop_min }
}

// 날짜 섹션에 나오는 키(루프 조건이 없고, 그 날에 처음 나오는 것)
pub fn day_keys(table: &[Rule], day: usize) -> Vec<&'static str> {
    table
        .iter()
        .filter(|r| r.loop_min == 0 && r.day == day)
        .map(|r| r.key)
        .collect()
}

// 루프 횟수 조건으로 보이는 키
pub fn loop_keys(table: &[Rule], loops: u32) -> Vec<&'static str> {
    table
        .iter()
        .filter(|r| r.loop_min > 0 && loops >= r.loop_min)
        .map(|r| r.key)
        .collect()
}

// 날짜와 루프 조건을 함께 본 판정(테스트와 확인용)
pub fn visible(r: &Rule, day: usize, loops: u32) -> bool {
    day >= r.day && loops >= r.loop_min
}

// 의뢰 메시지. 같은 날 안에서는 적힌 순서대로 나온다.
// 루프 3회 이후 메시지는 발신이 관리실이다(phone_apps.rs의 발신 이름).
pub const CLIENT_RULES: &[Rule] = &[
    rule("msg.client.house1.1", 1, 0),
    rule("msg.client.day1.2", 1, 0),
    rule("msg.client.day1.3", 1, 0),
    rule("msg.client.day2", 2, 0),
    rule("msg.client.house2.1", 2, 0),
    rule("msg.client.day2.2", 2, 0),
    rule("msg.client.day2.3", 2, 0),
    rule("msg.client.day3", 3, 0),
    rule("msg.client.house3.1", 3, 0),
    rule("msg.client.day3.2", 3, 0),
    rule("msg.client.day3.3", 3, 0),
    rule("msg.client.day4", 4, 0),
    rule("msg.client.house4.1", 4, 0),
    rule("msg.client.day4.2", 4, 0),
    rule("msg.client.day4.3", 4, 0),
    rule("msg.client.payment", 4, 0),
    rule("msg.client.day5", 5, 0),
    rule("msg.client.day5.1", 5, 0),
    rule("msg.client.day5.2", 5, 0),
    rule("msg.client.day5.3", 5, 0),
    rule("msg.client.ending", 5, 0),
    rule("msg.client.loop1.1", 1, 1),
    rule("msg.client.loop2.1", 1, 2),
    rule("msg.client.loop3.1", 1, 3),
    rule("msg.client.loop4.1", 1, 4),
    rule("msg.client.loop4.2", 1, 4),
];

// 후기. 집 후기는 그 집을 치운 뒤 날(집 번호 + 1일차)에 보인다. 익명 후기는 따로 본다.
pub const REVIEW_RULES: &[Rule] = &[
    rule("app.review.house1.1", 2, 0),
    rule("app.review.house1.2", 2, 0),
    rule("app.review.anon.1", 3, 0),
    rule("app.review.house2.1", 3, 0),
    rule("app.review.house2.2", 3, 0),
    rule("app.review.anon.2", 4, 0),
    rule("app.review.house3.1", 4, 0),
    rule("app.review.house3.2", 4, 0),
    rule("app.review.house4.1", 5, 0),
    rule("app.review.house4.2", 5, 0),
    rule("app.review.loop2.1", 2, 2),
];

// 건물 공지(관리실)
pub const NOTICE_RULES: &[Rule] = &[
    rule("app.notice.day1.1", 1, 0),
    rule("app.notice.day1.2", 1, 0),
    rule("app.notice.day2.1", 2, 0),
    rule("app.notice.day2.2", 2, 0),
    rule("app.notice.day3.1", 3, 0),
    rule("app.notice.day3.2", 3, 0),
    rule("app.notice.day4.1", 4, 0),
    rule("app.notice.day4.2", 4, 0),
    rule("app.notice.day5.1", 5, 0),
    rule("app.notice.loop2.1", 1, 2),
    rule("app.notice.loop3.1", 1, 3),
];

// 키 이름에서 집 번호를 찾는다("app.review.house3.1" → 3). 없으면 None.
pub fn house_of_key(key: &str) -> Option<usize> {
    let i = key.find(".house")? + ".house".len();
    key[i..].chars().next()?.to_digit(10).map(|d| d as usize)
}

// 사진첩 자동 메모. houses는 찍은 사진의 집 번호들, day는 지금 날.
// 집 메모는 그 집 사진이 있을 때 나온다. 사진 속 이물 메모는 4일차 이후, 같은 집 사진이 두 장 이상일 때 나온다.
pub fn album_note_keys(houses: &[usize], day: usize) -> Vec<&'static str> {
    let has = |h: usize| houses.iter().any(|x| *x == h);
    let mut out = Vec::new();
    if has(2) {
        out.push("app.album.note.house2.1");
        out.push("app.album.note.house2.2");
    }
    if has(3) {
        out.push("app.album.note.house3.1");
    }
    if has(4) {
        out.push("app.album.note.house4.1");
    }
    if has(5) {
        out.push("app.album.note.house5.1");
    }
    let same_house_twice = (1..=5).any(|h| houses.iter().filter(|x| **x == h).count() >= 2);
    if same_house_twice && day >= 4 {
        out.push("app.album.extra.1");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digits_map_to_apps() {
        assert_eq!(app_from_digit(1), Some(App::Client));
        assert_eq!(app_from_digit(7), Some(App::Log));
        assert_eq!(app_from_digit(8), Some(App::Camera));
        assert_eq!(app_from_digit(0), None);
        assert_eq!(app_from_digit(9), None);
    }

    #[test]
    fn review_and_chat_unlock_later() {
        assert!(!app_visible(App::Review, 1));
        assert!(app_visible(App::Review, 2));
        assert!(!app_visible(App::Chat, 2));
        assert!(app_visible(App::Chat, 3));
        assert!(app_visible(App::Client, 1));
    }

    #[test]
    fn client_day_sections_follow_day() {
        assert!(day_keys(CLIENT_RULES, 2).contains(&"msg.client.house2.1"));
        assert!(!day_keys(CLIENT_RULES, 1).contains(&"msg.client.house2.1"));
    }

    #[test]
    fn loop_messages_wait_for_loop_count() {
        assert!(!loop_keys(CLIENT_RULES, 2).contains(&"msg.client.loop3.1"));
        assert!(loop_keys(CLIENT_RULES, 3).contains(&"msg.client.loop3.1"));
        assert!(visible(&rule("x", 1, 3), 5, 3));
        assert!(!visible(&rule("x", 1, 3), 5, 2));
    }

    #[test]
    fn house_key_parses() {
        assert_eq!(house_of_key("app.review.house3.1"), Some(3));
        assert_eq!(house_of_key("app.review.anon.1"), None);
    }

    #[test]
    fn album_notes_need_matching_house() {
        assert!(album_note_keys(&[1], 4).is_empty());
        assert_eq!(album_note_keys(&[2], 2).len(), 2);
        assert!(!album_note_keys(&[2, 2], 3).contains(&"app.album.extra.1"));
        assert!(album_note_keys(&[2, 2], 4).contains(&"app.album.extra.1"));
    }
}
