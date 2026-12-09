// 하루 청소 체크리스트. 집마다 따로 기록한다(progress.rs의 checks). 항목 이름 키는 chk.*.
// 완료 처리는 props.rs(소품)와 phone.rs(인증샷)가 하고, 그리기는 render.rs가 한다.
#![allow(dead_code)]

pub const COUNT: usize = 8;
pub const TRASH: usize = 0; // 쓰레기 전부 줍기(필수)
pub const FLOOR: usize = 1; // 얼룩 전부 닦기(필수, 날마다 얼룩이 다시 생긴다)
pub const WINDOW: usize = 2; // 창문 확인(필수)
pub const PHOTO: usize = 3; // 인증샷 성공(필수, 성공하면 완료)
pub const SINK: usize = 4; // 선택: 싱크대
pub const BED: usize = 5; // 선택: 침대
pub const SHOES: usize = 6; // 선택: 신발
pub const MIRROR: usize = 7; // 선택: 거울

pub const KEYS: [&str; COUNT] = [
    "chk.trash",
    "chk.floor",
    "chk.window",
    "chk.photo",
    "chk.sink",
    "chk.bed",
    "chk.shoes",
    "chk.mirror",
];

pub type Checklist = [bool; COUNT];

pub fn new() -> Checklist {
    [false; COUNT]
}

pub fn complete(list: &mut Checklist, idx: usize) {
    if idx < COUNT {
        list[idx] = true;
    }
}

// 인증샷 전에 끝나 있어야 하는 필수 항목(쓰레기, 바닥, 창문)
pub fn ready_for_photo(list: &Checklist) -> bool {
    list[TRASH] && list[FLOOR] && list[WINDOW]
}

// 필수 4항목 전부(쓰레기, 바닥, 창문, 인증샷)
pub fn required_done(list: &Checklist) -> bool {
    ready_for_photo(list) && list[PHOTO]
}

// 저장용 문자열: 항목 순서대로 0/1 여덟 글자
pub fn to_bits(list: &Checklist) -> String {
    list.iter().map(|b| if *b { '1' } else { '0' }).collect()
}

pub fn from_bits(s: &str) -> Option<Checklist> {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() != COUNT {
        return None;
    }
    let mut out = new();
    for (i, c) in chars.iter().enumerate() {
        out[i] = match *c {
            '0' => false,
            '1' => true,
            _ => return None,
        };
    }
    Some(out)
}

// 이 날의 필수 항목인지 (날 파일의 req 줄). 키는 chk.* 이름 그대로 쓴다.
// 현재 날 파일은 네 항목(쓰레기, 바닥, 창문, 인증샷)만 적어 기존 판정과 같다.
pub fn day_required(day: &Option<crate::days::DayData>, idx: usize) -> bool {
    match day.as_ref() {
        Some(d) => crate::days::is_required(d, KEYS[idx.min(COUNT - 1)]),
        None => false,
    }
}
