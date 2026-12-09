// 설정 파일(settings.txt) 읽기와 저장. 형식: 한 줄에 key=value, ; 으로 시작하면 주석.
// concat!로 나눠 쓴 것은 키 검사(tests.rs i18n_every_code_key_exists_in_en)가 파일 이름을 문구 키로 오탐하지 않게 하려는 것이다.
pub const PATH: &str = concat!("settings", ".txt");

// 값 범위(설정 파일을 손으로 고쳐도 게임이 깨지지 않게 한다)
const MIN_W: i32 = 640;
const MAX_W: i32 = 7680;
const MIN_H: i32 = 360;
const MAX_H: i32 = 4320;
const SENS_MIN: f32 = 0.02;
const SENS_MAX: f32 = 0.40;
const FOV_MIN: f32 = 40.0;
const FOV_MAX: f32 = 100.0;

pub struct Config {
    pub width: i32,
    pub height: i32,
    pub language: String,
    pub mouse_sensitivity: f32,
    pub fov: f32,
    pub map_path: String,
    pub retro: bool,
    pub camera_shake: bool,
    pub headphone_seen: bool,
    pub reduce_scare: bool,   // 점프스케어 약화(기본 꺼짐)
    pub reduce_flicker: bool, // 깜빡임 줄이기(기본 꺼짐)
    pub reduce_motion: bool,  // v9: 카메라 움직임 줄이기(흔들림, 기울기, 연출 시선을 약하게. 기본 꺼짐)
    pub cinema_letterbox: bool, // v9: 컷신 때 가로 띠(레터박스) 켜기(기본 꺼짐)
}

// 설정 파일을 읽지 못하면(깨진 글자 등) 원본을 "<이름>.bak"으로 옮긴다. 파일이 없으면 아무 일도 없다.
fn backup_bad(path: &str) {
    if std::path::Path::new(path).exists() {
        let _ = std::fs::rename(path, format!("{path}.bak"));
    }
}

pub fn load(path: &str) -> Config {
    let mut c = Config {
        width: 1280,
        height: 720,
        language: "en".to_string(),
        mouse_sensitivity: 0.12,
        fov: 65.0,
        map_path: "data/maps/house.txt".to_string(),
        retro: true,
        camera_shake: true,
        headphone_seen: false,
        reduce_scare: false,
        reduce_flicker: false,
        reduce_motion: false,
        cinema_letterbox: false,
    };
    let Ok(text) = std::fs::read_to_string(path) else {
        backup_bad(path); // 못 읽는 설정 파일은 .bak으로 옮기고 기본값을 쓴다
        return c; // 설정 파일이 없으면 기본값 사용
    };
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
                if let Ok(x) = v.parse() {
                    c.width = x;
                }
            }
            "height" => {
                if let Ok(x) = v.parse() {
                    c.height = x;
                }
            }
            "language" => c.language = v.to_string(),
            "mouse_sensitivity" => {
                if let Ok(x) = v.parse() {
                    c.mouse_sensitivity = x;
                }
            }
            "fov" => {
                if let Ok(x) = v.parse() {
                    c.fov = x;
                }
            }
            "map" => c.map_path = v.to_string(),
            "retro" => c.retro = flag(v),
            "camera_shake" => c.camera_shake = flag(v),
            "headphone_seen" => c.headphone_seen = flag(v),
            "reduce_scare" => c.reduce_scare = flag(v),
            "reduce_flicker" => c.reduce_flicker = flag(v),
            "reduce_motion" => c.reduce_motion = flag(v),
            "cinema_letterbox" => c.cinema_letterbox = flag(v),
            _ => {}
        }
    }
    // 값 범위 맞추기: 0, 음수, 너무 큰 값, NaN이 와도 게임이 깨지지 않게 한다
    c.width = c.width.clamp(MIN_W, MAX_W);
    c.height = c.height.clamp(MIN_H, MAX_H);
    c.mouse_sensitivity = finite_or(c.mouse_sensitivity, 0.12).clamp(SENS_MIN, SENS_MAX);
    c.fov = finite_or(c.fov, 65.0).clamp(FOV_MIN, FOV_MAX);
    if !valid_lang(&c.language) {
        c.language = "en".to_string(); // 언어 코드는 파일 이름에 쓰이므로 영숫자와 -만 허용
    }
    c
}

// 설정 한 값을 파일에 저장한다. 실패하면 콘솔에 경고만 남긴다.
pub fn save_setting(key: &str, value: &str) {
    if let Err(e) = write_key(PATH, key, value) {
        eprintln!("경고: {PATH} 저장 실패({key}): {e}");
    }
}

pub fn flag_str(b: bool) -> &'static str {
    if b { "1" } else { "0" }
}

// key 줄만 바꾼다. 주석과 다른 줄은 그대로 두고, 없는 key는 맨 아래에 붙인다.
pub(crate) fn write_key(path: &str, key: &str, value: &str) -> Result<(), String> {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    let mut out: Vec<String> = Vec::new();
    let mut found = false;
    for raw in text.lines() {
        let line = raw.trim();
        let is_target = !line.starts_with(';')
            && line.split_once('=').is_some_and(|(k, _)| k.trim() == key);
        if is_target {
            if !found {
                out.push(format!("{key}={value}"));
                found = true;
            }
        } else {
            out.push(raw.to_string());
        }
    }
    if !found {
        out.push(format!("{key}={value}"));
    }
    let mut body = out.join("\n");
    body.push('\n');
    std::fs::write(path, body).map_err(|e| e.to_string())
}

// 1 또는 true면 켜짐, 그 밖의 값은 꺼짐
fn flag(v: &str) -> bool {
    v == "1" || v.eq_ignore_ascii_case("true")
}

// NaN이나 무한대면 기본값
fn finite_or(v: f32, default: f32) -> f32 {
    if v.is_finite() { v } else { default }
}

// 언어 코드: 영숫자와 '-', 1~8자
fn valid_lang(s: &str) -> bool {
    !s.is_empty() && s.len() <= 8 && s.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '-')
}
