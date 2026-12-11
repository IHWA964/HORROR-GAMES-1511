// 대형 세트피스 B1~B8: 조건 판정, 발동 기록, 순수 연출 계산.
// raylib과 kira를 부르지 않는다. 그리기와 소리는 game.rs와 render 쪽이 이 파일의 값을 받아서 한다.
// 점프스케어는 이 파일에 없다. 세트피스는 한 번만 나오고 발동 기록(0101 문자열)으로 세이브에 남는다.
// 컴파일 확인 안 됨(이 환경에는 cargo가 없다). 새 호출은 raylib과 kira를 쓰지 않는 std 기능뿐이다.
use std::collections::VecDeque;
use std::f32::consts::TAU;

use crate::audio::sfxgen;
use crate::map::{CELL, WALL_H};

// 데이터 파일(연출 이벤트와 세트피스 발동 조건). 글은 컴파일할 때 넣는다.
pub const DATA_TEXT: &str = include_str!("../data/director/events_setpieces.txt");
// 세트피스 조명 패턴 파일(lighting_patterns::load로 읽는다)
pub const PATTERN_PATH: &str = "data/lighting/setpiece_patterns.txt";
// 세트피스 조명 패턴 파일이 쓰는 줄 수(테스트가 확인한다)
pub const PATTERN_LINES: usize = 6;

// 세트피스가 끝난 뒤 다음 연출까지 쉬는 시간(초). director의 25초와 같은 값.
pub const COOLDOWN_SEC: f32 = 25.0;
pub const MAX_DAY: usize = 5;
pub const MAX_HOUSE: usize = 5; // 0은 복도, 1~5는 집
pub const MAX_LOOP: usize = 9;

// B2: 발소리 메아리 지연(초)
pub const ECHO_DELAY_SECS: f32 = 0.6;
// B4: 거울 속 청소부가 따라오는 지연(초)
pub const MIRROR_LAG_SECS: f32 = 0.4;
// B5: 폰 화면이 방을 보여주는 지연(초)
pub const PHONE_LAG_SECS: f32 = 0.5;
// B6: 머리카락이 떨어지는 속도(m/s)와 새로 떨어뜨리는 간격(초)
pub const FALL_SPEED: f32 = 0.35;
pub const FALL_EVERY_SECS: f32 = 2.5;
// B8: 시계가 되돌아가는 분
pub const CLOCK_BACK_MIN: f32 = 3.0;
// B3: 문이 모두 닫히는 구간(세트피스 시작부터 흐른 초). sp_b3_doors_sync.txt 의 sound 단계와 맞춘다.
pub const DOOR_SYNC_WINDOWS: [(f32, f32); 3] = [(40.0, 43.0), (45.0, 48.0), (98.0, 101.0)];

// 세트피스 시퀀스 이름(번호 0~7이 B1~B8). 파일 이름은 data/sequences/<이름>.txt
pub const DOOR_SHUT: &str = "sp_d1_door_shut";
pub const WATER_WATCH: &str = "sp_d2_water_watch";
pub const SEQ_NAMES: [&str; 10] = [
    "sp_b1_flood",
    "sp_b2_hall_stretch",
    "sp_b3_doors_sync",
    "sp_b4_mirror_lag",
    "sp_b5_phone_lag",
    "sp_b6_ceiling_hair",
    "sp_b7_sofa_figure",
    "sp_b8_clock_back",
    DOOR_SHUT,
    WATER_WATCH,
];

// 세트피스 전용 소리 이름. sequence.rs(sound=)와 game.rs(play_seq_sound)가 이 목록을 함께 쓴다.
pub const SP_SOUND_NAMES: [&str; 6] = [
    "water_rise",
    "hall_stretch",
    "doors_sync",
    "mirror_step",
    "hair_fall",
    "tv_far",
];
// B2 메아리 발소리(코드가 소리를 낸다. 시퀀스 글에는 나오지 않는다)
pub const ECHO_SOUND: &str = "echo_step";
// 세트피스 전용 응시 대상 이름. sequence.rs(gaze=)가 쓴다. game.rs gaze_point가 위치를 준다.
pub const SP_GAZE_NAMES: [&str; 2] = ["ceiling", "mirror"];

// 이상 현상 A(미세 변화) 이름
pub const STATE_NAMES: [&str; 7] = [
    "hair_move",
    "water_nudge",
    "cup_shift",
    "shoe_shift",
    "check_undo",
    "photo_mismatch",
    "cup_full",
];

// 세트피스 번호마다 쓰는 조명 패턴 이름(setpiece_patterns.txt 또는 patterns.txt에 있어야 한다)
pub const PATTERN_BY_SP: [&str; 10] = [
    "tint_drown",
    "breath_long",
    "triple_dip",
    "breath_long",
    "steady",
    "tube_weak",
    "tube_dying",
    "steady",
    "tube_weak",
    "steady",
];

// 발동한 동작 하나. 세트피스 시작, A 상태 변화, 문구 띄우기 중 하나다.
#[derive(Clone, Debug, PartialEq)]
pub enum Fire {
    Seq(String),   // 세트피스 시퀀스 이름(SEQ_NAMES 중 하나)
    State(String), // A 상태 이름(STATE_NAMES 중 하나)
    Text(String),  // 문구 키(director. 으로 시작)
}

// 맵 칸의 사각형 범위(양 끝 포함)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Zone {
    pub x0: usize,
    pub y0: usize,
    pub x1: usize,
    pub y1: usize,
}

// 이벤트 하나. 조건이 None이면 아무 때나라는 뜻이다.
#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    pub id: String,
    pub day: Option<usize>,
    pub house: Option<usize>,
    pub zone: Option<Zone>,
    pub time: Option<(f32, f32)>, // 게임 시계 분. 시작 포함, 끝 제외
    pub loop_min: Option<u32>,    // 루프 횟수가 이 값 이상이어야 함
    pub after: Option<String>,    // 이 id가 먼저 발동했어야 함
    pub fire: Fire,
}

// 판정에 쓰는 지금 상태. game.rs가 매 프레임 채운다.
pub struct Ctx {
    pub house: usize,               // 지금 집 번호(복도면 0)
    pub day: usize,                 // 1~5
    pub cell: Option<(usize, usize)>, // 지금 칸
    pub clock_min: f32,             // 게임 시계(분)
    pub loops: u32,                 // 루프 횟수
}

// 발동 엔진. 이벤트 목록, 발동 기록, 쉬는 시간을 가진다.
pub struct Engine {
    pub events: Vec<Event>,
    pub fired: Vec<bool>, // 이벤트마다 이미 나왔는지
    pub cooldown: f32,    // 남은 쉬는 시간(초)
}

pub fn new(events: Vec<Event>) -> Engine {
    let fired = vec![false; events.len()];
    Engine { events, fired, cooldown: 0.0 }
}

// ---------- 파싱 ----------

// "any"면 None, 아니면 f로 읽는다.
fn opt<T>(v: &str, f: impl Fn(&str) -> Result<T, String>) -> Result<Option<T>, String> {
    if v == "any" {
        Ok(None)
    } else {
        f(v).map(Some)
    }
}

// 0 이상 hi 이하의 숫자
fn parse_num(s: &str, lo: usize, hi: usize, what: &str) -> Result<usize, String> {
    let n = s
        .parse::<usize>()
        .map_err(|_| format!("{what} 숫자 아님: {s}"))?;
    if n < lo || n > hi {
        return Err(format!("{what} 범위 밖: {s}"));
    }
    Ok(n)
}

// "HH:MM" 를 그날 0시부터 흐른 분으로 바꾼다
fn hm(v: &str) -> Result<u32, String> {
    let (h, m) = v
        .split_once(':')
        .ok_or_else(|| format!("시각 형식은 HH:MM: {v}"))?;
    let h: u32 = h.parse().map_err(|_| format!("시 숫자 아님: {v}"))?;
    let m: u32 = m.parse().map_err(|_| format!("분 숫자 아님: {v}"))?;
    if h > 23 || m > 59 {
        return Err(format!("시각 범위 밖: {v}"));
    }
    Ok(h * 60 + m)
}

// "HH:MM-HH:MM" 구간
fn parse_time(v: &str) -> Result<(f32, f32), String> {
    let (a, b) = v
        .split_once('-')
        .ok_or_else(|| format!("시간 형식은 HH:MM-HH:MM: {v}"))?;
    let s = hm(a)?;
    let e = hm(b)?;
    if s >= e {
        return Err(format!("시간 구간 순서 오류: {v}"));
    }
    Ok((s as f32, e as f32))
}

// "x0,y0,x1,y1" 사각형 칸
fn parse_zone(v: &str) -> Result<Zone, String> {
    let mut p: Vec<usize> = Vec::new();
    for s in v.split(',') {
        let n = s
            .parse::<usize>()
            .map_err(|_| format!("칸 숫자 아님: {s}"))?;
        p.push(n);
    }
    if p.len() != 4 {
        return Err(format!("칸 형식은 x0,y0,x1,y1: {v}"));
    }
    let z = Zone { x0: p[0], y0: p[1], x1: p[2], y1: p[3] };
    if z.x0 > z.x1 || z.y0 > z.y1 {
        return Err(format!("칸 범위 순서 오류: {v}"));
    }
    Ok(z)
}

// 동작 하나. 예: seq:sp_b1_flood, state:hair_move, text:director.v10.c1
fn parse_fire(v: &str) -> Result<Fire, String> {
    let (k, arg) = v
        .split_once(':')
        .ok_or_else(|| format!("동작 형식 오류: {v}"))?;
    match k {
        "seq" => {
            if SEQ_NAMES.contains(&arg) || crate::cinema_seq::is_name(arg) {
                Ok(Fire::Seq(arg.to_string()))
            } else {
                Err(format!("알 수 없는 세트피스: {arg}"))
            }
        }
        "state" => {
            if STATE_NAMES.contains(&arg) {
                Ok(Fire::State(arg.to_string()))
            } else {
                Err(format!("알 수 없는 상태: {arg}"))
            }
        }
        "text" => {
            if arg.starts_with("director.") && arg.len() > 9 {
                Ok(Fire::Text(arg.to_string()))
            } else {
                Err(format!("문구 키는 director.으로 시작: {arg}"))
            }
        }
        _ => Err(format!("알 수 없는 동작: {k}")),
    }
}

// 한 줄을 이벤트 하나로 바꾼다.
pub fn parse_line(line: &str) -> Result<Event, String> {
    let mut ev = Event {
        id: String::new(),
        day: None,
        house: None,
        zone: None,
        time: None,
        loop_min: None,
        after: None,
        fire: Fire::Text(String::new()),
    };
    let mut has_do = false;
    for tok in line.split_whitespace() {
        let (k, v) = tok
            .split_once('=')
            .ok_or_else(|| format!("key=value 아님: {tok}"))?;
        match k {
            "id" => ev.id = v.to_string(),
            "day" => ev.day = opt(v, |s| parse_num(s, 1, MAX_DAY, "날짜"))?,
            "house" => ev.house = opt(v, |s| parse_num(s, 0, MAX_HOUSE, "집"))?,
            "zone" => ev.zone = opt(v, parse_zone)?,
            "time" => ev.time = opt(v, parse_time)?,
            "loop" => ev.loop_min = opt(v, |s| parse_num(s, 1, MAX_LOOP, "루프"))?.map(|n| n as u32),
            "after" => ev.after = if v == "none" { None } else { Some(v.to_string()) },
            "do" => {
                ev.fire = parse_fire(v)?;
                has_do = true;
            }
            _ => return Err(format!("알 수 없는 조건 키: {k}")),
        }
    }
    if ev.id.is_empty() {
        return Err("id가 없음".to_string());
    }
    if !has_do {
        return Err(format!("do가 없음: {}", ev.id));
    }
    Ok(ev)
}

// 파일 전체를 읽는다. 틀린 줄은 버리고 오류 문장을 모은다. (이벤트 목록, 오류 목록)
pub fn load_text(src: &str) -> (Vec<Event>, Vec<String>) {
    let mut events: Vec<Event> = Vec::new();
    let mut errors: Vec<String> = Vec::new();
    for (n, raw) in src.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        match parse_line(line) {
            Ok(ev) => {
                if events.iter().any(|e| e.id == ev.id) {
                    errors.push(format!("{}줄: id 중복 {}", n + 1, ev.id));
                } else {
                    events.push(ev);
                }
            }
            Err(e) => errors.push(format!("{}줄: {}", n + 1, e)),
        }
    }
    // after로 가리키는 id가 실제로 있는지 본다
    for ev in &events {
        if let Some(a) = &ev.after {
            if !events.iter().any(|e| &e.id == a) {
                errors.push(format!("after 대상 없음: {} -> {}", ev.id, a));
            }
        }
    }
    (events, errors)
}

// ---------- 판정과 발동 ----------

// 조건이 모두 맞는지 본다. after는 그 이벤트가 이미 발동했는지 본다.
fn matches(ev: &Event, ctx: &Ctx, events: &[Event], fired: &[bool]) -> bool {
    if let Some(d) = ev.day {
        if ctx.day != d {
            return false;
        }
    }
    if let Some(h) = ev.house {
        if ctx.house != h {
            return false;
        }
    }
    if let Some(z) = ev.zone {
        match ctx.cell {
            Some((x, y)) if x >= z.x0 && x <= z.x1 && y >= z.y0 && y <= z.y1 => {}
            _ => return false,
        }
    }
    if let Some((s, e)) = ev.time {
        if ctx.clock_min < s || ctx.clock_min >= e {
            return false;
        }
    }
    if let Some(n) = ev.loop_min {
        if ctx.loops < n {
            return false;
        }
    }
    if let Some(a) = &ev.after {
        let done = events
            .iter()
            .position(|x| &x.id == a)
            .map(|k| fired[k])
            .unwrap_or(false);
        if !done {
            return false;
        }
    }
    true
}

// 매 프레임 호출한다. busy는 세트피스 시퀀스가 도는 중인지(그때는 다른 연출을 내지 않는다).
// 쉬는 시간이 끝나면 조건에 맞는 연출 하나를 발동한다. 발동 기록은 원래 목록 순서로 남긴다.
pub fn update(e: &mut Engine, ctx: &Ctx, dt: f32, busy: bool) -> Option<Fire> {
    e.cooldown = (e.cooldown - dt).max(0.0);
    if busy || e.cooldown > 0.0 {
        return None;
    }
    // 같은 집의 긴 연출이 먼저 시작하면 FO 2의 짧은 발동 시간대를 통째로 놓친다.
    let (i, event) = e.events.iter().enumerate()
        .filter(|(i, ev)| !e.fired[*i] && matches(ev, ctx, &e.events, &e.fired))
        .min_by_key(|(_, ev)| !matches!(&ev.fire, Fire::Seq(name) if name == DOOR_SHUT || name == WATER_WATCH))?;
    e.fired[i] = true;
    e.cooldown = COOLDOWN_SEC;
    Some(event.fire.clone())
}

// 세이브: 발동 기록을 "0101..." 문자열로 바꾼다(director와 같은 방식).
pub fn fired_to_string(e: &Engine) -> String {
    e.fired.iter().map(|f| if *f { '1' } else { '0' }).collect()
}

// 세이브: 문자열을 읽어 발동 기록을 되돌린다. 길이가 다르면 아무것도 바꾸지 않고 false.
pub fn fired_from_string(e: &mut Engine, s: &str) -> bool {
    let old_fo2_save = s.len() + 2 == e.fired.len()
        && e.events[s.len()].id == "v13_d1_door_shut"
        && e.events[s.len() + 1].id == "v13_d2_water_watch";
    if (s.len() != e.fired.len() && !old_fo2_save) || !s.bytes().all(|b| matches!(b, b'0' | b'1')) {
        return false;
    }
    for (i, fired) in e.fired.iter_mut().enumerate() {
        *fired = s.as_bytes().get(i) == Some(&b'1');
    }
    true
}

// 세트피스 이름을 번호(0~7)로 바꾼다.
pub fn sp_index(name: &str) -> Option<usize> {
    SEQ_NAMES.iter().position(|n| *n == name)
}

// ---------- 지연 버퍼(B4 거울, B5 폰) ----------

// 값을 시간과 함께 쌓아 두었다가, secs 초 전 값을 돌려준다.
#[derive(Clone, Debug)]
pub struct Lag<T: Copy> {
    pub buf: VecDeque<(f32, T)>,
    pub secs: f32,
}

impl<T: Copy> Lag<T> {
    pub fn new(secs: f32) -> Lag<T> {
        Lag { buf: VecDeque::new(), secs }
    }

    // 새 값을 넣고, 지연에 필요 없는 오래된 값은 버린다
    pub fn push(&mut self, now: f32, v: T) {
        self.buf.push_back((now, v));
        while self.buf.len() > 2 && self.buf[1].0 <= now - self.secs {
            self.buf.pop_front();
        }
    }

    // secs 초 전 값. 아직 그만큼 쌓이지 않았으면 가장 오래된 값을 쓴다.
    pub fn at(&self, now: f32) -> Option<T> {
        let target = now - self.secs;
        let mut out: Option<T> = None;
        for &(t, v) in self.buf.iter() {
            if t <= target {
                out = Some(v);
            } else {
                break;
            }
        }
        out.or_else(|| self.buf.front().map(|p| p.1))
    }
}

// ---------- 세트피스 실행 상태 ----------

// 머리카락 한 가닥(B6). 위치는 세계 좌표(m)다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fall {
    pub x: f32,
    pub z: f32,
    pub y: f32,
}

// 세트피스가 도는 동안 쓰는 상태. game.rs가 들고 매 프레임 live_tick을 부른다.
pub struct Live {
    pub active: Option<usize>, // 지금 도는 세트피스 번호(0~7)
    pub t: f32,                // 세트피스 시작 뒤 흐른 시간(초)
    pub spawn_t: f32,          // B6 머리카락 떨어뜨리기 시계
    pub seed: u32,             // 머리카락 위치 씨앗(결정적)
    pub yaw_lag: Lag<f32>,    // B4 거울용 플레이어 방향 지연
    pub house_lag: Lag<usize>, // B5 폰용 집 번호 지연
    pub echo: VecDeque<f32>,  // B2 발소리 메아리 대기열(발소리가 난 시각)
    pub falls: Vec<Fall>,     // B6 떨어지는 머리카락
    pub door_shut: bool,      // D1 자동으로 닫히는 문만 반쯤 열린 상태로 유지
    pub water_watch: f32,    // D2 컵을 본 누적 시간
}

pub fn live_new() -> Live {
    Live {
        active: None,
        t: 0.0,
        spawn_t: 0.0,
        seed: 0x5EED_0006,
        yaw_lag: Lag::new(MIRROR_LAG_SECS),
        house_lag: Lag::new(PHONE_LAG_SECS),
        echo: VecDeque::new(),
        falls: Vec::new(),
        door_shut: false,
        water_watch: 0.0,
    }
}

// 매 프레임: active는 지금 재생 중인 시퀀스 이름(없으면 None), now는 연출 시각(초),
// yaw는 플레이어 방향, house는 지금 집 번호, room_center는 천장 아래 세계 좌표(B6).
pub fn live_tick(l: &mut Live, active: Option<&str>, dt: f32, now: f32, yaw: f32, house: usize, room_center: (f32, f32)) {
    let idx = active.and_then(sp_index);
    if idx != l.active {
        l.active = idx;
        l.t = 0.0;
        l.spawn_t = 0.0;
        l.falls.clear();
        l.echo.clear();
        l.door_shut = false;
        l.water_watch = 0.0;
    }
    if l.active.is_some() {
        l.t += dt;
    }
    l.yaw_lag.push(now, yaw);
    l.house_lag.push(now, house);
    step_falls(&mut l.falls, dt);
    if l.active == Some(5) {
        l.spawn_t += dt;
        if l.spawn_t >= FALL_EVERY_SECS {
            l.spawn_t -= FALL_EVERY_SECS;
            l.seed = l.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            spawn_fall(&mut l.falls, l.seed, room_center);
        }
    }
}

// B2: 플레이어가 한 걸음 디딜 때 부른다(B2 중에만 메아리를 쌓는다)
pub fn on_step(l: &mut Live, now: f32) {
    if l.active == Some(1) {
        l.echo.push_back(now);
    }
}

// B2: 메아리 발소리를 낼 때가 됐는지. 맞으면 true 하고 대기열에서 뺀다.
pub fn echo_due(l: &mut Live, now: f32) -> bool {
    let mut hit = false;
    while let Some(&t) = l.echo.front() {
        if t + ECHO_DELAY_SECS <= now {
            l.echo.pop_front();
            hit = true;
        } else {
            break;
        }
    }
    hit
}

// B6: 머리카락 하나를 천장에 만든다. 씨앗으로 자리를 흔든다.
pub fn spawn_fall(falls: &mut Vec<Fall>, seed: u32, center: (f32, f32)) {
    let dx = unit(seed) * 0.6;
    let dz = unit(seed.wrapping_add(7)) * 0.6;
    falls.push(Fall { x: center.0 + dx, z: center.1 + dz, y: WALL_H });
}

// B6: 떨어뜨리기. 바닥에 닿은 머리카락은 소리 없이 사라진다.
pub fn step_falls(falls: &mut Vec<Fall>, dt: f32) {
    for f in falls.iter_mut() {
        f.y -= FALL_SPEED * dt;
    }
    falls.retain(|f| f.y > 0.0);
}

// 씨앗으로 -1~1 값을 만든다(같은 씨앗이면 같은 값)
fn unit(seed: u32) -> f32 {
    ((seed >> 8) % 1000) as f32 / 500.0 - 1.0
}

// ---------- 화면 값 계산(순수) ----------

// B1: 물이 차는 정도 0~1(처음 부드럽게, 끝에서 부드럽게 멈춘다)
pub fn water_level(t: f32, total: f32) -> f32 {
    if total <= 0.0 {
        return 1.0;
    }
    let p = (t / total).clamp(0.0, 1.0);
    p * p * (3.0 - 2.0 * p)
}

// B2: 복도가 넓어지는 FOV 더하기(도). 30초 뒤부터 천천히, 최대 6도.
pub fn hall_fov_add(t: f32) -> f32 {
    ((t - 30.0) / 120.0).clamp(0.0, 1.0) * 6.0
}

// B3: 지금 문이 모두 닫힌 구간인지
pub fn door_sync_closed(t: f32) -> bool {
    DOOR_SYNC_WINDOWS.iter().any(|(a, b)| t >= *a && t < *b)
}

// B7: 실루엣 투명도 0~0.6. 플레이어가 2.5m 안으로 가까워지면 0이 된다(없어진다).
pub fn silhouette_alpha(dist_m: f32, t: f32) -> f32 {
    if dist_m < 2.5 {
        return 0.0;
    }
    ((t - 20.0) / 20.0).clamp(0.0, 1.0) * 0.6
}

// B8: 표시하는 시각(분). 세트피스 중에는 3분 전을 보여준다. 게임 시계는 그대로다.
pub fn clock_shown(real_min: f32, active: bool) -> f32 {
    if active {
        (real_min - CLOCK_BACK_MIN).max(0.0)
    } else {
        real_min
    }
}

// 분을 HH:MM 글로 바꾼다(하루 1440분 안에서 감싼다)
pub fn clock_text(min: f32) -> String {
    let m = (min.max(0.0) as u32) % 1440;
    format!("{:02}:{:02}", m / 60, m % 60)
}

// B6 머리카락 칸에 해당하는 세계 좌표 중심 (칸 중심)
pub fn cell_center(cx: usize, cy: usize) -> (f32, f32) {
    (cx as f32 * CELL + CELL * 0.5, cy as f32 * CELL + CELL * 0.5)
}

// ---------- 합성 소리(음원 파일이 없을 때 코드로 만든다) ----------

const RATE_F: f32 = 44100.0;

// 씨앗 없는 -1~1 잡음(샘플 번호로 해시)
fn noise(i: usize) -> f32 {
    let mut x = (i as u32).wrapping_mul(2_654_435_761);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    (x as f32 / u32::MAX as f32) * 2.0 - 1.0
}

// 처음과 끝 0.03초를 페이드로 줄인다(루프와 끊김 방지)
fn edge(i: usize, n: usize) -> f32 {
    let e = (0.03 * RATE_F) as usize;
    if e == 0 {
        return 1.0;
    }
    if i < e {
        i as f32 / e as f32
    } else if i + e > n {
        (n - i) as f32 / e as f32
    } else {
        1.0
    }
}

// 소리 이름으로 샘플을 만든다. 모르는 이름이면 None. 재생 쪽(spatial.rs)이 한 번만 부른다.
pub fn synth(name: &str) -> Option<Vec<f32>> {
    match name {
        "water_rise" => Some(sweep(4.0, 120.0, 260.0, 0.05)),
        "hall_stretch" => Some(sweep(4.0, 60.0, 40.0, 0.08)),
        "doors_sync" => Some(knock(0.5, 90.0, 18.0)),
        "mirror_step" => Some(knock(0.35, 260.0, 22.0)),
        "hair_fall" => Some(rustle(1.5)),
        "echo_step" => Some(knock(0.25, 180.0, 30.0)),
        _ => None,
    }
}

// 음높이가 f0에서 f1으로 천천히 바뀌는 소리 + 약한 잡음
fn sweep(secs: f32, f0: f32, f1: f32, noise_amt: f32) -> Vec<f32> {
    let n = sfxgen::count(secs);
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let p = i as f32 / n as f32;
        let t = i as f32 / RATE_F;
        let f = f0 + (f1 - f0) * p;
        let s = (TAU * f * t).sin() * 0.25 + noise(i) * noise_amt;
        out.push(s * edge(i, n));
    }
    out
}

// 짧은 똑 소리: 낮은 음이 빨리 줄어든다
fn knock(secs: f32, freq: f32, decay: f32) -> Vec<f32> {
    let n = sfxgen::count(secs);
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / RATE_F;
        let tone = (TAU * freq * t).sin() * (-t * decay).exp() * 0.6;
        let hiss = noise(i) * (-t * decay * 2.0).exp() * 0.25;
        out.push((tone + hiss) * edge(i, n));
    }
    out
}

// 머리카락이 천장에서 내려오는 마른 스침 소리
fn rustle(secs: f32) -> Vec<f32> {
    let n = sfxgen::count(secs);
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let p = i as f32 / n as f32;
        out.push(noise(i) * 0.15 * (1.0 - p) * (1.0 - p) * edge(i, n));
    }
    out
}

// 세트피스 시퀀스 글을 번호로 찾는다(컴파일할 때 넣는다). 모르는 이름이면 None.
pub fn seq_text(name: &str) -> Option<&'static str> {
    match name {
        "sp_b1_flood" => Some(include_str!("../data/sequences/sp_b1_flood.txt")),
        "sp_b2_hall_stretch" => Some(include_str!("../data/sequences/sp_b2_hall_stretch.txt")),
        "sp_b3_doors_sync" => Some(include_str!("../data/sequences/sp_b3_doors_sync.txt")),
        "sp_b4_mirror_lag" => Some(include_str!("../data/sequences/sp_b4_mirror_lag.txt")),
        "sp_b5_phone_lag" => Some(include_str!("../data/sequences/sp_b5_phone_lag.txt")),
        "sp_b6_ceiling_hair" => Some(include_str!("../data/sequences/sp_b6_ceiling_hair.txt")),
        "sp_b7_sofa_figure" => Some(include_str!("../data/sequences/sp_b7_sofa_figure.txt")),
        "sp_b8_clock_back" => Some(include_str!("../data/sequences/sp_b8_clock_back.txt")),
        DOOR_SHUT => Some(include_str!("../data/sequences/sp_d1_door_shut.txt")),
        WATER_WATCH => Some(include_str!("../data/sequences/sp_d2_water_watch.txt")),
        _ => crate::cinema_seq::text(name),
    }
}

// ---------- 도우미 ----------

// 세트피스 번호로 조명 패턴 이름을 고른다(pattern_of)
pub fn pattern_of(idx: usize) -> &'static str {
    PATTERN_BY_SP[idx % SEQ_NAMES.len()]
}
