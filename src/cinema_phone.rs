// 폰 연출: 폰을 들면 고개가 아래로 기울고, 내리면 돌아온다. 셔터 때 플래시와 손 흔들림.
use std::f32::consts::TAU;

use raylib::prelude::*;

use crate::camera_shake::Shake;
use crate::cinema_ease::{clamp01, ease_in_out};
use crate::cinema_params::Params;

// raise: 폰을 든 정도 0(내림)~1(들림). 이징을 적용한다. 결과는 음수(아래)이다.
pub fn raise_pitch(raise: f32, p: &Params, mul: f32) -> f32 {
    -p.get("phone.look_down", 0.20).abs() * ease_in_out(raise) * mul
}

// 셔터 뒤 플래시 투명도 0~1. age는 셔터 뒤 흐른 시간(초), 음수면 아직 없다.
pub fn flash_alpha(age: f32, p: &Params) -> f32 {
    if age < 0.0 {
        return 0.0;
    }
    let d = p.get("phone.flash_s", 0.25).max(0.01);
    (1.0 - clamp01(age / d)) * clamp01(p.get("phone.flash_max", 0.7))
}

// 셔터 때 손이 짧게 떨렸다가 가라앉는다.
pub fn shutter_hand(age: f32, time: f32, p: &Params, mul: f32) -> Shake {
    let d = p.get("phone.flash_s", 0.25).max(0.01);
    if age < 0.0 || age >= d {
        return Shake::default();
    }
    let w = 1.0 - age / d;
    let amp = p.get("phone.hand_shake", 0.01) * w * mul;
    let hz = p.get("phone.hand_hz", 9.0);
    Shake {
        lift: 0.0,
        yaw: (time * TAU * hz).sin() * amp,
        pitch: (time * TAU * hz * 1.3).cos() * amp * 0.6,
        roll: 0.0,
    }
}

// 플래시를 그린다. alpha 0~1, 창 해상도(sw, sh) 전체를 덮는다.
pub fn draw_flash(d: &mut RaylibDrawHandle<'_>, sw: i32, sh: i32, alpha: f32) {
    if alpha <= 0.0 {
        return;
    }
    let a = (clamp01(alpha) * 255.0) as u8;
    d.draw_rectangle(0, 0, sw, sh, Color::new(240, 240, 255, a));
}
