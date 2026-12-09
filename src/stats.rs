// 통계 수집. 플레이 시간, 걸음 수, 폰 사진 수 등을 한곳에 모은다.
// 값은 사용자 폴더의 stats.txt에 "키=값" 줄로 저장한다. raylib에 기대지 않는다.
#![allow(dead_code)]

pub const FILE: &str = "stats.txt";
pub const STEP_M: f32 = 0.7; // 한 걸음의 길이(게임 단위 근사)
pub const TELEPORT_M: f32 = 2.0; // 이보다 한 번에 많이 움직이면 순간이동으로 보고 걸음에 넣지 않는다

#[derive(Clone, Debug, PartialEq)]
pub struct Stats {
    pub play_secs: f32,     // 플레이 시간(초)
    pub steps: u32,         // 걸음 수
    pub photos: u32,        // 폰 인증샷(셔터) 수
    pub empty_photos: u32,  // 컵이 없는 상태로 찍은 사진 수
    pub wipes: u32,         // 물 컵 닦기 시도 수
    pub houses_cleaned: u32, // 인증까지 끝낸 집 수(0~5)
    pub hair_picked: u32,   // 주운 머리카락 수
    pub loops: u32,         // 루프 횟수
    pub scares: u32,        // 점프스케어 발생 수
    pub walk_carry: f32,    // 아직 걸음으로 바뀌지 않은 거리
    pub last: Option<(f32, f32)>, // 마지막 위치(저장하지 않는다)
}

// 처음 값
pub fn new() -> Stats {
    Stats {
        play_secs: 0.0,
        steps: 0,
        photos: 0,
        empty_photos: 0,
        wipes: 0,
        houses_cleaned: 0,
        hair_picked: 0,
        loops: 0,
        scares: 0,
        walk_carry: 0.0,
        last: None,
    }
}

// 플레이 시간을 더한다. 비정상으로 큰 dt(멈춘 창 등)는 버린다.
pub fn add_play(st: &mut Stats, dt: f32) {
    if dt > 0.0 && dt < 5.0 {
        st.play_secs += dt;
    }
}

// 거리를 걸음으로 바꾼다. 남는 거리는 walk_carry에 모은다.
pub fn add_walk(st: &mut Stats, dist: f32) {
    if dist <= 0.0 {
        return;
    }
    st.walk_carry += dist;
    let whole = (st.walk_carry / STEP_M) as u32;
    st.steps += whole;
    st.walk_carry -= whole as f32 * STEP_M;
    if st.walk_carry < 0.0 {
        st.walk_carry = 0.0;
    }
}

// 위치가 바뀐 만큼 걸음에 넣는다. 첫 위치는 기준만 잡는다.
pub fn add_pos(st: &mut Stats, x: f32, z: f32) {
    if let Some((px, pz)) = st.last {
        let dx = x - px;
        let dz = z - pz;
        let d = (dx * dx + dz * dz).sqrt();
        if d < TELEPORT_M {
            add_walk(st, d);
        }
    }
    st.last = Some((x, z));
}

// 저장 글. 키=값 한 줄씩.
pub fn to_text(st: &Stats) -> String {
    let mut s = String::from("; 통계 기록. 키=값 한 줄씩.\n");
    s.push_str(&format!("play_secs={:.1}\n", st.play_secs));
    s.push_str(&format!("steps={}\n", st.steps));
    s.push_str(&format!("photos={}\n", st.photos));
    s.push_str(&format!("empty_photos={}\n", st.empty_photos));
    s.push_str(&format!("wipes={}\n", st.wipes));
    s.push_str(&format!("houses_cleaned={}\n", st.houses_cleaned));
    s.push_str(&format!("hair_picked={}\n", st.hair_picked));
    s.push_str(&format!("loops={}\n", st.loops));
    s.push_str(&format!("scares={}\n", st.scares));
    s
}

// 저장 글을 읽는다. 값이 깨졌거나 모르는 키는 무시한다.
pub fn parse_text(text: &str) -> Stats {
    let mut st = new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with(';') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let k = k.trim();
        let v = v.trim();
        if k == "play_secs" {
            if let Ok(x) = v.parse::<f32>() {
                if x.is_finite() && x >= 0.0 {
                    st.play_secs = x;
                }
            }
        } else if let Ok(x) = v.parse::<u32>() {
            match k {
                "steps" => st.steps = x,
                "photos" => st.photos = x,
                "empty_photos" => st.empty_photos = x,
                "wipes" => st.wipes = x,
                "houses_cleaned" => st.houses_cleaned = x.min(5),
                "hair_picked" => st.hair_picked = x,
                "loops" => st.loops = x,
                "scares" => st.scares = x,
                _ => {}
            }
        }
    }
    st
}

// 사용자 폴더의 파일을 읽는다. 없으면 처음 값이다.
pub fn load_file() -> Stats {
    match std::fs::read_to_string(FILE) {
        Ok(text) => parse_text(&text),
        Err(_) => new(),
    }
}

// 사용자 폴더의 파일에 쓴다.
pub fn save_file(st: &Stats) -> Result<(), String> {
    std::fs::write(FILE, to_text(st)).map_err(|e| e.to_string())
}
