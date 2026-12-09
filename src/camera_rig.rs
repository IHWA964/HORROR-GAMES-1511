// v12_cinema: 카메라워크 라이브러리. 순수 계산만 한다(raylib, kira를 부르지 않는다).
// 각 함수는 시간과 세기를 받아 각도(라디안), 거리(m), 화각(도), 0~1 값을 돌려준다.
// 호출하는 쪽(cinema.rs 계열)이 이 값을 기존 흔들림·FOV·시선 값에 더한다.
// 접근성: reduce_motion 이면 motion_scale()이 0.3을 돌려주고, 흔들림과 FOV 변화에 곱한다.
// 컴파일 확인 안 됨(이 환경에는 cargo가 없다). 이 파일은 std 함수와 cinema_ease만 쓴다.
#![allow(dead_code)]

use crate::cinema_ease::{bell, clamp01, ease_in_out};
use std::f32::consts::TAU;

// 접근성 흔들림 줄이기 때의 배수(data/cinema/params.txt 의 access.reduce_scale 과 같은 값)
pub const REDUCE_SCALE: f32 = 0.3;

// 접근성 배수. reduce_motion이 켜져 있으면 0.3, 아니면 1.0
pub fn motion_scale(reduce_motion: bool) -> f32 {
    if reduce_motion {
        REDUCE_SCALE
    } else {
        1.0
    }
}

// 1. 달리 인/아웃. t는 경과 시간 비율(0~1). 반환은 0~1 거리 비율.
pub fn dolly_in(t: f32) -> f32 {
    ease_in_out(t)
}

pub fn dolly_out(t: f32) -> f32 {
    1.0 - ease_in_out(t)
}

// 2. 느린 푸시인. elapsed(초) 동안 speed(m/s)로 다가가며 max(m)에서 멈춘다.
pub fn slow_push_in(elapsed: f32, speed: f32, max: f32) -> f32 {
    let d = elapsed.max(0.0) * speed.max(0.0);
    d.min(max.max(0.0))
}

// 3. 시선 고정 후 해제. hold(초) 동안 1, 그 뒤 release(초) 동안 부드럽게 0으로.
pub fn gaze_lock(elapsed: f32, hold: f32, release: f32) -> f32 {
    if elapsed <= hold {
        return 1.0;
    }
    if release <= 0.0 {
        return 0.0;
    }
    1.0 - ease_in_out((elapsed - hold) / release)
}

// 4. 돌리 줌. 피사체까지 거리를 d0에서 d1(m)로 옮기면서 화각을 보정한다.
// 화각 = 2 * atan(tan(base/2) * d0 / d). t는 0~1. 반환은 도(degree).
pub fn dolly_zoom_fov(base_deg: f32, d0: f32, d1: f32, t: f32) -> f32 {
    if d0 <= 0.0 || d1 <= 0.0 {
        return base_deg;
    }
    let k = ease_in_out(t);
    let d = d0 + (d1 - d0) * k;
    let half = (base_deg * 0.5).to_radians();
    let fov = 2.0 * ((half.tan() * d0 / d).atan());
    fov.to_degrees()
}

// 4-1. 돌리 줌을 접근성 배수로 줄인 값. 기준 화각에서 변화량에 mul을 곱한다.
pub fn dolly_zoom_fov_scaled(base_deg: f32, d0: f32, d1: f32, t: f32, mul: f32) -> f32 {
    let full = dolly_zoom_fov(base_deg, d0, d1, t);
    base_deg + (full - base_deg) * mul.max(0.0)
}

// 5. 핸드헬드 호흡 흔들림. time(초)과 amp(기준 세기), mul(접근성 배수)을 받는다.
// 서로 다른 주기의 사인 세 개를 섞은 곡선. 반환 (yaw 라디안, pitch 라디안, roll 라디안).
pub fn handheld(time: f32, amp: f32, mul: f32) -> (f32, f32, f32) {
    let a = amp.max(0.0) * mul.max(0.0);
    let yaw = (time * TAU / 5.3).sin() * 0.6
        + (time * TAU / 2.1).sin() * 0.3
        + (time * TAU / 0.9).sin() * 0.1;
    let pitch = (time * TAU / 3.7).sin() * 0.5 + (time * TAU / 1.6).sin() * 0.2;
    let roll = (time * TAU / 7.1).sin() * 0.4;
    (yaw * a * 0.006, pitch * a * 0.004, roll * a * 0.003)
}

// 6. 문을 열 때 카메라가 앞으로 기운다. 열림 시작 후 dur(초) 동안 종 모양 곡선.
// depth는 최대 숙임(라디안, 양수면 아래를 본다). 반환은 pitch 추가 값.
pub fn door_lean(elapsed: f32, dur: f32, depth: f32, mul: f32) -> f32 {
    if dur <= 0.0 {
        return 0.0;
    }
    bell(elapsed / dur) * depth * mul
}

// 7. 컵에 가까이 갈 때 천천히 초점. dist(m)가 far에서 near로 줄수록 1에 가까워진다.
// 반환은 0~1 흐림 정도(0 선명, 1 가장 흐림)가 아니라 초점 세기: near에서 1, far에서 0.
pub fn focus_pull(dist: f32, near: f32, far: f32) -> f32 {
    if far <= near {
        return 0.0;
    }
    1.0 - ease_in_out((dist - near) / (far - near))
}

// 8. 이상 현상에 시선이 닿을 때 반응. angle_to_target은 목표까지 남은 각(라디안, 부호 있음),
// strength(0~1)는 연출 세기, max_step은 한 프레임에 돌릴 수 있는 최대 각(라디안).
// 반환은 이번 프레임에 더할 yaw 보조 값이다.
pub fn anomaly_glance(angle_to_target: f32, strength: f32, max_step: f32) -> f32 {
    let s = clamp01(strength);
    let m = max_step.abs();
    (angle_to_target * 0.1 * s).clamp(-m, m)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn motion_scale_reduces_only_when_asked() {
        assert!(near(motion_scale(true), REDUCE_SCALE));
        assert!(near(motion_scale(false), 1.0));
    }

    #[test]
    fn dolly_in_and_out_are_mirror() {
        assert!(near(dolly_in(0.0), 0.0));
        assert!(near(dolly_in(1.0), 1.0));
        assert!(near(dolly_out(0.0), 1.0));
        assert!(near(dolly_out(1.0), 0.0));
        assert!(near(dolly_in(0.4) + dolly_out(0.4), 1.0));
    }

    #[test]
    fn slow_push_stops_at_max() {
        assert!(near(slow_push_in(-1.0, 0.05, 0.4), 0.0));
        assert!(near(slow_push_in(2.0, 0.05, 0.4), 0.1));
        assert!(near(slow_push_in(100.0, 0.05, 0.4), 0.4));
    }

    #[test]
    fn gaze_lock_holds_then_releases() {
        assert!(near(gaze_lock(1.0, 2.0, 1.0), 1.0));
        assert!(near(gaze_lock(2.0, 2.0, 1.0), 1.0));
        assert!(near(gaze_lock(3.0, 2.0, 1.0), 0.0));
        let mid = gaze_lock(2.5, 2.0, 1.0);
        assert!(mid > 0.0 && mid < 1.0);
        assert!(near(gaze_lock(9.0, 2.0, 0.0), 0.0));
    }

    #[test]
    fn dolly_zoom_keeps_base_at_start_and_narrows_when_pushed_back() {
        let base = 60.0;
        assert!(near(dolly_zoom_fov(base, 1.0, 2.0, 0.0), base));
        // 피사체에서 멀어지면(d 증가) 화각이 좁아져야 한다
        let end = dolly_zoom_fov(base, 1.0, 2.0, 1.0);
        assert!(end < base);
        assert!(end > 1.0);
        // 잘못된 거리는 기준 화각을 돌려준다
        assert!(near(dolly_zoom_fov(base, 0.0, 2.0, 0.5), base));
    }

    #[test]
    fn dolly_zoom_scaled_by_reduce_motion() {
        let base = 60.0;
        let full = dolly_zoom_fov(base, 1.0, 2.0, 1.0);
        let reduced = dolly_zoom_fov_scaled(base, 1.0, 2.0, 1.0, REDUCE_SCALE);
        assert!((reduced - base).abs() <= (full - base).abs() * 0.31 + 1e-4);
        assert!(near(dolly_zoom_fov_scaled(base, 1.0, 2.0, 1.0, 0.0), base));
    }

    #[test]
    fn handheld_is_zero_when_muted_and_smaller_when_reduced() {
        let (y, p, r) = handheld(1.3, 1.0, 0.0);
        assert!(y.abs() < 1e-9 && p.abs() < 1e-9 && r.abs() < 1e-9);
        let (fy, _, _) = handheld(1.3, 1.0, 1.0);
        let (ry, _, _) = handheld(1.3, 1.0, REDUCE_SCALE);
        assert!(ry.abs() <= fy.abs() * 0.31 + 1e-9);
        // 기준 세기 1에서 한 바퀴 안의 값은 작은 각이어야 한다(약 0.01 라디안 이내)
        for i in 0..200 {
            let (y2, p2, r2) = handheld(i as f32 * 0.05, 1.0, 1.0);
            assert!(y2.abs() < 0.01 && p2.abs() < 0.01 && r2.abs() < 0.01);
        }
    }

    #[test]
    fn door_lean_peaks_in_the_middle() {
        assert!(near(door_lean(0.0, 1.0, 0.05, 1.0), 0.0));
        assert!(near(door_lean(0.5, 1.0, 0.05, 1.0), 0.05));
        assert!(near(door_lean(1.0, 1.0, 0.05, 1.0), 0.0));
        assert!(near(door_lean(0.5, 0.0, 0.05, 1.0), 0.0));
        assert!(near(door_lean(0.5, 1.0, 0.05, 0.0), 0.0));
    }

    #[test]
    fn focus_pull_sharpens_as_cup_gets_close() {
        assert!(near(focus_pull(3.0, 0.5, 3.0), 0.0));
        assert!(near(focus_pull(0.5, 0.5, 3.0), 1.0));
        assert!(near(focus_pull(0.2, 0.5, 3.0), 1.0));
        let mid = focus_pull(1.75, 0.5, 3.0);
        assert!(mid > 0.0 && mid < 1.0);
        assert!(near(focus_pull(1.0, 2.0, 1.0), 0.0));
    }

    #[test]
    fn anomaly_glance_is_capped_and_signed() {
        let step = anomaly_glance(2.0, 1.0, 0.02);
        assert!(near(step, 0.02));
        let neg = anomaly_glance(-2.0, 1.0, 0.02);
        assert!(near(neg, -0.02));
        assert!(near(anomaly_glance(0.1, 0.0, 0.02), 0.0));
        assert!(anomaly_glance(0.1, 1.0, 0.02) > 0.0);
    }
}
