// 시선 유도: 이벤트 쪽으로 아주 약하게 따라가기, 문 열 때 숙이기, 문 닫을 때 따라가기.
// 플레이어가 직접 돌리는 중에는 보조를 끈다(조작을 빼앗지 않는다).
use std::f32::consts::{PI, TAU};

use crate::cinema_ease::{bell, clamp01};
use crate::cinema_params::Params;

// -PI~PI 사이로 감는다
pub fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}

// 플레이어 (px, pz)가 yaw를 보고 있을 때 (tx, tz)를 보려면 yaw를 얼마나 돌려야 하는지(rad).
// player::forward(yaw) = (sin yaw, -cos yaw) 규칙과 맞춘다.
pub fn yaw_delta_to(px: f32, pz: f32, yaw: f32, tx: f32, tz: f32) -> f32 {
    let dx = tx - px;
    let dz = tz - pz;
    if dx.abs() < 1e-6 && dz.abs() < 1e-6 {
        return 0.0;
    }
    let want = dx.atan2(-dz);
    wrap(want - yaw)
}

// 시선 보조: delta(목표까지 돌아갈 각)의 일부를 아주 조금 돌린다. 최대치를 넘지 않는다.
pub fn assist_yaw(delta: f32, turning: bool, p: &Params, mul: f32) -> f32 {
    if turning {
        return 0.0;
    }
    let strength = clamp01(p.get("gaze.assist_strength", 0.35));
    let k = p.get("gaze.assist_k", 0.08);
    let max = p.get("gaze.assist_max", 0.012).abs();
    (delta * k).clamp(-max, max) * strength * mul
}

// 문 여는 중: 고개를 살짝 숙인다. open_t 0→1, 가운데에서 가장 깊고 끝에서 돌아온다. (rad, 아래가 음수)
pub fn door_bow_pitch(open_t: f32, p: &Params, mul: f32) -> f32 {
    -p.get("gaze.door_bow", 0.03).abs() * bell(open_t) * mul
}

// 문 닫는 중: 시선이 문 쪽을 따라간다. close_t 0→1, 끝에서 0으로 돌아오므로 시선이 남지 않는다.
pub fn door_follow_yaw(delta: f32, close_t: f32, p: &Params, mul: f32) -> f32 {
    let max = p.get("gaze.door_follow_max", 0.05).abs();
    let k = p.get("gaze.door_follow_k", 0.3);
    (delta * k * bell(close_t)).clamp(-max, max) * mul
}
