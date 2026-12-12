// 세이브(save.txt): key=value 한 줄씩. 버전이 다르거나 값이 깨졌으면 읽지 않고 Err를 돌려준다.
// 저장 시점은 main.rs가 정한다(인증 성공, 일시정지에서 메인 메뉴로, 종료).
// 버전 2: 체크리스트(checks), 집어 간 쓰레기(gone), 닦은 얼룩(wiped)을 더했다.
// 버전 3: 연출 발동 기록(director_fired)과 연출 비트(director_flags)를 더했다. 구버전 파일은 읽지 않는다(main.rs가 save_broken.txt로 옮긴다).
use std::collections::HashMap;
use std::str::FromStr;

use crate::checklist::{self, Checklist};
use crate::director;
use crate::game::GameState;
use crate::map::{house_at_pos, HOUSE_COUNT};
use crate::messages::Feed;
use crate::phone::Shot;
use crate::player;
use crate::progress::DAY_MAX;
use crate::props;
use crate::scare::JUMP_COUNT;

pub const PATH: &str = "save.txt";
pub const VERSION: u32 = 3;
const MAX_HAIR: i32 = 99; // 집 하나의 머리카락 수 상한(세이브 값 검사용)
const MAX_SHOTS: usize = crate::film::HISTORY; // 저장하는 인증샷 기록 상한
const MAX_COORDS: usize = 256; // 쓰레기와 얼룩 좌표 목록 상한

pub struct Data {
    pub day: u8,
    pub verified: [bool; HOUSE_COUNT],
    pub visited: [bool; HOUSE_COUNT],
    pub hair_picked: [i32; HOUSE_COUNT],
    pub hair_extra: [i32; HOUSE_COUNT],
    pub paid: bool,
    pub loops: u32,
    pub shots: Vec<(usize, String)>,
    prints: String,
    pub clock_min: f32,
    pub px: f32,
    pub pz: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub scare_used: [bool; JUMP_COUNT],
    pub door_open: Vec<f32>,
    pub checks: [Checklist; HOUSE_COUNT],
    pub gone: Vec<(usize, usize)>,  // 집어 간 쓰레기 자리
    pub wiped: Vec<(usize, usize)>, // 닦은 얼룩 자리
    pub director_fired: String,     // 연출 발동 기록 "0101..."
    pub director_flags: u32,
    pub call: crate::last_call::Step,
    pub witness: String,
    pub evidence: String,
    pub map_key: String, // 세이브한 맵 이름(없으면 house)        // 연출 비트
    pub setpiece_fired: String,     // v10: 세트피스 발동 기록 "0101..."(없으면 빈 글)
    pub state_props: String,        // v10: 이상 현상 A 상태(집마다)
}

pub fn exists() -> bool {
    std::path::Path::new(PATH).exists()
}

// 임시 파일에 쓴 뒤 이름을 바꾼다. 쓰는 도중 꺼져도 예전 파일이 남는다.
pub fn write(s: &GameState) -> Result<(), String> {
    write_to(PATH, s)
}

// [menus_ux v12] 저장 한 칸(path)에 쓴다. 임시 파일(path + .tmp)에 다 쓴 뒤에만 본파일 이름으로 바꾼다.
// 쓰는 도중 실패해도 예전 저장은 그대로 남는다. 실패한 임시 파일은 지운다.
pub fn write_to(path: &str, s: &GameState) -> Result<(), String> {
    let tmp = format!("{path}.tmp");
    if let Err(e) = std::fs::write(&tmp, to_text(s)) {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("{tmp}: {e}"));
    }
    std::fs::rename(&tmp, path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("{path}: {e}")
    })
}

// 파일이 없으면 Ok(None). 있는데 읽지 못하거나 깨졌으면 Err.
pub fn read() -> Result<Option<Data>, String> {
    match std::fs::read_to_string(PATH) {
        Ok(text) => parse(&text).map(Some),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{PATH} 읽기 실패: {e}")),
    }
}

fn bools(a: &[bool]) -> String {
    a.iter().map(|b| if *b { "1" } else { "0" }).collect::<Vec<_>>().join(",")
}

fn ints<T: std::fmt::Display>(a: &[T]) -> String {
    a.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(",")
}

// "x,y;x,y" 형식
fn coords(v: &[(usize, usize)]) -> String {
    v.iter().map(|(x, y)| format!("{x},{y}")).collect::<Vec<_>>().join(";")
}

pub fn to_text(s: &GameState) -> String {
    let p = &s.progress;
    let shots: Vec<String> = s
        .phone
        .shots
        .iter()
        .skip(s.phone.shots.len().saturating_sub(MAX_SHOTS))
        .map(|sh| format!("{}|{}", sh.house, sh.clock))
        .collect();
    let doors: Vec<String> = crate::wire_world::house_door_open(s).iter().map(|o| format!("{:.3}", o)).collect();
    let checks: Vec<String> = p.checks.iter().map(checklist::to_bits).collect();
    let gone: Vec<(usize, usize)> = s
        .home
        .trash
        .iter()
        .copied()
        .filter(|&(x, y)| crate::wire_world::house_cell(s, x, y) != 't')
        .collect();
    let wiped: Vec<(usize, usize)> = s
        .home
        .stains
        .iter()
        .copied()
        .filter(|&(x, y)| crate::wire_world::house_cell(s, x, y) != 's')
        .collect();
    let lines: Vec<String> = vec![
        "; 세이브 파일. 게임이 자동으로 씁니다.".to_string(),
        format!("version={VERSION}"),
        format!("day={}", p.day),
        format!("map={}", s.map_id.key()),
        format!("last_call={}", s.call.step.id()),
        format!("witness={}", crate::witness::encode(s)),
        format!("evidence={}", s.call.negatives.serialize()),
        format!("verified={}", bools(&p.verified)),
        format!("visited={}", bools(&p.visited)),
        format!("hair_picked={}", ints(&p.hair_picked)),
        format!("hair_extra={}", ints(&p.hair_extra)),
        format!("paid={}", if p.paid { "1" } else { "0" }),
        format!("loops={}", p.loops),
        format!("shots={}", shots.join(";")),
        format!("prints={}", s.phone.roll.serialize()),
        format!("clock_min={:.2}", s.clock_min),
        format!("player_x={:.3}", s.player.x),
        format!("player_z={:.3}", s.player.z),
        format!("player_yaw={:.4}", s.player.yaw),
        format!("player_pitch={:.4}", s.player.pitch),
        format!("scare_used={}", bools(&s.scare.used)),
        format!("door_open={}", doors.join(",")),
        format!("checks={}", checks.join(";")),
        format!("gone={}", coords(&gone)),
        format!("wiped={}", coords(&wiped)),
        format!("director_fired={}", director::fired_to_string(&s.director)),
        format!("director_flags={}", s.director.flags),
        format!("setpiece_fired={}", crate::setpiece::fired_to_string(&s.setpiece)),
        format!("state_props={}", crate::state_props::to_text(&s.props)),
    ];
    let mut body = lines.join("\n");
    body.push('\n');
    body
}

pub fn parse(text: &str) -> Result<Data, String> {
    let mut m: HashMap<String, String> = HashMap::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with(';') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            return Err(format!("줄 형식 오류: {line}"));
        };
        m.insert(k.trim().to_string(), v.trim().to_string());
    }

    let ver: u32 = num(&m, "version")?;
    if ver != VERSION {
        return Err(format!("버전 불일치(파일 {ver}, 게임 {VERSION})"));
    }
    let day: u8 = num(&m, "day")?;
    if !(1..=DAY_MAX).contains(&day) {
        return Err("day 범위 오류".to_string());
    }
    let clock_min: f32 = num(&m, "clock_min")?;
    let px: f32 = num(&m, "player_x")?;
    let pz: f32 = num(&m, "player_z")?;
    let yaw: f32 = num(&m, "player_yaw")?;
    let pitch: f32 = num(&m, "player_pitch")?;
    if ![clock_min, px, pz, yaw, pitch].iter().all(|v| v.is_finite()) {
        return Err("실수 값 오류".to_string());
    }
    let door_open: Vec<f32> = get(&m, "door_open")?
        .split(',')
        .filter(|x| !x.trim().is_empty())
        .map(|x| {
            x.trim()
                .parse::<f32>()
                .ok()
                .filter(|v| v.is_finite())
                .ok_or_else(|| format!("door_open 값 오류: {x}"))
        })
        .collect::<Result<Vec<f32>, String>>()?;

    Ok(Data {
        day,
        verified: flags(&m, "verified")?,
        visited: flags(&m, "visited")?,
        hair_picked: clamp_counts(ints_arr(&m, "hair_picked")?),
        hair_extra: clamp_counts(ints_arr(&m, "hair_extra")?),
        paid: flags::<1>(&m, "paid")?[0],
        loops: num(&m, "loops")?,
        shots: parse_shots(get(&m, "shots")?)?,
        prints: m.remove("prints").unwrap_or_default(),
        clock_min,
        px,
        pz,
        yaw,
        pitch,
        scare_used: flags(&m, "scare_used")?,
        door_open,
        checks: parse_checks(get(&m, "checks")?)?,
        gone: parse_coords(get(&m, "gone")?)?,
        wiped: parse_coords(get(&m, "wiped")?)?,
        director_fired: get(&m, "director_fired")?.to_string(),
        director_flags: num(&m, "director_flags")?,
        witness: m.get("witness").cloned().unwrap_or_default(),
        evidence: m.get("evidence").cloned().unwrap_or_default(),
        call: crate::last_call::Step::parse(m.get("last_call").map(String::as_str)),
        map_key: m.get("map").cloned().unwrap_or_else(|| "house".to_string()),
        setpiece_fired: m.get("setpiece_fired").cloned().unwrap_or_default(), // v10: 옛 세이브는 빈 글
        state_props: m.get("state_props").cloned().unwrap_or_default(),
    })
}

// 세이브 값을 게임 상태에 넣는다. 맞지 않으면 Err를 돌려준다.
// 호출하는 쪽(main.rs)은 Err면 이 상태를 버리고 새 게임을 쓰므로, 적용 도중의 변경은 남지 않는다.
pub fn apply(s: &mut GameState, d: &Data) -> Result<(), String> {
    if d.door_open.len() != s.map.doors.len() {
        return Err("문 개수가 맞지 않습니다".to_string());
    }
    // 쓰레기와 얼룩 좌표는 맵에 원래 있던 자리여야 한다
    // 날 변화가 치운 칸(이제 '.')도 집어 간 자리로 받는다. 날 맵을 먼저 만들기 때문이다.
    if d.gone.iter().any(|&(x, y)| !s.home.trash.contains(&(x, y)) && s.map.cells.get(y).and_then(|r| r.get(x)).is_some_and(|&c| c != '.')) {
        return Err("쓰레기 위치가 맞지 않습니다".to_string());
    }
    if d.wiped.iter().any(|&(x, y)| !s.home.stains.contains(&(x, y)) && s.map.cells.get(y).and_then(|r| r.get(x)).is_some_and(|&c| c != '.')) {
        return Err("얼룩 위치가 맞지 않습니다".to_string());
    }
    // 문 상태를 먼저 맞춘 뒤 위치를 검사한다. 열린 문 칸에 선 상태가 벽으로 잘못 보이지 않게 한다.
    for (door, open) in s.map.doors.iter_mut().zip(d.door_open.iter()) {
        door.open = open.clamp(0.0, 1.0);
        door.target = door.open >= 0.5;
    }
    props::apply_saved(&mut s.map, &s.home, &d.gone, &d.wiped);
    let p = &mut s.progress;
    p.day = d.day;
    p.verified = d.verified;
    p.visited = d.visited;
    p.hair_picked = d.hair_picked;
    p.hair_extra = d.hair_extra;
    p.paid = d.paid;
    p.loops = d.loops;
    p.checks = d.checks;
    let pending_loop = crate::progress::loop_pending(p);
    if !pending_loop && d.map_key == "house" && player::blocked(&s.map, d.px, d.pz) {
        return Err("플레이어 위치가 벽 안입니다".to_string());
    }
    s.phone.shots = d
        .shots
        .iter()
        .map(|(h, c)| Shot { house: *h, clock: c.clone() })
        .collect();
    s.phone.roll = crate::film::Roll::restore(&d.prints, d.shots.len());
    s.clock_min = d.clock_min;
    if !pending_loop {
        crate::wire_world::enter_saved(s, &d.map_key); // 집이 아닌 맵이면 그 맵으로 옮긴다
    }
    s.player.x = d.px;
    s.player.z = d.pz;
    s.player.yaw = d.yaw;
    s.player.pitch = d.pitch;
    crate::last_call::restore(s, d.call);
    crate::witness::restore(s,&d.witness);
    if d.loops > 0 {
        s.call.negatives = crate::film::Roll::restore(&d.evidence, 3);
        s.call.evidence = s.call.negatives.evidence_mask();
    }
    s.scare.used = d.scare_used;
    s.scare.shots_seen = d.shots.len();
    // 저장 위치가 집 안이면 그 집을 마지막 집으로 본다(나올 때 2호 번쩍임이 빠지지 않게)
    s.scare.last_house = house_at_pos(d.px, d.pz);
    s.cur_house = if d.map_key == "house" { house_at_pos(d.px, d.pz).unwrap_or(0) } else { 0 };
    s.wipe_hold = 0.0;
    // 연출 발동 기록과 비트를 되돌린다. 이벤트 수가 달라 길이가 안 맞으면 발동 기록은 처음부터 다시 본다.
    // 이벤트 수가 바뀌어 길이가 안 맞으면 발동 기록을 버리고 처음부터 다시 본다(세이브를 버리지 않는다).
    if !director::fired_from_string(&mut s.director, &d.director_fired) {
        s.director.fired = vec![false; s.director.events.len()];
    }
    s.director.flags = d.director_flags;
    // v10: 세트피스 발동 기록과 이상 현상 A 상태. 옛 세이브(항목 없음)는 발동 기록을 처음부터 다시 본다.
    if !crate::setpiece::fired_from_string(&mut s.setpiece, &d.setpiece_fired) {
        s.setpiece.fired = vec![false; s.setpiece.events.len()];
    }
    s.setpiece.cooldown = 0.0;
    s.setpiece_live = crate::setpiece::live_new();
    s.props = crate::state_props::from_text(&d.state_props);
    s.director.cooldown = 0.0;
    s.light_mul = 1.0;
    s.light_secs = 0.0;
    // 이미 들른 집의 물소리는 다시 내지 않는다
    s.water_sfx = d.visited;
    s.client_msgs = Feed::new(); // 이어하기 때 1호 메시지가 다시 뜨지 않게 비운다
    s.toast = Feed::new();
    if pending_loop {
        // 엔딩 도중 저장된 기존 버전도 인증을 다시 받지 않고 복귀한다.
        crate::progress::finish_loop(s);
    }
    Ok(())
}

fn get<'a>(m: &'a HashMap<String, String>, k: &str) -> Result<&'a str, String> {
    m.get(k)
        .map(|s| s.as_str())
        .ok_or_else(|| format!("{k} 항목이 없습니다"))
}

fn num<T: FromStr>(m: &HashMap<String, String>, k: &str) -> Result<T, String> {
    get(m, k)?
        .parse::<T>()
        .map_err(|_| format!("{k} 값 오류"))
}

fn list<T: FromStr>(m: &HashMap<String, String>, k: &str, n: usize) -> Result<Vec<T>, String> {
    let parts: Vec<&str> = get(m, k)?.split(',').map(|p| p.trim()).collect();
    if parts.len() != n {
        return Err(format!("{k} 개수 오류"));
    }
    parts
        .iter()
        .map(|p| p.parse::<T>().map_err(|_| format!("{k} 값 오류: {p}")))
        .collect()
}

fn flags<const N: usize>(m: &HashMap<String, String>, k: &str) -> Result<[bool; N], String> {
    let v: Vec<u8> = list(m, k, N)?;
    let mut out = [false; N];
    for (i, x) in v.iter().enumerate() {
        out[i] = match *x {
            0 => false,
            1 => true,
            _ => return Err(format!("{k} 값은 0 또는 1이어야 합니다")),
        };
    }
    Ok(out)
}

fn ints_arr<const N: usize>(m: &HashMap<String, String>, k: &str) -> Result<[i32; N], String> {
    let v: Vec<i32> = list(m, k, N)?;
    v.try_into().map_err(|_| format!("{k} 개수 오류"))
}

// 머리카락 개수 값을 0~MAX_HAIR로 자른다(음수나 큰 값으로 그리기 루프가 멈추는 것을 막는다)
fn clamp_counts<const N: usize>(mut a: [i32; N]) -> [i32; N] {
    for v in a.iter_mut() {
        *v = (*v).clamp(0, MAX_HAIR);
    }
    a
}

// 집마다 "01010101" 여덟 글자, 집 사이는 ';'
fn parse_checks(v: &str) -> Result<[Checklist; HOUSE_COUNT], String> {
    let parts: Vec<&str> = v.split(';').map(str::trim).collect();
    if parts.len() != HOUSE_COUNT {
        return Err("checks 개수 오류".to_string());
    }
    let mut out = [checklist::new(); HOUSE_COUNT];
    for (i, p) in parts.iter().enumerate() {
        out[i] = checklist::from_bits(p).ok_or_else(|| format!("checks 값 오류: {p}"))?;
    }
    Ok(out)
}

fn parse_coords(v: &str) -> Result<Vec<(usize, usize)>, String> {
    let mut out = Vec::new();
    for part in v.split(';').map(str::trim).filter(|p| !p.is_empty()) {
        if out.len() >= MAX_COORDS {
            return Err("좌표 기록이 너무 많습니다".to_string());
        }
        let Some((x, y)) = part.split_once(',') else {
            return Err(format!("좌표 형식 오류: {part}"));
        };
        let x: usize = x.trim().parse().map_err(|_| format!("좌표 오류: {part}"))?;
        let y: usize = y.trim().parse().map_err(|_| format!("좌표 오류: {part}"))?;
        out.push((x, y));
    }
    Ok(out)
}

// "1|09:15;2|10:02" 형식. 집 번호는 1~5, 시각은 짧은 문자열
fn parse_shots(v: &str) -> Result<Vec<(usize, String)>, String> {
    let mut out = Vec::new();
    // 구버전은 저장할 때 제한이 없어 65장째부터 불러오기가 실패했다.
    for part in v.rsplit(';').map(str::trim).filter(|p| !p.is_empty()).take(MAX_SHOTS) {
        let Some((h, c)) = part.split_once('|') else {
            return Err(format!("사진 형식 오류: {part}"));
        };
        let house: usize = h
            .trim()
            .parse()
            .map_err(|_| format!("사진 집 번호 오류: {part}"))?;
        let clock = c.trim();
        if !(1..=HOUSE_COUNT).contains(&house) || clock.is_empty() || clock.len() > 8 {
            return Err(format!("사진 값 오류: {part}"));
        }
        out.push((house, clock.to_string()));
    }
    out.reverse();
    Ok(out)
}

