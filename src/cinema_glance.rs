// 강제 응시: 짧은 시간 시선을 천천히 한 점으로 돌렸다가 풀어 준다.
// 컷신이 아니다. 플레이어 시점 안에서 일어나고, 값은 "지금 시선에 더할 각"이라서 끝나면 0으로 돌아온다.
// 시작과 끝은 ease-in-out.
use crate::cinema_ease::{clamp01, ease_in_out};
use crate::cinema_params::Params;

#[derive(Clone, Copy, Debug)]
pub struct Glance {
    pub start: f32,  // 시작 시각(초)
    pub yaw: f32,    // 목표까지의 좌우 각(rad)
    pub pitch: f32,  // 목표까지의 위아래 각(rad)
    pub t_in: f32,   // 돌아가는 시간
    pub t_hold: f32, // 머무는 시간
    pub t_out: f32,  // 풀어 주는 시간
}

// 호출하는 쪽이 목표 각을 계산해 넘긴다. 시간은 params의 glance.* 값.
pub fn new_glance(start: f32, yaw: f32, pitch: f32, p: &Params) -> Glance {
    Glance {
        start,
        yaw,
        pitch,
        t_in: p.get("glance.in_s", 0.9).max(0.05),
        t_hold: p.get("glance.hold_s", 0.9).max(0.0),
        t_out: p.get("glance.out_s", 1.2).max(0.05),
    }
}

// 전체 길이(초)
pub fn total(g: &Glance) -> f32 {
    g.t_in + g.t_hold + g.t_out
}

// 끝났는지
pub fn is_done(g: &Glance, now: f32) -> bool {
    now - g.start >= total(g)
}

// 지금 시선에 더할 (yaw, pitch). 시작 전과 끝난 뒤에는 (0, 0).
pub fn value(g: &Glance, now: f32) -> (f32, f32) {
    let age = now - g.start;
    if age <= 0.0 || is_done(g, now) {
        return (0.0, 0.0);
    }
    let k = if age < g.t_in {
        ease_in_out(age / g.t_in)
    } else if age < g.t_in + g.t_hold {
        1.0
    } else {
        1.0 - ease_in_out((age - g.t_in - g.t_hold) / g.t_out)
    };
    let k = clamp01(k);
    (g.yaw * k, g.pitch * k)
}
