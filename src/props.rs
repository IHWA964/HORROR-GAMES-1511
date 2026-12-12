// 소품 상호작용(비폭력): 쓰레기 줍기(E), 얼룩 닦기(마우스 왼쪽 2초 누르기), 창문, 싱크대, 침대, 신발, 거울 확인(E).
// 물 컵은 여기서 다루지 않는다(interact.rs의 닦기 시도가 막는다).
// v8: 쓰레기 줍기에 종이 구김 소리, 얼룩 닦기가 끝나면 천 문지름 소리를 낸다.
use raylib::prelude::*;

use crate::checklist;
use crate::game::GameState;
use crate::map::{self, Map, CELL};
use crate::messages::TOAST_SECS;
use crate::player::{forward, Player};

pub const REACH: f32 = 1.4; // 플레이어 앞 이 거리의 칸을 대상으로 본다(m)
pub const WIPE_SECS: f32 = 2.0; // 얼룩 한 개를 닦는 데 누르고 있는 시간(초)

// 처음 맵에 놓인 쓰레기와 얼룩 자리. 쓰레기는 되돌아가지 않고, 얼룩은 날이 바뀌면 다시 생긴다.
pub struct Home {
    pub trash: Vec<(usize, usize)>,
    pub stains: Vec<(usize, usize)>,
}

pub fn scan_home(map: &Map) -> Home {
    let mut trash = Vec::new();
    let mut stains = Vec::new();
    for (cy, row) in map.cells.iter().enumerate() {
        for (cx, &c) in row.iter().enumerate() {
            match c {
                't' => trash.push((cx, cy)),
                's' => stains.push((cx, cy)),
                _ => {}
            }
        }
    }
    Home { trash, stains }
}

// 신발장 아래에서 문 쪽으로 삐져나온 그림. 칸 중심과 실제 물건 위치가 다르다.
pub const DRAWING: (f32,f32) = (11.27,11.53);

// 플레이어 앞 REACH 거리 칸의 좌표와 글자. 맵 밖이면 None.
pub fn target(map: &Map, p: &Player) -> Option<(usize, usize, char)> {
    let (fx, fz) = forward(p.yaw);
    if (8.0..12.0).contains(&p.x) && (8.0..14.0).contains(&p.z)
        && map.cells.get(5).and_then(|r| r.get(5)) == Some(&'t') {
        let (dx,dz) = (DRAWING.0-p.x,DRAWING.1-p.z);
        let dist = dx.hypot(dz);
        let aim = (-crate::player::EYE_H).atan2(dist);
        if dist <= 2.95 && dx*fx+dz*fz >= 0.9*dist && (p.pitch-aim).abs() < 0.32 {
            return Some((5,5,'t'));
        }
    }
    let tx = p.x + fx * REACH;
    let tz = p.z + fz * REACH;
    if tx < 0.0 || tz < 0.0 {
        return None;
    }
    let cx = (tx / CELL) as usize;
    let cy = (tz / CELL) as usize;
    if cx >= map.w || cy >= map.h {
        return None;
    }
    Some((cx, cy, map.cells[cy][cx]))
}

// 한 집 안(y 1~6)에 글자 c가 남은 칸 수
fn count_in_house(map: &Map, house: usize, c: char) -> usize {
    let mut n = 0;
    for cy in 1..=map::ROOM_ROWS {
        for cx in 0..map.w {
            if map.cells[cy][cx] == c && map::house_at(cx, cy) == Some(house) {
                n += 1;
            }
        }
    }
    n
}

// E 상호작용. 소품을 처리했으면 true.
pub fn on_interact(s: &mut GameState) -> bool {
    let Some((cx, cy, c)) = target(&s.map, &s.player) else {
        return false;
    };
    let Some(house) = map::house_at(cx, cy) else {
        return false;
    };
    let idx = house - 1;
    match c {
        't' => {
            s.map.cells[cy][cx] = '.';
            if (cx,cy) != (5,5) { s.toast.push("act.trash.picked", TOAST_SECS); }
            if let Some(a) = s.audio.as_mut() {
                a.play_crumple(); // 쓰레기 줍기: 종이 구김
            }
            if count_in_house(&s.map, house, 't') == 0 {
                checklist::complete(&mut s.progress.checks[idx], checklist::TRASH);
            }
            true
        }
        'W' => check(s, idx, checklist::WINDOW, "act.window.checked"),
        'k' => check(s, idx, checklist::SINK, "act.sink.checked"),
        'b' => check(s, idx, checklist::BED, "act.bed.checked"),
        'h' => check(s, idx, checklist::SHOES, "act.shoes.checked"),
        'm' => check(s, idx, checklist::MIRROR, "act.mirror.checked"),
        _ => false,
    }
}

fn check(s: &mut GameState, idx: usize, item: usize, key: &str) -> bool {
    let first = !s.progress.checks[idx][item];
    checklist::complete(&mut s.progress.checks[idx], item);
    if first && idx==4 && item==checklist::WINDOW && crate::witness::window(s) { return true; }
    s.toast.push(key, TOAST_SECS);
    true
}

// 얼룩 닦기: 앞의 얼룩을 마우스 왼쪽으로 WIPE_SECS 동안 누르고 있으면 닦인다.
// 이 프레임에 얼룩을 누르고 있었으면 true(같은 프레임의 물 컵 클릭 처리와 겹치지 않게 한다).
pub fn update_wipe(s: &mut GameState, rl: &RaylibHandle, dt: f32) -> bool {
    if let Some((cx, cy, 's')) = target(&s.map, &s.player) {
        if crate::ending::wipe_blocked(map::house_at(cx, cy).unwrap_or(0)) {
            s.wipe_hold = 0.0;
            s.toast.push("ending.wipe.blocked", TOAST_SECS);
            return false;
        }
    }
    let stain = match target(&s.map, &s.player) {
        Some((cx, cy, 's')) if !s.phone.open && map::house_at(cx, cy).is_some() => Some((cx, cy)),
        _ => None,
    };
    let Some((cx, cy)) = stain else {
        s.wipe_hold = 0.0;
        return false;
    };
    if !rl.is_mouse_button_down(MouseButton::MOUSE_BUTTON_LEFT) {
        s.wipe_hold = 0.0;
        return false;
    }
    s.wipe_hold += dt;
    if s.wipe_hold >= WIPE_SECS {
        s.wipe_hold = 0.0;
        s.map.cells[cy][cx] = '.';
        s.toast.push("act.stain.wiped", TOAST_SECS);
        if let Some(a) = s.audio.as_mut() {
            a.play_wipe(); // 얼룩을 다 닦은 순간 천 문지름 소리
        }
        if let Some(house) = map::house_at(cx, cy) {
            if count_in_house(&s.map, house, 's') == 0 {
                checklist::complete(&mut s.progress.checks[house - 1], checklist::FLOOR);
            }
        }
    }
    true
}

// 날이 바뀌면 얼룩을 다시 놓고 바닥 항목을 지운다. 쓰레기는 그대로 둔다.
pub fn new_day(s: &mut GameState) {
    for &(x, y) in &s.home.stains {
        s.map.cells[y][x] = 's';
    }
    for list in s.progress.checks.iter_mut() {
        list[checklist::FLOOR] = false;
    }
}

// 다섯 번째 집 루프가 끝나면 그 집의 쓰레기와 얼룩과 체크리스트를 처음으로 돌린다.
pub fn reset_house(s: &mut GameState, house: usize) {
    for &(x, y) in &s.home.trash {
        if map::house_at(x, y) == Some(house) {
            s.map.cells[y][x] = 't';
        }
    }
    for &(x, y) in &s.home.stains {
        if map::house_at(x, y) == Some(house) {
            s.map.cells[y][x] = 's';
        }
    }
    s.progress.checks[house - 1] = checklist::new();
}

// 세이브에서 읽은 상태를 맵에 적용한다. 집어 간 쓰레기와 닦은 얼룩은 '.'이 된다.
pub fn apply_saved(map: &mut Map, home: &Home, gone: &[(usize, usize)], wiped: &[(usize, usize)]) {
    for &(x, y) in &home.trash {
        map.cells[y][x] = if gone.contains(&(x, y)) { '.' } else { 't' };
    }
    for &(x, y) in &home.stains {
        map.cells[y][x] = if wiped.contains(&(x, y)) { '.' } else { 's' };
    }
}
