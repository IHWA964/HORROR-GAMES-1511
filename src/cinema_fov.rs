// FOV 연출: 긴장 때 미세 줌인, 무음 직전 좁아짐, 현기증 느낌의 느린 FOV 호흡.
// 결과는 도(degree)로 더할 값이다. 호출하는 쪽이 40~100 범위로 다시 자른다.
use std::f32::consts::TAU;

use crate::cinema_ease::clamp01;
use crate::cinema_params::Params;

// tension: 긴장도 0~1, silence_t: 무음 직전 0~1, time: 전체 시간(초), mul: 접근성 배수
pub fn fov_add(tension: f32, silence_t: f32, time: f32, p: &Params, mul: f32) -> f32 {
    let t = clamp01(tension);
    let s = clamp01(silence_t);
    // 긴장하면 FOV를 줄여 미세하게 다가간다 (음수 = 줌인)
    let zoom = -p.get("fov.tension_zoom", 2.0).abs() * t;
    // 무음 직전에는 점점 좁아진다 (제곱으로 뒤로 갈수록 강해진다)
    let narrow = -p.get("fov.silence_narrow", 4.0).abs() * s * s;
    // 현기증 호흡: 아주 느린 사인파. 긴장이 높을수록 조금 커진다.
    let period = p.get("fov.dizzy_period", 9.0).max(1.0);
    let dizzy = (time * TAU / period).sin() * p.get("fov.dizzy_amp", 0.6) * (0.3 + 0.7 * t);
    (zoom + narrow + dizzy) * mul
}
