// E키(문, 소품, 머리카락 집기)와 마우스 왼쪽 닦기 시도(물 컵 막힘, 머리카락 집기)를 처리한다.
// v8: 문 소리를 문 종류(복도 문은 무겁게, 방 문은 가볍게)와 열림/닫힘으로 나눈다.
use crate::cinema;
use crate::cinema_gaze;
use crate::doors;
use crate::game::GameState;
use crate::map::{DoorKind, PropKind, CELL};
use crate::messages::TOAST_SECS;
use crate::progress;
use crate::props;

pub const NEAR_PROP_DIST: f32 = 1.8; // 물건과 이 거리 안이면 가까운 것으로 본다

// 이 집에 남은 머리카락 수
pub fn hair_left(s: &GameState, house: usize) -> i32 {
    progress::hair_count(&s.progress, house, s.hair_base[house - 1])
}

// 플레이어에게 가장 가까운 물건의 번호(거리 안쪽만). 남은 올이 없는 머리카락은 뺀다.
pub fn nearest_prop(s: &GameState) -> Option<usize> {
    let p = &s.player;
    let mut best: Option<(f32, usize)> = None;
    for (i, pr) in s.map.props.iter().enumerate() {
        if pr.kind == PropKind::Hair && hair_left(s, pr.house()) <= 0 {
            continue;
        }
        let wx = pr.cx as f32 * CELL + CELL * 0.5;
        let wz = pr.cy as f32 * CELL + CELL * 0.5;
        let dist = ((wx - p.x).powi(2) + (wz - p.z).powi(2)).sqrt();
        if dist <= NEAR_PROP_DIST && best.map_or(true, |(bd, _)| dist < bd) {
            best = Some((dist, i));
        }
    }
    best.map(|(_, i)| i)
}

// E: 앞에 문이 있으면 문, 다음으로 앞의 소품, 마지막으로 가까운 머리카락을 집는다.
// 돌려주는 값: E가 문, 소품, 머리카락에 쓰였으면 true(같은 프레임의 클릭을 막는다).
pub fn on_interact(s: &mut GameState) -> bool {
    // 조사 창이 열려 있으면 E는 닫기만 한다
    if s.inspect_win.open_key.is_some() {
        crate::inspect::toggle(&mut s.inspect_win, None);
        return true;
    }
    if let Some(i) = doors::door_in_front(&s.map, &s.player) {
        if !doors::unlocked(&s.map, &s.progress, i) || (s.map_id == crate::world::MapId::House && doors::day_locked(&s.map, &s.day_data, i)) {
            s.toast.push(crate::objective::lock_key(&s.progress), TOAST_SECS);
        } else if doors::interact(&mut s.map, i, &s.player) {
            // 문 종류와 방향에 맞는 소리: 복도 문은 무겁게, 방 문은 가볍게. 열림은 target이 true다.
            let heavy = matches!(s.map.doors[i].kind, DoorKind::Hall);
            let opening = s.map.doors[i].target;
            // v9: 문 연출. 열 때는 고개를 숙이고, 닫을 때는 문 쪽으로 시선을 돌린다.
            if opening {
                cinema::on_door_open(&mut s.cin, s.clock_s);
            } else {
                let dx = s.map.doors[i].cx as f32 * CELL + CELL * 0.5;
                let dz = s.map.doors[i].cy as f32 * CELL + CELL * 0.5;
                let delta = cinema_gaze::yaw_delta_to(s.player.x, s.player.z, s.player.yaw, dx, dz);
                cinema::on_door_close(&mut s.cin, s.clock_s, delta);
            }
            if let Some(a) = s.audio.as_mut() {
                a.play_door_kind(heavy, opening);
            }
        } else {
            s.toast.push("action.door.blocked", TOAST_SECS);
        }
        return true;
    }
    // 우선순위: 문(위) > 조사물 > 소품 > 머리카락. 조사물은 문 다음, 소품 앞이다
    if let Some(i) = crate::inspect::aimed(&s.inspect_targets, s.progress.day as u32, s.progress.loops, s.player.x / CELL, s.player.z / CELL, s.player.yaw) {
        let key = s.inspect_targets[i].key.clone();
        crate::inspect::toggle(&mut s.inspect_win, Some(key.as_str()));
        return true;
    }
    if s.map_id == crate::world::MapId::House && props::on_interact(s) {
        return true;
    }
    if let Some(i) = nearest_prop(s) {
        let pr = s.map.props[i];
        if pr.kind == PropKind::Hair {
            pick_hair(s, pr.house());
            return true;
        }
    }
    false
}

// v12_first: 닦기 대상 칸이 바뀌면 진행을 처음부터 다시 잰다.
pub fn sync_wipe_focus(s: &mut GameState) {
    let cur = crate::props::target(&s.map, &s.player).filter(|t| t.2 == 's').map(|t| (t.0, t.1));
    if cur != s.wipe_focus {
        s.wipe_focus = cur;
        s.wipe_hold = 0.0;
    }
}

// 머리카락 한 올을 집는다. 집은 올은 다음 집에서 한 올 늘어난다.
pub fn pick_hair(s: &mut GameState, house: usize) {
    if hair_left(s, house) <= 0 {
        return;
    }
    progress::pick_hair(&mut s.progress, house);
    s.toast.push("action.hair.pick", TOAST_SECS);
}

// 마우스 왼쪽(닦기 시도). 물 컵은 옮길 수 없어서 대사를 보이고 청소를 멈춘다.
pub fn on_wipe(s: &mut GameState) {
    let Some(i) = nearest_prop(s) else {
        return;
    };
    let pr = s.map.props[i];
    match pr.kind {
        PropKind::Water => {
            s.wipe_attempts += 1;
            // 컵을 건드리면 물이 쏟아져 번지기 시작한다. 0이 '안 쏟음'이라 아주 작은 양을 넣는다
            if s.spill_t <= 0.0 {
                s.spill_t = f32::MIN_POSITIVE;
            }
            let key = if s.wipe_attempts % 2 == 1 {
                "action.wipe.blocked"
            } else {
                "action.wipe.blocked2"
            };
            s.toast.push(key, TOAST_SECS);
        }
        PropKind::Hair => pick_hair(s, pr.house()),
    }
}
