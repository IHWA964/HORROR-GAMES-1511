// 사용성 설정 값: 볼륨 셋, 해상도, 전체화면, 시야각, 자막, 큰 소리 제한.
// settings.txt에서 읽고 쓴다. config.rs는 건드리지 않는다. 이 파일이 자기 키만 읽는다.
use crate::config;

// 고를 수 있는 해상도 목록(가로, 세로)
pub const RESOLUTIONS: [(i32, i32); 4] = [(1280, 720), (1600, 900), (1920, 1080), (2560, 1440)];
const VOL_STEP: f32 = 0.05;
const FOV_MIN: f32 = 40.0;
const FOV_MAX: f32 = 100.0;
const FOV_STEP: f32 = 2.5;

#[derive(Clone, Debug, PartialEq)]
pub struct UxOptions {
    pub width: i32,
    pub height: i32,
    pub fullscreen: bool,
    pub master: f32,      // 전체 음량 0~1
    pub sfx: f32,         // 효과음 음량 0~1
    pub ambience: f32,    // 앰비언스 음량 0~1
    pub fov: f32,         // 시야각(도)
    pub subtitles: bool,  // 소리 설명 자막 켜기
    pub subtitle_size: u8, // 0 작게, 1 보통, 2 크게
    pub loud_limit: bool, // 큰 소리 제한(spatial.set_dread의 두 번째 인자)
}

pub fn defaults() -> UxOptions {
    UxOptions {
        width: 1280,
        height: 720,
        fullscreen: false,
        master: 1.0,
        sfx: 1.0,
        ambience: 1.0,
        fov: 65.0,
        subtitles: false,
        subtitle_size: 1,
        loud_limit: false,
    }
}

// 설정 글자를 읽는다. 모르는 줄은 건너뛰고, 값 범위를 맞춘다.
pub fn parse(text: &str) -> UxOptions {
    let mut o = defaults();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with(';') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let (k, v) = (k.trim(), v.trim());
        match k {
            "width" => {
                if let Ok(x) = v.parse::<i32>() {
                    o.width = x;
                }
            }
            "height" => {
                if let Ok(x) = v.parse::<i32>() {
                    o.height = x;
                }
            }
            "fullscreen" => o.fullscreen = flag(v),
            "master_volume" => o.master = vol(v, o.master),
            "sfx_volume" => o.sfx = vol(v, o.sfx),
            "ambience_volume" => o.ambience = vol(v, o.ambience),
            "fov" => {
                if let Ok(x) = v.parse::<f32>() {
                    o.fov = x;
                }
            }
            "subtitles" => o.subtitles = flag(v),
            "subtitle_size" => {
                if let Ok(x) = v.parse::<u8>() {
                    o.subtitle_size = x.min(2);
                }
            }
            "loud_limit" => o.loud_limit = flag(v),
            _ => {}
        }
    }
    // 값 범위: 해상도가 너무 작거나 크면 기본값으로
    if !(640..=7680).contains(&o.width) {
        o.width = 1280;
    }
    if !(360..=4320).contains(&o.height) {
        o.height = 720;
    }
    o.fov = if o.fov.is_finite() { o.fov.clamp(FOV_MIN, FOV_MAX) } else { 65.0 };
    o
}

// 파일을 읽는다. 파일이 없으면 기본값.
pub fn load(path: &str) -> UxOptions {
    parse(&std::fs::read_to_string(path).unwrap_or_default())
}

fn flag(v: &str) -> bool {
    v == "1" || v.eq_ignore_ascii_case("true")
}

// 볼륨 글자를 0~1 숫자로. 틀리면 기본값.
fn vol(v: &str, default: f32) -> f32 {
    match v.parse::<f32>() {
        Ok(x) if x.is_finite() => x.clamp(0.0, 1.0),
        _ => default,
    }
}

// 볼륨을 한 칸(0.05) 올리거나 내린다. dir는 1 또는 -1.
pub fn step_volume(v: f32, dir: i32) -> f32 {
    let n = ((v / VOL_STEP).round() + dir as f32).clamp(0.0, 20.0);
    (n * VOL_STEP * 100.0).round() / 100.0
}

// 시야각을 한 칸 바꾼다. 범위 안에 맞춘다.
pub fn step_fov(f: f32, dir: i32) -> f32 {
    (f + dir as f32 * FOV_STEP).clamp(FOV_MIN, FOV_MAX)
}

// 해상도 목록에서 다음(dir=1) 또는 이전(dir=-1) 해상도. 목록에 없으면 첫 번째에서 시작한다.
pub fn next_resolution(w: i32, h: i32, dir: i32) -> (i32, i32) {
    let cur = RESOLUTIONS.iter().position(|r| r.0 == w && r.1 == h).unwrap_or(0) as i32;
    let n = RESOLUTIONS.len() as i32;
    RESOLUTIONS[(cur + dir).rem_euclid(n) as usize]
}

// 자막 글자 크기(픽셀). 0 작게, 1 보통, 2 크게.
pub fn subtitle_px(size: u8) -> i32 {
    match size {
        0 => 20,
        1 => 28,
        _ => 36,
    }
}

// 자막 크기를 한 칸 바꾼다(순환).
pub fn subtitle_next(size: u8, dir: i32) -> u8 {
    (size as i32 + dir).rem_euclid(3) as u8
}

// 설정 파일에 한 줄 저장한다(config의 저장 함수를 그대로 쓴다).
pub fn save(key: &str, value: &str) {
    config::save_setting(key, value);
}
