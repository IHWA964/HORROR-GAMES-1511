// 단위 테스트 모음 (cargo test). 창과 소리 장치를 열지 않고 순수 로직만 확인한다.
// 컴파일 확인 안 됨. [실패 가능] 표시가 붙은 테스트는 데이터나 환경에 따라 깨질 수 있다.
use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crate::camera_shake::Shake;
use crate::checklist;
use crate::cinema_ease::{bell, ease_in_out};
use crate::cinema_motion;
use crate::cinema_params::{self, Params};
use crate::sequence::{self, Kind};
use crate::config;
use crate::game::GameState;
use crate::i18n;
use crate::light;
use crate::map::{self, DoorKind, Map, PropKind, CELL, HOUSE_COLS, HOUSE_COUNT};
use crate::messages::Feed;
use crate::phone::{self, Phone, Shot};
use crate::player::{self, Player};
use crate::progress::{self, Event, Progress};
use crate::props;
use crate::save;
use crate::scare::{self, Scare};

const MAP_PATH: &str = "data/maps/house.txt";
const EN_PATH: &str = "data/lang/en.txt";
const KO_PATH: &str = "data/lang/ko.txt";
const MAP_W: usize = 41;
const MAP_H: usize = 12;
const ROOM_ROWS: usize = 6;
const DOOR_XS: [usize; 5] = [4, 12, 20, 28, 36];
const DOOR_Y: usize = 7;
const EPS: f32 = 0.001;
// 키 모양 검사에 쓰는 접두 목록. 새 영역을 만들면 여기에 접두를 더한다.
const KEY_PREFIXES: [&str; 18] = [
    "hud.",
    "house",
    "msg.",
    "action.",
    "ending.",
    "phone.",
    "settings.",
    "menu.",
    "chk.",
    "act.",
    "app.",
    "anomaly.",
    "ach.",
    "col.",
    "director.",
    "window.",
    "seq.", // v9: 장면 시퀀스 문구
    "dread.", // v9: 긴장도 문구(있을 때만)
];

// ---------- 도우미 ----------

fn real_map() -> Map {
    map::load(MAP_PATH).expect("맵 파일을 읽지 못했습니다. cargo test는 프로젝트 폴더에서 실행해야 합니다")
}

// 창과 소리 장치 없이 GameState를 만든다(audio는 None)
fn state_with(map: Map) -> GameState {
    let (sx, sz) = map.spawn;
    let home = props::scan_home(&map);
    GameState {
        map,
        player: Player::new(sx, sz),
        flashlight_on: true,
        fov: 60.0,
        sens: 0.002,
        screen_w: 1280,
        screen_h: 720,
        audio: None,
        progress: Progress::new(),
        hair_base: [0; HOUSE_COUNT],
        witness: Default::default(),
        call: Default::default(),
        phone: Phone::new(),
        client_msgs: Feed::new(),
        toast: Feed::new(),
        wipe_attempts: 0,
        clock_min: 540.0,
        scare: Scare::new(),
        water_sfx: [false; HOUSE_COUNT],
        room_out: [false; 2],
        home,
        cur_house: 0,
        spill_t: 0.0,
        wipe_hold: 0.0,
        wipe_focus: None,
        hud: crate::ui_hud::HudState::default(),
        day_data: None,
        director: crate::director::Director::new(Vec::new()),
        light_mul: 1.0,
        light_secs: 0.0,
        screen_fx: None,
        access: crate::access::Access::default(),
        cin: crate::cinema::new(Params::from_text(""), false, false), // v9: 연출 상태(파일을 읽지 않는 기본값)
        seq: None,
        seq_last: usize::MAX,
        clock_s: 0.0,
        stats: crate::stats::new(),
        dread: 0.0,
        dread_curve: crate::dread::default_curve(), // v9
        map_id: crate::world::MapId::House,
        world: crate::world::new_world(crate::world::MapId::House),
        unlock: Vec::new(),
        links: Vec::new(),
        spots: Vec::new(),
        moods: Vec::new(),
        house_stash: None,
        inspect_targets: Vec::new(),
        inspect_win: crate::inspect::Window::default(),
        ux: crate::ux_options::defaults(), // [menus_ux]
        keys: crate::keymap::defaults(), // [menus_ux]
        subs: Default::default(), // [menus_ux]
        setpiece: crate::setpiece::new(Vec::new()),
        setpiece_live: crate::setpiece::live_new(),
        setpiece_seq_name: None,
        props: crate::state_props::Props::new(),
    }
}

fn test_state() -> GameState {
    state_with(real_map())
}

// 임시 파일 경로. 프로세스 번호와 이름으로 다른 테스트와 겹치지 않게 한다.
fn temp_path(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("horror_proto_{}_{}.txt", std::process::id(), name))
}

fn path_str(p: &Path) -> &str {
    p.to_str().expect("임시 경로가 UTF-8이 아닙니다")
}

// 맵 파일의 원본 줄(속성 줄과 [props] 이전, 주석과 빈 줄 제외). map::load는 줄을 채우므로 원본을 따로 읽는다.
fn raw_map_rows() -> Vec<String> {
    let text = std::fs::read_to_string(MAP_PATH).expect("맵 파일 읽기 실패");
    text.lines()
        .map(|l| l.trim())
        .take_while(|l| *l != "[props]")
        .filter(|l| !l.is_empty() && !l.starts_with(';'))
        .map(|l| l.to_string())
        .collect()
}

// 통행 가능한 칸 글자: 바닥, 시작, 복도 문, 방 사이 문(열린 상태로 본다), 쓰레기, 얼룩, 신발
fn is_passable(c: char) -> bool {
    matches!(c, '.' | 'S' | 'D' | 'I' | 't' | 's' | 'h')
}

// 칸 (x, y)에서 시작해 통행 가능한 칸을 모은다. inside가 false인 칸은 지나지 않는다.
fn bfs_in(map: &Map, start: (usize, usize), inside: &dyn Fn(usize, usize) -> bool) -> HashSet<(usize, usize)> {
    let mut seen: HashSet<(usize, usize)> = HashSet::new();
    let mut stack = vec![start];
    seen.insert(start);
    while let Some((x, y)) = stack.pop() {
        let mut next: Vec<(usize, usize)> = Vec::new();
        if x > 0 {
            next.push((x - 1, y));
        }
        if y > 0 {
            next.push((x, y - 1));
        }
        if x + 1 < map.w {
            next.push((x + 1, y));
        }
        if y + 1 < map.h {
            next.push((x, y + 1));
        }
        for (nx, ny) in next {
            if inside(nx, ny) && is_passable(map.cells[ny][nx]) && seen.insert((nx, ny)) {
                stack.push((nx, ny));
            }
        }
    }
    seen
}

// src 아래 .rs 파일을 모은다. 테스트 파일 자신은 뺀다.
fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("src 폴더 읽기 실패") {
        let path = entry.expect("항목 읽기 실패").path();
        if path.is_dir() {
            collect_rs_files(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs")
            && path.file_name().and_then(|n| n.to_str()) != Some("tests.rs")
        {
            out.push(path);
        }
    }
}

// 소스 한 파일에서 문자열 리터럴을 뽑는다. 주석 줄은 건너뛴다. 홀수 번째 조각이 리터럴이다.
fn key_literals(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with("//") {
            continue;
        }
        for (i, part) in t.split('"').enumerate() {
            if i % 2 == 1 && is_key_like(part) {
                out.push(part.to_string());
            }
        }
    }
    out
}

// 키 모양: 접두가 맞고, {} 형식 문자열이 아니고, 공백이 없다
fn is_key_like(s: &str) -> bool {
    // 파일 경로(/ 또는 확장자 .rs .txt .md .ps1 .fs)는 키가 아니다. 예: "app.rs", "house.txt"
    let is_path = s.contains('/') || [".rs", ".txt", ".md", ".ps1", ".fs"].iter().any(|e| s.ends_with(e));
    !s.contains('{')
        && !is_path
        && s.contains('.') // 키는 점을 포함한다(house 같은 접두만은 키가 아니다)
        && !s.ends_with('.') // 접두만 있는 글자("hud.")는 키가 아니다
        && !s.chars().any(char::is_whitespace)
        && KEY_PREFIXES.iter().any(|p| s.starts_with(p))
}

// 집 n의 x 범위(칸)
fn house_x_range(h: usize) -> (usize, usize) {
    let x0 = (h - 1) * HOUSE_COLS + 1;
    (x0, x0 + 6)
}

// ---------- 맵 검증 ----------

#[test]
fn map_file_rows_have_same_length() {
    let rows = raw_map_rows();
    assert_eq!(rows.len(), MAP_H, "맵 줄 수");
    for (y, r) in rows.iter().enumerate() {
        assert_eq!(r.chars().count(), MAP_W, "y={y} 줄 길이");
    }
}

#[test]
fn map_load_real_file_reads_size_and_props() {
    let m = real_map();
    assert_eq!(m.w, MAP_W);
    assert_eq!(m.h, MAP_H);
    assert_eq!(m.props.len(), 10, "물 5개 + 머리카락 5개");
}

#[test]
fn map_has_five_hall_doors_in_order_first() {
    let m = real_map();
    let hall: Vec<_> = m.doors.iter().filter(|d| d.kind == DoorKind::Hall).collect();
    assert_eq!(hall.len(), 5, "복도 문 개수");
    for (i, d) in hall.iter().enumerate() {
        assert_eq!(d.cx, DOOR_XS[i], "복도 문 {i}번 x");
        assert_eq!(d.cy, DOOR_Y, "복도 문 {i}번 y");
    }
    assert!(m.doors[..5].iter().all(|d| d.kind == DoorKind::Hall), "복도 문이 앞 다섯 자리");
}

#[test]
fn map_room_doors_are_four_per_house() {
    let m = real_map();
    for h in 1..=HOUSE_COUNT {
        let n = m
            .doors
            .iter()
            .filter(|d| d.kind == DoorKind::Room && map::house_at(d.cx, d.cy) == Some(h))
            .count();
        assert_eq!(n, 4, "{h}호 방 사이 문 개수");
    }
}

#[test]
fn map_door_marks_only_on_door_row() {
    let rows = raw_map_rows();
    let mut found: Vec<(usize, usize)> = Vec::new();
    for (y, r) in rows.iter().enumerate() {
        for (x, c) in r.chars().enumerate() {
            if c == 'D' {
                found.push((x, y));
            }
        }
    }
    let expect: Vec<(usize, usize)> = DOOR_XS.iter().map(|&x| (x, DOOR_Y)).collect();
    assert_eq!(found, expect, "D 기호 위치(순서 포함)");
}

#[test]
fn map_props_sit_on_floor_cells() {
    let m = real_map();
    for p in &m.props {
        let c = m.cells[p.cy][p.cx];
        assert_eq!(c, '.', "물건 ({},{})이 바닥 칸이 아닙니다", p.cx, p.cy);
    }
}

#[test]
fn map_props_are_same_relative_spot_in_every_house() {
    let m = real_map();
    for p in &m.props {
        let rel_x = p.cx % HOUSE_COLS;
        let expect = match p.kind {
            PropKind::Water => (4, 2),
            PropKind::Hair => (5, 4),
        };
        assert_eq!((rel_x, p.cy), expect, "물건 상대 좌표");
    }
}

#[test]
fn map_each_house_has_one_water_and_one_hair() {
    let m = real_map();
    for h in 1..=HOUSE_COUNT {
        let water = m
            .props
            .iter()
            .filter(|p| p.kind == PropKind::Water && p.house() == h)
            .count();
        let hair = m
            .props
            .iter()
            .filter(|p| p.kind == PropKind::Hair && p.house() == h)
            .count();
        assert_eq!(water, 1, "{h}호 물 개수");
        assert_eq!(hair, 1, "{h}호 머리카락 개수");
    }
}

#[test]
fn map_each_house_has_expected_objects() {
    let m = real_map();
    for h in 1..=HOUSE_COUNT {
        let (x0, x1) = house_x_range(h);
        let count = |c: char| -> usize {
            let mut n = 0;
            for y in 1..=ROOM_ROWS {
                for x in x0..=x1 {
                    if m.cells[y][x] == c {
                        n += 1;
                    }
                }
            }
            n
        };
        assert_eq!(count('t'), 3, "{h}호 쓰레기 수");
        assert_eq!(count('s'), 2, "{h}호 얼룩 수");
        assert_eq!(count('W'), 1, "{h}호 창문 수");
        assert_eq!(count('k'), 1, "{h}호 싱크대 수");
        assert_eq!(count('b'), 1, "{h}호 침대 수");
        assert_eq!(count('m'), 1, "{h}호 거울 수");
        assert_eq!(count('h'), 1, "{h}호 신발 수");
    }
}

#[test]
fn map_each_house_reachable_from_entry_and_objects_touchable() {
    let m = real_map();
    for h in 1..=HOUSE_COUNT {
        let (x0, x1) = house_x_range(h);
        let inside = move |x: usize, y: usize| x >= x0 && x <= x1 && y >= 1 && y <= ROOM_ROWS;
        let entry = (x0 + 3, 6); // 복도 문 바로 위 칸(현관)
        let seen = bfs_in(&m, entry, &inside);
        for y in 1..=ROOM_ROWS {
            for x in x0..=x1 {
                let c = m.cells[y][x];
                if is_passable(c) {
                    assert!(seen.contains(&(x, y)), "{h}호 칸 ({x},{y})에 현관에서 닿지 못함");
                }
                if matches!(c, 't' | 's' | 'h' | 'W' | 'k' | 'b' | 'm') {
                    let near = [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)];
                    assert!(
                        near.iter().any(|p| seen.contains(p)),
                        "{h}호 소품 {c} ({x},{y})에 인접해 설 수 없음"
                    );
                }
            }
        }
    }
}

#[test]
fn map_spawn_is_on_floor() {
    let m = real_map();
    let (cx, cy) = map::cell_of(m.spawn.0, m.spawn.1).expect("시작 위치가 음수입니다");
    let c = m.cells[cy][cx];
    assert!(c == 'S' || c == '.', "시작 칸 ({cx},{cy})이 {c}입니다");
}

#[test]
fn map_house5_return_point_is_floor() {
    // progress.rs의 reset_to_corridor와 같은 좌표를 여기 적었다. 한쪽을 바꾸면 이쪽도 바꿔야 한다.
    let m = real_map();
    let x = 36.0 * CELL + CELL * 0.5;
    let z = 8.0 * CELL + CELL * 0.5;
    let (cx, cy) = map::cell_of(x, z).expect("복귀 좌표가 음수입니다");
    assert_eq!((cx, cy), (36, 8));
    let c = m.cells[cy][cx];
    assert!(c == '.' || c == 'S', "5호 복귀 칸이 {c}입니다");
}

#[test]
fn map_mirror_cell_is_floor_next_to_mirror_in_house3() {
    let m = real_map();
    let (cx, cy) = scare::MIRROR_CELL;
    assert_eq!(m.cells[cy][cx], '.', "거울 칸 바닥 여부");
    assert_eq!(map::house_at(cx, cy), Some(3), "거울 칸이 3호 안인지");
    assert_eq!(m.cells[cy - 1][cx - 1], 'm', "거울 칸 대각선 위에 거울이 있는지");
}

// [실패 가능] 방 안에 막힌 칸이 떨어져 있으면 실패한다. 실패하면 실패한 칸 좌표를 보고 맵을 확인한다.
#[test]
fn map_every_room_and_hallway_reachable_with_doors_open() {
    let m = real_map();
    let reach = bfs_in(&m, (1, 8), &|_, _| true);
    for cy in 0..MAP_H {
        for cx in 0..MAP_W {
            let in_room = map::house_at(cx, cy).is_some();
            let in_hall = (MAP_H - 5..=MAP_H - 3).contains(&cy);
            if is_passable(m.cells[cy][cx]) && (in_room || in_hall) {
                assert!(reach.contains(&(cx, cy)), "칸 ({cx},{cy})에 복도에서 닿지 못합니다");
            }
        }
    }
    for h in 1..=HOUSE_COUNT {
        let any = reach.iter().any(|&(x, y)| map::house_at(x, y) == Some(h));
        assert!(any, "{h}호에 복도에서 갈 수 있는 칸이 없습니다");
    }
    assert_eq!(ROOM_ROWS, 6, "방 줄 수 상수");
}

#[test]
fn map_load_missing_file_is_error() {
    assert!(map::load("no_such_dir/none.txt").is_err());
}

#[test]
fn map_load_pads_short_rows_with_walls() {
    let path = temp_path("map_short");
    std::fs::write(&path, "#####\n#S.\n#####\n").expect("임시 파일 쓰기 실패");
    let loaded = map::load(path_str(&path));
    let _ = std::fs::remove_file(&path);
    let m = loaded.expect("짧은 줄 맵 로드 실패");
    assert_eq!(m.w, 5);
    assert_eq!(m.h, 3);
    assert_eq!(m.cells[1][3], '#', "짧은 줄은 벽으로 채운다");
    assert!((m.spawn.0 - 3.0).abs() < EPS, "S(1,1)의 월드 x");
    assert!((m.spawn.1 - 3.0).abs() < EPS, "S(1,1)의 월드 z");
}

#[test]
fn parse_prop_reads_water_and_hair() {
    let w = map::parse_prop("water 2 4 0.25").expect("water 줄");
    assert!(w.kind == PropKind::Water);
    assert_eq!((w.cx, w.cy), (2, 4));
    assert!((w.amount - 0.25).abs() < EPS);
    let h = map::parse_prop("hair 35 5 5").expect("hair 줄");
    assert!(h.kind == PropKind::Hair);
    assert_eq!(h.house(), 5);
}

#[test]
fn parse_prop_rejects_bad_lines() {
    let bad = [
        "water 2 4",    // 칸 수 부족
        "oil 1 1 1",    // 모르는 종류
        "water a 1 1",  // x 오류
        "water 1 1 x",  // 양 오류
        "hair 1 1 1 1", // 칸 수 초과
    ];
    for line in bad {
        assert!(map::parse_prop(line).is_err(), "오류여야 하는 줄: {line}");
    }
}

#[test]
fn house_at_maps_rooms_and_walls() {
    assert_eq!(map::house_at(1, 1), Some(1));
    assert_eq!(map::house_at(7, 6), Some(1));
    assert_eq!(map::house_at(9, 1), Some(2));
    assert_eq!(map::house_at(23, 3), Some(3));
    assert_eq!(map::house_at(39, 5), Some(5));
    assert_eq!(map::house_at(8, 3), None, "방 사이 벽 열");
    assert_eq!(map::house_at(0, 3), None, "맵 왼쪽 벽 열");
    assert_eq!(map::house_at(40, 3), None, "맵 오른쪽 벽 열");
    assert_eq!(map::house_at(41, 3), None, "맵 밖");
    assert_eq!(map::house_at(4, 7), None, "문 줄은 방이 아님");
    assert_eq!(map::house_at(4, 6), Some(1), "방 맨 아랫줄은 방");
    assert_eq!(map::house_at(4, 0), None, "윗벽 줄은 방이 아님");
    assert_eq!(map::house_at(20, 8), None, "복도");
}

#[test]
fn cell_of_converts_and_rejects_negative() {
    assert_eq!(map::cell_of(0.0, 0.0), Some((0, 0)));
    assert_eq!(map::cell_of(1.99, 3.99), Some((0, 1)));
    assert_eq!(map::cell_of(2.0, 4.0), Some((1, 2)));
    assert_eq!(map::cell_of(-0.01, 1.0), None);
    assert_eq!(map::cell_of(1.0, -0.01), None);
}

#[test]
fn house_at_pos_corridor_and_rooms() {
    assert_eq!(map::house_at_pos(3.0, 3.0), Some(1), "1호 안");
    assert_eq!(map::house_at_pos(18.5, 3.0), Some(2), "2호 안(cx 9)");
    assert_eq!(map::house_at_pos(3.0, 13.0), Some(1), "1호 맨 아랫줄(cy 6)");
    assert_eq!(map::house_at_pos(3.0, 17.0), None, "복도(cy 8)");
    assert_eq!(map::house_at_pos(-1.0, 3.0), None, "음수 좌표");
}

#[test]
fn room_door_blocks_when_closed_passes_when_open() {
    let mut m = real_map();
    // 욕실-주방 방 사이 문 (2,3). 칸 가운데 좌표.
    let idx = map::door_index_at(&m, 2, 3).expect("(2,3) 방 사이 문이 있어야 합니다");
    assert_eq!(m.doors[idx].kind, DoorKind::Room);
    let (x, z) = (2.0 * CELL + CELL * 0.5, 3.0 * CELL + CELL * 0.5);
    assert!(player::blocked(&m, x, z), "닫힌 방 사이 문은 막는다");
    m.doors[idx].open = 1.0;
    assert!(!player::blocked(&m, x, z), "열린 방 사이 문은 통과한다");
}

// ---------- 진행 상태 (progress) ----------

#[test]
fn progress_door_unlock_rules() {
    let mut p = Progress::new();
    assert!(progress::door_unlocked(&p, 0), "0번 문은 처음부터 열림");
    assert!(!progress::door_unlocked(&p, 1), "1번 문은 1호 인증 전 잠김");
    p.verified[0] = true;
    assert!(progress::door_unlocked(&p, 1), "1호 인증 후 1번 문 열림");
    assert!(!progress::door_unlocked(&p, 2), "2번 문은 2호 인증 전 잠김");
    assert!(!progress::door_unlocked(&p, 4), "복도 끝 문은 정산 전 잠김");
    p.paid = true;
    assert!(progress::door_unlocked(&p, 4), "정산 후 복도 끝 문 열림");
}

#[test]
fn progress_hair_moves_to_next_house() {
    let mut p = Progress::new();
    assert_eq!(progress::hair_count(&p, 1, 1), 1);
    assert_eq!(progress::hair_count(&p, 2, 2), 2);
    progress::pick_hair(&mut p, 1);
    assert_eq!(progress::hair_count(&p, 1, 1), 0, "1호에서 한 올 집음");
    assert_eq!(progress::hair_count(&p, 2, 2), 3, "2호에는 한 올 늘어남");
    progress::pick_hair(&mut p, 5);
    assert_eq!(p.hair_picked[4], 1, "마지막 집도 집은 수는 기록");
    assert_eq!(progress::hair_count(&p, 5, 5), 4, "마지막 집은 다음 집이 없어 늘지 않음");
}

#[test]
fn progress_hair_never_negative() {
    let mut p = Progress::new();
    p.hair_picked[0] = 3;
    assert_eq!(progress::hair_count(&p, 1, 1), 0);
}

#[test]
fn progress_mark_verified_house4_pays_once() {
    let mut s = test_state();
    let first = progress::mark_verified(&mut s, 4);
    assert!(first == Some(Event::Paid), "4호 첫 인증은 정산");
    assert!(s.progress.paid);
    assert!(progress::mark_verified(&mut s, 4).is_none(), "정산은 한 번만");
}

#[test]
fn progress_day_follows_houses_and_payment_up_to_five() {
    let mut s = test_state();
    assert_eq!(s.progress.day, 1);
    assert!(progress::mark_verified(&mut s, 1).is_none());
    assert_eq!(s.progress.day, 2, "1호 인증 후 2일차");
    assert!(progress::mark_verified(&mut s, 2).is_none());
    assert_eq!(s.progress.day, 3, "2호 인증 후 3일차");
    assert!(progress::mark_verified(&mut s, 3).is_none());
    assert_eq!(s.progress.day, 4, "3호 인증 후 4일차");
    assert!(progress::mark_verified(&mut s, 4) == Some(Event::Paid));
    assert_eq!(s.progress.day, 5, "4호 정산 후 5일차");
}

#[test]
fn progress_house5_verify_starts_loop_and_resets() {
    let mut s = test_state();
    s.map.doors[4].target = true;
    s.phone.open = true;
    s.player.x = 0.0;
    s.player.z = 0.0;
    let ev = progress::mark_verified(&mut s, 5);
    assert!(ev == Some(Event::LoopEnd), "5호 인증은 루프 시작");
    assert_eq!(s.progress.loops, 1);
    assert!(!s.progress.verified[4], "5호는 다시 인증할 수 있게 비운다");
    assert!(s.seq.as_ref().is_some_and(|r| r.seq.name == "ending"), "엔딩 컷이 먼저 돈다");
    progress::finish_loop(&mut s);
    assert!(!s.map.doors[4].target, "복도 끝 문은 닫힌 채로");
    assert!((s.player.x - 73.0).abs() < EPS, "복귀 x");
    assert!((s.player.z - 17.0).abs() < EPS, "복귀 z");
    assert!(!s.phone.open, "폰은 닫힌다");
}

#[test]
fn v12_p0_fifth_house_regular_stain_not_blocked() {
    assert!(!crate::ending::wipe_blocked(5), "5호 일반 얼룩도 닦인다");
}

#[test]
fn v12_p0_opening_natural_end_and_skip_release_seq() {
    let mut r = sequence::start(sequence::opening().unwrap());
    sequence::tick(&mut r, 40.0);
    assert!(r.done, "자연 종료");
    assert!(sequence::current(&r).is_none());
    assert!(!sequence::input_locked(&r));
    let mut q = sequence::start(sequence::opening().unwrap());
    sequence::tick(&mut q, 3.0);
    assert!(sequence::skip(&mut q), "스킵");
    assert!(q.done && sequence::current(&q).is_none());
}

#[test]
fn v12_p0_fifth_house_floor_photo_ending_then_loop_once() {
    let mut s = test_state();
    s.map.doors[4].target = true;
    for k in [checklist::TRASH, checklist::FLOOR, checklist::WINDOW] {
        checklist::complete(&mut s.progress.checks[4], k);
    }
    assert!(checklist::ready_for_photo(&s.progress.checks[4]), "필수 청소 완료");
    s.phone.open = true;
    s.player.x = 0.0;
    s.player.z = 0.0;
    assert!(progress::mark_verified(&mut s, 5) == Some(Event::LoopEnd));
    assert_eq!(s.progress.loops, 1, "인증 한 번에 루프 +1");
    assert!(progress::mark_verified(&mut s, 5).is_none(), "엔딩 도중에는 다시 인증하지 않는다");
    assert!(s.seq.as_ref().is_some_and(|r| r.seq.name == "ending"), "엔딩 컷");
    progress::finish_loop(&mut s);
    assert!(s.seq.as_ref().is_some_and(|r| r.seq.name == "loop_fade"), "복귀 뒤 페이드 인");
    assert_eq!(s.progress.loops, 1);
}

#[test]
fn fourth_house_window_is_reachable_after_bed_moves() {
    let (map, _) = crate::days::build_day_map("data/maps/house.txt", 4).unwrap();
    let p = crate::player::Player::new(63.0, 5.0);
    assert!(!crate::player::blocked(&map, p.x, p.z));
    assert_eq!(props::target(&map, &p), Some((31, 1, 'W')));
    assert_eq!(map.cells[6][31], 'b');
}

#[test]
fn save_during_ending_resumes_after_the_counted_loop() {
    let mut s = test_state();
    assert!(progress::mark_verified(&mut s, 5) == Some(Event::LoopEnd));
    s.map.doors[4].open = 1.0;
    let ending_save = save::parse(&save::to_text(&s)).unwrap();
    for _ in 0..2 {
        let mut resumed = test_state();
        save::apply(&mut resumed, &ending_save).unwrap();
        assert_eq!(resumed.progress.loops, 1);
        assert_eq!((resumed.player.x, resumed.player.z), (73.0, 17.0));
        assert_eq!(resumed.map.doors[4].open, 0.0);
        assert_eq!(resumed.progress.checks[4], checklist::new());
        assert!(resumed.seq.as_ref().is_some_and(|r| r.seq.name == "loop_fade"));
        assert!(!progress::loop_pending(&resumed.progress));
    }
}

#[test]
fn v12_p0_setpiece_after_chain_is_in_data() {
    let (ev, errs) = crate::setpiece::load_text(crate::setpiece::DATA_TEXT);
    assert!(errs.is_empty(), "{errs:?}");
    assert!(ev.iter().any(|e| e.id == "v10_b5_phone_lag" && e.after.as_deref() == Some("v10_b2_hall_stretch")));
}

#[test]
fn progress_verify_marks_photo_item_done() {
    let mut s = test_state();
    assert!(!s.progress.checks[0][checklist::PHOTO]);
    let _ = progress::mark_verified(&mut s, 1);
    assert!(s.progress.checks[0][checklist::PHOTO], "인증하면 chk.photo 완료");
}

// ---------- 체크리스트 (checklist) ----------

#[test]
fn checklist_photo_needs_trash_floor_window() {
    let mut list = checklist::new();
    assert!(!checklist::ready_for_photo(&list));
    checklist::complete(&mut list, checklist::TRASH);
    checklist::complete(&mut list, checklist::FLOOR);
    assert!(!checklist::ready_for_photo(&list), "창문이 아직이면 안 된다");
    checklist::complete(&mut list, checklist::WINDOW);
    assert!(checklist::ready_for_photo(&list));
    assert!(!checklist::required_done(&list), "인증샷 전에는 필수 4개가 끝난 게 아니다");
    checklist::complete(&mut list, checklist::PHOTO);
    assert!(checklist::required_done(&list));
}

#[test]
fn checklist_bits_round_trip() {
    let mut list = checklist::new();
    checklist::complete(&mut list, checklist::SINK);
    let bits = checklist::to_bits(&list);
    assert_eq!(bits, "00001000");
    assert_eq!(checklist::from_bits(&bits), Some(list));
    assert!(checklist::from_bits("0101").is_none(), "길이가 다르면 읽지 않는다");
    assert!(checklist::from_bits("0101010x").is_none(), "0/1 아닌 글자는 읽지 않는다");
}

// ---------- 세이브 (save) ----------

fn sample_state() -> GameState {
    let mut s = test_state();
    s.progress.day = 2;
    s.progress.verified = [true, false, true, false, false];
    s.progress.visited = [true, true, true, false, false];
    s.progress.hair_picked = [1, 0, 2, 0, 0];
    s.progress.hair_extra = [0, 1, 0, 2, 0];
    s.progress.checks[0] = [true, true, true, true, false, false, false, false];
    s.phone.shots.push(Shot {
        house: 2,
        clock: "09:15".to_string(),
    });
    s.clock_min = 600.5;
    s.player.x = 3.25;
    s.player.z = 5.5;
    s.player.yaw = 0.5;
    s.player.pitch = -0.25;
    s.scare.used = [true, false, true];
    // 1호 쓰레기 한 개를 집고 1호 얼룩 하나를 닦은 상태
    let t0 = s.home.trash[0];
    let s0 = s.home.stains[0];
    s.map.cells[t0.1][t0.0] = '.';
    s.map.cells[s0.1][s0.0] = '.';
    s
}

#[test]
fn save_round_trip_keeps_values() {
    let s = sample_state();
    let text = save::to_text(&s);
    let d = save::parse(&text).expect("세이브 읽기 실패");
    assert_eq!(d.day, 2);
    assert_eq!(d.verified, [true, false, true, false, false]);
    assert_eq!(d.visited, [true, true, true, false, false]);
    assert_eq!(d.hair_picked, [1, 0, 2, 0, 0]);
    assert_eq!(d.hair_extra, [0, 1, 0, 2, 0]);
    assert!(!d.paid);
    assert_eq!(d.loops, 0);
    assert_eq!(d.shots, vec![(2usize, "09:15".to_string())]);
    assert!((d.clock_min - 600.5).abs() < EPS, "clock_min");
    assert!((d.px - 3.25).abs() < EPS, "px");
    assert!((d.pz - 5.5).abs() < EPS, "pz");
    assert!((d.yaw - 0.5).abs() < EPS, "yaw");
    assert!((d.pitch + 0.25).abs() < EPS, "pitch");
    assert_eq!(d.scare_used, [true, false, true]);
    assert_eq!(d.door_open.len(), 25, "문 개수(복도 5 + 방 사이 20)");
    assert_eq!(d.checks[0], [true, true, true, true, false, false, false, false]);
    assert_eq!(d.gone, vec![s.home.trash[0]], "집어 간 쓰레기");
    assert_eq!(d.wiped, vec![s.home.stains[0]], "닦은 얼룩");
}

#[test]
fn save_empty_shots_round_trip() {
    let s = test_state();
    let text = save::to_text(&s);
    let d = save::parse(&text).expect("사진 없는 세이브 읽기 실패");
    assert!(d.shots.is_empty());
    assert!(d.gone.is_empty());
}

#[test]
fn save_parse_rejects_bad_version_day_and_missing_key() {
    let text = save::to_text(&test_state());
    assert!(save::parse(&text.replace(&format!("version={}", save::VERSION), "version=9")).is_err(), "버전 불일치");
    assert!(save::parse(&text.replace("day=1", "day=9")).is_err(), "날짜 범위 밖");
    assert!(save::parse(&text.replace("paid=0", "paid=2")).is_err(), "0/1 아닌 값");
    let no_day: String = text
        .lines()
        .filter(|l| !l.starts_with("day="))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(save::parse(&no_day).is_err(), "항목 누락");
}

#[test]
fn save_apply_rejects_coordinates_not_in_map() {
    let s = test_state();
    let text = save::to_text(&s).replace("gone=", "gone=1,1;");
    let d = save::parse(&text).expect("좌표 형식은 맞다");
    let mut target = test_state();
    assert!(save::apply(&mut target, &d).is_err(), "쓰레기 자리가 아니면 적용하지 않는다");
}

// ---------- 설정 (config) ----------

#[test]
fn config_missing_file_gives_defaults() {
    let p = temp_path("cfg_missing");
    let _ = std::fs::remove_file(&p);
    let c = config::load(path_str(&p));
    assert_eq!(c.width, 1280);
    assert_eq!(c.height, 720);
    assert_eq!(c.language, "en");
    assert!(c.retro);
    assert!(c.camera_shake);
    assert!(!c.headphone_seen);
    assert_eq!(c.map_path, "data/maps/house.txt");
}

#[test]
fn config_reads_values_and_skips_comments() {
    let p = temp_path("cfg_values");
    let body = "; 주석\nwidth=1920\nheight=1080\nlanguage=ko\nmouse_sensitivity=0.2\nfov=70\nmap=data/maps/house.txt\nretro=0\ncamera_shake=true\nheadphone_seen=1\nbad line\nunknown=5\n";
    std::fs::write(&p, body).expect("임시 파일 쓰기 실패");
    let c = config::load(path_str(&p));
    let _ = std::fs::remove_file(&p);
    assert_eq!(c.width, 1920);
    assert_eq!(c.height, 1080);
    assert_eq!(c.language, "ko");
    assert!((c.mouse_sensitivity - 0.2).abs() < EPS);
    assert!((c.fov - 70.0).abs() < EPS);
    assert!(!c.retro);
    assert!(c.camera_shake);
    assert!(c.headphone_seen);
}

#[test]
fn config_bad_numbers_keep_defaults() {
    let p = temp_path("cfg_bad");
    std::fs::write(&p, "width=abc\nheight=\n").expect("임시 파일 쓰기 실패");
    let c = config::load(path_str(&p));
    let _ = std::fs::remove_file(&p);
    assert_eq!(c.width, 1280);
    assert_eq!(c.height, 720);
}

#[test]
fn config_flag_accepts_1_and_true_only() {
    let p = temp_path("cfg_flag");
    std::fs::write(&p, "retro=yes\ncamera_shake=TRUE\nheadphone_seen=1\n").expect("임시 파일 쓰기 실패");
    let c = config::load(path_str(&p));
    let _ = std::fs::remove_file(&p);
    assert!(!c.retro, "yes는 꺼짐");
    assert!(c.camera_shake, "TRUE는 켜짐(대소문자 무관)");
    assert!(c.headphone_seen, "1은 켜짐");
}

#[test]
fn config_write_key_replaces_and_appends() {
    let p = temp_path("cfg_write");
    std::fs::write(&p, "; 머리말\nretro=1\n; retro=1 주석\nwidth=800\n").expect("임시 파일 쓰기 실패");
    let path = path_str(&p);
    config::write_key(path, "retro", "0").expect("retro 저장 실패");
    config::write_key(path, "fov", "70").expect("fov 추가 실패");
    let text = std::fs::read_to_string(&p).expect("임시 파일 읽기 실패");
    let c = config::load(path);
    let _ = std::fs::remove_file(&p);
    assert!(text.contains("; 머리말"), "머리말 주석 보존");
    assert!(text.contains("; retro=1 주석"), "주석 줄 보존");
    assert!(text.contains("retro=0"), "값이 바뀜");
    assert!(!text.contains("retro=1\n"), "옛 값 제거");
    assert!(text.contains("width=800"), "다른 줄 보존");
    assert_eq!(c.fov, 70.0, "없던 키는 끝에 추가");
    assert!(!c.retro);
}

// [실패 가능] settings.txt의 map= 값을 바꾸고 그 파일이 없으면 실패한다.
#[test]
fn config_real_settings_map_exists() {
    let c = config::load(config::PATH);
    assert!(
        Path::new(&c.map_path).exists(),
        "settings.txt의 map 경로가 없습니다: {}",
        c.map_path
    );
}

// ---------- 문구 키 (i18n) ----------

#[test]
fn i18n_en_and_ko_have_same_keys() {
    let en = i18n::parse_file(EN_PATH);
    let ko = i18n::parse_file(KO_PATH);
    assert!(!en.is_empty(), "en.txt를 읽지 못했습니다");
    let mut only_en: Vec<&str> = en
        .keys()
        .filter(|k| !ko.contains_key(*k))
        .map(|k| k.as_str())
        .collect();
    let mut only_ko: Vec<&str> = ko
        .keys()
        .filter(|k| !en.contains_key(*k))
        .map(|k| k.as_str())
        .collect();
    only_en.sort();
    only_ko.sort();
    assert!(only_en.is_empty(), "ko.txt에 없는 키: {only_en:?}");
    assert!(only_ko.is_empty(), "en.txt에 없는 키: {only_ko:?}");
}

// [실패 가능] 문자열 검색으로 모으므로 특이한 리터럴이 있으면 실패하거나 빠질 수 있다.
#[test]
fn i18n_every_code_key_exists_in_en() {
    let mut files: Vec<PathBuf> = Vec::new();
    collect_rs_files(Path::new("src"), &mut files);
    assert!(!files.is_empty(), "src 아래 .rs 파일을 찾지 못했습니다");
    let en = i18n::parse_file(EN_PATH);
    assert!(!en.is_empty(), "en.txt를 읽지 못했습니다");
    // v9: 연출 파라미터 이름(params.txt에 있는 이름)은 문구 키가 아니므로 뺀다
    let pnames = crate::cinema_params::parse(&std::fs::read_to_string(crate::cinema_params::PATH).unwrap_or_default());
    let mut missing: Vec<String> = Vec::new();
    for f in &files {
        let text = std::fs::read_to_string(f).expect("소스 읽기 실패");
        for key in key_literals(&text) {
            if !en.contains_key(&key) && !pnames.contains_key(&key) {
                missing.push(format!("{} : \"{}\"", f.display(), key));
            }
        }
    }
    missing.sort();
    missing.dedup();
    assert!(missing.is_empty(), "en.txt에 없는 키 목록:\n{}", missing.join("\n"));
}

#[test]
fn i18n_note_keys_for_all_houses_exist() {
    let en = i18n::parse_file(EN_PATH);
    for h in 1..=4 {
        for kind in ["water", "hair"] {
            let k = format!("house{h}.note.{kind}");
            assert!(en.contains_key(&k), "빠진 키: {k}");
        }
    }
    for kind in ["water", "hair"] {
        let k = format!("ending.note.{kind}");
        assert!(en.contains_key(&k), "빠진 키: {k}");
    }
    assert!(en.contains_key("ending.note.hall"), "빠진 키: ending.note.hall");
}

#[test]
fn i18n_checklist_keys_exist() {
    let en = i18n::parse_file(EN_PATH);
    for k in checklist::KEYS {
        assert!(en.contains_key(k), "빠진 체크리스트 키: {k}");
    }
    assert!(en.contains_key("chk.title"));
    assert!(en.contains_key("chk.need"));
}

#[test]
fn i18n_missing_key_shows_bracket_name() {
    let empty = i18n::Texts::new();
    assert_eq!(i18n::t(&empty, "x.y"), "[x.y]");
}

// ---------- 조명 (light) ----------

#[test]
fn light_cell_factor_stays_0_to_1_2() {
    let flickers = [0.0f32, 0.5, 1.0];
    let times = [0.0f32, 1.3, 7.7];
    let h2s = [-1.0f32, 0.0, 0.5];
    let players = [Player::new(3.0, 3.0), Player::new(20.0, 9.0)];
    for p in &players {
        for cy in 0..MAP_H {
            for cx in 0..MAP_W {
                let wx = cx as f32 * CELL + CELL * 0.5;
                let wz = cy as f32 * CELL + CELL * 0.5;
                for on in [true, false] {
                    for &fl in &flickers {
                        for &t in &times {
                            for &h in &h2s {
                                let f = light::cell_factor(p, cx, cy, wx, wz, on, fl, t, h);
                                assert!(
                                    (0.0..=1.2).contains(&f),
                                    "칸 ({cx},{cy}) 밝기 {f}가 범위(0~1.2)를 벗어남"
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn light_ambient_darker_toward_house4() {
    let a1 = light::ambient_for_house(1);
    let a2 = light::ambient_for_house(2);
    let a3 = light::ambient_for_house(3);
    let a4 = light::ambient_for_house(4);
    assert!(a1 > a2 && a2 > a3 && a3 > a4, "1호 > 2호 > 3호 > 4호");
}

// ---------- 폰, 점프스케어 ----------

#[test]
fn phone_clock_text_formats_hh_mm() {
    assert_eq!(phone::clock_text(9.0 * 60.0), "09:00");
    assert_eq!(phone::clock_text(0.0), "00:00");
    assert_eq!(phone::clock_text(1439.9), "23:59");
    assert_eq!(phone::clock_text(1440.0), "00:00", "하루가 지나면 감싼다");
    assert_eq!(phone::clock_text(-1.0), "23:59", "음수도 감싼다");
    assert_eq!(phone::clock_text(25.0 * 60.0 + 5.0), "01:05");
}

#[test]
fn scare_constants_are_fixed() {
    assert_eq!(scare::JUMP_COUNT, 3);
    assert_eq!(scare::MIRROR_CELL, (18, 2));
    let s = Scare::new();
    assert!(s.effect.is_none(), "처음에는 효과 없음");
    assert!(s.house2_t < 0.0, "2호 시간은 아직 없음(-1)");
    assert!(s.used.iter().all(|u| !u), "스케어는 아직 안 나옴");
    assert_eq!(s.shots_seen, 0);
}

// ---------- 장식 층 (decor) ----------

fn decor_text() -> String {
    std::fs::read_to_string(crate::decor::DATA_PATH).expect("장식 데이터 파일을 읽지 못했습니다")
}

#[test]
fn decor_data_file_parses_with_rooms_and_items() {
    let d = crate::decor::parse(&decor_text());
    assert_eq!(d.rooms.len(), 26, "방 개수: 1~5호 각 5개 + 복도 1개");
    assert!(d.items.len() > 100, "장식 항목 수가 너무 적습니다: {}", d.items.len());
}

#[test]
fn decor_every_item_line_has_known_kind() {
    // 모르는 종류는 파서가 버린다. 항목 줄 수와 파싱된 항목 수가 같아야 아무것도 빠지지 않은 것이다.
    let item_lines = decor_text()
        .lines()
        .map(|l| l.split(';').next().unwrap_or("").trim())
        .filter(|l| l.starts_with("item "))
        .count();
    let d = crate::decor::parse(&decor_text());
    assert_eq!(d.items.len(), item_lines, "알 수 없는 종류의 항목이 있습니다(data/decor/rooms.txt 확인)");
}

#[test]
fn decor_rooms_are_inside_map() {
    let m = real_map();
    let d = crate::decor::parse(&decor_text());
    for r in &d.rooms {
        assert!(r.x0 <= r.x1 && r.y0 <= r.y1, "방 범위가 뒤집혔습니다: x {}..{} y {}..{}", r.x0, r.x1, r.y0, r.y1);
        assert!(r.x1 < m.w && r.y1 < m.h, "방이 맵 밖: ({},{})~({},{})", r.x0, r.y0, r.x1, r.y1);
    }
}

#[test]
fn decor_items_are_inside_map() {
    let m = real_map();
    let d = crate::decor::parse(&decor_text());
    let (w, h) = (m.w as f32, m.h as f32);
    for it in &d.items {
        assert!(it.x >= 0.0 && it.x <= w, "{:?} x={} 맵 밖", it.kind, it.x);
        assert!(it.y >= 0.0 && it.y <= h, "{:?} y={} 맵 밖", it.kind, it.y);
    }
}

#[test]
fn decor_has_no_solid_items_in_v5() {
    // v5 맵에는 F 칸이 없으므로 solid=1 항목은 그려지지 않는다. 데이터에서는 모두 0이어야 한다.
    let d = crate::decor::parse(&decor_text());
    assert!(d.items.iter().all(|it| !it.solid), "solid=1 항목이 있습니다. 이 맵에는 F 칸이 없습니다");
}

#[test]
fn decor_clock_time_parsed_per_house() {
    let d = crate::decor::parse(&decor_text());
    let clocks: Vec<f32> = d
        .items
        .iter()
        .filter(|it| it.kind == crate::decor::Kind::Clock)
        .map(|it| it.tmin)
        .collect();
    assert_eq!(clocks.len(), 5, "집마다 시계 하나");
    assert!(clocks.iter().all(|t| *t >= 0.0 && *t < 1440.0), "시계 시각 범위");
}

#[test]
fn decor_source_has_no_key_like_literals() {
    // decor.rs의 문자열 리터럴 중 키 모양(접두 hud. 등)인 것이 없어야 i18n 검사에 걸리지 않는다.
    let text = std::fs::read_to_string("src/decor.rs").expect("decor.rs 읽기 실패");
    let keys = key_literals(&text);
    assert!(keys.is_empty(), "decor.rs에서 키 모양 리터럴이 나왔습니다: {keys:?}");
}



// tests.rs 에 덧붙이는 director 테스트 조각. 파일 맨 아래에 붙인다.
// 주의: 아래 include_str 경로는 src/tests.rs 기준(../data/director/events.txt).
#[cfg(test)]
mod director_tests {
    use crate::director::*;

    fn ctx(house: usize, day: usize, clock: f32, checks: u32) -> Ctx {
        Ctx { house, day, cell: None, clock_min: clock, checks }
    }

    #[test]
    fn parse_ok_line_and_comment() {
        let src = "# 주석 줄\n\nid=t_ok day=1 house=1 time=09:30-10:00 do=sfx:hall_hum;light:0.8:2\n";
        let (evs, errs) = load_text(src);
        assert!(errs.is_empty(), "오류 없어야 함: {:?}", errs);
        assert_eq!(evs.len(), 1);
        assert_eq!(evs[0].house, Some(1));
        assert_eq!(evs[0].time, Some((570.0, 600.0)));
        assert_eq!(evs[0].actions.len(), 2);
    }

    #[test]
    fn reject_unknown_condition_key() {
        assert!(parse_line("id=x weather=rain do=sfx:hall_hum").is_err());
    }

    #[test]
    fn reject_unknown_action() {
        assert!(parse_line("id=x do=explode:now").is_err());
    }

    #[test]
    fn reject_unknown_sfx_name() {
        assert!(parse_line("id=x do=sfx:scream_loud").is_err());
    }

    #[test]
    fn reject_bad_house_day_and_time() {
        assert!(parse_line("id=x house=9 do=sfx:hall_hum").is_err());
        assert!(parse_line("id=x day=0 do=sfx:hall_hum").is_err());
        assert!(parse_line("id=x time=10:00-09:00 do=sfx:hall_hum").is_err());
    }

    #[test]
    fn reject_light_out_of_range() {
        assert!(parse_line("id=x do=light:1.5:2").is_err());
    }

    #[test]
    fn bad_line_does_not_stop_others() {
        let src = "id=a do=sfx:hall_hum\nid=b bogus=1 do=sfx:hall_hum\nid=c do=sfx:drip_far\n";
        let (evs, errs) = load_text(src);
        assert_eq!(evs.len(), 2);
        assert_eq!(errs.len(), 1);
    }

    #[test]
    fn reject_duplicate_id() {
        let (evs, errs) = load_text("id=a do=sfx:hall_hum\nid=a do=sfx:drip_far\n");
        assert_eq!(evs.len(), 1);
        assert_eq!(errs.len(), 1);
    }

    #[test]
    fn same_event_never_fires_twice() {
        let (evs, _) = load_text("id=a day=1 do=sfx:hall_hum");
        let mut d = Director::new(evs);
        let c = ctx(1, 1, 600.0, 0);
        let mut out = Vec::new();
        assert_eq!(update(&mut d, &c, 0.0, &mut out), Some(0));
        assert_eq!(out.len(), 1);
        out.clear();
        d.cooldown = 0.0;
        assert_eq!(update(&mut d, &c, 0.0, &mut out), None);
        assert!(out.is_empty());
    }

    #[test]
    fn cooldown_blocks_next_event() {
        let (evs, _) = load_text("id=a do=sfx:hall_hum\nid=b do=sfx:drip_far");
        let mut d = Director::new(evs);
        let c = ctx(1, 1, 600.0, 0);
        let mut out = Vec::new();
        assert_eq!(update(&mut d, &c, 0.0, &mut out), Some(0));
        assert_eq!(update(&mut d, &c, 1.0, &mut out), None);
        assert_eq!(update(&mut d, &c, COOLDOWN_SEC, &mut out), Some(1));
    }

    #[test]
    fn flag_gate_and_set() {
        let (evs, _) = load_text("id=a do=flag:hair_seen\nid=b need=hair_seen do=sfx:pulse_low");
        let mut d = Director::new(evs);
        let c = ctx(1, 1, 600.0, 0);
        let mut out = Vec::new();
        assert_eq!(update(&mut d, &c, 0.0, &mut out), Some(0));
        assert!(out.is_empty(), "flag 동작은 out에 넣지 않는다");
        d.cooldown = 0.0;
        assert_eq!(update(&mut d, &c, 0.0, &mut out), Some(1));
    }

    #[test]
    fn checklist_condition() {
        let (evs, _) = load_text("id=a check=trash:1 do=sfx:hall_hum");
        let mut d = Director::new(evs);
        let mut out = Vec::new();
        assert_eq!(update(&mut d, &ctx(1, 1, 600.0, 0), 0.0, &mut out), None);
        assert_eq!(update(&mut d, &ctx(1, 1, 600.0, 1), 0.0, &mut out), Some(0));
    }

    #[test]
    fn fired_string_roundtrip() {
        let (evs, _) = load_text("id=a do=sfx:hall_hum\nid=b do=sfx:drip_far");
        let mut d = Director::new(evs);
        assert!(fired_from_string(&mut d, "10"));
        assert_eq!(fired_to_string(&d), "10");
        assert!(!fired_from_string(&mut d, "1"));
    }

    #[test]
    fn shipped_events_file_loads_with_12_or_more() {
        let src = include_str!("../data/director/events.txt");
        let (evs, errs) = load_text(src);
        assert!(errs.is_empty(), "events.txt 오류: {:?}", errs);
        assert!(evs.len() >= 12);
    }
}


// tests_days.rs: src/tests.rs 끝에 mod 줄로 넣는다. 날 파일과 맵 BFS를 검사한다.
#[cfg(test)]
mod days_tests {
    use crate::days;
    use crate::map;

    const BASE: &str = "data/maps/house.txt";

    // 칸이 바닥이나 소품인지: 벽과 막힌 칸이 아니면 통과
    fn walkable(c: char) -> bool {
        !matches!(c, '#' | 'W' | 'F' | 'k' | 'b' | 'm')
    }

    // 시작칸에서 걸을 수 있는 칸 수와 전체 칸 수
    fn reach(m: &map::Map, locked: &[(usize, usize)]) -> (Vec<(usize, usize)>, usize) {
        let (sx, sy) = map::cell_of(m.spawn.0, m.spawn.1).unwrap();
        let mut seen = vec![vec![false; m.w]; m.h];
        let mut q = vec![(sx, sy)];
        seen[sy][sx] = true;
        let mut got = Vec::new();
        while let Some((x, y)) = q.pop() {
            got.push((x, y));
            let nb = [(x + 1, y), (x.wrapping_sub(1), y), (x, y + 1), (x, y.wrapping_sub(1))];
            for (nx, ny) in nb {
                if nx < m.w && ny < m.h && !seen[ny][nx] && walkable(m.cells[ny][nx]) && !locked.contains(&(nx, ny)) {
                    seen[ny][nx] = true;
                    q.push((nx, ny));
                }
            }
        }
        let total = m.cells.iter().flatten().filter(|&&c| walkable(c)).count();
        (got, total)
    }

    #[test]
    fn all_day_files_parse() {
        for n in 1..=5 {
            let d = days::load_day(n).expect("날 파일 읽기 실패");
            assert_eq!(d.day, n);
        }
    }

    #[test]
    fn changes_inside_map_and_on_floor_or_prop() {
        for n in 1..=5 {
            let (m, d) = days::build_day_map(BASE, n).expect("적용 실패");
            for s in &d.sets {
                assert!(s.x < m.w && s.y < m.h, "맵 밖 칸 {n}일차");
            }
            days::check(&m, &d).expect("검사 실패");
        }
    }

    #[test]
    fn every_day_map_is_reachable() {
        // 손 계산: 4일차 걷기 칸 260, 닿은 칸 232, 닿지 않음 28 = 잠긴 복도 문(36,7) 1 + 5호 안 27칸.
        // 3일차는 잠긴 방 문(19,4) 하나만 닿지 않는다. 1, 2, 5일차는 모두 닿는다.
        for n in 1..=5 {
            let (m, d) = days::build_day_map(BASE, n).expect("적용 실패");
            let locked: Vec<(usize, usize)> = d.locks.iter().filter(|l| l.2).map(|l| (l.0, l.1)).collect();
            let (got, total) = reach(&m, &locked);
            let expect_miss = match n {
                3 => 1,
                4 => 28,
                _ => 0,
            };
            assert_eq!(total - got.len(), expect_miss, "{n}일차 닿지 못하는 칸 수");
        }
    }

    #[test]
    fn parse_rejects_bad_symbol() {
        assert!(days::parse("day 1\nset 1 1 D\n").is_err());
    }
}



// v8 연결 테스트. tests.rs 맨 아래에 붙여 쓴다(이 파일에는 use 줄을 두지 않는다. 중복 import 오류를 피하려고 전체 경로를 쓴다).

#[test]
fn wiring_every_director_sound_name_is_mapped() {
    for name in crate::director::SFX_NAMES.iter() {
        assert!(
            crate::director_fx::MAPPED_SFX.contains(name),
            "연출 소리 이름이 연결되지 않음: {name}"
        );
    }
    assert_eq!(crate::director_fx::MAPPED_SFX.len(), crate::director::SFX_NAMES.len());
}

#[test]
fn wiring_silence_curve_fades_down_holds_and_returns() {
    use crate::audio::spatial::silence_progress;
    // 시작 0, 중간은 0과 1 사이, 무음 구간은 1
    assert_eq!(silence_progress(0.0, 3.0), Some(0.0));
    let mid = silence_progress(0.4, 3.0).unwrap();
    assert!(mid > 0.0 && mid < 1.0);
    assert_eq!(silence_progress(2.0, 3.0), Some(1.0));
    // 복귀 구간은 줄어든다
    let back = silence_progress(0.8 + 3.0 + 0.4, 3.0).unwrap();
    assert!(back > 0.0 && back < 1.0);
    // 끝나면 None
    assert_eq!(silence_progress(0.8 + 3.0 + 0.8, 3.0), None);
    assert_eq!(silence_progress(-0.1, 3.0), None);
}

#[test]
fn wiring_silence_hold_is_longer_after_payment() {
    assert!(crate::director_fx::silence_hold(true) > crate::director_fx::silence_hold(false));
    assert!(crate::director_fx::silence_hold(true) <= 10.0);
    assert!(crate::director_fx::silence_hold(false) >= 2.0 && crate::director_fx::silence_hold(false) <= 4.0);
}

#[test]
fn wiring_floor_is_concrete_in_hall_and_wood_in_house() {
    use crate::audio::sfxgen::Surface;
    assert_eq!(crate::director_fx::floor_of(false), Surface::Concrete);
    assert_eq!(crate::director_fx::floor_of(true), Surface::Wood);
}

#[test]
fn wiring_shake_only_for_shake_effect() {
    use crate::director::ScreenFx;
    let none = crate::director_fx::shake_extra(None, 1.0);
    assert_eq!(none.yaw, 0.0);
    let flash = crate::director_fx::shake_extra(Some((ScreenFx::Flash, 0.2)), 1.0);
    assert_eq!(flash.yaw, 0.0);
    let shake = crate::director_fx::shake_extra(Some((ScreenFx::Shake, 0.4)), 0.01);
    assert!(shake.yaw.abs() <= 0.012 + 1e-6);
}

#[test]
fn wiring_access_scare_scale_and_light() {
    use crate::access::{self, Access};
    assert_eq!(Access::from_config(false, false).scare_scale(), 1.0);
    assert_eq!(Access::from_config(true, false).scare_scale(), access::SCARE_REDUCED);
    // 깜빡임 줄이기: 배수 0은 0.5가 된다. 옵션이 꺼지면 그대로다.
    assert_eq!(access::light_mul(0.0, true), 0.5);
    assert_eq!(access::light_mul(0.6, false), 0.6);
    assert!((access::light_mul(0.6, true) - 0.8).abs() < 1e-6);
    assert!(!access::flicker_sound(0.6, true));
    assert!(access::flicker_sound(0.6, false));
    assert!(!access::flicker_sound(0.9, false));
}

#[test]
fn wiring_config_reads_accessibility_flags() {
    let path = std::env::temp_dir().join("wiring_cfg_test.txt");
    std::fs::write(&path, "reduce_scare=1\nreduce_flicker=true\n").unwrap();
    let c = crate::config::load(path.to_str().unwrap());
    assert!(c.reduce_scare);
    assert!(c.reduce_flicker);
    let _ = std::fs::remove_file(&path);
    let d = crate::config::load("no_such_file_wiring.txt");
    assert!(!d.reduce_scare && !d.reduce_flicker);
}

// ---------- v9: 카메라 연출 (cinema) ----------
// 연출 테스트 조각. src/tests.rs 안에서 mod 줄로 넣는다(연결 줄 목록 참고).
// 컴파일은 이 환경에서 확인하지 못했다(cargo 없음).


#[test]
fn easing_stays_between_zero_and_one() {
    for i in -20..=120 {
        let t = i as f32 / 100.0; // -0.2 ~ 1.2 를 모두 본다
        let e = ease_in_out(t);
        assert!((0.0..=1.0).contains(&e), "ease_in_out({t}) = {e}");
        let b = bell(t);
        assert!((0.0..=1.0 + 1e-6).contains(&b), "bell({t}) = {b}");
    }
    assert_eq!(ease_in_out(0.0), 0.0);
    assert_eq!(ease_in_out(1.0), 1.0);
}

#[test]
fn ease_is_nan_safe() {
    let e = ease_in_out(f32::NAN);
    assert!((0.0..=1.0).contains(&e));
}

#[test]
fn params_parse_names_and_skip_bad_lines() {
    let text = "; 주석\nmotion.breath_period = 4.2\n# 주석2\nbad line\n=5\nx=abc\nfov.dizzy_amp=0.6\n";
    let p = Params::from_text(text);
    assert!((p.get("motion.breath_period", 0.0) - 4.2).abs() < 1e-6);
    assert!((p.get("fov.dizzy_amp", 0.0) - 0.6).abs() < 1e-6);
    assert_eq!(p.get("x", 7.0), 7.0, "잘못된 값은 기본값");
    assert_eq!(p.get("없는이름", 3.0), 3.0);
}

#[test]
fn params_file_contains_all_names_used_in_code() {
    // data/cinema/params.txt 를 실제로 읽어 주요 이름이 있는지 확인한다
    let p = Params::load(cinema_params::PATH);
    let text = std::fs::read_to_string(cinema_params::PATH).unwrap_or_default();
    for name in ["access.reduce_scale", "motion.breath_period", "gaze.door_bow", "glance.in_s", concat!("phone", ".look_down")] {
        assert!(text.contains(name), "params.txt에 {name} 없음");
    }
    let _ = p;
}

#[test]
fn reduce_motion_zero_gives_no_shake() {
    let p = Params::from_text("access.reduce_scale=0\n");
    let mul = cinema_params::motion_mul(&p, true);
    assert_eq!(mul, 0.0);
    let s: Shake = cinema_motion::extra(1.0, 1.0, 5.0, 1.0, 2.0, &p, mul);
    assert_eq!(s.lift, 0.0);
    assert_eq!(s.yaw, 0.0);
    assert_eq!(s.pitch, 0.0);
    assert_eq!(s.roll, 0.0);
}

#[test]
fn motion_off_means_mul_one() {
    let p = Params::from_text("");
    assert_eq!(cinema_params::motion_mul(&p, false), 1.0);
}

// ---------- v9: 장면 시퀀스 (sequence) ----------
// 시퀀스 테스트 조각. cargo test 에서 실행한다. 창과 소리 장치를 열지 않는다.
// 컴파일 확인 안 됨. main.rs에 #[cfg(test)] mod tests_sequence; 를 넣어야 한다.

#[test]
fn parse_small_ok() {
    let s = sequence::parse("t", "seq t skip=1\nstep black secs=1.0\nstep wait secs=2.0\n").unwrap();
    assert_eq!(s.steps.len(), 2);
    assert!(s.skip);
    assert_eq!(s.steps[0].kind, Kind::Black);
}

#[test]
fn unknown_step_rejected() {
    assert!(sequence::parse("t", "seq t\nstep jump secs=1.0\n").is_err());
}

#[test]
fn unknown_sound_gaze_sub_rejected() {
    assert!(sequence::parse("t", "seq t\nstep sound secs=1 sound=boom\n").is_err());
    assert!(sequence::parse("t", "seq t\nstep wait secs=1 gaze=nowhere_xyz\n").is_err());
    assert!(sequence::parse("t", "seq t\nstep caption secs=1 sub=bad.key\n").is_err());
}

#[test]
fn bad_time_and_missing_fields_rejected() {
    assert!(sequence::parse("t", "seq t\nstep wait secs=0\n").is_err());
    assert!(sequence::parse("t", "seq t\nstep wait secs=31\n").is_err());
    assert!(sequence::parse("t", "seq t\nstep lock secs=3.5\n").is_err());
    assert!(sequence::parse("t", "seq t\nstep caption secs=1\n").is_err());
    assert!(sequence::parse("t", "seq t\nstep sound secs=1\n").is_err());
    assert!(sequence::parse("t", "seq t\n").is_err());
}

#[test]
fn all_data_files_parse() {
    assert!(sequence::opening().is_ok());
    assert!(sequence::day_end().is_ok());
    assert!(sequence::settle().is_ok());
    assert!(sequence::ending_cut().is_ok());
}

#[test]
fn total_seconds_match_timetable() {
    let eps = 0.01;
    let o = sequence::total_secs(&sequence::opening().unwrap());
    let d = sequence::total_secs(&sequence::day_end().unwrap());
    let s = sequence::total_secs(&sequence::settle().unwrap());
    let e = sequence::total_secs(&sequence::ending_cut().unwrap());
    assert!((o - 9.0).abs() < eps, "opening {o}");
    assert!((d - 6.5).abs() < eps, "day_end {d}");
    assert!((s - 19.0).abs() < eps, "settle {s}");
    assert!((e - 22.0).abs() < eps, "ending {e}");
}

#[test]
fn skip_only_when_allowed() {
    let mut open = sequence::start(sequence::opening().unwrap());
    assert!(sequence::skip(&mut open));
    assert!(open.done);
    let mut end = sequence::start(sequence::ending_cut().unwrap());
    assert!(!sequence::skip(&mut end));
    assert!(!end.done);
}

#[test]
fn tick_moves_to_next_step() {
    let mut r = sequence::start(sequence::opening().unwrap());
    sequence::tick(&mut r, 0.6); // 첫 단계 암전
    assert_eq!(r.idx, 1);
}

#[test]
fn lock_step_locks_input() {
    // v12_first: 오프닝 단계를 바꿔도 불변식은 같다. 첫 lock 단계의 시작 시각 전에는 잠기지 않고, 그 시각에 잠긴다.
    let seq = sequence::opening().unwrap();
    let mut at = 0.0f32;
    let mut lock_at = None;
    for st in &seq.steps {
        if st.kind == sequence::Kind::Lock {
            lock_at = Some(at);
            break;
        }
        at += st.secs;
    }
    let lock_at = lock_at.expect("오프닝에 lock 단계가 있어야 한다");
    let mut r = sequence::start(seq);
    sequence::tick(&mut r, lock_at - 0.5);
    assert!(!sequence::input_locked(&r), "lock 전에는 잠기지 않는다");
    sequence::tick(&mut r, 0.6);
    assert!(sequence::input_locked(&r));
}

#[test]
fn dark_level_fades_out_then_stays_black() {
    let mut r = sequence::start(sequence::day_end().unwrap());
    assert!(sequence::dark_level(&r) < 0.01);
    sequence::tick(&mut r, 0.7); // fade_out 절반
    assert!((sequence::dark_level(&r) - 0.5).abs() < 0.01);
    sequence::tick(&mut r, 3.0);
    let mut e = sequence::start(sequence::ending_cut().unwrap());
    sequence::tick(&mut e, 22.5);
    assert!(e.done);
    assert!((sequence::dark_level(&e) - 1.0).abs() < 0.01);
}

// v9 엔딩 테스트 조각
mod ending_add_tests {
    // v9 ending 테스트 조각. tests.rs에 옮겨 붙인다(tests.rs는 직접 고치지 않는다).
    use crate::ending;
    use crate::progress::{silence_extra_secs, water_level_extra, Progress};

    #[test]
    fn water_extra_applies_from_loop_four() {
        let (list, _) = ending::load_text(ending::DATA);
        assert_eq!(ending::water_extra(&list, 3), 0);
        assert_eq!(ending::water_extra(&list, 4), 1);
    }

    #[test]
    fn silence_extra_grows_with_loops() {
        let all = ending::all();
        assert_eq!(ending::silence_extra(all, 2), 0.0);
        assert_eq!(ending::silence_extra(all, 3), 1.0);
        assert_eq!(ending::silence_extra(all, 4), 3.0);
    }

    #[test]
    fn progress_extras_follow_loop_count() {
        let mut p = Progress::new();
        assert_eq!(water_level_extra(&p), 0.0);
        assert_eq!(silence_extra_secs(&p), 0.0);
        p.loops = 4;
        assert_eq!(water_level_extra(&p), 0.25);
        assert_eq!(silence_extra_secs(&p), 3.0);
    }

    #[test]
    fn fifth_house_regular_stain_is_wipeable() {
        assert!(!crate::ending::wipe_blocked(5));
        for h in 1..=4 {
            assert!(!crate::ending::wipe_blocked(h));
        }
    }

    #[test]
    fn ending_events_parse() {
        let ev = include_str!("../data/director/events.txt");
        let (list, errs) = crate::director::load_text(ev);
        assert!(errs.is_empty(), "오류: {errs:?}");
        assert!(list.iter().any(|e| e.id == "d3_tv_far"));
        assert!(list.iter().any(|e| e.id == "d4_tv_far"));
        assert!(list.iter().any(|e| e.id == "d5_end_front_silence"));
    }

    #[test]
    fn ending_add_keys_match_in_both_languages() {
        let en = include_str!("../data/lang/en_ending_add.txt");
        let ko = include_str!("../data/lang/ko_ending_add.txt");
        let keys = |t: &str| -> Vec<String> {
            t.lines().filter(|l| !l.starts_with(';') && l.contains('='))
                .map(|l| l.split('=').next().unwrap().to_string()).collect()
        };
        assert_eq!(keys(en), keys(ko));
    }

}

// tests.rs 맨 아래에 붙이는 불변식 테스트 조각. 중첩 mod 안에 둔다.
// 컴파일 확인 안 됨. 'quality_' 접두사로 기존 이름과 겹치지 않게 했다.
#[cfg(test)]
mod quality_cleanup {
    use std::collections::BTreeSet;
    use std::path::{Path, PathBuf};

    fn root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    }

    fn read(p: &Path) -> String {
        std::fs::read_to_string(p).unwrap_or_default()
    }

    // src 아래의 모든 .rs 파일을 모은다.
    fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
        if let Ok(rd) = std::fs::read_dir(dir) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    rs_files(&p, out);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    out.push(p);
                }
            }
        }
    }

    // 파일 안의 키=값 줄에서 키만 모은다(# 주석과 빈 줄은 뺀다).
    fn keys_of(text: &str) -> BTreeSet<String> {
        text.lines()
            .filter(|l| !l.trim_start().starts_with('#') && l.contains('='))
            .filter_map(|l| l.split_once('=').map(|(k, _)| k.trim().to_string()))
            .filter(|k| !k.is_empty())
            .collect()
    }

    // 소스의 한 줄에 여러 매크로가 있어도 전부 확인한다. // 뒤의 예시는 검사하지 않는다.
    fn include_paths(src: &str) -> impl Iterator<Item = &str> {
        src.lines().flat_map(|line| {
            let code = line.split_once("//").map_or(line, |(code, _)| code);
            code.split("include_str!(\"").skip(1)
                .filter_map(|tail| tail.split_once('"').map(|(path, _)| path))
        })
    }

    #[test]
    fn include_paths_ignore_examples_and_keep_real_includes() {
        let src = "include_str!(\"first\"), include_str!(\"second\") // include_str!(\"...\")";
        assert_eq!(include_paths(src).collect::<Vec<_>>(), ["first", "second"]);
    }

    #[test]
    fn quality_every_include_str_target_exists() {
        let mut files = Vec::new();
        rs_files(&root().join("src"), &mut files);
        let mut missing = Vec::new();
        for f in &files {
            let text = read(f);
            let dir = f.parent().unwrap_or(Path::new("."));
            for rel in include_paths(&text) {
                if !dir.join(rel).is_file() {
                    missing.push(format!("{} -> {}", f.display(), rel));
                }
            }
        }
        assert!(missing.is_empty(), "없는 data 파일 참조: {missing:?}");
    }

    // main.rs의 모든 mod 선언에는 대응하는 파일(xxx.rs 또는 xxx/mod.rs)이 있어야 한다.
    #[test]
    fn quality_every_mod_declaration_has_a_file() {
        let main = read(&root().join("src/main.rs"));
        let src = root().join("src");
        let mut missing = Vec::new();
        for line in main.lines() {
            let t = line.trim_start();
            if let Some(rest) = t.strip_prefix("mod ") {
                let name: String = rest
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                if name.is_empty() {
                    continue;
                }
                let ok = src.join(format!("{name}.rs")).exists()
                    || src.join(&name).join("mod.rs").exists();
                if !ok {
                    missing.push(name);
                }
            }
        }
        assert!(missing.is_empty(), "파일 없는 mod 선언: {missing:?}");
    }

    // 영어와 한국어 문구 키 집합이 같아야 한다. [실패 가능] 새 키를 한쪽만 넣었을 때 깨진다.
    #[test]
    fn quality_en_and_ko_keys_match() {
        let en = keys_of(&read(&root().join("data/lang/en.txt")));
        let ko = keys_of(&read(&root().join("data/lang/ko.txt")));
        let only_en: Vec<_> = en.difference(&ko).cloned().collect();
        let only_ko: Vec<_> = ko.difference(&en).cloned().collect();
        assert!(only_en.is_empty(), "한국어에 없는 키: {only_en:?}");
        assert!(only_ko.is_empty(), "영어에 없는 키: {only_ko:?}");
    }

    // 크래시 기록 글에 메시지와 위치가 들어가는지.
    #[test]
    fn quality_crash_report_contains_message_and_location() {
        let r = crate::crashlog::format_report("boom", "a.rs:1", "bt", 5);
        assert!(r.contains("boom"));
        assert!(r.contains("a.rs:1"));
        assert!(crate::crashlog::crash_path().ends_with(crate::crashlog::CRASH_FILE));
    }
}

// 테스트 조각: src/tests.rs 안의 mod tests 안쪽에 붙인다(hooks 참고). 모든 use는 crate:: 전체 경로다.
#[cfg(test)]
mod achievements_progress_tests {
    use crate::achieve::{self, Snap};
    use crate::phone_log::{self, LogRow};
    use crate::stats::{self, Stats};

    fn base() -> Snap {
        Snap {
            verified_house1: false,
            paid: false,
            day: 1,
            wipe_attempts: 0,
            mirror_scare: false,
            empty_shot: false,
            hair_left_1_4: 99,
            loops: 0,
            in_house5: false,
        }
    }

    #[test]
    fn ach_nothing_at_start() {
        assert!(achieve::check(&base()).is_empty());
    }

    #[test]
    fn ach_day3_and_wipe() {
        let mut s = base();
        s.day = 3;
        s.wipe_attempts = 2;
        let got = achieve::check(&s);
        assert!(got.contains(&"ACH_DAY_3"));
        assert!(got.contains(&"ACH_WIPE_STOP"));
        assert_eq!(got.len(), 2);
    }

    #[test]
    fn ach_hair_all_only_at_zero() {
        let mut s = base();
        s.hair_left_1_4 = 1;
        assert!(!achieve::check(&s).contains(&"ACH_HAIR_ALL"));
        s.hair_left_1_4 = 0;
        assert!(achieve::check(&s).contains(&"ACH_HAIR_ALL"));
    }

    #[test]
    fn ach_loop3_needs_three() {
        let mut s = base();
        s.loops = 2;
        assert!(!achieve::check(&s).contains(&"ACH_LOOP_3"));
        s.loops = 3;
        assert!(achieve::check(&s).contains(&"ACH_LOOP_3"));
    }

    #[test]
    fn ach_all_nine_reachable() {
        let s = Snap {
            verified_house1: true,
            paid: true,
            day: 5,
            wipe_attempts: 9,
            mirror_scare: true,
            empty_shot: true,
            hair_left_1_4: 0,
            loops: 3,
            in_house5: true,
        };
        assert_eq!(achieve::check(&s).len(), 9);
    }

    #[test]
    fn ach_apply_dedupes() {
        let mut saved: Vec<String> = Vec::new();
        let first = achieve::apply(&mut saved, &["ACH_PAID", "NOPE"]);
        assert_eq!(first, vec!["ACH_PAID".to_string()]);
        let second = achieve::apply(&mut saved, &["ACH_PAID"]);
        assert!(second.is_empty());
        assert_eq!(achieve::count(&saved), 1);
    }

    #[test]
    fn ach_file_roundtrip() {
        let v = vec!["ACH_MIRROR".to_string(), "ACH_FIFTH_DOOR".to_string()];
        let text = achieve::to_text(&v);
        let back = achieve::parse(&text);
        assert_eq!(back.len(), 2);
        assert!(back.iter().any(|x| x.as_str() == "ACH_MIRROR"));
        assert_eq!(text.lines().filter(|l| l.contains('=')).count(), 9);
    }

    #[test]
    fn ach_parse_drops_unknown_and_zero() {
        let back = achieve::parse("; 설명\nACH_PAID=1\nACH_DAY_3=0\nBAD_ID=1\n");
        assert_eq!(back, vec!["ACH_PAID".to_string()]);
    }

    #[test]
    fn stats_walk_counts_steps() {
        let mut st = stats::new();
        stats::add_walk(&mut st, 0.7 * 3.0 + 0.1);
        assert_eq!(st.steps, 3);
        stats::add_pos(&mut st, 0.0, 0.0);
        stats::add_pos(&mut st, 50.0, 0.0);
        assert_eq!(st.steps, 3);
    }

    #[test]
    fn stats_play_ignores_huge_dt() {
        let mut st = stats::new();
        stats::add_play(&mut st, 0.5);
        stats::add_play(&mut st, 60.0);
        assert!((st.play_secs - 0.5).abs() < 0.001);
    }

    #[test]
    fn stats_text_roundtrip() {
        let mut st = stats::new();
        st.steps = 12;
        st.photos = 4;
        st.loops = 2;
        st.houses_cleaned = 3;
        let back = stats::parse_text(&stats::to_text(&st));
        assert_eq!(back.steps, 12);
        assert_eq!(back.photos, 4);
        assert_eq!(back.loops, 2);
        assert_eq!(back.houses_cleaned, 3);
    }

    #[test]
    fn log_rows_and_end_choice() {
        let mut st: Stats = stats::new();
        st.houses_cleaned = 2;
        let rows: Vec<LogRow> = phone_log::rows(&st);
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[3].value, 3);
        assert!(phone_log::choice_keys(3).is_empty());
        assert_eq!(phone_log::choice_keys(4).len(), 2);
    }
}

// 세트피스 테스트 조각. tests.rs 안의 mod 블록 안에 붙인다. use는 전체 경로(crate::...)만 쓴다.
// 컴파일 확인 안 됨. Engine과 Fire에는 Debug와 PartialEq가 있으므로 assert_eq를 쓸 수 있다.
mod setpiece_tests {
    use crate::setpiece::{self, Ctx, Fire, Lag};
    use crate::state_props;

    fn ctx(house: usize, day: usize, cell: Option<(usize, usize)>, clock: f32, loops: u32) -> Ctx {
        Ctx { house, day, cell, clock_min: clock, loops }
    }

    #[test]
    fn setpiece_data_loads_without_errors() {
        let (events, errs) = crate::setpiece::load_text(crate::setpiece::DATA_TEXT);
        assert!(errs.is_empty(), "세트피스 데이터 오류: {:?}", errs);
        assert!(events.len() >= 15);
    }

    #[test]
    fn every_seq_name_has_text() {
        for name in crate::setpiece::SEQ_NAMES.iter() {
            assert!(crate::setpiece::seq_text(name).is_some(), "글 없음: {}", name);
        }
    }

    #[test]
    fn b1_fires_once_in_zone_on_day_3() {
        let (events, _) = crate::setpiece::load_text(crate::setpiece::DATA_TEXT);
        let mut e = setpiece::new(events);
        let c = ctx(3, 3, Some((20, 2)), 900.0, 0);
        let first = setpiece::update(&mut e, &c, 0.1, false);
        assert_eq!(first, Some(Fire::Seq("sp_b1_flood".to_string())));
        // 쿨다운 동안과 발동 뒤에는 같은 것이 다시 나오지 않는다
        let again = setpiece::update(&mut e, &c, 100.0, false);
        assert!(again != Some(Fire::Seq("sp_b1_flood".to_string())));
    }

    #[test]
    fn b1_not_in_wrong_cell() {
        let (events, _) = crate::setpiece::load_text(crate::setpiece::DATA_TEXT);
        let mut e = setpiece::new(events);
        let c = ctx(3, 3, Some((4, 7)), 900.0, 0);
        assert_eq!(setpiece::update(&mut e, &c, 0.1, false), None);
    }

    #[test]
    fn b5_comes_after_b2() {
        let (events, _) = crate::setpiece::load_text(crate::setpiece::DATA_TEXT);
        let mut e = setpiece::new(events);
        let c = ctx(0, 5, Some((25, 9)), 600.0, 0);
        let mut b2_at: Option<usize> = None;
        let mut b5_at: Option<usize> = None;
        for k in 0..40 {
            if let Some(Fire::Seq(name)) = setpiece::update(&mut e, &c, 30.0, false) {
                if name == "sp_b2_hall_stretch" { b2_at = Some(k); }
                if name == "sp_b5_phone_lag" { b5_at = Some(k); }
            }
        }
        assert!(b2_at.is_some(), "B2가 안 나옴");
        assert!(b5_at.is_some(), "B5가 안 나옴");
        assert!(b2_at < b5_at, "B5는 B2 뒤에 나와야 함");
    }

    #[test]
    fn busy_blocks_new_setpiece() {
        let (events, _) = crate::setpiece::load_text(crate::setpiece::DATA_TEXT);
        let mut e = setpiece::new(events);
        let c = ctx(3, 3, Some((20, 2)), 900.0, 0);
        assert_eq!(setpiece::update(&mut e, &c, 0.1, true), None);
    }

    #[test]
    fn fired_record_roundtrip() {
        let (events, _) = crate::setpiece::load_text(crate::setpiece::DATA_TEXT);
        let mut e = setpiece::new(events);
        e.fired[0] = true;
        let text = setpiece::fired_to_string(&e);
        let (events2, _) = crate::setpiece::load_text(crate::setpiece::DATA_TEXT);
        let mut e2 = setpiece::new(events2);
        assert!(setpiece::fired_from_string(&mut e2, &text));
        assert_eq!(e2.fired, e.fired);
        assert!(!setpiece::fired_from_string(&mut e2, "01"));
    }

    #[test]
    fn fo2_gets_its_time_window_without_reordering_saved_events() {
        let (events, errors) = setpiece::load_text(&format!(
            "id=original day=2 house=2 time=10:00-12:00 do=state:water_nudge\n{}",
            include_str!("../data/director/events_fo2.txt")
        ));
        assert!(errors.is_empty(), "{errors:?}");
        let mut e = setpiece::new(events);
        let during = ctx(2, 2, Some((12, 6)), 670.0, 0);
        assert_eq!(setpiece::update(&mut e, &during, 0.1, false), Some(Fire::Seq(setpiece::WATER_WATCH.into())));
        assert_eq!(setpiece::fired_to_string(&e), "001");
        assert!(setpiece::fired_from_string(&mut e, "1"));
        assert_eq!(setpiece::fired_to_string(&e), "100");
        let after = ctx(2, 2, Some((12, 6)), 690.0, 0);
        assert_eq!(setpiece::update(&mut e, &after, 30.0, false), None);
    }

    #[test]
    fn lag_returns_old_value() {
        let mut l: Lag<f32> = Lag::new(0.4);
        l.push(0.0, 1.0);
        l.push(0.2, 2.0);
        l.push(0.5, 3.0);
        assert_eq!(l.at(0.5), Some(1.0)); // 0.5 - 0.4 = 0.1 이전의 마지막 값
    }

    #[test]
    fn water_level_bounds() {
        assert!((setpiece::water_level(0.0, 10.0) - 0.0).abs() < 1e-6);
        assert!((setpiece::water_level(10.0, 10.0) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn clock_back_only_during_b8() {
        assert!((setpiece::clock_shown(600.0, true) - 597.0).abs() < 1e-4);
        assert!((setpiece::clock_shown(600.0, false) - 600.0).abs() < 1e-4);
        assert_eq!(setpiece::clock_text(600.0), "10:00");
    }

    #[test]
    fn silhouette_hidden_when_close() {
        assert_eq!(setpiece::silhouette_alpha(1.0, 100.0), 0.0);
        assert!(setpiece::silhouette_alpha(5.0, 100.0) > 0.0);
    }

    #[test]
    fn sound_samples_exist_and_are_finite() {
        for name in ["water_rise", "hall_stretch", "doors_sync", "mirror_step", "hair_fall"] {
            let s = setpiece::synth(name).expect("소리 없음");
            assert!(!s.is_empty());
            assert!(s.iter().all(|v| v.is_finite()));
        }
        assert!(setpiece::synth("no_such_sound").is_none());
    }

    #[test]
    fn state_props_apply_once_and_roundtrip() {
        let mut p = state_props::Props::new();
        assert!(state_props::apply(&mut p, 2, "water_nudge"));
        assert!(!state_props::apply(&mut p, 2, "water_nudge"));
        assert!((state_props::water_value(&p, 2, 0.5) - 0.55).abs() < 1e-4);
        let text = state_props::to_text(&p);
        let back = state_props::from_text(&text);
        assert_eq!(back.bits, p.bits);
        assert_eq!(state_props::hair_cell(&p, 1), (5, 4));
    }
}


// 맵 전환 테스트 조각(world_maps). 중첩 mod 안에 넣는다.
// 컴파일 확인 안 됨. 새 맵 세 개가 시작 칸에서 모두 도달되는지 BFS로 본다.
mod world_maps_tests {
    use crate::map;
    use crate::world::{self, MapId};

    // 막힘 칸 판정은 map.rs의 is_solid_char와 같다. 문(D, I)과 전환 칸(E, T)은 막히지 않는다.
    fn reach_count(path: &str) -> (usize, usize) {
        let m = map::load(path).unwrap_or_else(|e| panic!("맵 로드 실패: {e}"));
        let mut start = (0usize, 0usize);
        let mut walk = 0usize;
        for (y, row) in m.cells.iter().enumerate() {
            for (x, &c) in row.iter().enumerate() {
                if c == 'S' {
                    start = (x, y);
                }
                if !map::is_solid_char(c) {
                    walk += 1;
                }
            }
        }
        let mut seen = vec![vec![false; m.w]; m.h];
        let mut stack = vec![start];
        seen[start.1][start.0] = true;
        let mut n = 0usize;
        while let Some((x, y)) = stack.pop() {
            n += 1;
            let cand = [
                (x as i32 + 1, y as i32),
                (x as i32 - 1, y as i32),
                (x as i32, y as i32 + 1),
                (x as i32, y as i32 - 1),
            ];
            for (nx, ny) in cand {
                let c = map::cell_char(&m, nx, ny);
                if nx < 0 || ny < 0 || (nx as usize) >= m.w || (ny as usize) >= m.h {
                    continue;
                }
                let (ux, uy) = (nx as usize, ny as usize);
                if map::is_solid_char(c) || seen[uy][ux] {
                    continue;
                }
                seen[uy][ux] = true;
                stack.push((ux, uy));
            }
        }
        (walk, n)
    }

    #[test]
    fn new_maps_all_reachable_from_start() {
        for p in ["data/maps/lobby.txt", "data/maps/basement.txt", "data/maps/rooftop.txt"] {
            let (walk, reached) = reach_count(p);
            assert!(walk > 0, "{p}: 걸을 칸이 없다");
            assert_eq!(walk, reached, "{p}: 도달 못 한 칸이 있다");
        }
    }

    #[test]
    fn links_point_to_walkable_cells() {
        let text = std::fs::read_to_string("data/world/links.txt").expect("links.txt 읽기");
        let links = world::parse_links(&text).expect("links.txt 형식");
        assert!(!links.is_empty());
        for l in links {
            let Some(path) = l.from.file() else { continue };
            let m = map::load(path).expect("맵 로드");
            let c = map::cell_char(&m, l.x as i32, l.y as i32);
            assert!(c == 'E' || c == 'T', "전환 칸이 E 또는 T가 아님");
        }
    }

    #[test]
    fn map_ids_round_trip() {
        for id in [MapId::House, MapId::Lobby, MapId::Basement, MapId::Rooftop] {
            assert_eq!(MapId::from_key(id.key()), Some(id));
        }
        assert_eq!(MapId::from_key("nope"), None);
    }

    #[test]
    fn fade_swaps_once_then_clears() {
        let mut w = world::new_world(MapId::Lobby);
        assert!(world::begin(&mut w, MapId::Basement, (1.0, 1.0)));
        assert!(!world::begin(&mut w, MapId::Rooftop, (1.0, 1.0)));
        let mut swapped = 0;
        for _ in 0..200 {
            if world::step_fade(&mut w, 0.05).is_some() {
                swapped += 1;
            }
        }
        assert_eq!(swapped, 1);
        assert_eq!(w.cur, MapId::Basement);
        assert_eq!(w.fade, 0.0);
    }
}


// 조사물 테스트 조각(tests_readables_add.rs). 중첩 mod 안에 넣는다.
#[cfg(test)]
mod inspect_tests {
    use crate::inspect::{cond_holds, parse_all, parse_cond, Cond};

    #[test]
    fn parse_one_line() {
        let t = parse_all("read.house1.item01|2|1|floor|always|0", 0);
        assert_eq!(t.len(), 1);
        assert_eq!(t[0].cx, 2);
        assert_eq!(t[0].cy, 1);
        assert!(!t[0].wall);
    }

    #[test]
    fn house_offset_applies() {
        let t = parse_all("read.house2.item01|2|1|floor|always|0", 8);
        assert_eq!(t[0].cx, 10);
    }

    #[test]
    fn cond_parse() {
        assert_eq!(parse_cond("day>=2"), Some(Cond::Day(2)));
        assert_eq!(parse_cond("loop>=1"), Some(Cond::Loop(1)));
        assert_eq!(parse_cond("bogus"), None);
    }

    #[test]
    fn cond_holds_rules() {
        assert!(!cond_holds(Cond::Day(2), 1, 0));
        assert!(cond_holds(Cond::Loop(1), 1, 1));
    }
}


    // [menus_ux] 키 재설정 테스트. tests.rs 안의 mod 안에 넣는다.
    mod keymap_ux {
        use crate::keymap::{self, Action, ALL};

        #[test]
        fn keymap_defaults_have_no_conflict() {
            let km = keymap::defaults();
            assert_eq!(keymap::conflicts(&km), None);
            assert_eq!(km.names.len(), ALL.len());
        }

        #[test]
        fn keymap_default_names_are_valid_keys() {
            for a in ALL {
                assert!(keymap::key_from_name(keymap::default_name(a)).is_some());
            }
        }

        #[test]
        fn keymap_parse_line_reads_key_and_lowercase_name() {
            let got = keymap::parse_line("key.interact = e");
            assert_eq!(got, Some((Action::Interact, "E".to_string())));
        }

        #[test]
        fn keymap_parse_line_skips_comments_and_unknown() {
            assert_eq!(keymap::parse_line("; key.interact=E"), None);
            assert_eq!(keymap::parse_line("key.nothing=E"), None);
            assert_eq!(keymap::parse_line("key.interact=??"), None);
        }

        #[test]
        fn keymap_load_from_text_applies_changes() {
            let km = keymap::load_from_text("key.move_forward=UP\nkey.interact=G\n");
            assert_eq!(km.names[Action::MoveForward as usize], "UP");
            assert_eq!(km.names[Action::Interact as usize], "G");
        }

        #[test]
        fn keymap_load_from_text_falls_back_on_conflict() {
            // 두 동작이 같은 키면 전부 기본값으로 되돌린다
            let km = keymap::load_from_text("key.interact=W\n");
            assert_eq!(km, keymap::defaults());
        }

        #[test]
        fn keymap_canonical_rejects_empty_and_unknown() {
            assert_eq!(keymap::canonical("  "), None);
            assert_eq!(keymap::canonical("f13x"), None);
            assert_eq!(keymap::canonical(" f5 "), Some("F5".to_string()));
        }
    }


    // [menus_ux] 설정 값, 슬롯, 자막 테스트 조각. tests.rs 안의 mod 안에 넣는다.
    mod ux_menus {
        use crate::keymap;
        use crate::ux_options;
        use crate::ux_slots;
        use crate::ux_subs;
        use crate::ux_credits;

        #[test]
        fn ux_slot_names_are_unique() {
            assert!(ux_slots::names_unique());
            assert_eq!(ux_slots::slot_path(0), "save.txt");
        }

        #[test]
        fn ux_options_defaults_parse() {
            let o = ux_options::parse("");
            assert_eq!(o, ux_options::defaults());
        }

        #[test]
        fn ux_options_volume_clamps() {
            let o = ux_options::parse("master_volume=9\nfov=nan\n");
            assert_eq!(o.master, 1.0);
            assert_eq!(o.fov, 65.0);
        }

        #[test]
        fn ux_options_step_volume_stays_in_range() {
            assert_eq!(ux_options::step_volume(1.0, 1), 1.0);
            assert_eq!(ux_options::step_volume(0.0, -1), 0.0);
        }

        #[test]
        fn ux_options_resolution_cycles() {
            assert_eq!(ux_options::next_resolution(1280, 720, 1), (1600, 900));
            assert_eq!(ux_options::next_resolution(2560, 1440, 1), (1280, 720));
        }

        #[test]
        fn ux_subs_table_parses_pairs() {
            let t = ux_subs::parse_table("door_far=ux.sub.door_far\n; 주석\n");
            assert_eq!(ux_subs::key_for(&t, "door_far"), Some("ux.sub.door_far".to_string()));
            assert_eq!(ux_subs::key_for(&t, "nothing"), None);
        }

        #[test]
        fn ux_credits_parse_kinds() {
            let l = ux_credits::parse("h|window.title\nt|text\n");
            assert_eq!(l.len(), 2);
            assert_eq!(l[0].kind, 'h');
        }

        #[test]
        fn keymap_capture_names_all_parse() {
            for n in keymap::CAPTURE_NAMES.iter() {
                assert!(keymap::key_from_name(n).is_some());
            }
        }
    }

mod game_update_route;

#[test]
fn bathroom_molding_does_not_cover_mirror_glass() {
    let decor = crate::decor::parse(include_str!("../data/decor/rooms.txt"));
    for house in 1..=HOUSE_COUNT {
        let (x, z) = crate::glass::surface_target((house-1)*HOUSE_COLS+1, 1);
        for item in decor.items.iter().filter(|i| i.house == house && i.kind == crate::decor::Kind::Molding) {
            let in_front = (item.x*CELL-x).abs() < 0.49 + item.w*CELL/2.
                && (item.y*CELL-z).abs() < item.d*CELL/2.;
            assert!(!in_front || item.yb >= 2.05 || item.yb+item.ht <= 1.03, "{house}호 거울 가림");
        }
    }
}

#[test]
fn glass_checks_win_over_floor_notes_only_until_done() {
    for (house, col, flag, prompt) in [
        (3, 17, checklist::MIRROR, "hud.interact.mirror"),
        (3, 18, checklist::WINDOW, "hud.interact.window"),
        (4, 31, checklist::WINDOW, "hud.interact.window"),
        (5, 39, checklist::WINDOW, "hud.interact.window"),
    ] {
        let mut s = test_state();
        s.progress.day = house as u8;
        s.inspect_targets = crate::wire_world::inspect_for(s.map_id);
        s.player = Player::new((col as f32 + 0.5) * CELL, 5.0);
        let panes = crate::glass::nearby(&s);
        let pane = panes.iter().find(|p| p.cell == (col, 1)).unwrap();
        assert!(pane.center.z > CELL * 2.0 && pane.center.z < CELL * 2.0 + player::RADIUS);
        assert_eq!(crate::ui_hud::prompt_key(&s), Some(prompt));
        assert!(crate::interact::on_interact(&mut s));
        assert!(s.progress.checks[house-1][flag]);
        assert!(s.inspect_win.open_key.is_none());
        assert_eq!(crate::ui_hud::prompt_key(&s), Some("hud.inspect.read"));
        assert!(crate::interact::on_interact(&mut s));
        assert!(s.inspect_win.open_key.is_some());
    }
}

#[test]
fn bathroom_scare_waits_for_a_visible_mirror_and_respects_accessibility() {
    let mut s = test_state();
    s.player = Player::new(37.0, 5.0);
    scare::update(&mut s, 0.1);
    assert!(!s.scare.used[1]);
    s.player.yaw = -1.1;
    s.phone.open = true;
    scare::update(&mut s, 0.1);
    assert!(!s.scare.used[1]);
    s.phone.open = false;
    scare::update(&mut s, 0.1);
    assert_eq!(scare::mirror_strength(&s), 1.0);
    s.access.reduce_scare = true;
    assert_eq!(scare::mirror_strength(&s), crate::access::SCARE_REDUCED);
    scare::update(&mut s, 0.6);
    scare::update(&mut s, 0.1);
    assert!(s.scare.used[1] && s.scare.effect.is_none());
}

#[test]
fn shot_hint_tracks_failed_and_successful_retries() {
    let mut s = test_state();
    s.player = Player::new(9.0, 6.0);
    for key in ["phone.shot.pitch", "first.where"] {
        assert_eq!(phone::aim_hint(&s), key);
        phone::take_shot(&mut s);
        assert_eq!(s.phone.status.current(), Some(key));
        assert!(!s.progress.verified[0]);
        s.player.pitch = -1.0;
    }
    for k in [checklist::TRASH, checklist::FLOOR, checklist::WINDOW] {
        s.progress.checks[0][k] = true;
    }
    assert_eq!(phone::aim_hint(&s), "phone.camera.ready");
    phone::take_shot(&mut s);
    assert_eq!(s.phone.status.current(), Some("phone.status.verified"));
    assert!(s.progress.verified[0]);
    assert_eq!(s.phone.shots.len(), 3);
}

#[test]
fn legacy_oversize_history_keeps_newest_64_and_accepts_missing_prints() {
    let mut s = sample_state();
    let old_history = (0..70).map(|n| format!("1|{:02}:00", n % 24)).collect::<Vec<_>>().join(";");
    let text = save::to_text(&s).replace("shots=2|09:15", &format!("shots={old_history}"))
        .replace("prints=\n", "");
    let old = save::parse(&text).unwrap();
    assert_eq!(old.shots.len(), 64);
    assert_eq!(old.shots[0].1, "06:00");
    assert_eq!(old.shots[63].1, "21:00");
    save::apply(&mut s, &old).unwrap();
    assert!(s.phone.roll.serialize().is_empty());
    s.player = Player::new(9., 6.);
    for _ in 0..80 { phone::take_shot(&mut s); }
    assert_eq!(s.phone.shots.len(), 64);
    assert_eq!(save::parse(&save::to_text(&s)).unwrap().shots.len(), 64);
}

#[test]
fn closed_fifth_door_does_not_reset_the_active_house_objective() {
    let mut s = test_state();
    s.progress.verified[..4].fill(true);
    s.player = Player::new(73., 17.);
    crate::ui_hud::tick(&mut s, 0.1);
    assert_eq!(s.hud.obj_key, Some("job.enter"));
    assert_eq!(s.hud.job, 5);
    s.player = Player::new(73., 13.);
    crate::ui_hud::tick(&mut s, 0.1);
    assert_eq!((s.hud.obj_key, s.hud.remaining), (Some("job.trash"), 3));
    s.map.cells[5][37] = '.';
    crate::ui_hud::tick(&mut s, 0.1);
    assert_eq!(s.hud.remaining, 2);
    s.progress.checks[4][checklist::TRASH] = true;
    crate::ui_hud::tick(&mut s, 0.1);
    assert_eq!((s.hud.obj_key, s.hud.remaining), (Some("job.stain"), 2));
}

#[test]
fn looking_down_prioritises_trash_and_wiping_over_notes() {
    let mut s = test_state();
    s.inspect_targets = crate::wire_world::inspect_for(s.map_id);
    s.player = Player::new(11., 4.4);
    s.player.pitch = -0.8;
    assert_eq!(crate::ui_hud::prompt_key(&s), Some("hud.interact.pick"));
    assert!(crate::interact::on_interact(&mut s));
    assert_eq!(s.map.cells[1][5], '.');
    assert!(s.inspect_win.open_key.is_none());
    s.player = Player::new(9., 10.3);
    s.player.pitch = -0.8;
    assert_eq!(crate::ui_hud::prompt_key(&s), Some("job.hold"));
}

#[test]
fn last_call_legacy_slot_escapes_new_cabinets_without_false_evidence() {
    use crate::world::{self, MapId};
    let mut s = test_state();
    s.progress.loops = 1;
    let old = world::spawn_at(4, 1);
    crate::wire_world::swap_map(&mut s, MapId::Lobby, old);
    let legacy = save::to_text(&s).replace("last_call=office", "").replace("evidence=", "evidence=0:0:broken");
    let mut loaded = test_state();
    save::apply(&mut loaded, &save::parse(&legacy).unwrap()).unwrap();
    assert_eq!(loaded.world.cur, MapId::Lobby);
    assert_eq!(loaded.call.step, crate::last_call::Step::Office);
    assert_eq!(loaded.call.evidence, 0);
    assert!(!player::blocked(&loaded.map, loaded.player.x, loaded.player.z));
}

#[test]
fn last_call_knocks_count_motion_only_in_the_danger_window() {
    use crate::{last_call as call, world};
    let mut s = test_state();
    s.progress.loops = 1;
    crate::wire_world::swap_map(&mut s, world::MapId::Basement, world::spawn_at(15, 6));
    s.call.step = call::Step::Escape;
    for _ in 0..66 {
        let moving = s.call.chase < call::WARN;
        call::tick(&mut s, 0.1, if moving { 0.2 } else { 0. });
        assert_eq!(s.call.caught, 0.);
    }
    s.call.chase = call::HUSH;
    for _ in 0..7 { call::tick(&mut s, 0.1, 0.2); }
    assert!(s.call.caught > 0.);
    assert_eq!((s.player.x, s.player.z), world::spawn_at(29, 5));
    assert_eq!(s.call.step, call::Step::Escape);
}

#[test]
fn witness_picture_follows_cleanup_and_older_save() {
    use crate::{phone_chat::Answer, witness::{self, Paper, Visitor}};
    for (click, paper) in [(false, Paper::Pocket),(true, Paper::Torn)] {
        let mut s=test_state();
        s.player=Player::new(11.,12.2);
        s.player.pitch=-0.8;
        assert_eq!(witness::prompt(&s),Some("witness.take"));
        assert!(witness::interact(&mut s,click));
        assert_eq!(s.witness.paper,paper);
        assert!(!witness::interact(&mut s,!click));
        assert_ne!(s.map.cells[5][5],'t');
        s.witness.visitor=Visitor::Inside;
        s.phone.chat.answer=Some(Answer::Yes);
        let data=save::to_text(&s);
        let mut next=test_state();
        save::apply(&mut next,&save::parse(&data).unwrap()).unwrap();
        assert_eq!(next.witness.mark(),s.witness.mark());
        assert_eq!(next.phone.chat.answer,s.phone.chat.answer);
        let old=data.lines().filter(|l|!l.starts_with("witness=")).collect::<Vec<_>>().join("\n");
        save::apply(&mut next,&save::parse(&old).unwrap()).unwrap();
        assert_eq!(next.witness.paper,Paper::Missing);
        assert!(next.phone.chat.answer.is_none());
    }
}

#[test]
fn witness_a_glance_away_without_leaving_the_room() {
    use crate::{state_props,witness};
    let mut s=test_state();
    s.player=Player::new(9.,6.);
    s.player.pitch=-0.98;
    for _ in 0..9 { witness::tick(&mut s,0.1,0.); }
    assert!(!state_props::has(&s.props,1,"cup_full"));
    s.player.yaw=std::f32::consts::PI;
    witness::tick(&mut s,0.1,0.);
    assert!(!state_props::has(&s.props,1,"cup_full"));
    for _ in 0..4 { witness::tick(&mut s,0.1,0.); }
    assert!(state_props::has(&s.props,1,"cup_full"));
}

#[test]
fn witness_chat_buys_one_escape_even_after_reload() {
    use crate::{phone_chat::Answer,last_call as call,world};
    let mut s=test_state();
    s.progress.loops=1;
    s.phone.chat.answer=Some(Answer::Yes);
    crate::wire_world::swap_map(&mut s, world::MapId::Basement, world::spawn_at(15, 6));
    s.call.step=call::Step::Escape;
    s.call.chase=call::HUSH;
    for _ in 0..7 { call::tick(&mut s,0.1,0.2); }
    assert_eq!(s.call.caught,0.);
    assert!(s.witness.diverted);
    let mut next=test_state();
    save::apply(&mut next,&save::parse(&save::to_text(&s)).unwrap()).unwrap();
    assert!(next.witness.diverted);
    next.call.chase=call::HUSH;
    for _ in 0..7 { call::tick(&mut next,0.1,0.2); }
    assert!(next.call.caught>0.);
}

#[test]
fn first_contract_accepts_both_choices_and_old_missing_tile() {
    use crate::{first_print, witness::{self,Paper}};
    for click in [false,true] {
        let mut s=test_state();
        s.player=Player::new(9.,13.);
        s.player.yaw=std::f32::consts::FRAC_PI_4;
        s.player.pitch=-0.50;
        assert!(!first_print::ready(&s));
        assert_eq!(witness::prompt(&s), Some("witness.take"));
        assert!(witness::interact(&mut s,click));
        assert_eq!(s.witness.paper,if click {Paper::Torn}else{Paper::Pocket});
        assert!(first_print::ready(&s));
        assert_eq!(s.progress.checks[0],checklist::new());
        let legacy=save::to_text(&s).lines().filter(|l|!l.starts_with("witness=")).collect::<Vec<_>>().join("\n");
        let mut loaded=test_state();
        save::apply(&mut loaded,&save::parse(&legacy).unwrap()).unwrap();
        assert!(first_print::ready(&loaded));
        assert_eq!(loaded.witness.paper,Paper::Missing);
        loaded.player=Player::new(9.,6.);
        loaded.player.pitch=-1.;
        phone::take_shot(&mut loaded);
        assert!(loaded.progress.verified[0] && loaded.progress.day==2);
        loaded.player=Player::new(25.,6.);
        loaded.player.pitch=-1.;
        assert_eq!(phone::aim_hint(&loaded),"chk.need.trash");
    }
}
