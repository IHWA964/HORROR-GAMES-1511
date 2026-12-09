// 날짜별 변화 데이터를 읽고 맵에 적용한다.
// 날이 바뀔 때와 세이브를 이어할 때 같은 함수로 다시 적용한다.
use crate::map::{self, DoorKind, Map, Prop, PropKind};

// 맵 칸 하나를 다른 기호로 바꾼다. (x, y, 바꿀 기호)
pub struct CellSet {
    pub x: usize,
    pub y: usize,
    pub ch: char,
}

// 하루 데이터 한 장(data/days/dayN.txt)
pub struct DayData {
    pub day: usize,
    pub sets: Vec<CellSet>,
    pub props: Vec<Prop>,
    pub light: f32,               // 조명 배수(1.0이 기준)
    pub locks: Vec<(usize, usize, bool)>, // 문 칸 잠금: (x, y, 잠김 여부)
    pub required: Vec<String>,    // 체크리스트 필수 항목 키
}

// 칸 변경에 쓸 수 있는 기호. D(복도 문), I(방 사이 문), S(시작)는 바꾸지 않는다.
const SET_OK: &str = ".#WFkbmtsh";

// 날짜 파일 한 장을 읽는다. 줄 형식은 파일 맨 위 주석을 본다.
pub fn parse(text: &str) -> Result<DayData, String> {
    let mut d = DayData {
        day: 0,
        sets: Vec::new(),
        props: Vec::new(),
        light: 1.0,
        locks: Vec::new(),
        required: Vec::new(),
    };
    for (no, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with(';') {
            continue; // 빈 줄과 ; 주석은 건너뛴다
        }
        let p: Vec<&str> = line.split_whitespace().collect();
        let bad = |why: &str| format!("날짜 파일 {}줄: {why} ({line})", no + 1);
        match p[0] {
            "day" => d.day = num(&p, 1).ok_or_else(|| bad("날짜 번호"))?,
            "set" => {
                let ch = p.get(3).and_then(|s| s.chars().next()).ok_or_else(|| bad("기호"))?;
                if p.len() != 4 || !SET_OK.contains(ch) {
                    return Err(bad("set 형식 또는 기호 오류"));
                }
                d.sets.push(CellSet { x: num(&p, 1).ok_or_else(|| bad("x"))?, y: num(&p, 2).ok_or_else(|| bad("y"))?, ch });
            }
            "water" | "hair" => {
                if p.len() != 4 {
                    return Err(bad("물건 형식"));
                }
                let kind = if p[0] == "water" { PropKind::Water } else { PropKind::Hair };
                let amount: f32 = p[3].parse().map_err(|_| bad("양"))?;
                d.props.push(Prop {
                    cx: num(&p, 1).ok_or_else(|| bad("x"))?,
                    cy: num(&p, 2).ok_or_else(|| bad("y"))?,
                    kind,
                    amount,
                });
            }
            "light" => d.light = p.get(1).and_then(|s| s.parse().ok()).ok_or_else(|| bad("조명 배수"))?,
            "lock" => {
                if p.len() != 4 {
                    return Err(bad("lock 형식"));
                }
                let on = p[3] == "1";
                d.locks.push((num(&p, 1).ok_or_else(|| bad("x"))?, num(&p, 2).ok_or_else(|| bad("y"))?, on));
            }
            "req" => {
                let list = p.get(1).ok_or_else(|| bad("req 목록"))?;
                d.required = list.split(',').map(|s| s.to_string()).collect();
            }
            _ => return Err(bad("알 수 없는 줄")),
        }
    }
    if d.day == 0 {
        return Err("날짜 파일에 day 줄이 없다".to_string());
    }
    Ok(d)
}

// 줄의 i번째 낱말을 숫자로 바꾼다. 실패하면 None
fn num(p: &[&str], i: usize) -> Option<usize> {
    p.get(i)?.parse().ok()
}

// data/days/dayN.txt를 읽어 해석한다.
pub fn load_day(n: usize) -> Result<DayData, String> {
    let path = format!("data/days/day{n}.txt");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{path}: {e}"))?;
    parse(&text)
}

// 맵 칸 변경, 물건 값, 문 잠금 칸 위치가 맞는지 확인한다. 맞지 않으면 Err.
pub fn check(map: &Map, d: &DayData) -> Result<(), String> {
    for s in &d.sets {
        if s.x >= map.w || s.y >= map.h {
            return Err(format!("{}일차 칸 변경이 맵 밖: {},{}", d.day, s.x, s.y));
        }
    }
    for p in &d.props {
        if p.cx >= map.w || p.cy >= map.h {
            return Err(format!("{}일차 물건이 맵 밖: {},{}", d.day, p.cx, p.cy));
        }
    }
    for &(x, y, _) in &d.locks {
        match map::door_index_at(map, x, y) {
            Some(i) if map.doors[i].kind == DoorKind::Room || map.doors[i].kind == DoorKind::Hall => {}
            _ => return Err(format!("{}일차 잠금 칸이 문이 아님: {},{}", d.day, x, y)),
        }
    }
    Ok(())
}

// 하루 변화를 맵에 적용한다. 맵은 처음 읽은 기준 맵이어야 한다(build_day_map 사용).
pub fn apply(map: &mut Map, d: &DayData) -> Result<(), String> {
    check(map, d)?;
    for s in &d.sets {
        map.cells[s.y][s.x] = s.ch;
    }
    for p in &d.props {
        // 같은 종류와 같은 집의 물건 값을 바꾼다. 없으면 새로 넣는다.
        let found = map.props.iter_mut().find(|e| e.kind == p.kind && e.house() == p.house());
        match found {
            Some(e) => *e = *p,
            None => map.props.push(*p),
        }
    }
    Ok(())
}

// 기준 맵 파일을 읽고 n일차 변화를 적용한 맵과 데이터를 돌려준다.
// 날이 바뀔 때, 세이브를 이어할 때 모두 이 함수를 쓴다.
// 1일차부터 n일차까지 차례로 적용한다. 실제 플레이는 날마다 위에 얹으므로 이어하기도 같은 결과여야 한다.
// 돌려주는 데이터는 n일차의 것(잠금, 조명, 필수 항목).
pub fn build_day_map(base_path: &str, n: usize) -> Result<(Map, DayData), String> {
    let mut m = map::load(base_path)?;
    for day in 1..=n {
        let d = load_day(day)?;
        apply(&mut m, &d)?;
        if day == n {
            return Ok((m, d));
        }
    }
    Err(format!("날짜 번호 오류: {n}"))
}

// 이 칸의 문이 지금 날에 잠겨 있는지
pub fn is_locked(d: &DayData, x: usize, y: usize) -> bool {
    d.locks.iter().any(|&(lx, ly, on)| lx == x && ly == y && on)
}

// 체크리스트 항목 키가 이 날의 필수 항목인지
pub fn is_required(d: &DayData, key: &str) -> bool {
    d.required.iter().any(|k| k == key)
}
