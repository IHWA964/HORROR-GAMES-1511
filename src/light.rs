use std::sync::OnceLock;

use crate::access;
use crate::light_visual as lv;
use crate::lighting_patterns as lp;
use crate::map::{house_at, HOUSE_COLS};
use crate::player::{forward, Player};

// 데이터 파일은 처음 쓸 때 한 번만 읽고 프로그램이 끝날 때까지 둔다(매 프레임 읽지 않는다).
static TINTS: OnceLock<Vec<lv::Tint>> = OnceLock::new();
static PATS: OnceLock<Vec<lp::Pattern>> = OnceLock::new();

fn tints() -> &'static [lv::Tint] {
    TINTS.get_or_init(|| lv::load_tints(lv::TINT_PATH).map(|r| r.0).unwrap_or_default())
}

fn pats() -> &'static [lp::Pattern] {
    PATS.get_or_init(|| lp::load(lp::PATTERN_PATH).map(|r| r.0).unwrap_or_default())
}

// 집 번호(1~5)별 천장 조명 주변광. 1호 밝음 → 4호 가장 어둡게. 5호는 깜빡임 없는 고정된 빛.
pub fn ambient_for_house(house: usize) -> f32 {
    match house {
        1 => 0.34,
        2 => 0.26,
        3 => 0.18,
        4 => 0.07,
        _ => 0.22,
    }
}

// 칸이 속한 집 번호. 복도 칸은 x 위치로 정한다(5호 구간 포함).
pub fn house_of_cell(cx: usize, cy: usize) -> usize {
    house_at(cx, cy).unwrap_or((cx / HOUSE_COLS + 1).min(5))
}

// 복도 형광등 깜빡임. 패턴 데이터(patterns.txt)에서 구역마다 다른 패턴을 쓴다.
// 1구역 약함, 2구역 떨림, 3구역 죽어가는 빛, 0구역과 5호 구간은 고정(1.0).
// 칸마다 시간 위상을 조금씩 달리해 복도 등이 한꺼번에 깜빡이지 않게 한다.
pub fn corridor_flicker(cx: usize, t: f32) -> f32 {
    let zone = (cx / HOUSE_COLS).min(4);
    let name = match zone {
        1 => "tube_weak",
        2 => "tube_stutter",
        3 => "tube_dying",
        _ => return 1.0,
    };
    lp::value_at(pats(), name, t + cx as f32 * 0.37).unwrap_or(1.0)
}

// 2호 문 앞 복도 형광등 하나가 한 칸 늦게 켜진다. h2_t는 2호에 처음 들어간 뒤 흐른 시간(-1이면 아직 없음).
pub fn lamp_delay(cx: usize, cy: usize, h2_t: f32) -> f32 {
    if cx == 12 && (8..=10).contains(&cy) && h2_t >= 0.0 && h2_t < 0.9 {
        0.0
    } else {
        1.0
    }
}

// 3호 방(x 17~23, 로컬 x 1~7)의 오른쪽 절반(x 20~23, 로컬 4~7)만 어둡다.
// 새 맵(house.txt v3.5)에서도 같은 칸이다. 맵을 바꾸면 이 숫자도 같이 바꾼다.
const H3_DARK_FROM_X: usize = 20;

fn room_half(house: usize, cx: usize) -> f32 {
    if house == 3 && cx >= H3_DARK_FROM_X {
        0.3
    } else {
        1.0
    }
}

// 칸 하나의 밝기 배수(접근성 값 없이). 예전 호출 방식을 그대로 쓴다.
pub fn cell_factor(
    p: &Player,
    cx: usize,
    cy: usize,
    wx: f32,
    wz: f32,
    flashlight_on: bool,
    flicker: f32,
    time: f32,
    h2_t: f32,
) -> f32 {
    cell_factor_acc(p, cx, cy, wx, wz, flashlight_on, flicker, time, h2_t, false)
}

// 칸 하나의 밝기 배수. reduce_flicker가 켜지면 복도 깜빡임 폭이 절반이 된다(access::light_mul).
// 주변광(집별, 깜빡임, 지연, 절반 조명)에 손전등 원뿔을 더한다.
pub fn cell_factor_acc(
    p: &Player,
    cx: usize,
    cy: usize,
    wx: f32,
    wz: f32,
    flashlight_on: bool,
    flicker: f32,
    time: f32,
    h2_t: f32,
    reduce_flicker: bool,
) -> f32 {
    let house = house_of_cell(cx, cy);
    let in_hall = house_at(cx, cy).is_none();
    let mut amb = ambient_for_house(house);
    if in_hall {
        let fl = access::light_mul(corridor_flicker(cx, time), reduce_flicker);
        amb *= fl * lamp_delay(cx, cy, h2_t);
    } else {
        amb *= room_half(house, cx);
    }
    if !flashlight_on {
        return amb;
    }
    let dx = wx - p.x;
    let dz = wz - p.z;
    let dist = (dx * dx + dz * dz).sqrt();
    let (fx, fz) = forward(p.yaw);
    let cos = if dist > 0.0001 { (dx * fx + dz * fz) / dist } else { 1.0 };
    let cone = smoothstep(0.80, 0.95, cos); // 약 37도 원뿔 안쪽
    let falloff = (1.0 - dist / 7.0).clamp(0.0, 1.0).powf(1.6);
    (amb + cone * falloff * 1.1 * flicker).clamp(0.0, 1.2)
}

// 연출 배수(cell_factor 뒤에 곱한다): 한 구간만 어두워지는 계산과 물 주변 하이라이트.
// looped가 참이면(루프 뒤) 복도 3구간 칸이 14초 주기로 차례로 어두워진다. 구간 밖은 1.0이다.
// 주기 안의 시각은 t를 14초로 나눈 나머지다. 게임 상태 필드가 생기면 그 값으로 바꾼다(hooks_visual.md).
pub fn extra_mul(cx: usize, cy: usize, t: f32, looped: bool, water: &[(usize, usize)]) -> f32 {
    let mut m = 1.0;
    if looped && house_at(cx, cy).is_none() {
        m *= lv::cut_dim(cx, t % 14.0, 2.0, 4.0, 24, 31);
    }
    m * (1.0 + lv::water_glint(cx, cy, water, t))
}

// 칸의 색온도 배수(RGB 곱). 복도는 집 0번 색, 방은 집 번호 색을 쓴다.
pub fn tint_mul_for(cx: usize, cy: usize) -> [f32; 3] {
    let h = if house_at(cx, cy).is_none() { 0 } else { house_of_cell(cx, cy) };
    lv::tint_mul(lv::tint_for(tints(), h))
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
