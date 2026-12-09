// 걸음 흔들림의 추가 층, 긴장 때 숨, 멈췄을 때 숨소리 박자 흔들림.
// camera_shake.rs의 기본 흔들림 위에 더하기만 한다. 기본 값은 건드리지 않는다.
use std::f32::consts::TAU;

use crate::camera_shake::Shake;
use crate::cinema_ease::clamp01;
use crate::cinema_params::Params;

// walk_phase: 걸음 위상, walk_amount: 걷는 정도 0~1, still_t: 멈춘 시간(초),
// tension: 긴장도 0~1, time: 전체 시간(초), mul: 접근성 배수
pub fn extra(
    walk_phase: f32,
    walk_amount: f32,
    still_t: f32,
    tension: f32,
    time: f32,
    p: &Params,
    mul: f32,
) -> Shake {
    let t = clamp01(tension);
    let walk = clamp01(walk_amount);
    // 숨 주기는 camera_shake.rs와 같은 4.2초로 맞춰, 두 흔들림이 같은 박자를 탄다
    let period = p.get("motion.breath_period", 4.2).max(0.5);
    let b = (time * TAU / period).sin();

    // 멈춘 정도: 0.4초 뒤부터 서서히 커진다. 걷고 있으면 0이다.
    let still = clamp01((still_t - 0.4) / p.get("motion.still_ramp_s", 2.0).max(0.1)) * (1.0 - walk);

    // 걸을 때 긴장하면 몸이 더 무겁게 흔들린다
    let tense_lift = (walk_phase * 2.0).cos() * walk * t * p.get("motion.tense_bob_lift", 0.012);
    let tense_yaw = walk_phase.sin() * walk * t * p.get("motion.tense_bob_yaw", 0.0025);

    // 긴장하면 숨이 깊어지고, 멈추면 느린 숨 고개 끄덕임이 생긴다
    let breath_pitch = b * (p.get("motion.breath_pitch", 0.004) * t + p.get("motion.still_pitch", 0.0025) * still);
    let still_lift = b * p.get("motion.still_lift", 0.006) * still;
    let still_yaw = b * p.get("motion.still_yaw", 0.0018) * still;

    // 가쁜 숨: 긴장이 높을 때만 작고 빠르게 떤다
    let gasp_wave = (time * TAU * p.get("motion.gasp_hz", 1.1)).sin().max(0.0);
    let gasp = gasp_wave * t * t * p.get("motion.gasp_lift", 0.004);

    Shake {
        lift: (tense_lift + still_lift + gasp) * mul,
        yaw: (tense_yaw + still_yaw) * mul,
        pitch: breath_pitch * mul,
        roll: 0.0,
    }
}
