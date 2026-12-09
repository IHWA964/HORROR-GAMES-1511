// 맵 전환과 조사 데이터 테스트(wire_world). 데이터 파일의 칸 위치와 연결을 검사한다.
use crate::decor;
use crate::map;
use crate::wire_world;
use crate::world::{self, MapId};

fn map_of(id: MapId) -> map::Map {
    match id.file() {
        Some(p) => map::load(p).expect("맵 로드"),
        None => map::load("data/maps/house.txt").expect("집 맵 로드"),
    }
}

#[test]
fn floor_inspect_targets_are_not_solid_cells() {
    for id in [MapId::House, MapId::Lobby, MapId::Basement, MapId::Rooftop] {
        let m = map_of(id);
        for t in wire_world::inspect_for(id) {
            if t.wall {
                continue;
            }
            let c = map::cell_char(&m, t.cx as i32, t.cy as i32);
            assert!(!map::is_solid_char(c), "{}: 바닥 조사물이 막힌 칸 {}", t.key, c);
        }
    }
}

#[test]
fn link_cells_are_exits_and_targets_are_walkable() {
    let text = std::fs::read_to_string("data/world/links.txt").expect("links.txt 읽기");
    let links = world::parse_links(&text).expect("links.txt 형식");
    for l in links {
        let m = map_of(l.from);
        let c = map::cell_char(&m, l.x as i32, l.y as i32);
        assert!(c == 'E' || c == 'T', "전환 칸이 E 또는 T가 아님");
        let dest = map_of(l.to);
        let d = map::cell_char(&dest, l.tx as i32, l.ty as i32);
        assert!(!map::is_solid_char(d), "도착 칸이 막힌 칸");
    }
}

#[test]
fn lobby_opens_on_day_two() {
    let u = world::parse_unlock(include_str!("../data/world/unlock.txt")).expect("unlock");
    assert!(!world::is_open(&u, MapId::Lobby, 1));
    assert!(world::is_open(&u, MapId::Lobby, 2));
    assert!(world::is_open(&u, MapId::House, 1));
}

#[test]
fn decor_solid_items_sit_on_furniture_cells() {
    let m = map::load("data/maps/house.txt").expect("집 맵");
    for it in &decor::data().items {
        if !it.solid {
            continue;
        }
        let c = map::cell_char(&m, it.x as i32, it.y as i32);
        assert_eq!(c, 'F', "충돌 장식 ({},{})이 F 칸이 아님", it.x, it.y);
    }
}

#[test]
fn decor_items_stay_inside_map_bounds() {
    for it in &decor::data().items {
        assert!(it.x >= 0.0 && it.x <= 41.0 && it.y >= 0.0 && it.y <= 12.0, "장식 위치가 맵 밖: {},{}", it.x, it.y);
    }
}

#[test]
fn changed_korean_lines_fit_forty_chars() {
    let text = std::fs::read_to_string("data/lang/ko.txt").expect("ko 읽기");
    let keys = [
        "msg.client.house1.1", "director.d1.hint", "msg.client.day5", "read.house1.item18",
        "read.house4.item07", "read.lobby.mailbox_rack", "read.lobby.security_log",
        "read.lobby.elevator_sign", "read.lobby.doormat", "title.hint",
    ];
    for key in keys {
        let v = text.lines().filter_map(|l| l.split_once('=')).find(|(k, _)| *k == key).map(|(_, v)| v).expect("키 없음");
        assert!(v.chars().count() <= 40, "{key} 40자 초과");
    }
}
