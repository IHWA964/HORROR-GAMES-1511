// 이상 현상 A(미세 변화) 상태. 집마다 무엇이 옮겨졌는지 기억한다(세이브에 저장된다).
// 칸 자리만 계산한다. 그리기와 충돌 검사는 game.rs가 맡는다.
// 컴파일 확인 안 됨(이 환경에는 cargo가 없다). std 기능만 쓴다.
use crate::setpiece::STATE_NAMES;

pub const HOUSES: usize = 5; // 1~5호

// 집마다 상태 묶음. bits는 STATE_NAMES 번호를 비트로 쓴다(bit i = STATE_NAMES[i] 발동).
#[derive(Clone, Debug, PartialEq)]
pub struct Props {
    pub bits: [u32; HOUSES],
    pub water_add: [f32; HOUSES], // 물 높이 더하기(0~0.2)
}

impl Props {
    pub fn new() -> Props {
        Props { bits: [0; HOUSES], water_add: [0.0; HOUSES] }
    }
}

// 집 번호(1~5)를 배열 번호(0~4)로 바꾼다. 범위 밖이면 None.
fn slot(house: usize) -> Option<usize> {
    if (1..=HOUSES).contains(&house) { Some(house - 1) } else { None }
}

// 상태 이름의 번호
fn state_bit(name: &str) -> Option<u32> {
    STATE_NAMES.iter().position(|n| *n == name).map(|i| i as u32)
}

// 상태 하나를 집에 적용한다. 같은 상태는 한 집에서 한 번만 적용한다(true면 방금 적용).
pub fn apply(p: &mut Props, house: usize, name: &str) -> bool {
    let (Some(i), Some(b)) = (slot(house), state_bit(name)) else {
        return false;
    };
    if p.bits[i] & (1 << b) != 0 {
        return false;
    }
    p.bits[i] |= 1 << b;
    if name == "water_nudge" {
        p.water_add[i] = (p.water_add[i] + 0.05).min(0.2); // 물은 0.05씩, 최대 0.2
    }
    true
}

// 이 집에 상태가 켜졌는지
pub fn has(p: &Props, house: usize, name: &str) -> bool {
    match (slot(house), state_bit(name)) {
        (Some(i), Some(b)) => p.bits[i] & (1 << b) != 0,
        _ => false,
    }
}

// 머리카락 칸. 집 안 상대 좌표다(집 n의 실제 x는 8(n-1)을 더한다). 기본 (5,4), 켜지면 (4,4).
pub fn hair_cell(p: &Props, house: usize) -> (usize, usize) {
    if has(p, house, "hair_move") { (4, 4) } else { (5, 4) }
}

// 컵 칸(집 안 상대 좌표). 기본 (4,2), 켜지면 (5,2).
pub fn cup_cell(p: &Props, house: usize) -> (usize, usize) {
    if has(p, house, "cup_shift") { (5, 2) } else { (4, 2) }
}

// 신발 칸(집 안 상대 좌표). 기본 (5,5), 켜지면 (4,5).
pub fn shoe_cell(p: &Props, house: usize) -> (usize, usize) {
    if has(p, house, "shoe_shift") { (4, 5) } else { (5, 5) }
}

// 물 높이 값에 집 추가분을 더해 0~1로 자른다.
pub fn water_value(p: &Props, house: usize, base: f32) -> f32 {
    if has(p, house, "cup_full") {
        return 1.0;
    }
    let add = slot(house).map(|i| p.water_add[i]).unwrap_or(0.0);
    (base + add).clamp(0.0, 1.0)
}

// 체크 되돌리기: 체크리스트 바닥 항목(FLOOR=1)을 한 번 다시 풀어야 하는지. 한 번만 true.
pub fn take_check_undo(p: &mut Props, house: usize) -> bool {
    apply(p, house, "check_undo")
}

// 세이브 글: 집마다 "비트:물추가"를 쉼표로 잇는다. 예: "5:0.05,0:0,0:0,0:0,0:0"
pub fn to_text(p: &Props) -> String {
    let mut parts: Vec<String> = Vec::new();
    for i in 0..HOUSES {
        parts.push(format!("{}:{:.2}", p.bits[i], p.water_add[i]));
    }
    parts.join(",")
}

// 세이브 글을 읽는다. 틀리면 빈 상태(Props::new)를 돌려준다.
pub fn from_text(text: &str) -> Props {
    let mut p = Props::new();
    let items: Vec<&str> = text.split(',').collect();
    if items.len() != HOUSES {
        return p;
    }
    for (i, item) in items.iter().enumerate() {
        let Some((b, w)) = item.split_once(':') else {
            return Props::new();
        };
        let (Ok(bits), Ok(water)) = (b.parse::<u32>(), w.parse::<f32>()) else {
            return Props::new();
        };
        p.bits[i] = bits;
        p.water_add[i] = if water.is_finite() { water.clamp(0.0, 0.2) } else { 0.0 };
    }
    p
}
