use crate::map::{door_index_at, DoorKind, Map, CELL};
use crate::player::{forward, Player, RADIUS};
use crate::days::{self, DayData};
use crate::progress::{self, Progress};

// 문 판이 옆으로 줄어들며 남기는 폭. 그리기와 문틈 조명에서 같은 값을 쓴다.
pub fn panel_width(open: f32) -> f32 {
    (CELL * (1.0 - open)).max(0.05)
}

// 플레이어 앞 1.2 거리에 있는 문 칸의 번호(복도 문과 방 사이 문 모두)
pub fn door_in_front(map: &Map, p: &Player) -> Option<usize> {
    let (fx, fz) = forward(p.yaw);
    let tx = p.x + fx * 1.2;
    let tz = p.z + fz * 1.2;
    let cx = (tx / CELL).floor() as i32;
    let cz = (tz / CELL).floor() as i32;
    if cx < 0 || cz < 0 {
        return None;
    }
    door_index_at(map, cx as usize, cz as usize)
}

// 이 문을 지금 열 수 있는가. 복도 문은 진행 상태로, 방 사이 문은 언제든 연다.
pub fn unlocked(map: &Map, prog: &Progress, idx: usize) -> bool {
    match map.doors[idx].kind {
        DoorKind::Room => true,
        DoorKind::Hall => progress::door_unlocked(prog, idx),
    }
}

// E키: 열림/닫힘 목표를 뒤집는다.
// 닫을 때 플레이어의 몸(반지름 RADIUS)이 문 칸과 겹쳐 있으면 닫지 않는다(문 칸에 끼는 것을 막는다).
// 돌려주는 값: 목표가 바뀌었으면 true. 막혀서 못 닫았으면 false.
pub fn interact(map: &mut Map, idx: usize, p: &Player) -> bool {
    let (cx, cy) = (map.doors[idx].cx, map.doors[idx].cy);
    let d = &mut map.doors[idx];
    if d.target && overlaps_cell(p, cx, cy) {
        return false;
    }
    d.target = !d.target;
    true
}

// 플레이어 원이 칸 (cx, cy)의 사각형과 겹치는지
fn overlaps_cell(p: &Player, cx: usize, cy: usize) -> bool {
    let x0 = cx as f32 * CELL;
    let z0 = cy as f32 * CELL;
    p.x + RADIUS > x0 && p.x - RADIUS < x0 + CELL && p.z + RADIUS > z0 && p.z - RADIUS < z0 + CELL
}

// 매 프레임: open 값이 target 쪽으로 부드럽게 움직인다
pub fn update(map: &mut Map, dt: f32) {
    for d in map.doors.iter_mut() {
        let t = if d.target { 1.0 } else { 0.0 };
        let k = (dt * 5.0).min(1.0);
        d.open += (t - d.open) * k;
    }
}

// 이 날 데이터가 문 칸을 잠갔는지. 잠겼으면 열 수 없다(날 파일의 lock 줄).
pub fn day_locked(map: &Map, day: &Option<DayData>, idx: usize) -> bool {
    let Some(d) = day.as_ref() else {
        return false;
    };
    days::is_locked(d, map.doors[idx].cx, map.doors[idx].cy)
}
