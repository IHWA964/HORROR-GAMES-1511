// 맵 전환(world.rs). 로비, 지하실, 옥상을 다룬다. 집 5채 맵(house)은 days.rs의 build_day_map이 맡는다.
// 한 번에 맵 하나만 GameState.map에 들어 있다. 전환은 검게 했다가 밝히는 페이드로 한다.
use crate::map::{self, CELL, Map};

pub const FADE_SECS: f32 = 0.6; // 어두워지거나 밝아지는 데 걸리는 시간(초)
pub const SPOT_DIST: f32 = 1.8; // 물건과 이 거리 안이면 조사할 수 있다(월드 단위)

// 맵 이름. 세이브(map=)와 데이터 파일의 맵 칸에 같은 이름을 쓴다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum MapId {
    House,
    Lobby,
    Basement,
    Rooftop,
}

impl MapId {
    // 파일과 세이브에 쓰는 이름
    pub fn key(self) -> &'static str {
        match self {
            MapId::House => "house",
            MapId::Lobby => "lobby",
            MapId::Basement => "basement",
            MapId::Rooftop => "rooftop",
        }
    }

    // 이름으로 맵을 찾는다. 모르는 이름이면 None
    pub fn from_key(s: &str) -> Option<MapId> {
        match s {
            "house" => Some(MapId::House),
            "lobby" => Some(MapId::Lobby),
            "basement" => Some(MapId::Basement),
            "rooftop" => Some(MapId::Rooftop),
            _ => None,
        }
    }

    // 맵 파일 경로. house는 설정의 맵 경로를 쓰므로 None
    pub fn file(self) -> Option<&'static str> {
        match self {
            MapId::House => None,
            MapId::Lobby => Some("data/maps/lobby.txt"),
            MapId::Basement => Some("data/maps/basement.txt"),
            MapId::Rooftop => Some("data/maps/rooftop.txt"),
        }
    }
}

// 승강기인지 계단인지. 지금은 이름만 다르고 처리는 같다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum LinkKind {
    Elevator,
    Stairs,
}

// 전환 지점 한 개. from 맵의 (x, y) 칸에 서면 to 맵의 (tx, ty) 칸 가운데로 간다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Link {
    pub from: MapId,
    pub x: usize,
    pub y: usize,
    pub to: MapId,
    pub tx: usize,
    pub ty: usize,
    pub kind: LinkKind,
    pub min_day: u8, // 이 날부터 열린다
}

// 조사할 물건 한 개. key는 문구 키의 앞부분(예: world.lobby.mailbox)이다.
// 이름은 key.name, 본문은 key.body 키로 읽는다.
#[derive(Clone, PartialEq, Debug)]
pub struct Spot {
    pub map: MapId,
    pub x: usize,
    pub y: usize,
    pub key: String,
}

// 공간의 분위기 값. light는 조명 배수, hum은 기계 소리 크기, dread는 긴장도 기준, flicker는 깜빡임
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Mood {
    pub map: MapId,
    pub light: f32,
    pub hum: f32,
    pub dread: f32,
    pub flicker: f32,
}

// 지금 어느 맵에 있는지와 페이드 상태
pub struct World {
    pub cur: MapId,
    pub fade: f32,                             // 0 밝음 ~ 1 검음
    pub dir: f32,                              // 1이면 어두워지는 중, -1이면 밝아지는 중, 0이면 쉬는 중
    pub pending: Option<(MapId, (f32, f32))>,  // 바뀔 맵과 도착 위치(월드 좌표)
}

pub fn new_world(cur: MapId) -> World {
    World { cur, fade: 0.0, dir: 0.0, pending: None }
}

// 전환을 시작한다. 이미 전환 중이면 아무것도 하지 않고 false
pub fn begin(w: &mut World, to: MapId, spawn: (f32, f32)) -> bool {
    if is_busy(w) {
        return false;
    }
    w.pending = Some((to, spawn));
    w.dir = 1.0;
    true
}

// 전환 중이면 true. 이때 플레이어 움직임과 조사를 막는다
pub fn is_busy(w: &World) -> bool {
    w.dir != 0.0 || w.pending.is_some()
}

// 매 프레임 페이드를 한 걸음 진행한다.
// 화면이 완전히 검게 된 순간 맵을 바꿔야 하면 (바뀔 맵, 도착 위치)를 돌려준다. 호출한 쪽이 맵을 읽어 넣는다.
pub fn step_fade(w: &mut World, dt: f32) -> Option<(MapId, (f32, f32))> {
    let mut swap = None;
    if w.dir > 0.0 {
        w.fade += dt / FADE_SECS;
        if w.fade >= 1.0 {
            w.fade = 1.0;
            w.dir = -1.0; // 이제 밝아진다
            if let Some((to, spawn)) = w.pending.take() {
                w.cur = to;
                swap = Some((to, spawn));
            }
        }
    } else if w.dir < 0.0 {
        w.fade -= dt / FADE_SECS;
        if w.fade <= 0.0 {
            w.fade = 0.0;
            w.dir = 0.0;
        }
    }
    swap
}

// 줄을 나눈다. 빈 줄과 ; 주석은 None
fn fields(line: &str) -> Option<Vec<&str>> {
    let t = line.trim();
    if t.is_empty() || t.starts_with(';') {
        return None;
    }
    Some(t.split_whitespace().collect())
}

fn map_of(s: &str, line: &str) -> Result<MapId, String> {
    MapId::from_key(s).ok_or_else(|| format!("맵 이름 오류: {line}"))
}

fn num<T: std::str::FromStr>(s: &str, line: &str) -> Result<T, String> {
    s.parse::<T>().map_err(|_| format!("숫자 오류: {line}"))
}

// 전환 데이터 줄: from x y to tx ty elevator|stairs min_day
pub fn parse_links(text: &str) -> Result<Vec<Link>, String> {
    let mut out = Vec::new();
    for raw in text.lines() {
        let Some(p) = fields(raw) else { continue };
        if p.len() != 8 {
            return Err(format!("전환 줄 형식 오류: {raw}"));
        }
        let kind = match p[6] {
            "elevator" => LinkKind::Elevator,
            "stairs" => LinkKind::Stairs,
            _ => return Err(format!("전환 종류 오류: {raw}")),
        };
        out.push(Link {
            from: map_of(p[0], raw)?,
            x: num(p[1], raw)?,
            y: num(p[2], raw)?,
            to: map_of(p[3], raw)?,
            tx: num(p[4], raw)?,
            ty: num(p[5], raw)?,
            kind,
            min_day: num(p[7], raw)?,
        });
    }
    Ok(out)
}

// 조사 물건 줄: map x y key
pub fn parse_spots(text: &str) -> Result<Vec<Spot>, String> {
    let mut out = Vec::new();
    for raw in text.lines() {
        let Some(p) = fields(raw) else { continue };
        if p.len() != 4 {
            return Err(format!("물건 줄 형식 오류: {raw}"));
        }
        out.push(Spot {
            map: map_of(p[0], raw)?,
            x: num(p[1], raw)?,
            y: num(p[2], raw)?,
            key: p[3].to_string(),
        });
    }
    Ok(out)
}

// 분위기 줄: map light hum dread flicker
pub fn parse_moods(text: &str) -> Result<Vec<Mood>, String> {
    let mut out = Vec::new();
    for raw in text.lines() {
        let Some(p) = fields(raw) else { continue };
        if p.len() != 5 {
            return Err(format!("분위기 줄 형식 오류: {raw}"));
        }
        out.push(Mood {
            map: map_of(p[0], raw)?,
            light: num(p[1], raw)?,
            hum: num(p[2], raw)?,
            dread: num(p[3], raw)?,
            flicker: num(p[4], raw)?,
        });
    }
    Ok(out)
}

// 열리는 날 줄: map min_day
pub fn parse_unlock(text: &str) -> Result<Vec<(MapId, u8)>, String> {
    let mut out = Vec::new();
    for raw in text.lines() {
        let Some(p) = fields(raw) else { continue };
        if p.len() != 2 {
            return Err(format!("열림 줄 형식 오류: {raw}"));
        }
        out.push((map_of(p[0], raw)?, num(p[1], raw)?));
    }
    Ok(out)
}

// 지금 칸이 전환 지점이고 날짜가 맞으면 그 전환을 돌려준다
pub fn link_at(links: &[Link], cur: MapId, cx: usize, cy: usize, day: u8) -> Option<Link> {
    links
        .iter()
        .copied()
        .find(|l| l.from == cur && l.x == cx && l.y == cy && day >= l.min_day)
}

// 그 맵이 오늘 열려 있는지. 집 맵은 언제나 열려 있다
pub fn is_open(unlock: &[(MapId, u8)], id: MapId, day: u8) -> bool {
    if id == MapId::House {
        return true;
    }
    unlock.iter().any(|&(m, d)| m == id && day >= d)
}

// 맵의 분위기 값을 찾는다
pub fn mood_of(moods: &[Mood], id: MapId) -> Option<Mood> {
    moods.iter().copied().find(|m| m.map == id)
}

// 칸 가운데의 월드 좌표
pub fn spawn_at(cx: usize, cy: usize) -> (f32, f32) {
    (cx as f32 * CELL + CELL * 0.5, cy as f32 * CELL + CELL * 0.5)
}

// 현재 맵의 물건 가운데 거리 안에서 가장 가까운 것을 찾는다. x, z는 플레이어의 월드 좌표
pub fn spot_near<'a>(spots: &'a [Spot], cur: MapId, x: f32, z: f32, dist: f32) -> Option<&'a Spot> {
    let mut best: Option<(f32, &Spot)> = None;
    for s in spots.iter().filter(|s| s.map == cur) {
        let (sx, sz) = spawn_at(s.x, s.y);
        let dx = x - sx;
        let dz = z - sz;
        let d = (dx * dx + dz * dz).sqrt();
        if d <= dist && best.map_or(true, |(bd, _)| d < bd) {
            best = Some((d, s));
        }
    }
    best.map(|(_, s)| s)
}

// 새 맵 파일을 읽는다. house는 days.rs가 맡으므로 여기서는 읽지 않는다
pub fn load_new(id: MapId) -> Result<Map, String> {
    match id.file() {
        Some(path) => map::load(path),
        None => Err("house 맵은 days.rs의 build_day_map으로 읽는다".to_string()),
    }
}
