// 카메라 흔들림 계산. 순수 함수만 둔다(그리기나 입력을 다루지 않는다).
// 상태(걸음 위상, 걷는 정도)는 main.rs가 들고 있다가 advance()로 갱신한다.
use std::f32::consts::TAU;

pub const STEP_LEN: f32 = 1.1; // 한 걸음 거리(m). 걸음 위상 계산용
const WALK_REF_SPEED: f32 = 2.2; // 이 속도(m/s)면 걷는 정도 1.0. player.rs의 WALK_SPEED와 같은 값
const BOB_LIFT: f32 = 0.035; // 걸을 때 눈 높이 흔들림(m)
const BOB_SWAY: f32 = 0.006; // 걸을 때 좌우 흔들림(rad)
const BOB_ROLL: f32 = 0.008; // 걸을 때 기울기(rad)
const BREATH_PERIOD: f32 = 4.2; // 호흡 주기(초)
const BREATH_LIFT: f32 = 0.008; // 호흡 높이(m)
const BREATH_PITCH: f32 = 0.004; // 호흡 위아래 고개(rad)

#[derive(Clone, Copy, Default)]
pub struct Shake {
    pub lift: f32,  // 눈 높이 추가(m)
    pub yaw: f32,   // 좌우 추가 회전(rad)
    pub pitch: f32, // 위아래 추가 회전(rad)
    pub roll: f32,  // 기울기(rad)
}

// 프레임마다 부른다. moved는 이번 프레임에 움직인 거리(m), dt는 프레임 시간(초).
pub fn advance(phase: &mut f32, amount: &mut f32, moved: f32, dt: f32) {
    let speed = if dt > 0.0 { moved / dt } else { 0.0 };
    let target = (speed / WALK_REF_SPEED).clamp(0.0, 1.0);
    let k = (dt * 8.0).min(1.0); // 걷기 시작/멈춤을 부드럽게
    *amount += (target - *amount) * k;
    *phase = (*phase + moved / STEP_LEN * TAU) % TAU;
}

// 흔들림 값. walk_phase는 걸음 위상(0~TAU), walk_amount는 걷는 정도(0~1), time은 전체 시간(초).
pub fn shake(walk_phase: f32, walk_amount: f32, time: f32) -> Shake {
    let s = walk_phase.sin();
    let c2 = (walk_phase * 2.0).cos(); // 한 걸음에 두 번 오르내린다
    let b = (time * TAU / BREATH_PERIOD).sin();
    Shake {
        lift: c2 * BOB_LIFT * walk_amount + b * BREATH_LIFT,
        yaw: s * BOB_SWAY * walk_amount,
        pitch: b * BREATH_PITCH,
        roll: s * BOB_ROLL * walk_amount,
    }
}