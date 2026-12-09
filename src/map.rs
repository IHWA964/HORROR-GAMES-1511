pub const CELL: f32 = 2.0; // 격자 한 칸의 실제 크기(미터 비슷하게)
pub const WALL_H: f32 = 2.8;
pub const HOUSE_COLS: usize = 8; // 집 하나가 차지하는 칸 수(집 간격)
pub const ROOM_ROWS: usize = 6; // 방 세로 칸 수(y 1~6). y 0은 윗벽, y 7은 문 줄
pub const HOUSE_COUNT: usize = 5; // 1~4호 + 복도 끝 문 너머 다섯 번째 집

#[derive(Clone, Copy, PartialEq)]
pub enum PropKind {
    Water,
    Hair,
}

#[derive(Clone, Copy)]
pub struct Prop {
    pub cx: usize,
    pub cy: usize,
    pub kind: PropKind,
    pub amount: f32, // water: 0~1 물 높이, hair: 기본 머리카락 개수
}

impl Prop {
    // 집 번호 1~5 (x 0~7이 1호)
    pub fn house(&self) -> usize {
        (self.cx / HOUSE_COLS + 1).min(HOUSE_COUNT)
    }
}

// 복도 문(D, 집 입구)과 방 사이 문(I). 열고 닫는 방식은 같고, 잠금 규칙만 다르다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum DoorKind {
    Hall,
    Room,
}

#[derive(Clone, Copy)]
pub struct Door {
    pub cx: usize,
    pub cy: usize,
    pub open: f32,    // 0.0 닫힘 ~ 1.0 열림
    pub target: bool, // true면 열리는 중
    pub kind: DoorKind,
}

pub struct Map {
    pub w: usize,
    pub h: usize,
    pub cells: Vec<Vec<char>>,
    pub doors: Vec<Door>, // 복도 문 5개가 앞(번호 0~4), 방 사이 문이 뒤
    pub props: Vec<Prop>,
    pub spawn: (f32, f32),
}

// 몸이 지나가지 못하고 시선도 막는 칸 글자. 문(D, I)은 열림 상태를 따로 본다.
pub fn is_solid_char(c: char) -> bool {
    matches!(c, '#' | 'W' | 'F' | 'k' | 'b' | 'm')
}

// 칸 글자. 맵 밖이면 벽('#')으로 본다.
pub fn cell_char(map: &Map, cx: i32, cy: i32) -> char {
    if cx < 0 || cy < 0 {
        return '#';
    }
    map.cells
        .get(cy as usize)
        .and_then(|r| r.get(cx as usize))
        .copied()
        .unwrap_or('#')
}

pub fn load(path: &str) -> Result<Map, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    let mut rows: Vec<Vec<char>> = Vec::new();
    let mut props = Vec::new();
    let mut in_props = false;

    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with(';') {
            continue;
        }
        if line == "[props]" {
            in_props = true;
            continue;
        }
        if line.starts_with('[') {
            in_props = false; // 다른 섹션은 무시
            continue;
        }
        if in_props {
            props.push(parse_prop(line)?);
        } else {
            rows.push(line.chars().collect());
        }
    }

    let w = rows.iter().map(|r| r.len()).max().unwrap_or(0);
    let h = rows.len();
    for r in rows.iter_mut() {
        r.resize(w, '#'); // 길이가 모자라면 벽으로 채운다
    }

    let mut hall = Vec::new();
    let mut room = Vec::new();
    let mut spawn = (CELL * 1.5, CELL * 1.5);
    for (cy, row) in rows.iter().enumerate() {
        for (cx, &c) in row.iter().enumerate() {
            match c {
                'D' => hall.push(Door { cx, cy, open: 0.0, target: false, kind: DoorKind::Hall }),
                'I' => room.push(Door { cx, cy, open: 0.0, target: false, kind: DoorKind::Room }),
                'S' => spawn = (cx as f32 * CELL + CELL * 0.5, cy as f32 * CELL + CELL * 0.5),
                _ => {}
            }
        }
    }
    // 복도 문을 앞에, 방 사이 문을 뒤에 둔다. 복도 문 번호(0~4)는 진행 규칙이 쓴다.
    hall.extend(room);

    Ok(Map { w, h, cells: rows, doors: hall, props, spawn })
}

pub(crate) fn parse_prop(line: &str) -> Result<Prop, String> {
    let p: Vec<&str> = line.split_whitespace().collect();
    if p.len() != 4 {
        return Err(format!("물건 줄 형식 오류: {line}"));
    }
    let kind = match p[0] {
        "water" => PropKind::Water,
        "hair" => PropKind::Hair,
        other => return Err(format!("알 수 없는 물건: {other}")),
    };
    let cx = p[1].parse().map_err(|_| format!("x 오류: {line}"))?;
    let cy = p[2].parse().map_err(|_| format!("y 오류: {line}"))?;
    let amount = p[3].parse().map_err(|_| format!("양 오류: {line}"))?;
    Ok(Prop { cx, cy, kind, amount })
}

pub fn door_index_at(map: &Map, cx: usize, cy: usize) -> Option<usize> {
    map.doors.iter().position(|d| d.cx == cx && d.cy == cy)
}

// 칸 좌표가 방 안이면 집 번호(1~5), 복도나 벽이면 None
pub fn house_at(cx: usize, cy: usize) -> Option<usize> {
    // 방은 y 1~ROOM_ROWS 줄(맨 윗줄 y 0은 벽, y 7은 문 줄)
    if cy == 0 || cy > ROOM_ROWS || cx % HOUSE_COLS == 0 {
        return None;
    }
    let h = cx / HOUSE_COLS + 1;
    if h <= HOUSE_COUNT { Some(h) } else { None }
}

// 월드 좌표(x, z)를 칸 좌표로. 음수면 None
pub fn cell_of(x: f32, z: f32) -> Option<(usize, usize)> {
    if x < 0.0 || z < 0.0 {
        return None;
    }
    Some(((x / CELL) as usize, (z / CELL) as usize))
}

// v11_arch: 집 맵 복도 바깥 줄(y 8, y 10)의 가벽 칸. 충돌과 시각 폭을 함께 줄인다(맵 글자는 그대로).
// 문 앞(D 바로 아래), 복귀점과 승강기 쪽(x 35~39)은 비운다. 집 맵(D가 (4,7)에 있는 맵)에서만 켜진다.
pub fn hall_shell_blocked(map: &Map, cx: usize, cy: usize) -> bool {
    if (cy != 8 && cy != 10) || cx < 2 || cx > 34 {
        return false;
    }
    if map.cells.get(7).and_then(|r| r.get(4)) != Some(&'D') {
        return false;
    }
    if cy == 8 && (cx - 1..=cx + 1).any(|x| map.cells.get(7).and_then(|r| r.get(x)) == Some(&'D')) {
        return false;
    }
    map.cells.get(cy).and_then(|r| r.get(cx)) == Some(&'.')
}

// 월드 좌표가 어느 집 안인지(1~5), 복도면 None
pub fn house_at_pos(x: f32, z: f32) -> Option<usize> {
    let (cx, cy) = cell_of(x, z)?;
    house_at(cx, cy)
}