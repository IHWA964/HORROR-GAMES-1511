// 스팀 연동. 기능 "steam"을 켰을 때만 스팀 API를 쓴다(cargo build --features steam).
// 기능을 끄면 같은 이름의 빈 함수(no-op)가 쓰여서 스팀 없이도 같은 코드가 컴파일된다.
// 근거: docs.rs/steamworks 0.13.1 (Client, UserStats, RemoteStorage, SteamFile, Utils, Apps).
// 컴파일 확인 안 됨. 확인 못 한 호출은 "확인 필요"로 표시했다.
#![allow(dead_code)]

#[cfg(feature = "steam")]
use std::collections::HashSet;
#[cfg(feature = "steam")]
use std::sync::Mutex;

pub const DEV_APP_ID: u32 = 480; // 개발 테스트용 Spacewar. 실제 실행은 steam_appid.txt를 따른다.
pub const CLOUD_NAME: &str = "save.txt"; // 스팀 클라우드에 올리는 세이브 파일 이름

// 스팀 언어 코드(Steamworks API language code) -> 게임 언어 코드(data/lang/코드.txt)
// 근거: https://partner.steamgames.com/doc/store/localization/languages (API language code 열)
// 개발 중에는 en, ko만 채운다. 나머지 18개는 출시 전에 주석을 풀고 data/lang 파일을 만든다.
pub const LANG_TABLE: &[(&str, &str)] = &[
    ("english", "en"),
    ("koreana", "ko"),
    // ("japanese", "ja"),
    // ("schinese", "zh-CN"),
    // ("tchinese", "zh-TW"),
    // ("german", "de"),
    // ("french", "fr"),
    // ("spanish", "es"),
    // ("latam", "es-419"),
    // ("portuguese", "pt"),
    // ("brazilian", "pt-BR"),
    // ("russian", "ru"),
    // ("italian", "it"),
    // ("polish", "pl"),
    // ("thai", "th"),
    // ("indonesian", "id"),
    // ("dutch", "nl"),
    // ("swedish", "sv"),
    // ("czech", "cs"),
    // ("danish", "da"),
];

// 스팀 언어 코드를 게임 언어 코드로 바꾼다. 모르는 코드는 영어(en)로 한다.
pub fn to_game_lang(steam_code: &str) -> &'static str {
    LANG_TABLE
        .iter()
        .find(|(s, _)| *s == steam_code)
        .map(|(_, g)| *g)
        .unwrap_or("en")
}

#[cfg(feature = "steam")]
static CLIENT: std::sync::OnceLock<steamworks::Client> = std::sync::OnceLock::new();

// 이번 실행에서 이미 올린 업적 이름. 매 프레임 불러도 스팀에는 한 번만 보낸다.
#[cfg(feature = "steam")]
static UNLOCKED: Mutex<Option<HashSet<String>>> = Mutex::new(None);

// ---- 스팀 기능 켬 ----

// 스팀에 연결한다. 실행 파일 옆(또는 현재 폴더)의 steam_appid.txt를 읽는다.
// 확인: docs.rs Client::init (SIResult<Client>, steam_appid.txt 설명).
#[cfg(feature = "steam")]
pub fn init() -> bool {
    match steamworks::Client::init() {
        Ok(c) => {
            let _ = CLIENT.set(c);
            true
        }
        Err(_) => {
            eprintln!("경고: 스팀에 연결하지 못했습니다(스팀 실행 여부, steam_appid.txt, steam_api64.dll 확인).");
            false
        }
    }
}

// 매 프레임 호출한다. 스팀의 대기 중인 알림을 처리한다.
// 확인: docs.rs Client::run_callbacks (매 프레임 권장).
#[cfg(feature = "steam")]
pub fn run_callbacks() {
    if let Some(c) = CLIENT.get() {
        c.run_callbacks();
    }
}

// 스팀 오버레이(Shift+Tab)를 쓸 수 있는지. 확인: docs.rs Utils::is_overlay_enabled.
#[cfg(feature = "steam")]
pub fn overlay_available() -> bool {
    CLIENT.get().map_or(false, |c| c.utils().is_overlay_enabled())
}

// 스팀이 정한 언어 코드(예: "koreana"). 확인: docs.rs Apps::current_game_language.
// 값이 없으면 None. 이 값을 to_game_lang에 넣어 게임 언어를 고른다.
#[cfg(feature = "steam")]
pub fn steam_language() -> Option<String> {
    CLIENT.get().map(|c| c.apps().current_game_language())
}

// 업적 해금. 같은 실행 중에는 한 번만 보낸다.
// 확인 필요: AchievementHelper::set (docs.rs에서 해당 페이지가 404였다).
#[cfg(feature = "steam")]
pub fn unlock(name: &str) {
    let mut guard = UNLOCKED.lock().unwrap_or_else(|e| e.into_inner());
    let set = guard.get_or_insert_with(HashSet::new);
    if !set.insert(name.to_string()) {
        return; // 이미 보냈다
    }
    if let Some(c) = CLIENT.get() {
        let stats = c.user_stats();
        let _ = stats.achievement(name).set();
        let _ = stats.store_stats();
    }
}

// 통계 값 저장. 확인: docs.rs UserStats::set_stat_i32, store_stats.
#[cfg(feature = "steam")]
pub fn set_stat(name: &str, value: i32) {
    if let Some(c) = CLIENT.get() {
        let stats = c.user_stats();
        let _ = stats.set_stat_i32(name, value);
        let _ = stats.store_stats();
    }
}

// 로컬 파일(save.txt)을 스팀 클라우드에 올린다.
// 확인: RemoteStorage::file, SteamFile::write, Write(확인됨). 쓰기 완료 시점은 미확인(업로드가 끝났는지 드롭 뒤에 확인 필요).
#[cfg(feature = "steam")]
pub fn cloud_upload(local_path: &str) -> Result<(), String> {
    use std::io::Write;
    let Some(c) = CLIENT.get() else {
        return Err("스팀에 연결되지 않았습니다".to_string());
    };
    let storage = c.remote_storage();
    if !storage.is_cloud_enabled_for_app() {
        return Err("이 앱의 스팀 클라우드가 꺼져 있습니다(파트너 사이트 설정 확인)".to_string());
    }
    let bytes = std::fs::read(local_path).map_err(|e| format!("{local_path}: {e}"))?;
    let file = storage.file(CLOUD_NAME);
    let mut w = file.write();
    w.write_all(&bytes).map_err(|e| e.to_string())?;
    w.flush().map_err(|e| e.to_string())?;
    Ok(())
}

// 스팀 클라우드의 save.txt를 로컬 파일로 내려받는다. 클라우드에 파일이 없으면 Ok(false).
// 확인: SteamFile::exists, read(self) -> SteamFileReader, Read::read_to_end.
#[cfg(feature = "steam")]
pub fn cloud_download(local_path: &str) -> Result<bool, String> {
    use std::io::Read;
    let Some(c) = CLIENT.get() else {
        return Err("스팀에 연결되지 않았습니다".to_string());
    };
    let storage = c.remote_storage();
    let file = storage.file(CLOUD_NAME);
    if !file.exists() {
        return Ok(false);
    }
    let mut r = file.read();
    let mut buf = Vec::new();
    r.read_to_end(&mut buf).map_err(|e| e.to_string())?;
    std::fs::write(local_path, buf).map_err(|e| format!("{local_path}: {e}"))?;
    Ok(true)
}

#[cfg(feature = "steam")]
pub fn steam_available() -> bool {
    CLIENT.get().is_some()
}

// ---- 스팀 기능 끔 (같은 이름의 빈 함수) ----

#[cfg(not(feature = "steam"))]
pub fn init() -> bool {
    false
}

#[cfg(not(feature = "steam"))]
pub fn run_callbacks() {}

#[cfg(not(feature = "steam"))]
pub fn overlay_available() -> bool {
    false
}

#[cfg(not(feature = "steam"))]
pub fn steam_language() -> Option<String> {
    None
}

#[cfg(not(feature = "steam"))]
pub fn unlock(_name: &str) {}

#[cfg(not(feature = "steam"))]
pub fn set_stat(_name: &str, _value: i32) {}

#[cfg(not(feature = "steam"))]
pub fn cloud_upload(_local_path: &str) -> Result<(), String> {
    Err("스팀 기능이 꺼진 빌드입니다".to_string())
}

#[cfg(not(feature = "steam"))]
pub fn cloud_download(_local_path: &str) -> Result<bool, String> {
    Ok(false)
}

#[cfg(not(feature = "steam"))]
pub fn steam_available() -> bool {
    false
}