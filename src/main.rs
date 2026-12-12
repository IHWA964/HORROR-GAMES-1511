mod housework;
mod film;
mod album;
mod bedding;
mod entryway;
mod keepsakes;
mod audio;
mod autoshot; // [autoshot] 자동 촬영 모드(v11). 인자가 있을 때만 쓴다
mod camera_shake;
mod camera_rig; // v12_cinema: 카메라워크 값 계산(순수 함수)
mod cinema_seq; // v12_cinema: 연출 시퀀스 목록과 발동 연결
mod render_arch; // v11_arch: 복도 건축 디테일
mod cinema; // [CINEMA] 영화 같은 카메라 연출 한 곳(v9)
mod cinema_ease;
mod cinema_params;
mod cinema_motion;
mod cinema_gaze;
mod cinema_glance;
mod cinema_fov;
mod cinema_phone;
mod cinema_letterbox;
mod sequence; // [SEQ] 장면 시퀀스 엔진(v9)
mod crashlog; // [QC] 크래시 기록(crash.log)
mod checklist;
mod config;
mod decor;
mod decor_props;
#[cfg(test)]
mod decor_tests;
mod doors;
mod annex;
mod echo;
mod witness;
mod first_print;
mod game;
mod last_call;
mod last_call_view;
mod pressure;
mod switchboard;
mod i18n;
mod interact;
mod light;
mod map;
mod menu;
mod messages;
mod phone;
mod player;
mod objective; // v12_first: 목표 안내 순서와 잠긴 문 문구
mod postfx;
mod progress;
mod props;
mod lit; // v13_lightshader: 픽셀 단위 조명 셰이더
mod render;
mod render_cup;
mod glass;
mod save;
mod scare;
mod settings_menu;
mod steam;
mod text;
mod textures; // [TEXTURE] 절차적 텍스처
mod tex_extra; // v11_tex: 질감 변주 버퍼
mod photo_tex; // v13_assets: CC0 사진 텍스처(로파이 변환)
mod days; // [DAYS] 날짜별 변화
mod director; // [DIRECTOR] 연출 엔진
mod access; // [접근성] 점프스케어와 깜빡임 옵션
mod director_fx; // [DIRECTOR] 연출 효과
mod ending; // [ENDING] 루프 변화
mod dread; // [DREAD] 긴장도 곡선과 층 규칙(v9)
mod light_visual; // [VISUAL] 색온도, 구간 어둠, 물 하이라이트(v9)
mod look; // v12_look: 화면 톤 맞추기
mod light_fx; // v11_light: 빛 웅덩이, 접지 그림자, 문틈 빛, 손전등 원뿔(그리기)
mod lighting_patterns; // [VISUAL] 깜빡임 패턴 데이터(v9)
mod visual_fx; // [VISUAL] 가장자리 그림자, 반사, 문 틈(v9)
mod visual_scene; // [VISUAL] 장면별 공포 값과 예산(v9)
mod phone_apps; // [PHONE] 앱 그리기
mod phone_chat; // [PHONE] 윤서 채팅
mod phone_rules; // [PHONE] 앱 규칙
mod phone_log; // [ACH] 근무 기록 앱
mod achieve; // [ACH] 업적 판정
mod stats; // [STAT] 통계 수집
mod setpiece;
mod state_props;
mod world;
mod wire_world; // [wire_world] 맵 전환 적용과 맵별 조사 목록(v10)
mod inspect;
mod keymap;
mod ux_credits;
mod ux_keys;
mod ux_overlay;
mod ui_theme;
mod ui_hud; // v14 HUD: 목표, 안내, 알림, 닦기 막대, 레티클 // [v14] 메뉴 문법: 색, 글꼴, 공용 그리기 // [menus_ux v12] 겹침 화면 스택(슬롯, 크레딧, 키 설정, 설정, 새 의뢰 확인)
mod ux_options;
mod ux_pause;
mod ux_settings;
mod ux_slots;
mod ux_subs;
mod ux_title;
mod phone_wrap; // [PHONE] 줄바꿈
mod phone_skin; // v14: 폰 스킨(단색 LCD)
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_autoshot; // [autoshot] 인자와 목록 파싱 테스트(v11)
#[cfg(test)]
mod tests_visual; // [VISUAL] 연출 조명 테스트(v9)
#[cfg(test)]
mod tests_wire_world; // [wire_world] 전환과 조사 데이터 테스트(v10)
#[cfg(test)]
mod tests_wire_menus; // [menus_ux] 연결 테스트
#[cfg(test)]
mod tests_wire_visuals; // [WIRE] 연결 테스트

use raylib::prelude::*;

use camera_shake::Shake;
use config::Config;
use game::GameState;
use menu::Screen;
use settings_menu::Outcome;

// 한 프레임의 최대 시간(초). 창 끌기나 렉이 걸려도 플레이어가 벽을 통과하지 않게 한다.
const MAX_FRAME_DT: f32 = 0.1;

fn main() {
    crashlog::install(); // 패닉 시 crash.log 기록. 가장 먼저 건다
    // 자동 촬영 모드(v11): 인자가 없으면 아래 세 줄은 아무 일도 하지 않는다
    let argv: Vec<String> = std::env::args().collect();
    if let Some(ash) = autoshot::parse_args(&argv) {
        std::process::exit(autoshot::run(&ash));
    }
    let mut cfg = config::load(config::PATH);
    let mut texts = i18n::load(&cfg.language);
    ux_overlay::merge_add(&mut texts, &cfg.language); // v12 새 문구(add 파일)
    if cfg!(debug_assertions) {
        i18n::check_missing_keys(); // 개발용: 빠진 ko 키를 콘솔에 출력
    }
    let _ = steam::init(); // 스팀 기능이 꺼져 있으면 아무 일도 하지 않는다

    let (mut rl, thread) = raylib::init()
        .size(cfg.width, cfg.height)
        .title(&i18n::t(&texts, "window.title"))
        .build();
    rl.set_target_fps(60);
    rl.set_exit_key(None); // ESC는 일시정지와 뒤로 가기에 쓴다. 기본 종료 키를 끈다.
    rl.enable_cursor(); // 시작은 메뉴이므로 커서를 보인다

    let mut font = text::load(&mut rl, &thread, &texts);
    let mut fx = postfx::new(&mut rl, &thread, cfg.retro, cfg.width, cfg.height)
        .unwrap_or_else(|e| panic!("후처리 준비 실패: {e}"));
    // [TEXTURE] 절차적 텍스처 준비. 실패하면 None이고, 그리기는 단색 큐브로 대체된다.
    let mut assets = match textures::Assets::new(&mut rl, &thread, cfg.retro) {
        Ok(a) => Some(a),
        Err(e) => {
            eprintln!("경고: 텍스처 준비 실패, 단색 큐브로 그립니다: {e}");
            None
        }
    };

    // 헤드폰 안내: 처음 한 번만 보여주고, 보여준 순간 headphone_seen=1을 저장한다
    let mut headphone_open = !cfg.headphone_seen;
    if headphone_open {
        cfg.headphone_seen = true;
        config::save_setting("headphone_seen", "1");
    }

    let mut screen = Screen::Menu;
    let mut state: Option<GameState> = None;
    let mut cursor = 0usize;
    let mut settings_cursor = 0usize;
    let mut settings_back = Screen::Menu;
    let mut cursor_locked = false;
    let mut time = 0.0f32;
    let mut ui_time = 0.0f32; // [menus_ux v12] 메뉴에서도 흐르는 시계(타이틀 배경 연출)
    let mut walk_phase = 0.0f32;
    let mut walk_amount = 0.0f32;
    let mut shake = Shake::default();
    let mut ov: Vec<ux_overlay::Overlay> = Vec::new(); // [menus_ux v12] 겹침 화면 스택
    // [v14] 화면 전환 페이드: fade_t가 0 이상이면 페이드 중. fade_act는 검게 가렸을 때 할 일(1 새 의뢰, 2 이어하기, 3 타이틀).
    let mut fade_t = -1.0f32;
    let mut fade_act = 0u8;
    let mut menu_age = 0.0f32; // 메뉴에 들어온 뒤 흐른 초(타이틀 등장 연출)

    while !rl.window_should_close() {
        steam::run_callbacks(); // 매 프레임: 스팀 알림 처리(스팀이 꺼져 있으면 아무 일도 없다)

        let has_save = save::exists();
        let frame_dt = rl.get_frame_time().min(MAX_FRAME_DT);
        // 일시정지와 메뉴에서는 게임 시간이 멈춘다
        let dt = if screen == Screen::Playing { frame_dt } else { 0.0 };
        time += dt;
        ui_time += frame_dt;
        ui_theme::set_clock(ui_time, cfg.reduce_flicker); // [v14] 메뉴 깜빡임과 그레인 시계
        if screen == Screen::Menu { menu_age += frame_dt; } else { menu_age = 0.0; }
        let sw = cfg.width;
        let sh = cfg.height;

        // 커서: 플레이 중에만 잠근다
        let want_lock = screen == Screen::Playing && !state.as_ref().is_some_and(|g| g.phone.open); // v12: 폰을 열면 커서를 보인다
        if want_lock != cursor_locked {
            if want_lock {
                rl.disable_cursor();
            } else {
                rl.enable_cursor();
            }
            cursor_locked = want_lock;
        }

        // 헤드폰 안내가 떠 있으면 Enter, Esc, 클릭으로 닫는다. 이 프레임의 다른 입력은 받지 않는다.
        let mut input_free = true;
        if headphone_open {
            input_free = false;
            if rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT)
                || rl.is_key_pressed(KeyboardKey::KEY_ENTER)
                || rl.is_key_pressed(KeyboardKey::KEY_ESCAPE)
            {
                headphone_open = false;
            }
        }

        // [v14] 화면 전환 페이드: 검게 가린 가운데 화면 상태를 바꾼다. 페이드 중에는 입력을 받지 않는다.
        if fade_t >= 0.0 {
            input_free = false;
            fade_t += frame_dt;
            if fade_t >= FADE_HALF && fade_act != 0 {
                match fade_act {
                    1 => {
                        state = Some(start_new(&cfg));
                        cursor = 0;
                        screen = Screen::Playing;
                    }
                    2 => {
                        state = Some(load_game(&cfg));
                        cursor = 0;
                        screen = Screen::Playing;
                    }
                    _ => {
                        if let Some(s) = state.as_ref() {
                            save_state(s);
                        }
                        state = None;
                        cursor = 0;
                        screen = Screen::Menu;
                    }
                }
                fade_act = 0;
            }
            if fade_t >= FADE_TOTAL {
                fade_t = -1.0;
            }
        }
        // [menus_ux v12] 겹침 화면이 열려 있으면 그 화면이 입력을 먼저 받는다.
        let overlay_open = !ov.is_empty();
        if input_free && overlay_open {
            match ux_overlay::step(&mut rl, sw, sh, frame_dt, &mut ov, &mut cfg) {
                ux_overlay::Act::Stay => {}
                ux_overlay::Act::SaveSlot(n) => {
                    let key = match state.as_ref() {
                        Some(s) => match ux_overlay::write_slot(s, n) {
                            Ok(()) => "slots.saved",
                            Err(e) => {
                                eprintln!("경고: 슬롯 {} 저장 실패: {e}", n + 1);
                                "slots.save_failed"
                            }
                        },
                        None => "slots.save_failed",
                    };
                    ux_overlay::set_msg(&mut ov, key);
                }
                ux_overlay::Act::LoadSlot(n) => match load_slot(&cfg, n) {
                    Ok(g) => {
                        state = Some(g);
                        ov.clear();
                        cursor = 0;
                        screen = Screen::Playing;
                    }
                    Err(e) => {
                        eprintln!("경고: 슬롯 {} 불러오기 실패: {e}", n + 1);
                        ux_overlay::quarantine(&ux_slots::slot_path(n));
                        ux_overlay::set_msg(&mut ov, "slots.corrupt");
                    }
                },
                ux_overlay::Act::StartNew => {
                    ov.clear();
                    fade_act = 1;
                    fade_t = 0.0;
                }
                ux_overlay::Act::KeysDone(km) => {
                    if let Some(g) = state.as_mut() {
                        g.keys = km;
                    }
                }
                ux_overlay::Act::UxChanged(retro, lang) => {
                    if lang {
                        texts = i18n::load(&cfg.language);
                        ux_overlay::merge_add(&mut texts, &cfg.language);
                        font = text::load(&mut rl, &thread, &texts);
                    }
                    if retro {
                        match postfx::new(&mut rl, &thread, cfg.retro, cfg.width, cfg.height) {
                            Ok(n) => fx = n,
                            Err(e) => eprintln!("경고: 레트로 효과 전환 실패: {e}"),
                        }
                        assets = textures::Assets::new(&mut rl, &thread, cfg.retro).ok();
                    }
                    if let Some(g) = state.as_mut() {
                        g.ux = ux_options::load(config::PATH);
                        g.keys = keymap::load(config::PATH);
                        g.access = access::Access::from_config(cfg.reduce_scare, cfg.reduce_flicker);
                        g.cin = cinema::load(cfg.reduce_motion, cfg.cinema_letterbox);
                    }
                }
            }
        }

        match screen {
            Screen::Menu => {
                if input_free && !overlay_open {
                    let t = ux_title::update(&rl, sw, sh, &mut cursor, has_save);
                    if t == ux_title::TitleOut::Slots {
                        ov.push(ux_overlay::Overlay::slots(false));
                    } else if t == ux_title::TitleOut::Credits {
                        ov.push(ux_overlay::Overlay::credits());
                    } else if let Some(i) = title_index(t) {
                        match i {
                            menu::MAIN_START => {
                                if has_save {
                                    ov.push(ux_overlay::Overlay::confirm_new());
                                } else {
                                    fade_act = 1;
                                    fade_t = 0.0;
                                }
                            }
                            menu::MAIN_CONTINUE => {
                                fade_act = 2;
                                fade_t = 0.0;
                            }
                            menu::MAIN_SETTINGS => ov.push(ux_overlay::Overlay::ux()),
                            _ => break, // 종료
                        }
                    }
                }
            }
            Screen::Playing => {
                if input_free && rl.is_key_pressed(KeyboardKey::KEY_ESCAPE) {
                    cursor = 0;
                    screen = Screen::Paused;
                } else if let Some(s) = state.as_mut() {
                    s.sens = cfg.mouse_sensitivity;
                    let before = progress_mark(s);
                    let chapter = (s.call.step, s.map_id, s.call.evidence, s.witness.mark(), s.phone.chat.answer);
                    let p0 = (s.player.x, s.player.z);
                    let yaw0 = s.player.yaw;
                    s.clock_s = time; // v9: 연출 시각은 main의 time과 같은 값
                    game::update(s, &rl, dt);
                    film::collect(s, &fx);
                    let moved = ((s.player.x - p0.0).powi(2) + (s.player.z - p0.1).powi(2)).sqrt();
                    camera_shake::advance(&mut walk_phase, &mut walk_amount, moved, dt);
                    // 영화 연출: 걸음, 숨, 시선 보조, 문과 폰 연출 값을 매 프레임 갱신한다
                    let turning = (s.player.yaw - yaw0).abs() > 0.0005;
                    let ev = game::event_offset(s);
                    cinema::update(&mut s.cin, dt, time, walk_phase, walk_amount, moved > 0.0, turning, s.player.yaw, ev);
                    shake = if cfg.camera_shake {
                        camera_shake::shake(walk_phase, walk_amount, time)
                    } else {
                        Shake::default()
                    };
                    shake = shake_add(shake, director_fx::shake_extra(s.screen_fx, time));
                    if cfg.camera_shake {
                        shake = shake_add(shake, cinema_shake(&s.cin)); // v9: 연출 흔들림도 카메라 흔들림 설정을 따른다
                    }
                    check_achievements(s);
                    // 인증 성공(또는 루프 완료) 때 저장한다
                    if progress_mark(s) != before || chapter != (s.call.step, s.map_id, s.call.evidence, s.witness.mark(), s.phone.chat.answer) {
                        save_state(s);
                    }
                }
            }
            Screen::Paused => {
                if input_free && !overlay_open {
                    if rl.is_key_pressed(KeyboardKey::KEY_ESCAPE) {
                        screen = Screen::Playing;
                    } else if let Some(i) = menu::pick_at(&rl, &mut cursor, &[true; ux_pause::PAUSE_ROWS], &|i: usize| ux_title::row_rect(sw, sh, i)) {
                        match i {
                            ux_pause::P_RESUME => screen = Screen::Playing,
                            ux_pause::P_SETTINGS => ov.push(ux_overlay::Overlay::ux()),
                            ux_pause::P_KEYS => ov.push(ux_overlay::Overlay::keys()),
                            ux_pause::P_SLOT_SAVE => ov.push(ux_overlay::Overlay::slots(true)),
                            ux_pause::P_TO_TITLE => {
                                fade_act = 3;
                                fade_t = 0.0;
                            }
                            _ => break, // 종료(아래 마지막 저장)
                        }
                    }
                }
            }
            Screen::Settings => {
                if input_free {
                    match settings_menu::update(&rl, sw, &mut settings_cursor, &mut cfg) {
                        Outcome::Stay => {}
                        Outcome::Back => {
                            screen = settings_back;
                            // [menus_ux] 설정 값과 키 배치를 게임 상태에 다시 읽는다
                            if let Some(g) = state.as_mut() {
                                g.ux = ux_options::load(config::PATH);
                                g.keys = keymap::load(config::PATH);
                            }
                        }
                        Outcome::RetroChanged => {
                            // 레트로가 바뀌면 렌더 텍스처를 새 크기로 만든다. 이전 것은 대입 때 해제된다.
                            match postfx::new(&mut rl, &thread, cfg.retro, cfg.width, cfg.height) {
                                Ok(n) => fx = n,
                                Err(e) => eprintln!("경고: 레트로 효과 전환 실패: {e}"),
                            }
                            // [TEXTURE] 텍스처 필터도 새 설정에 맞춰 다시 만든다
                            assets = textures::Assets::new(&mut rl, &thread, cfg.retro).ok();
                        }
                        Outcome::LanguageChanged => {
                            texts = i18n::load(&cfg.language);
                            font = text::load(&mut rl, &thread, &texts); // 글자 목록 다시 만들기
                        }
                    }
                }
            }
        }

        let mut d = rl.begin_drawing(&thread);
        match state.as_ref() {
            Some(s) => {
                render::draw(&mut d, &thread, &mut fx, s, &texts, &font, time, &shake, assets.as_ref());
                if screen != Screen::Menu && s.phone.roll.review.is_none() {
                    scare::draw_overlay(&mut d, s);
                    director_fx::draw_screen(&mut d, s.screen_fx, s.screen_w, s.screen_h, s.access);
                    crate::ux_subs::draw(&mut d, s.screen_w, s.screen_h, &texts, &font, &s.ux, &s.subs);
                }
            }
            None => d.clear_background(Color::BLACK),
        }
        match screen {
            Screen::Menu => ux_title::draw_intro(&mut d, fx.title.as_mut(), sw, sh, &texts, &font, cursor, has_save, ui_time, menu_age, cfg.reduce_motion, cfg.reduce_flicker),
            Screen::Playing => {}
            Screen::Paused => ux_pause::draw(&mut d, sw, sh, &texts, &font, cursor),
            Screen::Settings => {
                settings_menu::draw(&mut d, sw, sh, &cfg, settings_cursor, &texts, &font)
            }
        }
        if let Some(top) = ov.last() {
            ux_overlay::draw(&mut d, sw, sh, &texts, &font, top, &cfg); // [menus_ux v12] 겹침 화면
        }
        if fade_t >= 0.0 {
            // [v14] 검게 덮었다가 걷는다(앞 절반 올라가고 뒤 절반 내려간다)
            let a = if fade_t < FADE_HALF { fade_t / FADE_HALF } else { (FADE_TOTAL - fade_t) / FADE_HALF };
            ui_theme::blackout(&mut d, sw, sh, a);
        }
        if headphone_open {
            menu::draw_notice(&mut d, sw, sh, &texts, &font);
        }
    }

    // 창을 닫거나 종료할 때 마지막으로 저장한다
    if let Some(s) = state.as_ref() {
        save_state(s);
    }
}

// [menus_ux] 타이틀 선택을 예전 메뉴 번호로 바꾼다. 아직 없는 줄(슬롯, 크레딧)은 None이다. 종료는 break로 간다.
fn title_index(o: ux_title::TitleOut) -> Option<usize> {
    match o {
        ux_title::TitleOut::NewGame => Some(menu::MAIN_START),
        ux_title::TitleOut::Continue => Some(menu::MAIN_CONTINUE),
        ux_title::TitleOut::Settings => Some(menu::MAIN_SETTINGS),
        ux_title::TitleOut::Quit => Some(usize::MAX),
        _ => None,
    }
}

// [v14] 화면 전환 페이드 길이(초). 앞 절반은 검게 가려지고 그때 화면을 바꾼다.
const FADE_TOTAL: f32 = 0.8;
const FADE_HALF: f32 = 0.4;

// 새 게임은 1일차 맵으로 시작한다
fn new_game(cfg: &Config) -> GameState {
    new_game_day(cfg, 1)
}

// n일차 맵으로 새 상태를 만든다(날짜 변화 적용). 맵 파일이 없으면 패닉(맵 로드와 같은 규칙).
fn new_game_day(cfg: &Config, n: usize) -> GameState {
    let (m, d) = days::build_day_map(&cfg.map_path, n).unwrap_or_else(|e| panic!("날짜 맵 로드 실패: {e}"));
    let mut s = game::new_state(m, cfg);
    s.day_data = Some(d);
    s
}

// 이어하기: save.txt를 읽는다. 저장된 날 번호로 맵을 먼저 만든 뒤 세이브 값을 얹는다.
// 없으면 새 게임. 깨졌으면 save_broken.txt로 옮겨 두고 새 게임으로 시작한다.
fn load_game(cfg: &Config) -> GameState {
    let data = match save::read() {
        Ok(Some(d)) => d,
        Ok(None) => return new_game(cfg),
        Err(e) => {
            eprintln!("경고: 세이브를 무시하고 새 게임으로 시작합니다: {e}");
            set_broken_save();
            return new_game(cfg);
        }
    };
    let mut s = new_game_day(cfg, data.day as usize);
    if let Err(e) = save::apply(&mut s, &data) {
        eprintln!("경고: 세이브를 적용하지 못해 새 게임으로 시작합니다: {e}");
        set_broken_save();
        s = new_game(cfg);
    }
    s
}

// 깨진 세이브를 지우지 않고 옆으로 옮긴다(진행을 되살릴 수 있게). 옮기지 못해도 게임은 계속된다.
fn set_broken_save() {
    let _ = std::fs::rename(save::PATH, "save_broken.txt");
}

// [menus_ux v12] 슬롯 n의 저장을 읽어 게임 상태를 만든다. 실패하면 Err(글)이고 상태는 만들지 않는다.
fn load_slot(cfg: &Config, n: usize) -> Result<GameState, String> {
    let path = ux_slots::slot_path(n);
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{path}: {e}"))?;
    let data = save::parse(&text)?;
    let mut s = new_game_day(cfg, data.day as usize);
    save::apply(&mut s, &data)?;
    Ok(s)
}

// [menus_ux v12] 새 의뢰: 기존 저장은 save_prev.txt로 옮겨 두고 1일차 오프닝으로 시작한다.
fn start_new(cfg: &Config) -> GameState {
    if save::exists() {
        let _ = std::fs::rename(save::PATH, "save_prev.txt");
    }
    let mut g = new_game(cfg);
    game::begin_opening(&mut g);
    if let Some(a) = g.audio.as_mut() {
        a.play_notify(); // 첫 의뢰 메시지 알림
    }
    g
}

fn save_state(s: &GameState) {
    if let Err(e) = save::write(s) {
        eprintln!("경고: 저장 실패: {e}");
    }
}

// 인증과 복도 복귀는 각각 자동 저장한다.
fn progress_mark(s: &GameState) -> (usize, u32, bool) {
    (s.progress.verified.iter().filter(|v| **v).count(), s.progress.loops, progress::loop_pending(&s.progress))
}

// 업적 조건 확인(매 프레임). 같은 업적은 steam::unlock이 한 번만 올린다.
// 인증, 정산, 거울, 빈 사진, 루프 업적은 각 파일에서 바로 건다(progress.rs, phone.rs, scare는 여기서 본다).
fn check_achievements(s: &GameState) {
    for id in achieve::check(&achieve_snap(s)) {
        steam::unlock(id);
    }
    let p = &s.player;
    if s.map_id == world::MapId::House && map::house_at_pos(p.x, p.z) == Some(5) {
        steam::unlock("ACH_FIFTH_DOOR");
    }
    if s.scare.used[1] {
        steam::unlock("ACH_MIRROR");
    }
    if s.wipe_attempts >= 2 {
        steam::unlock("ACH_WIPE_STOP");
    }
    if s.progress.day >= 3 {
        steam::unlock("ACH_DAY_3");
    }
    let all_picked = (1..=4).all(|h| progress::hair_count(&s.progress, h, s.hair_base[h - 1]) == 0);
    if all_picked {
        steam::unlock("ACH_HAIR_ALL");
    }
}



// 두 흔들림 값을 더한다(카메라 흔들림 + 연출 흔들림)
fn shake_add(a: Shake, b: Shake) -> Shake {
    Shake { lift: a.lift + b.lift, yaw: a.yaw + b.yaw, pitch: a.pitch + b.pitch, roll: a.roll + b.roll }
}

// 영화 연출의 흔들림과 시선 값을 카메라 흔들림 값으로 바꾼다(시선 값은 yaw, pitch에 더한다). v9.
fn cinema_shake(c: &cinema::Cinema) -> Shake {
    Shake {
        lift: c.out_shake.lift,
        yaw: c.out_shake.yaw + c.out_yaw,
        pitch: c.out_shake.pitch + c.out_pitch,
        roll: c.out_shake.roll,
    }
}

// 업적 판정용 값 모으기(achieve::check에 넘긴다)
fn achieve_snap(s: &GameState) -> achieve::Snap {
    let hair_left: i32 = (1..=4).map(|h| progress::hair_count(&s.progress, h, s.hair_base[h - 1])).sum();
    achieve::Snap {
        verified_house1: s.progress.verified[0],
        paid: s.progress.paid,
        day: s.progress.day,
        wipe_attempts: s.wipe_attempts,
        mirror_scare: s.scare.used[1],
        empty_shot: false, // 빈 사진 기록은 아직 연결 전
        hair_left_1_4: hair_left,
        loops: s.progress.loops,
        in_house5: map::house_at_pos(s.player.x, s.player.z) == Some(5),
    }
}
