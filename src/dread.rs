// 긴장도(dread, 0~1) 값 하나. 0은 평온, 1은 최고 긴장.
// 날짜, 집, 게임 시각, 이벤트 소리, 무음 구간에 따라 오르내린다. 숫자는 data/dread/curve.txt에 있다.
// 이 파일은 자유 함수만 쓴다. 소리와 그리기는 부르는 쪽(game.rs, spatial.rs)이 한다.
use std::fs;

pub const CURVE_PATH: &str = "data/dread/curve.txt";
const RISE_PER_SEC: f32 = 0.15; // 목표가 높으면 초당 이만큼 오른다
const FALL_PER_SEC: f32 = 0.05; // 목표가 낮으면 초당 이만큼 내린다(천천히 내려간다)
const SILENCE_RISE_PER_SEC: f32 = 0.03; // 무음 구간 동안 초당 오르는 양
pub const SMALL_SOUND_WITHIN: f32 = 1.5; // 무음이 끝나면 이 시간 안에 작은 소리가 반드시 있어야 한다

// 곡선 데이터. 날짜 5개, 집 5개(1~5호), 시각표(분, 더하는 값), 소리별 올림 값.
pub struct Curve {
    pub day: [f32; 5],           // 1~5일 기본값
    pub house: [f32; 5],         // 1~5호 더하는 값(복도 0호는 0)
    pub time: Vec<(f32, f32)>,   // (게임 시계 분, 더하는 값), 사이는 직선으로 잇는다
    pub sfx: Vec<(String, f32)>, // 효과음 이름별 올림 값(이벤트가 나면 더한다)
}

// 파일을 못 읽을 때 쓰는 기본값. data/dread/curve.txt와 같은 숫자다.
pub fn default_curve() -> Curve {
    Curve {
        day: [0.10, 0.30, 0.50, 0.65, 0.85],
        house: [0.00, 0.05, 0.10, 0.15, 0.20],
        time: vec![(540.0, 0.00), (900.0, 0.03), (1080.0, 0.08), (1200.0, 0.12), (1320.0, 0.16)],
        sfx: vec![
            ("hall_hum".to_string(), 0.05),
            ("knock_far".to_string(), 0.08),
            ("door_far".to_string(), 0.06),
            ("hair_rustle".to_string(), 0.04),
            ("pulse_low".to_string(), 0.04),
            ("drip_far".to_string(), 0.03),
            ("room_hum_lower".to_string(), 0.02),
        ],
    }
}

// 데이터 글자를 읽어 곡선을 만든다. 줄 형식: 종류 키 값. '#'으로 시작하는 줄은 설명이다.
// 알 수 없는 줄은 건너뛴다. 시각표 줄이 하나라도 있으면 기본 시각표를 버린다.
pub fn parse_curve(text: &str) -> Curve {
    let mut c = default_curve();
    let mut time_reset = false;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let w: Vec<&str> = line.split_whitespace().collect();
        match w.as_slice() {
            ["day", n, v] => {
                if let (Ok(n), Ok(v)) = (n.parse::<usize>(), v.parse::<f32>()) {
                    if (1..=5).contains(&n) {
                        c.day[n - 1] = v;
                    }
                }
            }
            ["house", n, v] => {
                if let (Ok(n), Ok(v)) = (n.parse::<usize>(), v.parse::<f32>()) {
                    if (1..=5).contains(&n) {
                        c.house[n - 1] = v;
                    }
                }
            }
            ["time", m, v] => {
                if let (Ok(m), Ok(v)) = (m.parse::<f32>(), v.parse::<f32>()) {
                    if !time_reset {
                        c.time.clear();
                        time_reset = true;
                    }
                    c.time.push((m, v));
                }
            }
            ["sfx", name, v] => {
                if let Ok(v) = v.parse::<f32>() {
                    c.sfx.retain(|(n, _)| n != name);
                    c.sfx.push((name.to_string(), v));
                }
            }
            _ => {}
        }
    }
    c.time.sort_by(|a, b| a.0.total_cmp(&b.0));
    c
}

// 파일을 읽는다. 없거나 깨지면 기본값을 쓴다.
pub fn load_curve() -> Curve {
    match fs::read_to_string(CURVE_PATH) {
        Ok(t) => parse_curve(&t),
        Err(_) => default_curve(),
    }
}

// 날짜 1~5를 배열 번호로. 범위 밖은 가장 가까운 값으로 자른다.
fn day_index(day: usize) -> usize {
    day.clamp(1, 5) - 1
}

// 집 번호 0(복도)~5. 복도는 더하는 값이 0이다.
fn house_add(c: &Curve, house: usize) -> f32 {
    if house == 0 {
        0.0
    } else {
        c.house[house.clamp(1, 5) - 1]
    }
}

// 게임 시계(분)에 맞춰 시각표를 직선으로 잇는다. 첫 점 앞과 마지막 점 뒤는 그 값을 쓴다.
pub fn time_add(c: &Curve, clock_min: f32) -> f32 {
    let t = &c.time;
    let Some(first) = t.first() else {
        return 0.0;
    };
    if clock_min <= first.0 {
        return first.1;
    }
    for w in t.windows(2) {
        let (a, b) = (w[0], w[1]);
        if clock_min <= b.0 {
            let k = (clock_min - a.0) / (b.0 - a.0).max(1e-3);
            return a.1 + (b.1 - a.1) * k;
        }
    }
    t.last().map(|p| p.1).unwrap_or(0.0)
}

// 목표 긴장도: 날짜 기본값 + 집 + 시각. 0~1로 자른다.
pub fn target_dread(c: &Curve, day: usize, house: usize, clock_min: f32) -> f32 {
    (c.day[day_index(day)] + house_add(c, house) + time_add(c, clock_min)).clamp(0.0, 1.0)
}

// 현재 값을 목표 쪽으로 움직인다. 오를 때는 빠르고 내릴 때는 느리다.
// 무음 구간이면 목표와 상관없이 조금씩 오른다(소리가 없을 때 더 무섭다).
pub fn step_dread(now: f32, target: f32, dt: f32, in_silence: bool) -> f32 {
    let next = if in_silence {
        now + SILENCE_RISE_PER_SEC * dt
    } else if target > now {
        (now + RISE_PER_SEC * dt).min(target)
    } else {
        (now - FALL_PER_SEC * dt).max(target)
    };
    next.clamp(0.0, 1.0)
}

// 효과음 하나가 나면 긴장도를 올린다(곡선의 sfx 줄). 올린 뒤 1 이하로 자른다.
pub fn kick(c: &Curve, now: f32, sfx_name: &str) -> f32 {
    let add = c.sfx.iter().find(|(n, _)| n == sfx_name).map(|p| p.1).unwrap_or(0.0);
    (now + add).clamp(0.0, 1.0)
}

// 층 음량과 간격 값 묶음. 값 설명은 dread_design_v1.md 3장과 같다.
pub struct Layers {
    pub hum_db: f32,      // 저음 웅웅(룸톤)
    pub aircon_db: f32,   // 에어컨 소음
    pub fridge_db: f32,   // 냉장고 소음
    pub pulse_period: f32, // 맥박 간격(초)
    pub pulse_db: f32,    // 맥박 크기(dB)
    pub far_gap: f32,     // 먼 소리(윗집 발소리 등) 최소 간격(초)
    pub tinnitus_db: f32, // 귀 울림 크기(dB). -90은 꺼짐
    pub drone_db: f32,    // 드론 층 크기(dB)
}

fn lerp(a: f32, b: f32, x: f32) -> f32 {
    a + (b - a) * x.clamp(0.0, 1.0)
}

// 긴장도 0~1을 층 값으로 바꾼다. 0.6 아래에서는 귀 울림이 꺼져 있다.
pub fn layers(d: f32) -> Layers {
    let x = d.clamp(0.0, 1.0);
    Layers {
        hum_db: lerp(-34.0, -18.0, x),
        aircon_db: lerp(-40.0, -26.0, x),
        fridge_db: lerp(-42.0, -30.0, x),
        pulse_period: lerp(1.6, 0.8, x),
        pulse_db: lerp(-30.0, -14.0, x),
        far_gap: lerp(40.0, 12.0, x),
        tinnitus_db: if x < 0.6 { -90.0 } else { lerp(-44.0, -34.0, (x - 0.6) / 0.4) },
        drone_db: lerp(-40.0, -24.0, x),
    }
}

// 연속 무음이 넘으면 안 되는 길이(초). 긴장도가 높을수록 짧아진다(8초 → 3초).
#[allow(dead_code)] // 무음 강제 끊기가 꺼져 있다. 되살리면 삭제 대신 사용
pub fn max_silence_secs(d: f32) -> f32 {
    lerp(8.0, 3.0, d)
}

// 무음을 중간에 강제로 끊지 않는다(소유자 결정 2026-12-09: 무음은 연출이 정한 길이만큼 간다).
// 무음이 끝난 뒤의 작은 소리 규칙은 그대로 둔다. 예전 규칙은 run >= max_silence_secs(d) 였다.
pub fn silence_must_break(_run: f32, _d: f32) -> bool {
    false
}

// 무음이 끝난 뒤 작은 소리를 넣어야 하는가. since는 무음이 끝난 뒤 흐른 시간.
pub fn small_sound_due(since: f32) -> bool {
    since <= SMALL_SOUND_WITHIN
}

// 무음으로 빠지는 순서(층 이름). 앞에서부터 먼저 줄어든다.
// drone → fridge → aircon → hum → breath 순서로 0.8초씩 내려간다(연출 silence_cut의 페이드).
pub const FADE_ORDER: [&str; 5] = ["drone", "fridge", "aircon", "hum", "breath"];

// 층 하나의 페이드 진행(0=그대로, 1=무음). 순서 번호 idx(0~4)와 전체 진행 p(0~1)로 정한다.
// 앞 층은 p가 작을 때 먼저 0이 된다. 같은 p에서 뒤 층일수록 늦게 줄어든다.
pub fn fade_of_layer(idx: usize, p: f32) -> f32 {
    let n = FADE_ORDER.len() as f32;
    let start = idx as f32 / n;
    ((p - start) * n / 1.0).clamp(0.0, 1.0)
}

// 접근성: 큰 소리 제한을 켜면 긴장도와 상관없이 층 음량을 낮춘다(dB 더하기 값).
// 점프스케어 약화(access.scare_scale)와 같이 쓴다. 꺼져 있으면 0.
pub fn loud_limit_db(loud_limit_on: bool) -> f32 {
    if loud_limit_on { -6.0 } else { 0.0 }
}
