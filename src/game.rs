use raylib::prelude::*;

use crate::access::{self, Access};
use crate::cinema::{self, Cinema};
use crate::dread;
use crate::cinema_gaze;
use crate::sequence::{self, Runner};
use crate::audio::spatial::{Audio, Env};
use crate::config::Config;
use crate::days::DayData;
use crate::director::{self, Action, Ctx, Director, ScreenFx};
use crate::director_fx;
use crate::doors;
use crate::interact::{self, NEAR_PROP_DIST};
use crate::map::{self, Map, CELL, HOUSE_COUNT, PropKind};
use crate::messages::{self, Feed};
use crate::phone::{self, Phone};
use crate::player::{self, Player};
use crate::progress::{Event, Progress};
use crate::props::{self, Home};
use crate::scare::{self, Scare};

pub const CLOCK_START_MIN: f32 = 9.0 * 60.0; // 게임 안 시계는 09:00에서 시작
pub const CLOCK_MIN_PER_SEC: f32 = 1.0; // 실제 1초 = 게임 1분
pub const HALL_CENTER_Z: f32 = 9.0 * CELL + CELL * 0.5; // 복도 가운데 줄(cy 9)의 z

// 게임의 모든 상태를 이 구조체 한 곳에 모은다.
pub struct GameState {
    pub map: Map,
    pub player: Player,
    pub flashlight_on: bool,
    pub fov: f32,
    pub sens: f32,
    pub screen_w: i32,
    pub screen_h: i32,
    pub audio: Option<Audio>,
    pub progress: Progress,
    pub hair_base: [i32; HOUSE_COUNT], // 맵에 적힌 집별 기본 머리카락 수
    pub witness: crate::witness::Witness,
    pub call: crate::last_call::Call,
    pub phone: Phone,
    pub client_msgs: Feed, // 의뢰인 메시지 창
    pub toast: Feed,       // 행동 대사, 결말 문구
    pub wipe_attempts: u32,
    pub clock_min: f32, // 게임 안 시각(분)
    pub scare: Scare,   // 점프스케어 3회 상태
    pub water_sfx: [bool; HOUSE_COUNT], // 집마다 물소리를 한 번 냈는지
    pub room_out: [bool; 2], // 1~2호 현관을 지나 복도로 나온 뒤 재방문 대기
    pub home: Home,     // 처음 맵에 놓인 쓰레기와 얼룩 자리
    pub cur_house: usize, // 마지막으로 들어간 집 번호(0이면 아직 없음). 체크리스트 HUD에 쓴다
    pub spill_t: f32, // [WIRE] 컵을 쏟은 뒤 흐른 시간(초). 0이면 쏟지 않음. water_bleed에 쓴다
    pub wipe_hold: f32,   // 얼룩을 누르고 있는 시간(초)
    pub wipe_focus: Option<(usize, usize)>, // v12_first: 닦기 대상 칸(바뀌면 진행 초기화)
    pub hud: crate::ui_hud::HudState, // v14: HUD 상태(목표, 안내, 막대)
    pub day_data: Option<DayData>,  // 지금 날의 변화 데이터(잠금, 조명 배수 등)
    pub director: Director,         // 연출 엔진 상태(이벤트 발동 기록, 비트, 쉬는 시간)
    pub light_mul: f32,             // 연출 조명 배수(1.0이 기준)
    pub light_secs: f32,            // 조명 배수가 남은 시간(초)
    pub screen_fx: Option<(ScreenFx, f32)>, // 화면 효과와 남은 시간(초)
    pub access: Access,             // 접근성 옵션(점프스케어 약화, 깜빡임 줄이기)
    pub cin: Cinema,                // v9: 영화 연출 상태(흔들림, 시선, FOV, 레터박스)
    pub seq: Option<Runner>,        // v9: 지금 재생 중인 장면 시퀀스
    pub seq_last: usize,            // v9: 마지막으로 효과를 낸 단계 번호(처음은 usize::MAX)
    pub clock_s: f32,               // v9: 플레이 시간(초). 연출 시각으로 쓴다
    pub stats: crate::stats::Stats, // 통계(플레이 시간, 걸음 등)
    pub dread: f32,                 // v9: 긴장도 0~1(소리와 화면이 함께 읽는다)
    pub dread_curve: dread::Curve,
    pub map_id: crate::world::MapId, // 지금 맵 이름(세이브 map= 과 같다)
    pub world: crate::world::World, // 맵 전환 페이드 상태
    pub unlock: Vec<(crate::world::MapId, u8)>, // 맵이 열리는 날(data/world/unlock.txt)
    pub links: Vec<crate::world::Link>, // 전환 칸(data/world/links.txt)
    pub spots: Vec<crate::world::Spot>, // 물건 이름 목록(data/world/spots.txt). 조사 창은 inspect 데이터를 쓴다
    pub moods: Vec<crate::world::Mood>, // 분위기 값(data/world/mood.txt)
    pub house_stash: Option<crate::map::Map>, // 집 맵을 떠날 때 보관한다(돌아오면 그대로 쓴다)
    pub inspect_targets: Vec<crate::inspect::Target>, // 지금 맵의 조사 대상
    pub inspect_win: crate::inspect::Window, // 조사 창 상태  // v9: 긴장도 곡선 데이터(data/dread/curve.txt)
    pub ux: crate::ux_options::UxOptions, // [menus_ux] 사용성 설정 값(큰 소리 제한, 자막)
    pub keys: crate::keymap::Keymap, // [menus_ux] 키 배치
    pub subs: crate::ux_subs::Subs, // [menus_ux] 소리 설명 자막 줄
    pub setpiece: crate::setpiece::Engine,  // v10: 세트피스 발동 엔진(한 번씩, 쿨다운 25초)
    pub setpiece_live: crate::setpiece::Live, // v10: 세트피스가 도는 동안의 상태(지연 버퍼, 머리카락)
    pub setpiece_seq_name: Option<String>,  // v10: 지금 도는 세트피스 시퀀스 이름
    pub props: crate::state_props::Props,   // v10: 이상 현상 A 상태(집마다)
}

pub fn new_state(map: Map, cfg: &Config) -> GameState {
    let (sx, sz) = map.spawn;
    let mut hair_base = [0i32; HOUSE_COUNT];
    for pr in &map.props {
        if pr.kind == PropKind::Hair {
            hair_base[pr.house() - 1] = pr.amount as i32;
        }
    }
    let home = props::scan_home(&map);
    let mut prog = Progress::new();
    prog.visited[0] = true; // 1호 메시지는 시작할 때 바로 보여준다
    let mut s = GameState {
        map,
        player: { let mut p = Player::new(sx, sz); p.yaw = crate::objective::spawn_yaw(); p }, // v12_first: 1호 문 방향
        flashlight_on: true,
        fov: cfg.fov,
        sens: cfg.mouse_sensitivity,
        screen_w: cfg.width,
        screen_h: cfg.height,
        audio: Audio::new(),
        progress: prog,
        hair_base,
        witness: Default::default(),
        call: Default::default(),
        phone: Phone::new(),
        client_msgs: Feed::new(),
        toast: Feed::new(),
        wipe_attempts: 0,
        clock_min: CLOCK_START_MIN,
        scare: Scare::new(),
        water_sfx: [false; HOUSE_COUNT],
        room_out: [false; 2],
        home,
        cur_house: 0,
        spill_t: 0.0,
        wipe_hold: 0.0,
        wipe_focus: None,
        hud: crate::ui_hud::HudState::default(),
        day_data: None,
        director: new_director(),
        light_mul: 1.0,
        light_secs: 0.0,
        screen_fx: None,
        access: Access::from_config(cfg.reduce_scare, cfg.reduce_flicker),
        cin: cinema::load(cfg.reduce_motion, cfg.cinema_letterbox),
        seq: None,
        seq_last: usize::MAX,
        clock_s: 0.0,
        stats: crate::stats::new(),
        dread: 0.0,
        dread_curve: dread::load_curve(),
        map_id: crate::world::MapId::House,
        world: crate::world::new_world(crate::world::MapId::House),
        unlock: crate::world::parse_unlock(include_str!("../data/world/unlock.txt")).unwrap_or_default(),
        links: crate::world::parse_links(include_str!("../data/world/links.txt")).unwrap_or_default(),
        spots: crate::world::parse_spots(include_str!("../data/world/spots.txt")).unwrap_or_default(),
        moods: crate::world::parse_moods(include_str!("../data/world/mood.txt")).unwrap_or_default(),
        house_stash: None,
        inspect_targets: crate::wire_world::inspect_for(crate::world::MapId::House),
        inspect_win: crate::inspect::Window::default(),
        ux: crate::ux_options::load(crate::config::PATH), // [menus_ux]
        keys: crate::keymap::load(crate::config::PATH), // [menus_ux]
        subs: Default::default(), // [menus_ux]
        setpiece: crate::setpiece::new(new_setpieces()),
        setpiece_live: crate::setpiece::live_new(),
        setpiece_seq_name: None,
        props: crate::state_props::Props::new(),
    };
    s.client_msgs.push("msg.client.house1.1", messages::CLIENT_SECS);
    s
}

pub fn update(s: &mut GameState, rl: &RaylibHandle, dt: f32) {
    if s.phone.roll.review.is_some() {
        crate::first_print::update(s, rl, dt);
        return;
    }
    crate::ui_hud::tick(s, dt); // v14: HUD 상태 갱신
    crate::stats::add_play(&mut s.stats, dt);
    crate::stats::add_pos(&mut s.stats, s.player.x, s.player.z);
    s.stats.loops = s.progress.loops;
    s.stats.wipes = s.wipe_attempts;
    s.stats.hair_picked = s.progress.hair_picked.iter().map(|&h| h.max(0) as u32).sum();
    s.stats.houses_cleaned = s.progress.verified.iter().filter(|&&v| v).count() as u32;
    s.clock_min += dt * CLOCK_MIN_PER_SEC;
    if s.call.mode != crate::last_call::Modal::None {
        crate::last_call::panel_input(s, rl, dt);
        return;
    }
    if s.spill_t > 0.0 {
        s.spill_t += dt; // 쏟은 뒤 물이 번진다
    }

    // v9: 장면 시퀀스 재생과 건너뛰기. 잠금 단계면 아래 입력을 모두 막는다.
    run_sequence(s, rl, dt);
    let locked = crate::progress::loop_pending(&s.progress) || s.seq.as_ref().is_some_and(sequence::input_locked);
    let locked = locked || crate::world::is_busy(&s.world); // 맵 전환 중에는 입력을 막는다
    if let Some((to, spawn)) = crate::world::step_fade(&mut s.world, dt) {
        crate::wire_world::swap_map(s, to, spawn); // 화면이 검게 된 순간 맵을 바꾼다
    }

    if !locked && crate::keymap::pressed(rl, &s.keys, crate::keymap::Action::Flashlight) {
        s.flashlight_on = !s.flashlight_on;
    }
    if !locked && crate::keymap::pressed(rl, &s.keys, crate::keymap::Action::Phone) {
        phone::toggle(s);
    }

    crate::witness::focus(s, !locked && rl.is_mouse_button_down(MouseButton::MOUSE_BUTTON_RIGHT), dt);
    let before = (s.player.x, s.player.z);
    if !locked {
        // 폰의 셔터나 사진첩으로 커서를 옮기는 동작과 시선 회전을 분리한다.
        let aim = !s.phone.open || (phone::camera_open(s)
            && rl.is_mouse_button_down(MouseButton::MOUSE_BUTTON_RIGHT));
        let jog = crate::witness::can_jog(s) && rl.is_key_down(KeyboardKey::KEY_LEFT_SHIFT);
        player::update(&mut s.player, &s.map, rl, if jog { dt * 1.75 } else { dt }, if aim { s.sens * (1.0 - 0.64 * s.witness.focus) } else { 0. });
    }
    let moved = ((s.player.x - before.0).powi(2) + (s.player.z - before.1).powi(2)).sqrt();
    if let Some(a) = s.audio.as_mut() {
        a.on_walk(moved);
    }
    if !locked {
        crate::last_call::tick(s, dt, moved);
        crate::witness::tick(s, dt, moved);
    }
    check_water_sound(s);
    // 전환 칸에 서면 전환을 시작한다(날짜가 맞고 그 맵이 열려 있을 때만. 전환 중이면 무시)
    if s.progress.loops == 0 && let Some((cx, cy)) = map::cell_of(s.player.x, s.player.z) {
        if let Some(l) = crate::world::link_at(&s.links, s.map_id, cx, cy, s.progress.day) {
            if crate::world::is_open(&s.unlock, l.to, s.progress.day) {
                let _ = crate::world::begin(&mut s.world, l.to, crate::world::spawn_at(l.tx, l.ty));
            }
        }
    }

    phone::update(s, dt);
    if !locked {
        // 얼룩을 누르고 있는 중이면 true. 이 프레임의 왼쪽 클릭은 얼룩 쪽이 쓴다.
        crate::interact::sync_wipe_focus(s); let stain_busy = if s.phone.open || s.map_id != crate::world::MapId::House { false } else { props::update_wipe(s, rl, dt) }; // 얼룩 닦기는 집에서만
        if s.phone.open {
            phone::input(s, rl); // 폰이 열려 있으면 입력은 폰이 쓴다
        } else {
            // 같은 프레임의 E와 클릭은 한 번만 쓴다. E가 문이나 소품이나 머리카락을 쓰면 클릭은 무시한다.
            let used_by_key = crate::keymap::pressed(rl, &s.keys, crate::keymap::Action::Interact) && interact::on_interact(s);
            if !used_by_key && !stain_busy && rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT) {
                interact::on_wipe(s);
            }
        }
    }

    doors::update(&mut s.map, dt);
    if s.map_id == crate::world::MapId::House && s.setpiece_live.door_shut {
        let door = &mut s.map.doors[0];
        if door.target {
            s.setpiece_live.door_shut = false;
        } else {
            door.open = door.open.max(0.5);
        }
    }
    s.client_msgs.tick(dt);
    s.toast.tick(dt);
    s.subs.tick(dt); // [menus_ux] 자막 남은 시간
    if s.map_id == crate::world::MapId::House {
        track_house(s, before); // 집 칸 기록과 집 메시지는 집 맵에서만
    }
    if s.map_id == crate::world::MapId::House {
        scare::update(s, dt); // 점프스케어는 집 맵에서만
    }
    run_director(s, dt); // v12_p0: 세트피스는 복도에서도 돈다. 집 연출 규칙은 run_director 안에서 집 맵만 본다
    update_water_watch(s, dt);
    update_dread(s, dt);
    update_audio(s, dt);
}

// 물 컵에 처음 가까이 가면 집마다 물소리를 한 번 낸다(파일이 없으면 조용히 넘어간다)
fn check_water_sound(s: &mut GameState) {
    let (px, pz) = (s.player.x, s.player.z);
    for pr in s.map.props.iter() {
        if pr.kind != PropKind::Water {
            continue;
        }
        let wx = pr.cx as f32 * CELL + CELL * 0.5;
        let wz = pr.cy as f32 * CELL + CELL * 0.5;
        let dist = ((wx - px).powi(2) + (wz - pz).powi(2)).sqrt();
        let h = pr.house();
        if dist <= NEAR_PROP_DIST && !s.water_sfx[h - 1] {
            s.water_sfx[h - 1] = true;
            if let Some(a) = s.audio.as_mut() {
                a.play_water();
            }
        }
    }
}

// 집에 들어가 있으면 현재 집을 기록하고, 처음 들어간 집이면 그 집의 의뢰 메시지를 낸다
fn track_house(s: &mut GameState, before: (f32, f32)) {
    let Some(h) = map::house_at_pos(s.player.x, s.player.z) else {
        if let Some((cx, 7)) = map::cell_of(before.0, before.1)
            && map::cell_of(s.player.x, s.player.z).is_some_and(|(_, cy)| cy >= 8)
            && let Some(i) = map::door_index_at(&s.map, cx, 7)
            && i < s.room_out.len() && s.cur_house == i + 1
        {
            s.room_out[i] = true;
        }
        return;
    };
    if let Some(out) = s.room_out.get_mut(h - 1) && std::mem::take(out) {
        crate::state_props::apply(&mut s.props, h, "cup_full");
    }
    s.cur_house = h;
    if !s.progress.visited[h - 1] {
        s.progress.visited[h - 1] = true;
        messages::on_event(s, Event::EnterHouse(h));
        // v12_p0: 엔딩 컷은 5호 인증 뒤(progress::mark_verified)에 튼다. 들어갈 때 틀지 않는다.
    }
}

// v9: 시퀀스를 시작한다. 파일을 못 읽으면 콘솔에 남기고 그냥 넘어간다. 시작하면 레터박스 목표를 컷신으로 바꾼다.
pub fn start_sequence(s: &mut GameState, q: Result<sequence::Seq, String>) {
    match q {
        Ok(seq) => {
            s.seq = Some(sequence::start(seq));
            s.seq_last = usize::MAX;
            cinema::set_cutscene(&mut s.cin, true);
        }
        Err(e) => eprintln!("경고: 장면 시퀀스를 읽지 못했습니다: {e}"),
    }
}

// v9: 새 게임의 오프닝 시퀀스
pub fn begin_opening(s: &mut GameState) {
    start_sequence(s, sequence::opening());
}

// v9: 시퀀스 한 프레임. 건너뛰기 키(Space), 시간 흐름, 단계가 바뀐 순간의 효과(소리, 자막, 응시).
fn run_sequence(s: &mut GameState, rl: &RaylibHandle, dt: f32) {
    let Some(r) = s.seq.as_mut() else {
        return;
    };
    if crate::keymap::pressed(rl, &s.keys, crate::keymap::Action::Skip) {
        sequence::skip(r);
    }
    sequence::tick(r, dt);
    let done = r.done;
    let idx = r.idx;
    let step = if done { None } else { sequence::current(r).cloned() };
    if done {
        cinema::set_cutscene(&mut s.cin, false); // 끝나면 레터박스를 내린다
        s.setpiece_seq_name = None; // v12_p0: 끝난 시퀀스는 세트피스를 막지 않는다
        if s.seq.as_ref().is_some_and(|r| r.seq.name == "ending") {
            crate::progress::finish_loop(s); // v12_p0: 엔딩 컷 끝 → 복도 복귀 → 루프 이어짐
        }
    }
    // 단계 번호가 바뀌었을 때만 효과를 한 번 낸다
    if let Some(st) = step {
        if idx != s.seq_last {
            s.seq_last = idx;
            apply_step(s, &st);
        }
    }
}

// v9: 단계 하나의 효과. 소리, 자막(날 번호 붙이기), 응시 방향.
fn apply_step(s: &mut GameState, st: &sequence::Step) {
    if let Some(name) = st.sound.as_deref() {
        play_seq_sound(s, name);
        if name == "doors_sync" && s.setpiece_seq_name.as_deref() == Some(crate::setpiece::DOOR_SHUT)
            && s.map_id == crate::world::MapId::House
            && s.map.doors.first().is_some_and(|d| d.target && d.open > 0.5)
        {
            s.setpiece_live.door_shut = doors::interact(&mut s.map, 0, &s.player);
        }
    }
    if let Some(sub) = st.sub.as_deref() {
        // 날 자막 키는 끝에 날 번호를 붙인다(seq.day.note.1 ~ 5)
        let key = if sub == concat!("seq.", "day.note") {
            format!("{}.{}", sub, s.progress.day)
        } else {
            sub.to_string()
        };
        s.toast.push(&key, st.secs);
    }
    if let Some(g) = st.gaze.as_deref() {
        let pitch = gaze_pitch(g);
        let yaw = match gaze_point(s, g) {
            Some((x, z)) => cinema_gaze::yaw_delta_to(s.player.x, s.player.z, s.player.yaw, x, z),
            None => 0.0,
        };
        cinema::start_glance(&mut s.cin, s.clock_s, yaw, pitch);
        if matches!(g, "cup" | "mirror" | "door") {
            cinema::start_rig(&mut s.cin, s.clock_s);
        }
    }
}

// v9: 시퀀스 소리 이름을 소리 함수에 붙인다. 두 가지는 여기서, 나머지는 director_fx에 맡긴다.
fn play_seq_sound(s: &mut GameState, name: &str) {
    sub_sound(s, name); // [menus_ux] 자막
    let paid = s.progress.paid;
    if let Some(a) = s.audio.as_mut() {
        match name {
            "notify" => a.play_notify(),
            "door" => a.play_door_kind(false, true),
            "water_rise" | "hall_stretch" | "doors_sync" | "mirror_step" | "hair_fall" => a.play_setpiece(name),
            _ => director_fx::play_sfx(a, name, paid, 0.0),
        }
    }
}

// v9: 응시 대상 이름의 세계 좌표(x, z). 위치가 없는 대상(바닥, 폰, 열쇠)은 None.
fn gaze_point(s: &GameState, name: &str) -> Option<(f32, f32)> {
    match name {
        "hall_end" => Some((36.0 * CELL + CELL * 0.5, HALL_CENTER_Z)),
        "door_end" => s.map.doors.get(4).map(|d| door_center(d.cx, d.cy)),
        "door" if s.setpiece_seq_name.as_deref() == Some(crate::setpiece::DOOR_SHUT) =>
            s.map.doors.first().map(|d| door_center(d.cx, d.cy)),
        "door" => doors::door_in_front(&s.map, &s.player)
            .map(|i| door_center(s.map.doors[i].cx, s.map.doors[i].cy)),
        "ceiling" => Some((s.player.x, s.player.z)),
        "mirror" => {
            let house = map::house_at_pos(s.player.x, s.player.z)?;
            let x = (house - 1) * map::HOUSE_COLS + 1;
            // 3호와 4호 모두 벽 안쪽 칸 중심 대신 유리 표면을 바라본다.
            (s.map.cells.get(1)?.get(x)? == &'m')
                .then(|| crate::glass::surface_target(x, 1))
        }
        "cup" => s
            .map
            .props
            .iter()
            .find(|pr| pr.kind == PropKind::Water
                && (s.setpiece_seq_name.as_deref() != Some(crate::setpiece::WATER_WATCH) || pr.house() == 2))
            .map(|pr| (pr.cx as f32 * CELL + CELL * 0.5, pr.cy as f32 * CELL + CELL * 0.5)),
        _ => None,
    }
}

// v9: 응시 대상의 위아래 각(rad). 바닥과 폰과 열쇠는 아래를 본다.
fn gaze_pitch(name: &str) -> f32 {
    match name {
        "floor" => -0.8,
        "ceiling" => 0.9,
        "phone" => -0.35,
        "key" => -0.2,
        "cup" => -0.3,
        _ => 0.0,
    }
}

fn door_center(cx: usize, cy: usize) -> (f32, f32) {
    (cx as f32 * CELL + CELL * 0.5, cy as f32 * CELL + CELL * 0.5)
}

// v9: 영화 연출이 보는 이벤트 쪽 위치(목표 - 플레이어). 응시 대상이 없으면 None.
pub fn event_offset(s: &GameState) -> Option<(f32, f32)> {
    let name = s.seq.as_ref().and_then(sequence::gaze_target)?;
    let (x, z) = gaze_point(s, name)?;
    Some((x - s.player.x, z - s.player.z))
}

// v9: 긴장도를 매 프레임 목표 쪽으로 움직인다. 무음 구간이면 조금씩 오른다.
fn update_dread(s: &mut GameState, dt: f32) {
    let house = if s.map_id == crate::world::MapId::House { map::house_at_pos(s.player.x, s.player.z).unwrap_or(0) } else { 0 };
    let target = dread::target_dread(&s.dread_curve, s.progress.day as usize, house, s.clock_min);
    let in_silence = s.cin.silence_t > 0.0;
    s.dread = dread::step_dread(s.dread, target, dt, in_silence);
}

// 룸톤과 복도 맥박에 필요한 상황 값을 넘긴다. 바닥 종류도 여기서 정한다.
fn update_audio(s: &mut GameState, dt: f32) {
    let in_hall = s.map_id != crate::world::MapId::House || map::house_at_pos(s.player.x, s.player.z).is_none();
    let max_h = s.progress.visited.iter().rposition(|&v| v).map_or(1, |i| i + 1);
    let env = Env {
        in_corridor: in_hall,
        corridor_dist: (s.player.z - HALL_CENTER_Z).abs(),
        water_level: ((max_h - 1) as f32 / 4.0 + crate::progress::water_level_extra(&s.progress)).min(1.0), // v9 ending: 루프 물 단계
    };
    if let Some(a) = s.audio.as_mut() {
        a.set_floor(director_fx::floor_of(!in_hall));
        a.set_ground(director_fx::ground_of(s.player.x, s.player.z)); // v10: 욕실, 카펫, 장판 발소리
        if let Some(h) = map::house_at_pos(s.player.x, s.player.z) {
            a.set_house(h); // v10: 집마다 다른 룸톤
        }
        a.set_dread(s.dread, s.ux.loud_limit); // v9: 긴장도를 소리에 넘긴다
        a.update(dt, &env);
    }
}

// 연출 이벤트 파일을 읽어 연출 상태를 만든다. 줄 오류는 콘솔에 남기고 나머지는 그대로 쓴다.
// v10: 세트피스 이벤트 파일을 읽는다. 줄 오류는 콘솔에 남기고 나머지는 그대로 쓴다.
fn new_setpieces() -> Vec<crate::setpiece::Event> {
    let (events, errs) = crate::setpiece::load_text(&format!("{}\n{}\n{}", crate::setpiece::DATA_TEXT,
        crate::cinema_seq::LINKS, include_str!("../data/director/events_fo2.txt")));
    for e in &errs {
        eprintln!("경고: 세트피스 줄 오류: {e}");
    }
    events
}

const WATER_WATCH_SECS: f32 = 8.0;

fn update_water_watch(s: &mut GameState, dt: f32) {
    if water_watch_running(s) && s.map_id == crate::world::MapId::House
        && map::house_at_pos(s.player.x, s.player.z) == Some(2)
        && !s.phone.open && phone::cup_reason(&s.map, &s.player, 2).is_none()
    {
        s.setpiece_live.water_watch += dt;
        if s.setpiece_live.water_watch >= WATER_WATCH_SECS {
            crate::state_props::apply(&mut s.props, 2, "cup_full");
        }
    }
}

fn water_watch_running(s: &GameState) -> bool {
    s.seq.as_ref().is_some_and(|r| !r.done && r.idx >= 1 && r.seq.name == crate::setpiece::WATER_WATCH)
}

pub fn water_amount(s: &GameState, house: usize, base: f32) -> f32 {
    let amount = crate::state_props::water_value(&s.props, house, base);
    if house == 2 && water_watch_running(s) {
        let t = (s.setpiece_live.water_watch / WATER_WATCH_SECS).clamp(0.0, 1.0);
        amount + (1.0 - amount) * t
    } else {
        amount
    }
}

// v10: 세트피스 발동 한 건을 처리한다. 시퀀스 시작, 이상 현상 A 기록, 문구 띄우기.
fn apply_setpiece(s: &mut GameState, fire: crate::setpiece::Fire, house: usize) {
    match fire {
        crate::setpiece::Fire::Seq(name) => {
            let q = match crate::setpiece::seq_text(&name) {
                Some(text) => sequence::parse(&name, text),
                None => Err(format!("세트피스 글이 없습니다: {name}")),
            };
            s.setpiece_seq_name = Some(name);
            start_sequence(s, q);
        }
        crate::setpiece::Fire::State(name) => {
            if house >= 1 {
                crate::state_props::apply(&mut s.props, house, &name);
            }
        }
        crate::setpiece::Fire::Text(key) => s.toast.push(&key, 4.0),
    }
}

fn new_director() -> Director {
    let (events, errs) = director::load_text(&format!("{}\n{}", include_str!("../data/director/events.txt"), include_str!("../data/director/events_cinema.txt")));
    for e in &errs {
        eprintln!("경고: 연출 줄 오류: {e}");
    }
    Director::new(events)
}

// 조명 배수 = 날 파일의 light 값 x 연출 조명 배수(깜빡임 줄이기 적용). 그리기 쪽(render.rs)이 칸 밝기에 곱한다.
pub fn light_scale(s: &GameState) -> f32 {
    let day = s.day_data.as_ref().map_or(1.0, |d| d.light);
    let ending = crate::ending::light_mul(crate::ending::all(), s.progress.loops); // 루프 변화 배수
    let mut light = s.light_mul;
    if let Some(i) = s.setpiece_live.active.filter(|&i| crate::setpiece::SEQ_NAMES[i] == crate::setpiece::DOOR_SHUT)
        && s.map_id == crate::world::MapId::House && map::house_at_pos(s.player.x, s.player.z) == Some(1)
    {
        static PATTERNS: std::sync::OnceLock<Vec<crate::lighting_patterns::Pattern>> = std::sync::OnceLock::new();
        let patterns = PATTERNS.get_or_init(|| crate::lighting_patterns::parse(include_str!("../data/lighting/setpiece_patterns.txt")).0);
        light *= crate::lighting_patterns::value_at(patterns, crate::setpiece::pattern_of(i), s.setpiece_live.t).unwrap_or(1.0);
    }
    day * access::light_mul(light, s.access.reduce_flicker) * ending
}

// 매 프레임: 조명과 화면 효과의 남은 시간을 줄이고, 연출 조건을 보고, 발동한 동작을 처리한다.
fn run_director(s: &mut GameState, dt: f32) {
    if s.light_secs > 0.0 {
        s.light_secs -= dt;
        if s.light_secs <= 0.0 {
            s.light_mul = 1.0;
        }
    }
    // v9: 무음 긴장은 천천히 내려간다(약 4초)
    s.cin.silence_t = crate::cinema_ease::approach(s.cin.silence_t, 0.0, dt, 0.25);
    let fx_done = match s.screen_fx.as_mut() {
        Some((_, t)) => {
            *t -= dt;
            *t <= 0.0
        }
        None => false,
    };
    if fx_done {
        s.screen_fx = None;
    }

    // 지금 집(복도면 0)과 그 집의 체크리스트 비트
    let house = if s.map_id == crate::world::MapId::House { map::house_at_pos(s.player.x, s.player.z).unwrap_or(0) } else { 0 };
    let mut checks: u32 = 0;
    if house >= 1 {
        for (i, on) in s.progress.checks[house - 1].iter().enumerate() {
            if *on {
                checks |= 1 << i;
            }
        }
    }
    let ctx = Ctx {
        house,
        day: s.progress.day as usize,
        cell: map::cell_of(s.player.x, s.player.z),
        clock_min: s.clock_min,
        checks,
    };
    let mut acts: Vec<Action> = Vec::new();
    if s.map_id == crate::world::MapId::House {
        director::update(&mut s.director, &ctx, dt, &mut acts);
    }
    for a in acts {
        apply_action(s, a);
    }
    // v10: 세트피스 발동. 시퀀스가 도는 동안은 새로 내지 않는다. 발동 기록은 setpiece가 남긴다.
    let sp_ctx = crate::setpiece::Ctx {
        house,
        day: s.progress.day as usize,
        cell: map::cell_of(s.player.x, s.player.z),
        clock_min: s.clock_min,
        loops: s.progress.loops,
    };
    let busy = s.seq.as_ref().is_some_and(|r| !r.done);
    if let Some(fire) = crate::setpiece::update(&mut s.setpiece, &sp_ctx, dt, busy) {
        apply_setpiece(s, fire, house);
    }
    // v10: 세트피스 시간과 지연 버퍼(B4 거울, B5 폰)를 매 프레임 넘긴다.
    let active = if s.seq.as_ref().is_some_and(|r| !r.done) { s.setpiece_seq_name.clone() } else { None };
    crate::setpiece::live_tick(
        &mut s.setpiece_live,
        active.as_deref(),
        dt,
        s.clock_s,
        s.player.yaw,
        house,
        (s.player.x, s.player.z),
    );
}

// 연출 동작 하나를 실제 처리로 넘긴다.
fn apply_action(s: &mut GameState, a: Action) {
    match a {
        Action::Sfx(name) => {
            s.dread = dread::kick(&s.dread_curve, s.dread, &name); // v9: 효과음이 긴장도를 올린다
            if name == "silence_cut" {
                s.cin.silence_t = 1.0; // v9: 무음이 시작하면 긴장 연출을 올린다
            }
            play_sfx(s, &name)
        }
        Action::Light { mul, secs } => {
            s.light_mul = mul;
            s.light_secs = secs;
            // 깜빡임 소리는 옵션이 꺼져 있고 배수가 많이 내려갈 때만 낸다
            if access::flicker_sound(mul, s.access.reduce_flicker) {
                if let Some(au) = s.audio.as_mut() {
                    au.play_flicker();
                }
            }
        }
        Action::Screen(fx) => s.screen_fx = Some((fx, director_fx::FX_SECS)),
        Action::Text(key) => s.toast.push(&key, 3.0),
        Action::SetFlag(_) => {} // 비트는 엔진 안에서 이미 처리했다
    }
}

// 효과음 이름을 소리 함수에 붙인다(연결 목록은 director_fx.rs).
// [menus_ux] 소리 이름을 자막 문구 키로 바꿔 자막 줄에 넣는다. 자막이 꺼져 있으면 아무 일도 없다.
fn sub_sound(s: &mut GameState, name: &str) {
    if !s.ux.subtitles {
        return;
    }
    let table = crate::ux_subs::parse_table(&std::fs::read_to_string("data/ux/subtitles.txt").unwrap_or_default());
    if let Some(key) = crate::ux_subs::key_for(&table, name) {
        s.subs.push(&s.ux, key, 0);
    }
}

fn play_sfx(s: &mut GameState, name: &str) {
    sub_sound(s, name); // [menus_ux] 자막
    let paid = s.progress.paid;
    if let Some(a) = s.audio.as_mut() {
        director_fx::play_sfx(a, name, paid, crate::progress::silence_extra_secs(&s.progress));
    }
}
