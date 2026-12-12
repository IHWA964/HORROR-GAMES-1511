// 자동 촬영 모드(v11). horror_proto --autoshot <출력폴더> [촬영목록] 으로 켜면 창을 1280x720으로 열고,
// 촬영 목록(기본 data/autoshot.txt)의 장면을 차례로 만들어 <출력폴더>/NN_이름.png로 저장한 뒤 끝난다.
// 세이브 파일은 읽지도 쓰지도 않는다. 사용자 입력도 쓰지 않는다. 인자가 없으면 이 모듈은 아무 일도 하지 않는다.
#![allow(dead_code)]

use std::panic::{catch_unwind, AssertUnwindSafe};

use raylib::prelude::{Color, RaylibDraw, RaylibHandle, RaylibThread};

use crate::camera_shake::Shake;
use crate::cinema;
use crate::config::{self, Config};
use crate::days;
use crate::director_fx;
use crate::game::{self, GameState};
use crate::i18n::{self, Texts};
use crate::inspect;
use crate::map::CELL;
use crate::phone;
use crate::phone_rules::App;
use crate::postfx::{self, PostFx};
use crate::render;
use crate::scare;
use crate::sequence::{self, Seq};
use crate::setpiece;
use crate::settings_menu;
use crate::text::{self, UiFont};
use crate::textures::Assets;
use crate::ux_pause;
use crate::ux_title;
use crate::wire_world;
use crate::world::{self, MapId};

pub const FLAG: &str = "--autoshot";
pub const DEFAULT_LIST: &str = "data/autoshot2.txt";
pub const SHOT_W: i32 = 1280;
pub const SHOT_H: i32 = 720;
pub const DT: f32 = 1.0 / 60.0;
const MAX_FRAMES: usize = 7200;
const MAPS: [&str; 4] = ["house", "lobby", "basement", "rooftop"];
const PHONE_APPS: [&str; 8] = ["client", "review", "notice", "chat", "album", "checklist", "log", "camera"];
const SEQS: [&str; 13] = [
    "opening", "day_end", "settle", "credits", "ending",
    "sp_b1_flood", "sp_b2_hall_stretch", "sp_b3_doors_sync", "sp_b4_mirror_lag",
    "sp_b5_phone_lag", "sp_b6_ceiling_hair", "sp_b7_sofa_figure", "sp_b8_clock_back",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScreenKind {
    Play,
    Title,
    Settings,
    Pause,
}

// 장면 동작(공백으로 나눈 토큰 하나)
#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    Phone(Option<String>),
    Inspect(String),
    Seq(String),
    Spill(f32),
    Dread(f32),
    Hand(f32),
    Tap,
    Focus,
    Call(crate::last_call::Step),
}

// 촬영 장면 하나
#[derive(Clone, Debug, PartialEq)]
pub struct Shot {
    pub name: String,
    pub screen: ScreenKind,
    pub map: String,
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub day: u8,
    pub loops: u32,
    pub frames: usize,
    pub acts: Vec<Act>,
}

// 실행 인자
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Args {
    pub out_dir: String,
    pub list_path: String,
}

// 인자 파싱. --autoshot 다음 칸이 출력 폴더, 그 다음 칸이 목록 파일(없으면 기본 경로).
// 플래그가 없거나 출력 폴더가 없으면 None(그러면 게임이 평소처럼 돈다).
pub fn parse_args(args: &[String]) -> Option<Args> {
    let pos = args.iter().position(|a| a.as_str() == FLAG)?;
    let out_dir = args.get(pos + 1)?.clone();
    if out_dir.is_empty() || out_dir.starts_with("--") {
        return None;
    }
    let list_path = match args.get(pos + 2) {
        Some(p) if !p.is_empty() && !p.starts_with("--") => p.clone(),
        _ => DEFAULT_LIST.to_string(),
    };
    Some(Args { out_dir, list_path })
}

// 저장 파일 이름: 순서 두 자리 + 장면 이름 + .png
pub fn file_name(index: usize, name: &str) -> String {
    format!("{:02}_{}.png", index + 1, name)
}

// 목록 전체를 읽는다. 빈 줄과 # 으로 시작하는 줄은 건너뛴다. 틀린 줄은 줄 번호와 함께 오류 목록에 든다.
pub fn parse_list(text: &str) -> (Vec<Shot>, Vec<String>) {
    let mut shots = Vec::new();
    let mut errs = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        match parse_line(line) {
            Ok(s) => shots.push(s),
            Err(e) => errs.push(format!("{}줄: {}", i + 1, e)),
        }
    }
    (shots, errs)
}

fn num(s: &str, what: &str) -> Result<f32, String> {
    match s.parse::<f32>() {
        Ok(v) if v.is_finite() => Ok(v),
        _ => Err(format!("{} 숫자가 아님: {}", what, s)),
    }
}

// 한 줄: 이름|화면|맵|x|z|yaw|pitch|날짜|루프|프레임|동작 (동작 칸은 없어도 된다)
pub fn parse_line(line: &str) -> Result<Shot, String> {
    let f: Vec<&str> = line.split('|').map(|s| s.trim()).collect();
    if f.len() < 10 || f.len() > 11 {
        return Err(format!("칸 수가 {}개입니다(10 또는 11이어야 함)", f.len()));
    }
    let name = f[0];
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Err(format!("이름이 잘못됨: {}", name));
    }
    let screen = match f[1] {
        "play" => ScreenKind::Play,
        "title" => ScreenKind::Title,
        "settings" => ScreenKind::Settings,
        "pause" => ScreenKind::Pause,
        other => return Err(format!("화면 이름이 잘못됨: {}", other)),
    };
    let map = f[2];
    if !MAPS.contains(&map) {
        return Err(format!("맵 이름이 잘못됨: {}", map));
    }
    let x = num(f[3], "x")?;
    let z = num(f[4], "z")?;
    let yaw = num(f[5], "yaw")?;
    let pitch = num(f[6], "pitch")?;
    let day: u8 = f[7].parse().map_err(|_| format!("날짜가 잘못됨: {}", f[7]))?;
    if !(1..=5).contains(&day) {
        return Err(format!("날짜는 1~5: {}", day));
    }
    let loops: u32 = f[8].parse().map_err(|_| format!("루프가 잘못됨: {}", f[8]))?;
    let frames: usize = f[9].parse().map_err(|_| format!("프레임이 잘못됨: {}", f[9]))?;
    if frames == 0 || frames > MAX_FRAMES {
        return Err(format!("프레임은 1~{}: {}", MAX_FRAMES, frames));
    }
    let acts_text = if f.len() == 11 { f[10] } else { "" };
    let acts = parse_acts(acts_text)?;
    Ok(Shot {
        name: name.to_string(),
        screen,
        map: map.to_string(),
        x,
        z,
        yaw,
        pitch,
        day,
        loops,
        frames,
        acts,
    })
}

// 동작 토큰: phone | phone=앱 | inspect=조사키 | seq=시퀀스 | spill=초 | dread=0~1
pub fn parse_acts(text: &str) -> Result<Vec<Act>, String> {
    let mut out = Vec::new();
    for tok in text.split_whitespace() {
        let act = if tok == "phone" {
            Act::Phone(None)
        } else if let Some(app) = tok.strip_prefix("phone=") {
            if !PHONE_APPS.contains(&app) {
                return Err(format!("폰 앱 이름이 잘못됨: {}", app));
            }
            Act::Phone(Some(app.to_string()))
        } else if let Some(k) = tok.strip_prefix("inspect=") {
            if k.is_empty() {
                return Err("inspect= 뒤에 조사 키가 없음".to_string());
            }
            Act::Inspect(k.to_string())
        } else if let Some(n) = tok.strip_prefix("seq=") {
            if !SEQS.contains(&n) {
                return Err(format!("시퀀스 이름이 잘못됨: {}", n));
            }
            Act::Seq(n.to_string())
        } else if let Some(v) = tok.strip_prefix("call=") {
            let step = crate::last_call::Step::parse(Some(v));
            if step.id() != v { return Err(format!("알 수 없는 통화 단계 {v}")); }
            Act::Call(step)
        } else if let Some(v) = tok.strip_prefix("hand=") {
            Act::Hand(num(v, "hand")?.clamp(0.0,9.0))
        } else if tok=="tap" {
            Act::Tap
        } else if tok=="focus" {
            Act::Focus
        } else if let Some(v) = tok.strip_prefix("spill=") {
            Act::Spill(num(v, "spill")?.max(0.0))
        } else if let Some(v) = tok.strip_prefix("dread=") {
            Act::Dread(num(v, "dread")?.clamp(0.0, 1.0))
        } else {
            return Err(format!("동작을 알 수 없음: {}", tok));
        };
        out.push(act);
    }
    Ok(out)
}

// ---------- 실행(창을 만들고 장면마다 PNG 저장) ----------

// 인자가 있을 때 main이 부른다. 끝나면 0을 돌려준다.
pub fn run(a: &Args) -> i32 {
    let _ = std::fs::create_dir_all(&a.out_dir);
    let mut log: Vec<String> = Vec::new();
    let text = match std::fs::read_to_string(&a.list_path) {
        Ok(t) => t,
        Err(e) => {
            log.push(format!("촬영 목록을 읽지 못함 {}: {}", a.list_path, e));
            finish(a, &log, 0, 0);
            return 1;
        }
    };
    let (shots, errs) = parse_list(&text);
    for e in errs {
        log.push(format!("목록 오류: {}", e));
    }

    let mut cfg = config::load(config::PATH);
    cfg.width = SHOT_W;
    cfg.height = SHOT_H;
    let (mut rl, thread) = raylib::init()
        .size(SHOT_W, SHOT_H)
        .title("horror_proto autoshot")
        .build();
    let texts = i18n::load(&cfg.language);
    let font = text::load(&mut rl, &thread, &texts);
    let mut fx = match postfx::new(&mut rl, &thread, cfg.retro, SHOT_W, SHOT_H) {
        Ok(f) => f,
        Err(e) => {
            log.push(format!("후처리 준비 실패: {}", e));
            finish(a, &log, 0, shots.len());
            return 1;
        }
    };
    let assets = crate::textures::Assets::new(&mut rl, &thread, cfg.retro).ok();

    let mut ok = 0usize;
    for (i, shot) in shots.iter().enumerate() {
        let path = format!("{}/{}", a.out_dir, file_name(i, &shot.name));
        let res = catch_unwind(AssertUnwindSafe(|| {
            capture(&mut rl, &thread, &cfg, &texts, &font, &mut fx, assets.as_ref(), shot, &path)
        }));
        match res {
            Ok(Ok(())) => ok += 1,
            Ok(Err(e)) => log.push(format!("{}: {}", shot.name, e)),
            Err(_) => log.push(format!("{}: 패닉(장면 건너뜀)", shot.name)),
        }
    }
    finish(a, &log, ok, shots.len());
    if ok == shots.len() && !shots.is_empty() { 0 } else { 1 }
}

fn finish(a: &Args, log: &[String], ok: usize, total: usize) {
    let body = format!("자동 촬영: 성공 {} / 전체 {}\n{}\n", ok, total, log.join("\n"));
    let _ = std::fs::write(format!("{}/log.txt", a.out_dir), &body);
    println!("{}", body);
}

fn app_of(name: &str) -> Option<App> {
    match name {
        "client" => Some(App::Client),
        "review" => Some(App::Review),
        "notice" => Some(App::Notice),
        "chat" => Some(App::Chat),
        "album" => Some(App::Album),
        "checklist" => Some(App::Checklist),
        "log" => Some(App::Log),
        "camera" => Some(App::Camera),
        _ => None,
    }
}

fn seq_for(name: &str) -> Result<Seq, String> {
    match name {
        "opening" => sequence::opening(),
        "day_end" => sequence::day_end(),
        "settle" => sequence::settle(),
        "credits" => sequence::credits(),
        "ending" => sequence::ending_cut(),
        other => match setpiece::seq_text(other) {
            Some(t) => sequence::parse(other, t),
            None => Err(format!("시퀀스 없음: {}", other)),
        },
    }
}

// 장면 상태를 만든다. 집 맵은 날짜별 맵을 쓰고, 다른 맵이면 그 파일로 바꾼다. 세이브는 건드리지 않는다.
fn make_state(cfg: &Config, shot: &Shot) -> Result<GameState, String> {
    let (hm, hd) = days::build_day_map(&cfg.map_path, shot.day as usize)?;
    let mut s = game::new_state(hm, cfg);
    s.day_data = Some(hd);
    s.progress.day = shot.day;
    // 날짜만 넘겼을 때도 이전 집 안내와 1호 의뢰가 고정 화면에 남지 않게 한다.
    if shot.day > 1 {
        let previous = (shot.day as usize - 1).min(4);
        s.progress.verified[..previous].fill(true);
        s.progress.visited[..previous].fill(true);
        s.progress.paid = previous == 4;
        s.client_msgs = crate::messages::Feed::new();
    }
    s.progress.loops = shot.loops;
    if shot.map.as_str() != "house" {
        let id = MapId::from_key(shot.map.as_str()).ok_or_else(|| format!("맵 없음: {}", shot.map))?;
        s.map = world::load_new(id)?;
        s.map_id = id;
        s.inspect_targets = wire_world::inspect_for(id);
        s.house_stash = None;
    }
    s.player.x = shot.x * CELL;
    s.player.z = shot.z * CELL;
    s.player.yaw = shot.yaw.to_radians();
    s.player.pitch = shot.pitch.to_radians();
    Ok(s)
}

fn apply_acts(s: &mut GameState, acts: &[Act]) {
    for act in acts {
        match act {
            Act::Phone(app) => {
                s.phone.open = true;
                if let Some(name) = app {
                    if let Some(a) = app_of(name.as_str()) {
                        phone::open_app(s, a);
                    }
                }
            }
            Act::Inspect(k) => inspect::toggle(&mut s.inspect_win, Some(k.as_str())),
            Act::Seq(n) => game::start_sequence(s, seq_for(n.as_str())),
            Act::Spill(t) => s.spill_t = *t,
            Act::Dread(v) => s.dread = *v,
            Act::Call(step) => s.call.step = *step,
            Act::Hand(t) => s.witness.bed = *t,
            Act::Tap => s.witness.tap = 0.,
            Act::Focus => s.witness.focus = 1.,
        }
    }
}

// 장면 하나: 상태 설정, 프레임 돌리기, 마지막 프레임을 PNG로 저장
fn capture(
    rl: &mut RaylibHandle,
    thread: &RaylibThread,
    cfg: &Config,
    texts: &Texts,
    font: &UiFont,
    fx: &mut PostFx,
    assets: Option<&Assets>,
    shot: &Shot,
    path: &str,
) -> Result<(), String> {
    let mut st: Option<GameState> = match shot.screen {
        ScreenKind::Title | ScreenKind::Settings => None,
        _ => Some(make_state(cfg, shot)?),
    };
    if let Some(s) = st.as_mut() {
        apply_acts(s, &shot.acts);
    }
    let playing = shot.screen == ScreenKind::Play;
    let mut time = 0.0f32;
    let frames = shot.frames.max(1);
    for f in 0..frames {
        if playing {
            if let Some(s) = st.as_mut() {
                time += DT;
                s.clock_s = time;
                game::update(s, rl, DT);
                if shot.acts.contains(&Act::Focus) { s.witness.focus = 1.; }
                let ev = game::event_offset(s);
                let yaw = s.player.yaw;
                cinema::update(&mut s.cin, DT, time, 0.0, 0.0, false, false, yaw, ev);
            }
        }
        let last = f + 1 == frames;
        let mut d = rl.begin_drawing(thread);
        match st.as_ref() {
            Some(s) => {
                render::draw(&mut d, thread, fx, s, texts, font, time, &Shake::default(), assets);
                scare::draw_overlay(&mut d, s);
                director_fx::draw_screen(&mut d, s.screen_fx, s.screen_w, s.screen_h, s.access);
            }
            None => d.clear_background(Color::BLACK),
        }
        match shot.screen {
            ScreenKind::Title => ux_title::draw_intro(&mut d, fx.title.as_mut(), SHOT_W, SHOT_H, texts, font, 0, false, frames as f32 * DT, 2., cfg.reduce_motion, cfg.reduce_flicker),
            ScreenKind::Settings => settings_menu::draw(&mut d, SHOT_W, SHOT_H, cfg, 0, texts, font),
            ScreenKind::Pause => ux_pause::draw(&mut d, SHOT_W, SHOT_H, texts, font, 0),
            ScreenKind::Play => {}
        }
        if last {
            // 배치를 먼저 비운다. 안 비우면 PNG에 이번 프레임이 아니라 그려지지 않은 화면이 찍힌다.
            unsafe {
                raylib::ffi::rlDrawRenderBatchActive();
            }
            d.take_screenshot(thread, path);
        }
    }
    if std::path::Path::new(path).exists() {
        Ok(())
    } else {
        Err("PNG가 저장되지 않음".to_string())
    }
}

