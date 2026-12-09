// 이징 함수 모음. 입력 t는 0~1로 자르므로 결과는 항상 0~1 안에 있다.
// 순수 계산만 한다(그리기, 입력을 다루지 않는다).
use std::f32::consts::PI;

// 0~1로 자른다. NaN이면 0으로 본다.
pub fn clamp01(t: f32) -> f32 {
    if t.is_nan() {
        0.0
    } else {
        t.clamp(0.0, 1.0)
    }
}

// 시작과 끝이 천천히 움직이는 ease-in-out (smoothstep)
pub fn ease_in_out(t: f32) -> f32 {
    let t = clamp01(t);
    t * t * (3.0 - 2.0 * t)
}

// 0 → 1 → 0 으로 부드럽게 솟았다 내려가는 곡선 (가운데가 가장 높다)
pub fn bell(t: f32) -> f32 {
    (clamp01(t) * PI).sin().max(0.0) // t=1에서 부동소수 오차로 아주 작은 음수가 나오지 않게 한다
}

// 현재 값 cur를 target 쪽으로 rate 속도로 조금씩 옮긴다 (프레임 시간 dt 사용)
pub fn approach(cur: f32, target: f32, dt: f32, rate: f32) -> f32 {
    let k = (dt.max(0.0) * rate.max(0.0)).min(1.0);
    cur + (target - cur) * k
}
