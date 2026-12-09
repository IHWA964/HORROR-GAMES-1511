// 영화 같은 카메라 연출 한 곳. 다른 파일은 이 모듈의 함수만 부른다.
// 매 프레임 cinema::update()로 상태를 갱신하고, 결과 값(흔들림, FOV 더하기, 시선 더하기, 레터박스)을 받아 쓴다.
// 기존 camera_shake.rs의 흔들림 위에 더하기만 한다(기존 값은 건드리지 않는다).
use crate::camera_shake::Shake;
use crate::cinema_ease::{approach, clamp01};
use crate::cinema_fov;
use crate::cinema_gaze::{self, door_bow_pitch, door_follow_yaw};
use crate::cinema_glance::{self, Glance};
use crate::cinema_letterbox;
use crate::cinema_motion;
use crate::cinema_params::{self, Params};
use crate::cinema_phone;
use crate::camera_rig;

// 연출 상태. main.rs가 들고 있다가 매 프레임 넘긴다.
pub struct Cinema {
    pub params: Params,
    pub reduce_motion: bool,  // 접근성: 흔들림 줄이기(배수 적용)
    pub letterbox_on: bool,   // 옵션: 컷신 때 레터박스 켜기(기본 꺼짐)
    pub tension: f32,         // 긴장도 0~1 (천천히 오르고 내린다)
    pub still_t: f32,         // 멈춰 있던 시간(초)
    pub silence_t: f32,       // 무음 직전 정도 0~1 (game 쪽이 설정)
    pub raise: f32,           // 폰을 든 정도 0~1
    pub raise_target: f32,    // 폰 상태 목표(들림 1, 내림 0)
    pub letter: f32,          // 레터박스 정도 0~1
    pub letter_target: f32,   // 레터박스 목표
    pub glance: Option<Glance>,
    pub shutter_at: f32,      // 마지막 셔터 시각(초), 없으면 -1
    pub door_open_at: f32,    // 마지막 문 열림 시작 시각, 없으면 -1
    pub door_close_at: f32,   // 마지막 문 닫힘 시작 시각, 없으면 -1
    pub door_yaw_delta: f32,  // 문 쪽을 보기 위해 돌아갈 각(문 닫을 때 쓴다)
    pub assist_delta: f32,    // 이벤트 쪽 시선 보조용 각
    pub turning: bool,        // 플레이어가 지금 직접 돌리는 중인지
    // 이번 프레임의 결과 (update가 채운다)
    pub out_shake: Shake,
    pub out_fov: f32,
    pub out_yaw: f32,
    pub out_pitch: f32,
    pub rig_t0: f32, // v12_cinema: 카메라 리그 시작 시각(초, -1이면 없음)
}

pub fn new(params: Params, reduce_motion: bool, letterbox_on: bool) -> Cinema {
    Cinema {
        params,
        reduce_motion,
        letterbox_on,
        tension: 0.0,
        still_t: 0.0,
        silence_t: 0.0,
        raise: 0.0,
        raise_target: 0.0,
        letter: 0.0,
        letter_target: 0.0,
        glance: None,
        shutter_at: -1.0,
        door_open_at: -1.0,
        door_close_at: -1.0,
        door_yaw_delta: 0.0,
        assist_delta: 0.0,
        turning: false,
        out_shake: Shake::default(),
        out_fov: 0.0,
        out_yaw: 0.0,
        out_pitch: 0.0,
        rig_t0: -1.0,
    }
}

// 설정 파일을 읽어 만든다. 파일이 없어도 기본값으로 돈다.
pub fn load(reduce_motion: bool, letterbox_on: bool) -> Cinema {
    new(Params::load(cinema_params::PATH), reduce_motion, letterbox_on)
}

// 매 프레임 상태 갱신. 입력 값:
//  dt: 프레임 시간(초), time: 전체 시간(초), walk_phase, walk_amount: camera_shake와 같은 값,
//  moving: 이번 프레임 움직였는지, turning: 플레이어가 직접 돌리는 중인지,
//  event_dx, event_dz: 이벤트 위치 - 플레이어 위치 (없으면 0, 0),
//  yaw: 플레이어가 보는 방향.
pub fn update(
    c: &mut Cinema,
    dt: f32,
    time: f32,
    walk_phase: f32,
    walk_amount: f32,
    moving: bool,
    turning: bool,
    yaw: f32,
    event: Option<(f32, f32)>,
) {
    let mul = cinema_params::motion_mul(&c.params, c.reduce_motion);
    c.turning = turning;

    // 멈춘 시간과 긴장도: 걷고 있으면 긴장이 조금 오르고, 멈추면 천천히 내려간다
    c.still_t = if moving { 0.0 } else { c.still_t + dt };
    let walk_tension = if moving { 0.35 } else { 0.0 };
    let event_tension = if event.is_some() { 0.15 } else { 0.0 };
    let tension_goal = walk_tension + clamp01(c.silence_t) * 0.6 + event_tension;
    c.tension = approach(c.tension, clamp01(tension_goal), dt, 0.8);

    // 폰 상태와 레터박스를 목표 쪽으로 부드럽게 옮긴다
    c.raise = approach(c.raise, c.raise_target, dt, 5.0);
    c.letter = approach(c.letter, c.letter_target, dt, 3.0);

    // 시선 보조: 이벤트 쪽을 조금 따라간다 (플레이어가 돌리는 중에는 끈다)
    let assist_delta = match event {
        Some((dx, dz)) => cinema_gaze::yaw_delta_to(0.0, 0.0, yaw, dx, dz),
        None => 0.0,
    };
    c.assist_delta = assist_delta;
    let assist = cinema_gaze::assist_yaw(assist_delta, turning, &c.params, mul);

    // 흔들림 층: 걸음 흔들림(camera_shake 위에 더함) + 긴장과 숨 + 폰 손 흔들림
    let mut sh = cinema_motion::extra(walk_phase, walk_amount, c.still_t, c.tension, time, &c.params, mul);
    let hand = cinema_phone::shutter_hand(time - c.shutter_at, time, &c.params, mul);
    sh.lift += hand.lift;
    sh.yaw += hand.yaw + assist;
    sh.pitch += hand.pitch + cinema_phone::raise_pitch(c.raise, &c.params, mul);
    c.out_shake = sh;

    // 문 연출: 열 때 고개 숙임, 닫을 때 문 쪽으로 시선 따라감 (각 0.6초 안에서만)
    let mut pitch_add = 0.0;
    if c.door_open_at >= 0.0 {
        let t = (time - c.door_open_at) / 0.6;
        if (0.0..=1.0).contains(&t) {
            pitch_add += door_bow_pitch(t, &c.params, mul);
        }
    }
    let mut yaw_add = 0.0;
    if c.door_close_at >= 0.0 {
        let t = (time - c.door_close_at) / 0.6;
        if (0.0..=1.0).contains(&t) {
            yaw_add += door_follow_yaw(c.door_yaw_delta, t, &c.params, mul);
        }
    }

    // 강제 응시: 끝났으면 지운다
    let (gy, gp) = match c.glance {
        Some(g) => {
            let v = cinema_glance::value(&g, time);
            if cinema_glance::is_done(&g, time) {
                c.glance = None;
            }
            v
        }
        None => (0.0, 0.0),
    };
    c.out_yaw = yaw_add + gy;
    c.out_pitch = pitch_add + gp;

    // FOV 연출 값
    c.out_fov = cinema_fov::fov_add(c.tension, c.silence_t, time, &c.params, mul);
    // v12_cinema: 카메라 리그(천천히 좁아지는 돌리 줌 + 핸드헬드 호흡). start_rig 뒤 14초.
    if c.rig_t0 >= 0.0 {
        let e = time - c.rig_t0;
        let rm = camera_rig::motion_scale(c.reduce_motion);
        let t = clamp01(e / 6.0);
        c.out_fov += camera_rig::dolly_zoom_fov_scaled(60.0, 1.0, 1.15, t, rm) - 60.0;
        let (hy, hp, hr) = camera_rig::handheld(time, 0.5 + c.tension * 0.5, rm);
        c.out_yaw += hy;
        c.out_pitch += hp;
        c.out_shake.roll += hr;
        if e > 14.0 {
            c.rig_t0 = -1.0;
        }
    }
}

// 문을 열기 시작할 때 부른다
pub fn on_door_open(c: &mut Cinema, time: f32) {
    c.door_open_at = time;
}

// 문을 닫기 시작할 때 부른다. delta_yaw는 문 쪽으로 돌아갈 각(cinema_gaze::yaw_delta_to로 계산).
pub fn on_door_close(c: &mut Cinema, time: f32, delta_yaw: f32) {
    c.door_close_at = time;
    c.door_yaw_delta = delta_yaw;
}

// v12_cinema: 카메라 리그 시작(돌리 줌과 호흡). 가까이 보는 단계(컵, 거울, 문)에서 부른다.
pub fn start_rig(c: &mut Cinema, time: f32) {
    c.rig_t0 = time;
}

// 폰 셔터를 눌렀을 때 부른다
pub fn on_shutter(c: &mut Cinema, time: f32) {
    c.shutter_at = time;
}

// 폰을 들었는지 (true) 내렸는지 (false)
pub fn set_phone_raised(c: &mut Cinema, raised: bool) {
    c.raise_target = if raised { 1.0 } else { 0.0 };
}

// 강제 응시를 시작한다. yaw, pitch는 목표까지 더할 각(rad). 이미 진행 중이면 새로 바꾼다.
pub fn start_glance(c: &mut Cinema, time: f32, yaw: f32, pitch: f32) {
    c.glance = Some(cinema_glance::new_glance(time, yaw, pitch, &c.params));
}

// 컷신 또는 엔딩 순간에 레터박스 목표를 정한다 (옵션이 꺼져 있으면 항상 0)
pub fn set_cutscene(c: &mut Cinema, cutscene: bool) {
    c.letter_target = cinema_letterbox::target(cutscene, c.letterbox_on);
}

// 플래시 투명도 0~1. 셔터 뒤 흐른 시간으로 계산한다.
pub fn flash_alpha(c: &Cinema, time: f32) -> f32 {
    cinema_phone::flash_alpha(time - c.shutter_at, &c.params)
}

// 레터박스 띠 높이(px)를 화면 높이에 맞춰 돌려준다
pub fn bar_px(c: &Cinema, sh: i32) -> i32 {
    cinema_letterbox::bar_px(sh, c.letter, &c.params)
}
