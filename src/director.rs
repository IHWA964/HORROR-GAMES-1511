// 연출 엔진. 이벤트 줄(데이터)을 읽고, 조건이 맞으면 동작 목록(Action)을 돌려준다.
// 소리, 조명, 화면 효과를 직접 부르지 않는다. game.rs가 돌려받은 Action을 보고 실제 호출을 한다.
// 그래서 이 파일은 raylib과 kira에 기대지 않는다. 기존 scare.rs의 3개 스케어는 건드리지 않는다.

// 집 번호 범위(1~4호 + 다섯 번째 집)와 날짜 범위(1~5일)
pub const MAX_HOUSE: usize = 5;
pub const MAX_DAY: usize = 5;

// 연출 하나가 나간 뒤 다음 연출까지 쉬는 시간(초). 연출이 몰려서 나오지 않게 한다.
pub const COOLDOWN_SEC: f32 = 25.0;

// 데이터에서 쓸 수 있는 소리 이름. 실제 파일 연결은 game.rs와 audio 쪽에서 한다.
pub const SFX_NAMES: [&str; 15] = [
    "paper_soak",
    "drain_gurgle",
    "stair_echo",
    "radio_static",
    "pipe_ring",
    "walk_on_water",
    "room_hum_lower",
    "hall_hum",
    "pulse_low",
    "drip_far",
    "knock_far",
    "hair_rustle",
    "silence_cut",
    "door_far",
    "tv_far", // v9: 옆집 TV 잡음(audio spatial.rs의 play_tv에 붙는다)
];

// 체크리스트 이름. 순서는 checklist.rs의 번호(TRASH=0 ... MIRROR=7)와 같아야 한다.
pub const CHECK_NAMES: [&str; 8] = [
    "trash", "floor", "window", "photo", "sink", "bed", "shoes", "mirror",
];

// 이벤트가 쓰는 비트 이름. 최대 32개(u32). 세이브에는 이 비트 값만 저장한다.
pub const FLAG_NAMES: [&str; 4] = ["hair_seen", "lamp_dim", "fridge_stop", "hint_shown"];

// 문구 키는 이 접두어로 시작해야 한다(data/lang/*.txt 의 director.* 줄).
pub const TEXT_PREFIX: &str = "director.";

// 화면 효과 이름
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ScreenFx {
    Flash,
    Shake,
    Vignette,
}

// 발동된 이벤트가 game.rs에 돌려주는 동작 하나
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Sfx(String),              // 효과음 이름 (SFX_NAMES 중 하나)
    Light { mul: f32, secs: f32 }, // 조명 배수(0~1)와 유지 시간(초)
    Screen(ScreenFx),         // 화면 효과
    SetFlag(usize),           // 비트 번호. 엔진이 내부에서 처리하고 out에는 넣지 않는다
    Text(String),             // 문구 키 (director.* 로 시작)
}

// 이벤트 하나. 조건이 None이면 "아무 때나"라는 뜻이다.
#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    pub id: String,
    pub house: Option<usize>,
    pub day: Option<usize>,
    pub cell: Option<(usize, usize)>,
    pub time: Option<(f32, f32)>,   // 게임 시계 분(0~1440). 시작 포함, 끝 제외
    pub check: Option<(usize, bool)>, // 체크리스트 항목 번호와 기대 상태(완료면 true)
    pub need: Option<usize>,        // 이 비트가 켜져 있어야 함
    pub no: Option<usize>,          // 이 비트가 꺼져 있어야 함
    pub actions: Vec<Action>,
}

// 판정에 쓰는 지금 상태. game.rs가 매 프레임 채워서 넘긴다.
pub struct Ctx {
    pub house: usize,               // 지금 있는 집 번호(복도면 0)
    pub day: usize,                 // 1~5
    pub cell: Option<(usize, usize)>, // 지금 칸(맵 좌표)
    pub clock_min: f32,             // 게임 시계(분)
    pub checks: u32,                // 체크리스트 완료 비트(bit i = CHECK_NAMES[i] 완료)
}

// 연출 상태. 이벤트 목록, 발동 기록, 비트, 쉬는 시간을 가진다.
pub struct Director {
    pub events: Vec<Event>,
    pub fired: Vec<bool>, // 이벤트마다 이미 나왔는지
    pub flags: u32,       // 이벤트 비트
    pub cooldown: f32,    // 남은 쉬는 시간(초)
}

impl Director {
    pub fn new(events: Vec<Event>) -> Director {
        let fired = vec![false; events.len()];
        Director {
            events,
            fired,
            flags: 0,
            cooldown: 0.0,
        }
    }
}

// ---------- 파싱 (텍스트 줄 -> Event) ----------

// 이름 목록에서 위치를 찾는다. 없으면 None.
fn index_of(names: &[&str], v: &str) -> Option<usize> {
    names.iter().position(|n| *n == v)
}

// "any"면 None, 아니면 f로 읽는다.
fn parse_opt<T>(v: &str, f: impl Fn(&str) -> Result<T, String>) -> Result<Option<T>, String> {
    if v == "any" {
        Ok(None)
    } else {
        f(v).map(Some)
    }
}

fn parse_house(v: &str) -> Result<usize, String> {
    v.parse::<usize>()
        .ok()
        .filter(|n| (1..=MAX_HOUSE).contains(n))
        .ok_or_else(|| format!("집 번호가 범위 밖: {v}"))
}

fn parse_day(v: &str) -> Result<usize, String> {
    v.parse::<usize>()
        .ok()
        .filter(|n| (1..=MAX_DAY).contains(n))
        .ok_or_else(|| format!("날짜가 범위 밖: {v}"))
}

// "cx,cy" 형식의 칸
fn parse_cell(v: &str) -> Result<(usize, usize), String> {
    let (a, b) = v
        .split_once(',')
        .ok_or_else(|| format!("칸 형식은 cx,cy: {v}"))?;
    let x = a.parse::<usize>().map_err(|_| format!("칸 숫자 아님: {a}"))?;
    let y = b.parse::<usize>().map_err(|_| format!("칸 숫자 아님: {b}"))?;
    Ok((x, y))
}

// "HH:MM" 를 그날 0시부터 흐른 분으로 바꾼다
fn hm_to_min(v: &str) -> Result<u32, String> {
    let (h, m) = v
        .split_once(':')
        .ok_or_else(|| format!("시각 형식은 HH:MM: {v}"))?;
    let h = h.parse::<u32>().map_err(|_| format!("시 숫자 아님: {v}"))?;
    let m = m.parse::<u32>().map_err(|_| format!("분 숫자 아님: {v}"))?;
    if h > 23 || m > 59 {
        return Err(format!("시각 범위 밖: {v}"));
    }
    Ok(h * 60 + m)
}

// "HH:MM-HH:MM" 구간. 시작이 끝보다 빨라야 한다.
fn parse_time(v: &str) -> Result<(f32, f32), String> {
    let (a, b) = v
        .split_once('-')
        .ok_or_else(|| format!("시간 형식은 HH:MM-HH:MM: {v}"))?;
    let s = hm_to_min(a)?;
    let e = hm_to_min(b)?;
    if s >= e {
        return Err(format!("시간 구간 순서 오류: {v}"));
    }
    Ok((s as f32, e as f32))
}

// "이름:0" 또는 "이름:1"
fn parse_check(v: &str) -> Result<(usize, bool), String> {
    let (name, val) = v
        .split_once(':')
        .ok_or_else(|| format!("체크 형식은 이름:0|1: {v}"))?;
    let i = index_of(&CHECK_NAMES, name)
        .ok_or_else(|| format!("알 수 없는 체크 항목: {name}"))?;
    let want = match val {
        "1" => true,
        "0" => false,
        _ => return Err(format!("체크 값은 0 또는 1: {v}")),
    };
    Ok((i, want))
}

// 비트 이름 -> 번호
fn flag_idx(v: &str) -> Result<usize, String> {
    index_of(&FLAG_NAMES, v).ok_or_else(|| format!("알 수 없는 비트: {v}"))
}

// 동작 하나. 예: sfx:hall_hum, light:0.8:2, screen:flash, flag:hair_seen, text:director.d1.hair
fn parse_action(s: &str) -> Result<Action, String> {
    let (kind, arg) = s
        .split_once(':')
        .ok_or_else(|| format!("동작 형식 오류: {s}"))?;
    match kind {
        "sfx" => {
            if index_of(&SFX_NAMES, arg).is_some() {
                Ok(Action::Sfx(arg.to_string()))
            } else {
                Err(format!("알 수 없는 소리: {arg}"))
            }
        }
        "light" => {
            let (m, sec) = arg
                .split_once(':')
                .ok_or_else(|| format!("light 형식은 light:배수:초: {arg}"))?;
            let mul = m.parse::<f32>().map_err(|_| format!("배수 숫자 아님: {m}"))?;
            let secs = sec.parse::<f32>().map_err(|_| format!("초 숫자 아님: {sec}"))?;
            if !(0.0..=1.0).contains(&mul) {
                return Err(format!("배수는 0~1: {m}"));
            }
            if !(0.0..=30.0).contains(&secs) {
                return Err(format!("초는 0~30: {sec}"));
            }
            Ok(Action::Light { mul, secs })
        }
        "screen" => match arg {
            "flash" => Ok(Action::Screen(ScreenFx::Flash)),
            "shake" => Ok(Action::Screen(ScreenFx::Shake)),
            "vignette" => Ok(Action::Screen(ScreenFx::Vignette)),
            _ => Err(format!("알 수 없는 화면 효과: {arg}")),
        },
        "flag" => Ok(Action::SetFlag(flag_idx(arg)?)),
        "text" => {
            if arg.starts_with(TEXT_PREFIX) && arg.len() > TEXT_PREFIX.len() {
                Ok(Action::Text(arg.to_string()))
            } else {
                Err(format!("문구 키는 director.으로 시작: {arg}"))
            }
        }
        _ => Err(format!("알 수 없는 동작: {kind}")),
    }
}

// 한 줄을 이벤트 하나로 바꾼다. 알 수 없는 키나 값이 있으면 Err.
pub fn parse_line(line: &str) -> Result<Event, String> {
    let mut ev = Event {
        id: String::new(),
        house: None,
        day: None,
        cell: None,
        time: None,
        check: None,
        need: None,
        no: None,
        actions: Vec::new(),
    };
    for tok in line.split_whitespace() {
        let (k, v) = tok
            .split_once('=')
            .ok_or_else(|| format!("key=value 아님: {tok}"))?;
        match k {
            "id" => ev.id = v.to_string(),
            "house" => ev.house = parse_opt(v, parse_house)?,
            "day" => ev.day = parse_opt(v, parse_day)?,
            "cell" => ev.cell = parse_opt(v, parse_cell)?,
            "time" => ev.time = parse_opt(v, parse_time)?,
            "check" => ev.check = parse_opt(v, parse_check)?,
            "need" => ev.need = parse_opt(v, flag_idx)?,
            "no" => ev.no = parse_opt(v, flag_idx)?,
            "do" => {
                for a in v.split(';') {
                    ev.actions.push(parse_action(a)?);
                }
            }
            _ => return Err(format!("알 수 없는 조건 키: {k}")),
        }
    }
    if ev.id.is_empty() {
        return Err("id가 없음".to_string());
    }
    if ev.actions.is_empty() {
        return Err(format!("do가 없음: {}", ev.id));
    }
    Ok(ev)
}

// 파일 전체 텍스트를 읽는다. 줄 단위로 읽고, 잘못된 줄은 버린 뒤 오류 목록에 적는다.
// 반환: (정상 이벤트 목록, 오류 문장 목록). 한 줄이 틀려도 나머지는 살린다.
pub fn load_text(src: &str) -> (Vec<Event>, Vec<String>) {
    let mut events: Vec<Event> = Vec::new();
    let mut errors: Vec<String> = Vec::new();
    for (n, raw) in src.lines().enumerate() {
        let line = raw.trim();
        // 빈 줄과 주석(# 또는 ;)은 건너뛴다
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
    (events, errors)
}

// ---------- 판정과 발동 ----------

// 조건이 모두 맞는지 본다. None인 조건은 건너뛴다.
fn matches(ev: &Event, ctx: &Ctx, flags: u32) -> bool {
    if let Some(h) = ev.house {
        if ctx.house != h {
            return false;
        }
    }
    if let Some(d) = ev.day {
        if ctx.day != d {
            return false;
        }
    }
    if let Some(c) = ev.cell {
        if ctx.cell != Some(c) {
            return false;
        }
    }
    if let Some((s, e)) = ev.time {
        if ctx.clock_min < s || ctx.clock_min >= e {
            return false;
        }
    }
    if let Some((i, want)) = ev.check {
        let got = (ctx.checks >> i) & 1 == 1;
        if got != want {
            return false;
        }
    }
    if let Some(i) = ev.need {
        if (flags >> i) & 1 == 0 {
            return false;
        }
    }
    if let Some(i) = ev.no {
        if (flags >> i) & 1 == 1 {
            return false;
        }
    }
    true
}

// 매 프레임 호출한다. 쉬는 시간이 끝났고 조건이 맞는 첫 이벤트 하나만 발동한다.
// 발동한 이벤트는 fired에 기록되어 다시 나오지 않는다. 동작은 out에 쌓는다.
// 반환: 발동한 이벤트의 번호(없으면 None).
pub fn update(d: &mut Director, ctx: &Ctx, dt: f32, out: &mut Vec<Action>) -> Option<usize> {
    d.cooldown = (d.cooldown - dt).max(0.0);
    if d.cooldown > 0.0 {
        return None;
    }
    for i in 0..d.events.len() {
        if d.fired[i] || !matches(&d.events[i], ctx, d.flags) {
            continue;
        }
        // 먼저 기록해서 같은 이벤트가 두 번 나오지 않게 한다
        d.fired[i] = true;
        d.cooldown = COOLDOWN_SEC;
        let acts = d.events[i].actions.clone();
        for a in acts {
            match a {
                Action::SetFlag(b) => d.flags |= 1u32 << b,
                other => out.push(other),
            }
        }
        return Some(i);
    }
    None
}

// ---------- 세이브 보조 (선택) ----------

// 발동 기록을 "0101..." 문자열로 바꾼다. 이벤트 순서가 데이터 파일과 같아야 맞는다.
pub fn fired_to_string(d: &Director) -> String {
    d.fired.iter().map(|f| if *f { '1' } else { '0' }).collect()
}

// 문자열을 읽어 발동 기록을 되돌린다. 길이가 다르면 아무것도 바꾸지 않고 false.
pub fn fired_from_string(d: &mut Director, s: &str) -> bool {
    if s.len() != d.fired.len() {
        return false;
    }
    for (i, c) in s.chars().enumerate() {
        d.fired[i] = c == '1';
    }
    true
}
