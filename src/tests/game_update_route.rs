//! 숨긴 GL 창 하나로 실제 입력과 고정 시간만 사용한다. 오디오, 사용자 세이브, 설정은 건드리지 않는다.
//! cargo test game_update_route -- --ignored --test-threads=1 (Linux에서는 xvfb-run -a 사용)
use super::{
    CELL, GameState, HOUSE_COLS, MAP_PATH, Player, checklist, map, phone, player, save, state_with,
};
use crate::{days, game, progress, sequence};
use raylib::prelude::{KeyboardKey, MouseButton, RaylibHandle, RaylibShader};
use std::f32::consts::FRAC_PI_2;

fn on_day(day: usize) -> GameState {
    let (map, data) = days::build_day_map(MAP_PATH, day).unwrap();
    let mut s = state_with(map);
    s.day_data = Some(data);
    s.progress.day = day as u8;
    s.inspect_targets = crate::wire_world::inspect_for(s.map_id);
    s.sens = 0.0; // 실제 포인터의 초기 위치가 테스트 시점에 영향을 주지 않도록 한다.
    s
}

fn frames(rl: &RaylibHandle, s: &mut GameState, count: usize) {
    for _ in 0..count {
        s.clock_s += crate::MAX_FRAME_DT;
        game::update(s, rl, crate::MAX_FRAME_DT);
        // SAFETY: 이 테스트의 같은 스레드에 살아 있는 창에서 프레임별 입력 상태만 갱신한다.
        unsafe { raylib::ffi::PollInputEvents() }
    }
}

enum Button {
    Key(KeyboardKey),
    Left,
}
use Button::{Key, Left};
use KeyboardKey::{KEY_E, KEY_EIGHT, KEY_TAB, KEY_W};

fn hold(rl: &RaylibHandle, s: &mut GameState, button: Button, count: usize) {
    // raylib 6.0 rcore.c AutomationEventType의 키/마우스 up, down 쌍.
    let (up, down, code) = match button {
        Key(k) => (1, 2, k as i32),
        Left => (5, 6, MouseButton::MOUSE_BUTTON_LEFT as i32),
    };
    for (type_, n) in [(down, count), (up, 1)] {
        // SAFETY: 창과 같은 스레드에서 raylib 열거형의 유효한 키/버튼 번호만 재생한다.
        unsafe {
            raylib::ffi::PlayAutomationEvent(raylib::ffi::AutomationEvent {
                frame: 0,
                type_,
                params: [code, 0, 0, 0],
            })
        }
        frames(rl, s, n);
    }
}

fn pose(s: &mut GameState, x: f32, z: f32, yaw: f32) {
    assert!(!player::blocked(&s.map, x, z), "막힌 시작점 ({x}, {z})");
    s.player = Player::new(x, z);
    s.player.yaw = yaw;
}

fn clean_and_shoot(rl: &RaylibHandle, s: &mut GameState, house: usize) {
    let i = house - 1;
    let x = (HOUSE_COLS * i) as f32 * CELL;
    // 청소 지점 사이의 이동은 생략하되 청소 판정, 완료 비트, 인증은 게임 입력만으로 얻는다.
    for (dx, z) in [(10.0, 3.0), (10.0, 11.0), (4.0, 11.0)] {
        pose(s, x + dx, z, FRAC_PI_2);
        hold(rl, s, Key(KEY_E), 1);
    }
    assert!(s.progress.checks[i][checklist::TRASH], "{house}호 쓰레기");
    for (dx, z, yaw) in [(9.0, 10.4, 0.0), (3.6, 13.0, FRAC_PI_2)] {
        pose(s, x + dx, z, yaw);
        hold(rl, s, Left, 21);
    }
    assert!(s.progress.checks[i][checklist::FLOOR], "{house}호 얼룩");

    // 거실에서 침실 문을 열어 걸어간다. 4호의 옛 침대 위치가 복원되면 여기서 막힌다.
    pose(s, x + 11.0, 7.0, FRAC_PI_2);
    hold(rl, s, Key(KEY_E), 1);
    hold(rl, s, Key(KEY_W), 18);
    s.player.yaw = 0.0;
    hold(rl, s, Key(KEY_W), 11);
    assert_eq!(map::cell_of(s.player.x, s.player.z), Some((8 * i + 7, 2)));
    hold(rl, s, Key(KEY_E), 1);
    assert!(
        checklist::ready_for_photo(&s.progress.checks[i]),
        "{house}호 창문"
    );

    pose(s, x + 9.0, 6.0, 0.0);
    s.player.pitch = -1.0;
    hold(rl, s, Key(KEY_TAB), 1);
    hold(rl, s, Key(KEY_EIGHT), 1);
    assert!(phone::camera_open(s));
    hold(rl, s, Left, 1);
    assert_eq!(s.phone.shots.last().unwrap().house, house);
}

fn enter_fifth(rl: &RaylibHandle, s: &mut GameState) {
    assert_eq!(map::cell_of(s.player.x, s.player.z), Some((36, 8)));
    assert_eq!(s.map.doors[4].open, 0.0);
    hold(rl, s, Key(KEY_E), 1);
    hold(rl, s, Key(KEY_W), 18);
    assert_eq!(s.cur_house, 5);
    assert_eq!(map::house_at_pos(s.player.x, s.player.z), Some(5));
}

#[test]
#[ignore = "raylib GL 창 필요. Linux는 xvfb-run -a cargo test game_update_route -- --ignored"]
fn fourth_window_to_fifth_ending_and_resume() {
    let (mut rl, thread) = raylib::init().size(1280, 720).hidden().build();
    // 셰이더 링크에 실패해 기본 셰이더로 대체된 경우에도 테스트가 실패해야 한다.
    assert!(crate::ux_title::load(&mut rl, &thread).is_some());
    let glass = crate::glass::load(&mut rl, &thread).expect("glass shader");
    assert!(glass.get_shader_location("uEffect") >= 0);
    let light = rl.load_shader(
        &thread,
        Some(crate::lit::VS_PATH),
        Some(crate::lit::FS_PATH),
    );
    for uniform in ["uClip", "uOverflow", "uDoorAperture[0]"] {
        assert!(light.get_shader_location(uniform) >= 0, "{uniform}");
    }
    let mut s = on_day(4);
    s.progress.verified[..3].fill(true);
    s.progress.visited[..3].fill(true);
    clean_and_shoot(&rl, &mut s, 4);
    assert!(s.progress.verified[3] && s.progress.paid);
    assert_eq!(s.progress.day, 5);
    frames(&rl, &mut s, 200);
    if s.phone.open {
        hold(&rl, &mut s, Key(KEY_TAB), 1);
    }
    pose(&mut s, 73.0, 17.0, 0.0);
    enter_fifth(&rl, &mut s);
    clean_and_shoot(&rl, &mut s, 5);
    assert_eq!(crate::progress_mark(&s), (4, 1, true));
    assert_eq!(s.seq.as_ref().unwrap().seq.name, "ending");
    hold(&rl, &mut s, Key(KEY_TAB), 1);
    assert!(!s.phone.open, "엔딩 중 입력 차단");
    let snapshot = save::parse(&save::to_text(&s)).unwrap();
    let mut loaded = on_day(snapshot.day as usize);
    save::apply(&mut loaded, &snapshot).unwrap();

    // 엔딩 자연 종료와 중간 저장 복귀 모두 같은 복도에서 다시 문을 열 수 있어야 한다.
    frames(&rl, &mut s, 225);
    for state in [&mut s, &mut loaded] {
        assert_eq!(state.seq.as_ref().unwrap().seq.name, "loop_fade");
        frames(&rl, state, 25);
        assert_eq!(sequence::dark_level(state.seq.as_ref().unwrap()), 0.0);
        assert_eq!(crate::progress_mark(state), (4, 1, false));
        assert!(!progress::loop_pending(&state.progress));
        assert_eq!(state.progress.checks[4], checklist::new());
        assert_eq!(state.map.cells[4][36], 's');
        assert_eq!(state.map.cells[1][37], 't');
        enter_fifth(&rl, state);
        assert_eq!(state.progress.loops, 1);
    }
}

#[test]
#[ignore = "Requires a GL context. Run with --test-threads=1."]
fn game_update_route_prints_survive_a_slot_round_trip() {
    use raylib::prelude::*;
    let (mut rl, thread) = raylib::init().size(640, 360).hidden().build();
    let mut fx = crate::postfx::new(&mut rl, &thread, true, 640, 360).unwrap();
    let mut s = on_day(1);
    s.player = Player::new(9., 6.);
    s.player.pitch = -1.;
    s.phone.open = true;
    phone::open_app(&mut s, crate::phone_rules::App::Camera);
    s.progress.checks[0][..3].fill(true);
    let pos = Vector3::new(9., player::EYE_H, 6.);
    let up = Vector3::new(0., 1., 0.);
    let cam = Camera3D::perspective(pos, Vector3::new(9., 0.09, 5.), up, 65.);
    fx.finder = Some(crate::film::frame(&rl, cam, &s, fx.tw, fx.th));
    // Asymmetric swatch checks orientation without relying on GPU-dependent lighting.
    {
        let mut d = rl.begin_drawing(&thread);
        let mut t = d.begin_texture_mode(&thread, &mut fx.target);
        t.clear_background(Color::BLACK);
        t.draw_rectangle(0, 0, 640, 180, Color::WHITE);
    }
    for _ in 0..10 {
        phone::take_shot(&mut s);
        crate::film::collect(&mut s, &fx);
    }
    let body = save::to_text(&s);
    let mut loaded = on_day(2);
    save::apply(&mut loaded, &save::parse(&body).unwrap()).unwrap();
    let roll = &loaded.phone.roll;
    assert_eq!(loaded.phone.shots.len(), 10);
    assert!(roll.photo(&mut rl, &thread, 1, 1, false, false).is_none());
    assert!(roll.has_echo(2) && roll.has_echo(9));
    let before = roll
        .photo(&mut rl, &thread, 9, 1, true, false)
        .unwrap()
        .load_image()
        .unwrap();
    let after = roll
        .photo(&mut rl, &thread, 9, 1, false, false)
        .unwrap()
        .load_image()
        .unwrap();
    assert!(before.get_color(5, 5).g > 200 && before.get_color(5, 100).g < 10);
    assert!(
        before
            .get_image_data()
            .iter()
            .zip(after.get_image_data().iter())
            .any(|(a, b)| a.g != b.g)
    );
    assert_eq!(s.phone.roll.serialize(), roll.serialize());
}

#[test]
#[ignore = "Requires a GL context. Run with --test-threads=1."]
fn last_call_checkpoints_and_both_rooftop_choices() {
    use crate::last_call::{Modal, Step};
    use crate::world::{self, MapId};
    use KeyboardKey::*;

    let (rl, _thread) = raylib::init().size(640, 360).hidden().build();
    let fresh = || {
        let mut s = on_day(5);
        s.links = world::parse_links(include_str!("../../data/world/links.txt")).unwrap();
        s.unlock = world::parse_unlock(include_str!("../../data/world/unlock.txt")).unwrap();
        s
    };
    // 매 단계가 끝날 때마다 실제 슬롯 형식으로 왕복하고, 이어하기 상태로 다음 과제를 푼다.
    let resume = |s: &GameState, expected: Step| {
        assert_eq!(s.call.step, expected);
        let mut loaded = fresh();
        save::apply(&mut loaded, &save::parse(&save::to_text(s)).unwrap()).unwrap();
        assert_eq!(loaded.call.step, expected);
        assert_eq!(loaded.progress.loops, 1);
        assert_eq!(loaded.map_id, s.map_id);
        loaded
    };
    let stand = |s: &mut GameState, id, x, z| {
        let at = world::spawn_at(x, z);
        if s.map_id != id {
            crate::wire_world::swap_map(s, id, at);
        }
        assert_eq!(s.map_id, id);
        pose(s, at.0, at.1, 0.);
    };
    let tap = |s: &mut GameState, k| hold(&rl, s, Key(k), 1);
    let open = |s: &mut GameState, mode: Modal| {
        tap(s, KEY_E);
        assert_eq!(s.call.mode, mode);
        let at = (s.player.x, s.player.z);
        for k in [KEY_W, KEY_A, KEY_S, KEY_D] {
            tap(s, k);
            assert_eq!((s.player.x, s.player.z), at, "장비 조작 중 이동 {k:?}");
        }
        tap(s, KEY_BACKSPACE);
        assert_eq!(s.call.mode, Modal::None);
        tap(s, KEY_E);
        assert_eq!(s.call.mode, mode);
    };

    let mut s = fresh();
    s.progress.verified[..4].fill(true);
    s.progress.visited.fill(true);
    s.progress.loops = 1;
    s.progress.paid = true;
    assert_eq!(s.call.step, Step::Office);
    stand(&mut s, MapId::Lobby, 4, 2);
    open(&mut s, Modal::Deck);
    for k in [
        KEY_TWO, KEY_SPACE, KEY_THREE, KEY_SPACE, KEY_ONE, KEY_SPACE, KEY_THREE, KEY_ZERO, KEY_TWO,
        KEY_ENTER,
    ] {
        tap(&mut s, k);
    }
    s = resume(&s, Step::Reel);
    stand(&mut s, MapId::Basement, 12, 2);
    tap(&mut s, KEY_E);
    s = resume(&s, Step::Valves);
    stand(&mut s, MapId::Basement, 30, 2);
    open(&mut s, Modal::Panel);
    for k in [
        KEY_UP, KEY_RIGHT, KEY_UP, KEY_UP, KEY_UP, KEY_UP, KEY_RIGHT, KEY_UP, KEY_UP, KEY_ENTER,
    ] {
        tap(&mut s, k);
    }
    s = resume(&s, Step::Escape);
    stand(&mut s, MapId::Basement, 1, 6);
    tap(&mut s, KEY_E);
    frames(&rl, &mut s, 16);
    assert_eq!(s.map_id, MapId::Lobby);
    for (side, outcome) in [(KEY_LEFT, Step::Warned), (KEY_RIGHT, Step::Erased)] {
        let mut branch = resume(&s, Step::Tower);
        stand(&mut branch, MapId::Rooftop, 4, 4);
        open(&mut branch, Modal::Choice);
        tap(&mut branch, side);
        hold(&rl, &mut branch, Key(KEY_ENTER), 8);
        assert_eq!(
            branch.call.mode,
            Modal::Choice,
            "짧은 입력으로 확정되면 안 된다"
        );
        hold(&rl, &mut branch, Key(KEY_ENTER), 15);
        assert_eq!(branch.call.mode, Modal::Ending);
        resume(&branch, outcome);
    }
}

#[test]
#[ignore = "Requires a GL context. Run with --test-threads=1."]
fn last_call_space_playback_and_emergency_water() {
    use crate::last_call::{Modal, Step};
    use crate::world::{self, MapId};
    use KeyboardKey::KEY_SPACE;

    let (rl, _thread) = raylib::init().size(640, 360).hidden().build();
    let mut s = on_day(5);
    s.progress.verified[..4].fill(true);
    s.progress.loops = 1;
    let use_at = |s: &mut GameState, id, x| {
        let at = world::spawn_at(x, 2);
        if s.map_id != id {
            crate::wire_world::swap_map(s, id, at);
        }
        pose(s, at.0, at.1, 0.);
        hold(&rl, s, Key(KEY_E), 1);
    };

    use_at(&mut s, MapId::Lobby, 4);
    assert_eq!(s.call.mode, Modal::Deck);
    hold(&rl, &mut s, Key(KEY_SPACE), 1);
    // 첫 입력 이후 세 녹음과 수신 대기까지 별도 선곡 없이 이어져야 한다.
    for (wait, clip) in [(0, 2), (39, 3), (40, 1), (40, 0)] {
        frames(&rl, &mut s, wait);
        assert_eq!(s.call.deck.playing(), Some(clip));
        assert_eq!((s.call.step, s.call.mode), (Step::Office, Modal::Deck));
    }
    hold(&rl, &mut s, Key(KEY_SPACE), 1);
    assert_eq!((s.call.step, s.call.mode), (Step::Reel, Modal::None));
    use_at(&mut s, MapId::Basement, 12);
    assert_eq!(s.call.step, Step::Valves);
    use_at(&mut s, MapId::Basement, 30);
    assert_eq!(s.call.mode, Modal::Panel);

    // 도중에 손을 떼면 추격을 시작하지 않고 압력만 빠진다.
    hold(&rl, &mut s, Key(KEY_SPACE), 7);
    assert!((s.call.panel.priming() - 0.5).abs() < 0.01);
    frames(&rl, &mut s, 18);
    assert_eq!(s.call.panel.priming(), 0.);
    assert_eq!((s.call.step, s.call.mode), (Step::Valves, Modal::Panel));
    hold(&rl, &mut s, Key(KEY_SPACE), 14);
    assert_eq!(s.call.panel.readings(), [10; 3]);
    assert_eq!((s.call.step, s.call.mode), (Step::Escape, Modal::None));
    assert!(s.call.chase > 0.);
}

#[test]
#[ignore = "Requires a GL context. Run with --test-threads=1."]
fn last_call_needs_three_real_exposures_and_supports_rewind() {
    use crate::last_call::{Modal, Step};
    use crate::world::{self, MapId::*};
    use KeyboardKey::*;
    use raylib::prelude::*;

    let (mut rl, thread) = raylib::init().size(640, 360).hidden().build();
    let mut fx = crate::postfx::new(&mut rl, &thread, true, 640, 360).unwrap();
    let mut s = on_day(5);
    s.progress.verified[..4].fill(true);
    s.progress.loops = 1;
    s.call.step = Step::Tower;
    for (id, x, y, yaw, mask) in [
        (Lobby, 25, 8, -FRAC_PI_2, 1),
        (Basement, 16, 6, FRAC_PI_2, 3),
        (Rooftop, 20, 5, -FRAC_PI_2, 7),
    ] {
        let loc = world::spawn_at(x, y);
        crate::wire_world::swap_map(&mut s, id, loc);
        pose(&mut s, loc.0, loc.1, 0.);
        hold(&rl, &mut s, Key(KEY_TAB), 1);
        hold(&rl, &mut s, Key(KEY_EIGHT), 1);
        assert!(phone::camera_open(&s));
        let eye = Vector3::new(loc.0, player::EYE_H, loc.1);
        let cam = Camera3D::perspective(
            eye,
            Vector3::new(loc.0 + yaw.sin(), player::EYE_H, loc.1),
            Vector3::new(0., 1., 0.),
            65.,
        );
        // 방금 방향을 바꾸었다면 실제로 찍힌 프레임이 아직 빈 화면일 수 있다.
        fx.finder = Some(crate::film::frame(&rl, cam, &s, fx.tw, fx.th));
        s.player.yaw = yaw;
        phone::take_shot(&mut s);
        crate::film::collect(&mut s, &fx);
        assert_ne!(s.call.evidence, mask);
        fx.finder = Some(crate::film::frame(&rl, cam, &s, fx.tw, fx.th));
        phone::take_shot(&mut s);
        crate::film::collect(&mut s, &fx);
        assert_eq!(s.call.evidence, mask);
        assert!(s.phone.shots.is_empty());
        assert_eq!(s.progress.loops, 1);
        let mut loaded = on_day(5);
        save::apply(&mut loaded, &save::parse(&save::to_text(&s)).unwrap()).unwrap();
        assert_eq!(loaded.call.evidence, mask);
        assert_eq!(
            loaded.call.negatives.serialize(),
            s.call.negatives.serialize()
        );
        s = loaded;
    }
    pose(&mut s, 9., 9., 0.);
    hold(&rl, &mut s, Key(KEY_E), 1);
    hold(&rl, &mut s, Key(KEY_ENTER), 14);
    assert_eq!(s.call.step, Step::Confessed);
    frames(&rl, &mut s, 48);
    hold(&rl, &mut s, Key(KEY_R), 1);
    assert_eq!((s.call.step, s.call.mode), (Step::Tower, Modal::Choice));
    hold(&rl, &mut s, Key(KEY_SPACE), 1);
    hold(&rl, &mut s, Key(KEY_ENTER), 14);
    assert_eq!(s.call.step, Step::Warned);
    assert_eq!(s.call.evidence, 7);
}

#[test]
#[ignore = "Requires a GL context. Run with --test-threads=1."]
fn first_photo_review_waits_and_moves_toy_only_when_compared() {
    use raylib::prelude::*;
    let (mut rl, thread) = raylib::init().size(640, 360).hidden().build();
    let mut fx = crate::postfx::new(&mut rl, &thread, true, 640, 360).unwrap();
    for compare in [false, true] {
        let mut s = on_day(1);
        pose(&mut s, 9., 13., std::f32::consts::FRAC_PI_4);
        s.player.pitch = -0.50;
        hold(&rl, &mut s, Key(KEY_E), 1);
        assert_eq!(s.witness.paper, crate::witness::Paper::Pocket);
        assert_eq!(s.progress.checks[0], checklist::new());
        pose(&mut s, 9., 6., 0.);
        s.player.pitch = -1.;
        hold(&rl, &mut s, Key(KEY_TAB), 1);
        hold(&rl, &mut s, Key(KEY_EIGHT), 1);
        let cam = Camera3D::perspective(
            Vector3::new(9., player::EYE_H, 6.),
            Vector3::new(9., 0.09, 5.),
            Vector3::new(0., 1., 0.),
            65.,
        );
        fx.finder = Some(crate::film::frame(&rl, cam, &s, fx.tw, fx.th));
        {
            let mut d = rl.begin_drawing(&thread);
            let mut target = d.begin_texture_mode(&thread, &mut fx.target);
            target.clear_background(Color::GRAY);
        }
        hold(&rl, &mut s, Left, 1);
        crate::film::collect(&mut s, &fx);
        assert!(s.phone.roll.review.is_some() && s.progress.verified[0]);
        let time = s.clock_min;
        frames(&rl, &mut s, 90);
        assert_eq!(time, s.clock_min);
        assert!(!s.witness.toy_at_door);
        if compare {
            hold(&rl, &mut s, Key(KeyboardKey::KEY_SPACE), 6);
            assert!(!s.phone.roll.compare && s.witness.toy_at_door);
        }
        hold(
            &rl,
            &mut s,
            Key(if compare {
                KeyboardKey::KEY_ENTER
            } else {
                KEY_TAB
            }),
            1,
        );
        assert!(s.phone.roll.review.is_none() && !s.phone.open);
        assert_eq!(s.phone.shots.len(), 1);
        let mut loaded = on_day(2);
        save::apply(&mut loaded, &save::parse(&save::to_text(&s)).unwrap()).unwrap();
        assert_eq!(loaded.witness.toy_at_door, compare);
        assert!(loaded.phone.roll.has_echo(0) && loaded.phone.roll.review.is_none());
    }
}
