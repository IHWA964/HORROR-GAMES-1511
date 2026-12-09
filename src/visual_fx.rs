// 연출용 시각 장치 계산: 시야 가장자리 그림자, 거울·창 반사의 미세한 차이, 문 틈 어둠, 물 번짐.
// 순수 계산만 한다. 그리기는 render 쪽에서 한다. 점프스케어를 새로 만들지 않는다(기대감 장치만).

use crate::access::Access;

pub const EDGE_SHADOW_MAX: f32 = 0.32; // 가장자리 그림자 최대 투명도
pub const REFLECT_LAG_M: f32 = 0.03; // 거울 속 시점이 실제보다 늦는 거리(m) 최대
pub const DOOR_GAP_MAX: f32 = 0.85; // 문 틈 최대 어둠
pub const DOOR_GAP_OPEN: f32 = 0.3; // 이 열림 정도를 넘으면 틈이 사라진다
pub const BLEED_RATE: f32 = 0.05; // 물 번짐 속도(칸 비율/초)
pub const BLEED_MAX: f32 = 1.0; // 물 번짐 최대(칸 비율)

fn unit(x: f32) -> f32 {
    if x.is_nan() {
        0.0
    } else {
        x.clamp(0.0, 1.0)
    }
}

// 시야 가운데에서 얼마나 떨어졌나(0~1). angle은 시선과 그림자 방향의 각(rad), half_fov는 화면 반각(rad).
// 60% 밖에서부터 가장자리로 본다.
pub fn edge_of_view(angle: f32, half_fov: f32) -> f32 {
    if half_fov <= 0.0 {
        return 0.0;
    }
    unit((angle.abs() / half_fov - 0.6) / 0.4)
}

// 시야 가장자리 그림자의 투명도. edge는 가장자리 정도(0~1), t는 전체 시간(초).
// 맥박처럼 천천히 세졌다 약해진다. 접근성 점프스케어 약화면 절반이다.
pub fn edge_shadow_alpha(edge: f32, t: f32, access: Access) -> f32 {
    let pulse = (0.5 + 0.5 * (t * 0.9).sin()).powf(3.0);
    unit(edge) * pulse * EDGE_SHADOW_MAX * access.scare_scale()
}

// 거울과 창의 반사 시점 차이(m). seen은 반사가 화면에 보이는 정도(0~1). 0 이상, REFLECT_LAG_M 이하다.
pub fn reflect_lag_m(seen: f32, t: f32) -> f32 {
    let wave = 0.5 + 0.5 * (t * 0.5).sin();
    unit(seen) * wave * REFLECT_LAG_M
}

// 문 틈 어둠(0~DOOR_GAP_MAX). open은 문이 열린 정도(0 닫힘 ~ 1 활짝).
// 조금만 열렸을 때 틈이 가장 어둡고, 많이 열리면 틈이 사라진다.
pub fn door_gap_dark(open: f32) -> f32 {
    let o = unit(open);
    if o <= 0.0 || o >= DOOR_GAP_OPEN {
        return 0.0;
    }
    DOOR_GAP_MAX * (1.0 - o / DOOR_GAP_OPEN)
}

// 물 번짐 반경(칸 비율 0~1). since_s는 쏟은 뒤 흐른 시간(초). 0 이하면 0이다.
pub fn water_bleed(since_s: f32) -> f32 {
    if since_s <= 0.0 || !since_s.is_finite() {
        return 0.0;
    }
    (since_s * BLEED_RATE).min(BLEED_MAX)
}
