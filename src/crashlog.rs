// 크래시 기록(crash.log). 패닉이 나면 메시지, 위치, 호출 기록을 사용자 폴더에 남긴다.
// 게임이 죽기 직전에 실행되므로 여기서 또 패닉하면 안 된다. 모든 실패는 조용히 넘긴다.
// 외부 크레이트를 쓰지 않는다(표준 라이브러리만). 컴파일 확인 안 됨.
#![allow(dead_code)] // 일부 함수는 테스트와 나중 기능에서만 쓴다

use std::io::Write;
use std::path::PathBuf;

pub const CRASH_FILE: &str = "crash.log"; // 기록 파일 이름
const APP_DIR: &str = "horror_proto"; // 사용자 폴더 안의 게임 폴더 이름

// 기록을 둘 폴더. Windows는 %APPDATA%\horror_proto 를 쓴다. 환경 변수가 없으면 실행 폴더.
pub fn crash_dir() -> PathBuf {
    match std::env::var("APPDATA") {
        Ok(p) if !p.is_empty() => PathBuf::from(p).join(APP_DIR),
        _ => PathBuf::from("."),
    }
}

// 기록 파일의 전체 경로.
pub fn crash_path() -> PathBuf {
    crash_dir().join(CRASH_FILE)
}

// 기록 한 덩어리의 글. 시간은 유닉스 초(UTC)로 쓴다. 순수 함수라서 테스트하기 쉽다.
pub fn format_report(msg: &str, location: &str, backtrace: &str, unix_secs: u64) -> String {
    format!(
        "[crash] time_unix={unix_secs}\nmessage: {msg}\nlocation: {location}\nbacktrace:\n{backtrace}\n----\n"
    )
}

// 기록 파일 끝에 덧붙인다. 성공하면 true. 폴더가 없으면 만든다.
pub fn write_report(text: &str) -> bool {
    let dir = crash_dir();
    let _ = std::fs::create_dir_all(&dir);
    match std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join(CRASH_FILE))
    {
        Ok(mut f) => f.write_all(text.as_bytes()).is_ok(),
        Err(_) => false,
    }
}

// 패닉 메시지 글자. 문자열 패닉이 대부분이고, 그 밖의 형식이면 알 수 없음이라고 쓴다.
fn payload_text(info: &std::panic::PanicHookInfo<'_>) -> String {
    let p = info.payload();
    if let Some(s) = p.downcast_ref::<&str>() {
        return s.to_string();
    }
    if let Some(s) = p.downcast_ref::<String>() {
        return s.clone();
    }
    "unknown payload".to_string()
}

// 패닉 훅을 건다. 기존 훅(콘솔 출력 등)은 그대로 뒤에 실행한다.
// main 맨 앞에서 한 번 부른다.
pub fn install() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info: &std::panic::PanicHookInfo<'_>| {
        let msg = payload_text(info);
        let loc = match info.location() {
            Some(l) => format!("{}:{}", l.file(), l.line()),
            None => "unknown".to_string(),
        };
        let bt = std::backtrace::Backtrace::force_capture().to_string();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let _ = write_report(&format_report(&msg, &loc, &bt, now));
        previous(info);
    }));
}

// 이전 실행의 기록이 남아 있는지(시작 때 안내에 쓸 수 있다).
pub fn has_old_report() -> bool {
    crash_path().exists()
}
