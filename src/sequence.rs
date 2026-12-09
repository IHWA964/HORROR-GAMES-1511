// 시퀀스 엔진. data/sequences/*.txt 의 단계 줄을 읽고, 시간에 맞춰 지금 단계를 알려 준다.
// 그리기와 소리는 하지 않는다. game.rs가 지금 단계를 보고 화면과 소리를 낸다.
// 그래서 이 파일은 raylib과 kira에 기대지 않는다. 컴파일 확인 안 됨.

// 한 단계의 최대 시간(초)
pub const MAX_STEP_SECS: f32 = 30.0;
// 입력 잠금 단계의 최대 시간(초). 짧게 둔다. 길면 플레이어가 멈춘 것처럼 느낀다.
pub const MAX_LOCK_SECS: f32 = 3.0;

// 단계 종류. wait는 입력이 열려 있고, lock은 입력이 잠겨 있다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Black,   // 검은 화면 유지
    FadeIn,  // 검은 화면에서 밝아짐
    FadeOut, // 밝은 화면에서 어두워짐
    Wait,    // 기다림(입력 열림)
    Sound,   // 소리 한 번(sound= 이름)
    Caption, // 자막 한 줄(sub= 키)
    Lock,    // 기다림(입력 잠금)
}

// 줄에 쓸 수 있는 단계 이름
#[allow(dead_code)] // 디버그 출력용 종류 이름. 진단 화면을 만들면 삭제 대신 사용
pub const KIND_NAMES: [&str; 7] = ["black", "fade_in", "fade_out", "wait", "sound", "caption", "lock"];
// 소리 이름. game.rs가 기존 소리 함수에 붙인다.
pub const SOUND_NAMES: [&str; 17] = [
    "notify",
    "door",
    "door_far",
    "drip_far",
    "hall_hum",
    "room_hum_lower",
    "silence_cut",
    "pulse_low",
    "water_rise",
    "hall_stretch",
    "doors_sync",
    "mirror_step",
    "hair_fall",
    "tv_far",
    "cup_drop",
    "tap_drip",
    "elevator_bell",
];
// 카메라 응시 대상 이름. game.rs가 좌표로 바꾼다.
pub const GAZE_NAMES: [&str; 9] = ["hall_end", "phone", "key", "door", "door_end", "cup", "floor", "ceiling", "mirror"];
// 자막 키 접두. 문구는 en.txt와 ko.txt에 있어야 한다.
pub const SUB_PREFIXES: [&str; 4] = ["seq.", "hud.", "ending.", "director."];

// 단계 하나
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub kind: Kind,
    pub secs: f32,
    pub sound: Option<String>,
    pub sub: Option<String>,
    pub gaze: Option<String>,
}

// 시퀀스 하나
#[derive(Clone, Debug, PartialEq)]
pub struct Seq {
    pub name: String,
    pub skip: bool, // 건너뛰기 키를 쓸 수 있는지
    pub steps: Vec<Step>,
}

// 재생 상태
pub struct Runner {
    pub seq: Seq,
    pub idx: usize, // 지금 단계 번호
    pub t: f32,     // 지금 단계에서 흐른 시간(초)
    pub done: bool,
}

// 단계 이름을 종류로 바꾼다. 모르는 이름이면 None.
fn kind_of(word: &str) -> Option<Kind> {
    match word {
        "black" => Some(Kind::Black),
        "fade_in" => Some(Kind::FadeIn),
        "fade_out" => Some(Kind::FadeOut),
        "wait" => Some(Kind::Wait),
        "sound" => Some(Kind::Sound),
        "caption" => Some(Kind::Caption),
        "lock" => Some(Kind::Lock),
        _ => None,
    }
}

// key=value 를 나눈다. = 이 없으면 줄 번호와 함께 오류.
fn split_kv(w: &str, no: usize) -> Result<(&str, &str), String> {
    w.split_once('=')
        .ok_or_else(|| format!("{no}줄: {w} 은 key=value 꼴이 아니다"))
}

// 0 또는 1만 받는다
fn parse_flag(v: &str, no: usize) -> Result<bool, String> {
    match v {
        "0" => Ok(false),
        "1" => Ok(true),
        _ => Err(format!("{no}줄: 값은 0 또는 1이어야 한다")),
    }
}

// step 줄 하나를 단계로 바꾼다. 규칙을 어기면 오류.
fn parse_step(words: &[&str], no: usize) -> Result<Step, String> {
    let Some(kw) = words.get(1) else {
        return Err(format!("{no}줄: 단계 이름이 없다"));
    };
    let Some(kind) = kind_of(kw) else {
        return Err(format!("{no}줄: 알 수 없는 단계 {kw}"));
    };
    let mut step = Step { kind, secs: -1.0, sound: None, sub: None, gaze: None };
    for w in &words[2..] {
        let (k, v) = split_kv(w, no)?;
        match k {
            "secs" => {
                step.secs = v
                    .parse::<f32>()
                    .map_err(|_| format!("{no}줄: secs 값이 숫자가 아니다"))?;
            }
            "sound" => {
                if !SOUND_NAMES.contains(&v) {
                    return Err(format!("{no}줄: 알 수 없는 소리 {v}"));
                }
                step.sound = Some(v.to_string());
            }
            "sub" => {
                if !SUB_PREFIXES.iter().any(|p| v.starts_with(*p)) {
                    return Err(format!("{no}줄: 자막 키 접두가 맞지 않는다 {v}"));
                }
                step.sub = Some(v.to_string());
            }
            "gaze" => {
                if !GAZE_NAMES.contains(&v) {
                    return Err(format!("{no}줄: 알 수 없는 응시 대상 {v}"));
                }
                step.gaze = Some(v.to_string());
            }
            _ => return Err(format!("{no}줄: 단계에 알 수 없는 키 {k}")),
        }
    }
    if !(step.secs > 0.0 && step.secs <= MAX_STEP_SECS) {
        return Err(format!("{no}줄: secs는 0 초과 {MAX_STEP_SECS} 이하여야 한다"));
    }
    if kind == Kind::Lock && step.secs > MAX_LOCK_SECS {
        return Err(format!("{no}줄: 입력 잠금은 {MAX_LOCK_SECS}초 이하여야 한다"));
    }
    if kind == Kind::Caption && step.sub.is_none() {
        return Err(format!("{no}줄: caption 단계에는 sub 키가 필요하다"));
    }
    if kind == Kind::Sound && step.sound.is_none() {
        return Err(format!("{no}줄: sound 단계에는 sound 이름이 필요하다"));
    }
    Ok(step)
}

// 시퀀스 글을 읽는다. 첫 줄은 seq 이름 [skip=0|1], 다음부터 step 줄.
// 빈 줄과 #으로 시작하는 줄은 무시한다. 오류는 줄 번호와 함께 돌려준다.
pub fn parse(name: &str, text: &str) -> Result<Seq, String> {
    let mut seq = Seq { name: name.to_string(), skip: false, steps: Vec::new() };
    let mut has_head = false;
    for (i, raw) in text.lines().enumerate() {
        let no = i + 1;
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let words: Vec<&str> = line.split_whitespace().collect();
        match words[0] {
            "seq" => {
                if has_head {
                    return Err(format!("{no}줄: seq 줄은 한 번만 쓴다"));
                }
                has_head = true;
                for w in words.iter().skip(2) {
                    let (k, v) = split_kv(w, no)?;
                    match k {
                        "skip" => seq.skip = parse_flag(v, no)?,
                        _ => return Err(format!("{no}줄: seq에 알 수 없는 키 {k}")),
                    }
                }
            }
            "step" => seq.steps.push(parse_step(&words, no)?),
            other => return Err(format!("{no}줄: 알 수 없는 줄 머리 {other}")),
        }
    }
    if !has_head {
        return Err("seq 줄이 없다".to_string());
    }
    if seq.steps.is_empty() {
        return Err("단계가 하나도 없다".to_string());
    }
    Ok(seq)
}

// 시퀀스 전체 시간(초). 단계 시간을 모두 더한다.
pub fn total_secs(seq: &Seq) -> f32 {
    seq.steps.iter().map(|s| s.secs).sum()
}

// 재생을 처음부터 시작한다
pub fn start(seq: Seq) -> Runner {
    let done = seq.steps.is_empty();
    Runner { seq, idx: 0, t: 0.0, done }
}

// 지금 단계. 끝났으면 None.
pub fn current(r: &Runner) -> Option<&Step> {
    if r.done {
        None
    } else {
        r.seq.steps.get(r.idx)
    }
}

// 시간을 흘려보낸다. 단계가 끝나면 다음 단계로 넘기고, 남은 시간은 이어서 쓴다.
pub fn tick(r: &mut Runner, dt: f32) {
    let mut left = dt;
    while !r.done && left > 0.0 {
        let Some(step) = r.seq.steps.get(r.idx) else {
            r.done = true;
            break;
        };
        let rest = step.secs - r.t;
        if left < rest {
            r.t += left;
            return;
        }
        left -= rest;
        r.t = 0.0;
        r.idx += 1;
        if r.idx >= r.seq.steps.len() {
            r.done = true;
        }
    }
}

// 건너뛰기. skip=1인 시퀀스만 건너뛴다. 건너뛰면 true, 끝 상태가 된다.
pub fn skip(r: &mut Runner) -> bool {
    if !r.seq.skip || r.done {
        return false;
    }
    r.done = true;
    true
}

// 지금 입력이 잠겨 있는지
pub fn input_locked(r: &Runner) -> bool {
    current(r).is_some_and(|s| s.kind == Kind::Lock)
}

// 지금 응시 대상(없으면 None)
pub fn gaze_target(r: &Runner) -> Option<&str> {
    current(r).and_then(|s| s.gaze.as_deref())
}

// 화면 어둠 정도 0.0(밝음)~1.0(검음). game.rs가 검은 덮개의 투명도로 쓴다.
// 끝난 뒤에도 마지막 단계가 black이면 1.0을 유지한다.
pub fn dark_level(r: &Runner) -> f32 {
    let Some(step) = current(r) else {
        let last_black = r.seq.steps.last().is_some_and(|s| s.kind == Kind::Black);
        return if last_black { 1.0 } else { 0.0 };
    };
    let p = (r.t / step.secs).clamp(0.0, 1.0);
    match step.kind {
        Kind::Black => 1.0,
        Kind::FadeOut => p,
        Kind::FadeIn => 1.0 - p,
        _ => 0.0,
    }
}

// 데이터 파일 불러오기. 글은 컴파일할 때 넣는다(파일 읽기 오류가 없다).
pub fn opening() -> Result<Seq, String> {
    parse("opening", include_str!("../data/sequences/opening.txt"))
}

pub fn day_end() -> Result<Seq, String> {
    parse("day_end", include_str!("../data/sequences/day_transition.txt"))
}

pub fn settle() -> Result<Seq, String> {
    parse("settle", include_str!("../data/sequences/settlement.txt"))
}

pub fn credits() -> Result<Seq, String> {
    parse("credits", include_str!("../data/sequences/credits_roll.txt"))
}

pub fn ending_cut() -> Result<Seq, String> {
    parse("ending", include_str!("../data/sequences/ending_cut.txt"))
}
