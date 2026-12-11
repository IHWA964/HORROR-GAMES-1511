// 맵 전환 적용(wire_world). 전환 칸에서 맵을 바꾸고, 집 맵은 떠날 때 보관했다가 돌아올 때 그대로 쓴다.
// 맵별 조사 목록도 여기서 고른다. 집 맵은 집 1~5의 조사 파일을 집 오프셋과 함께 합친다.
use crate::game::GameState;
use crate::inspect::{self, Target};
use crate::map::Map;
use crate::world::{self, MapId};

// 맵 이름에 맞는 조사 목록
pub fn inspect_for(id: MapId) -> Vec<Target> {
    match id {
        MapId::House => {
            let mut out = Vec::new();
            for n in 1..=5usize {
                out.extend(inspect::parse_all(house_text(n), 8 * (n - 1)));
            }
            out
        }
        MapId::Lobby => inspect::parse_all(include_str!("../data/inspect/lobby.txt"), 0),
        MapId::Basement => inspect::parse_all(include_str!("../data/inspect/basement.txt"), 0),
        MapId::Rooftop => inspect::parse_all(include_str!("../data/inspect/rooftop.txt"), 0),
    }
}

// 집 n의 조사 파일 글
fn house_text(n: usize) -> &'static str {
    match n {
        1 => include_str!("../data/inspect/house1.txt"),
        2 => include_str!("../data/inspect/house2.txt"),
        3 => include_str!("../data/inspect/house3.txt"),
        4 => include_str!("../data/inspect/house4.txt"),
        _ => include_str!("../data/inspect/house5.txt"),
    }
}

// 집 맵을 돌려준다. 지금 집이면 s.map, 아니면 떠날 때 보관한 집 맵
pub fn house_map(s: &GameState) -> Option<&Map> {
    if s.map_id == MapId::House {
        Some(&s.map)
    } else {
        s.house_stash.as_ref()
    }
}

// 집 맵의 문 열림 값 목록(세이브용)
pub fn house_door_open(s: &GameState) -> Vec<f32> {
    match house_map(s) {
        Some(m) => m.doors.iter().map(|d| d.open).collect(),
        None => Vec::new(),
    }
}

// 집 맵의 칸 글자(세이브의 쓰레기와 얼룩 판정용). 없으면 벽으로 본다.
pub fn house_cell(s: &GameState, x: usize, y: usize) -> char {
    house_map(s)
        .and_then(|m| m.cells.get(y))
        .and_then(|r| r.get(x))
        .copied()
        .unwrap_or('#')
}

// 맵을 바꾼다. 집을 떠날 때 집 맵은 보관하고, 집으로 돌아올 때 그 맵을 되찾는다.
pub fn swap_map(s: &mut GameState, to: MapId, spawn: (f32, f32)) {
    if to == MapId::House {
        match s.house_stash.take() {
            Some(m) => s.map = m,
            None => return,
        }
    } else {
        let next = match world::load_new(to) {
            Ok(m) => m,
            Err(e) => {
                eprintln!("경고: 맵을 읽지 못했습니다: {e}");
                return;
            }
        };
        let old = std::mem::replace(&mut s.map, next);
        if s.map_id == MapId::House {
            s.house_stash = Some(old); // 집 맵은 보관한다
        }
    }
    if s.map_id == MapId::Basement && to == MapId::Lobby && s.call.step == crate::last_call::Step::Escape {
        s.call.step = crate::last_call::Step::Tower;
        s.toast.push("call.signal", 5.0);
    }
    s.map_id = to;
    s.world.cur = to;
    s.player.x = spawn.0;
    s.player.z = spawn.1;
    s.inspect_targets = inspect_for(to);
    s.inspect_win = inspect::Window::default();
}

// 세이브의 map 키에 맞춰 맵을 옮긴다. 집이면 아무 일도 하지 않는다(플레이어 위치는 세이브가 정한다).
pub fn enter_saved(s: &mut GameState, key: &str) {
    match MapId::from_key(key) {
        Some(MapId::House) | None => {}
        Some(to) => swap_map(s, to, (0.0, 0.0)),
    }
}
