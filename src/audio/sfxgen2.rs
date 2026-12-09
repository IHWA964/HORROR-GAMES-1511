// 긴장도용 합성 소리 묶음 2. sfxgen.rs와 같은 방식으로 만든다.
// 규칙: 같은 씨앗이면 항상 같은 샘플이 나온다(난수는 샘플 번호로 해시). 길이는 sfxgen::count로 정한다.
// 모든 함수는 모노 샘플(-1~1)을 돌려준다. 좌우 위치는 pan_gains와 to_stereo로 직접 정한다.
// 이 파일은 sfxgen.rs를 고치지 않는다. 필요한 작은 도구(난수, 필터)는 여기에 다시 쓴다.
use std::f32::consts::{FRAC_PI_4, PI, TAU};
use std::sync::Arc;

use kira::{
    Frame,
    sound::static_sound::{StaticSoundData, StaticSoundSettings},
};

use super::sfxgen::{self, RATE};

const RATE_F: f32 = 44100.0;
const EDGE_SECS: f32 = 0.03; // 루프 양 끝 페이드 길이(끊김 방지)

// 샘플 번호와 씨앗으로 -1~1 난수. 같은 입력이면 같은 값.
fn rnd(seed: u32, i: usize) -> f32 {
    let mut x = (i as u32) ^ seed.wrapping_mul(0x9E37_79B9);
    x = x.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 13;
    x = x.wrapping_mul(0xC2B2_AE35);
    x ^= x >> 16;
    (x as f32 / u32::MAX as f32) * 2.0 - 1.0
}

// 시간 t와 샘플 번호로 샘플을 하나씩 만든다.
fn fill(secs: f32, mut f: impl FnMut(f32, usize) -> f32) -> Vec<f32> {
    (0..sfxgen::count(secs)).map(|i| f(i as f32 / RATE_F, i)).collect()
}

// 1차 저역 통과. 상태 y는 호출하는 쪽이 든다.
fn lp(y: &mut f32, x: f32, hz: f32) -> f32 {
    let a = 1.0 - (-TAU * hz / RATE_F).exp();
    *y += a * (x - *y);
    *y
}

// 1차 고역 통과 = 원래 값 - 저역 값
fn hp(y: &mut f32, x: f32, hz: f32) -> f32 {
    x - lp(y, x, hz)
}

// 시작이 튀지 않게 짧게 올라오는 값
fn attack(t: f32, secs: f32) -> f32 {
    (t / secs).clamp(0.0, 1.0)
}

// 루프용: 처음과 끝을 짧게 줄인다
fn loop_edge(t: f32, total: f32) -> f32 {
    (t / EDGE_SECS).min((total - t) / EDGE_SECS).clamp(0.0, 1.0)
}

// 배관 소리: 벽 속 물이 흐르는 낮은 웅얼거림(잡음, 음높이 없음)과 한 번 울리는 쇠 소리.
// 3초. 쇠 소리는 1.1초에 난다. 한 번만 재생하거나 연출에서 간격을 두고 부른다.
pub fn pipe_clank(seed: u32) -> Vec<f32> {
    let secs: f32 = 3.0;
    let mut y = 0.0;
    fill(secs, |t, i| {
        let gurgle = lp(&mut y, rnd(seed, i), 500.0) * 0.12 * (0.5 + 0.5 * (TAU * 0.4 * t).sin());
        let d = t - 1.1;
        let ring = if d >= 0.0 { (TAU * 190.0 * d).sin() * 0.18 * (-d * 6.0).exp() } else { 0.0 };
        (gurgle + ring) * loop_edge(t, secs)
    })
}

// 윗집 발소리 한 걸음: 뒤꿈치(48Hz 쿵)와 발끝(잡음 긁힘). 0.6초.
// 간격은 소리를 만드는 쪽이 정한다(긴장도가 높을수록 길게 쉰다. dread.rs upstairs_gap 참고).
pub fn upstairs_step(seed: u32) -> Vec<f32> {
    let secs: f32 = 0.6;
    let vary = 0.92 + 0.08 * rnd(seed, 0).abs();
    let mut y = 0.0;
    fill(secs, |t, i| {
        let n = lp(&mut y, rnd(seed, i), 180.0);
        let heel = (TAU * 48.0 * t).sin() * 0.5 * (-t * 9.0).exp();
        let toe = n * 0.3 * (-t * 14.0).exp();
        attack(t, 0.002) * (heel + toe) * vary
    })
}

// 벽 속 긁는 소리: 고역 잡음이 느리고 불규칙하게 밀렸다 당겨진다. 2.5초. 최대 약 0.12.
pub fn wall_scrape(seed: u32) -> Vec<f32> {
    let secs: f32 = 2.5;
    let mut y = 0.0;
    fill(secs, |t, i| {
        let n = hp(&mut y, rnd(seed, i), 1800.0);
        let stroke = 0.5 + 0.5 * (TAU * 2.5 * t).sin();
        let jitter = 0.6 + 0.4 * rnd(seed ^ 0x33, (t * 20.0) as usize).abs();
        let end = ((secs - t) / 0.4).clamp(0.0, 1.0);
        n * 0.12 * stroke * jitter * attack(t, 0.2) * end
    })
}

// 숨소리 비슷한 노이즈: 저역 잡음만 쓴다(음높이 없음). 들숨과 날숨이 한 봉우리로 부드럽게 오간다. 2.4초.
pub fn breath(seed: u32) -> Vec<f32> {
    let secs: f32 = 2.4;
    let mut y = 0.0;
    fill(secs, |t, i| {
        let n = lp(&mut y, rnd(seed, i), 700.0);
        let env = (PI * t / secs).sin().powi(2);
        n * 0.6 * env
    })
}

// 귀 울림: 4200Hz 아주 작은 사인파가 올라왔다 사라진다. 씨앗은 음높이를 1% 안에서만 흔든다. 4초. 최대 0.03.
pub fn tinnitus(seed: u32) -> Vec<f32> {
    let secs: f32 = 4.0;
    let hz = 4200.0 * (1.0 + 0.01 * rnd(seed, 0));
    fill(secs, |t, _| {
        let env = (PI * t / secs).sin().powi(2);
        (TAU * hz * t).sin() * 0.03 * env
    })
}

// 낮은 드론 층: 음정이 아닌 질감. 사인파 3개(55Hz, 55.125Hz, 82.5Hz)가 맥놀이로 떨린다.
// 8초 루프. 55×8=440, 55.125×8=441, 82.5×8=660, 0.125×8=1 모두 정수 주기라서 이어 반복해도 끊기지 않는다.
// 최대 약 0.32.
pub fn drone_loop(seed: u32) -> Vec<f32> {
    let secs: f32 = 8.0;
    let ph = 0.2 * rnd(seed, 0);
    fill(secs, |t, _| {
        let a = (TAU * 55.0 * t).sin();
        let b = (TAU * 55.125 * t + ph).sin();
        let c = (TAU * 82.5 * t).sin() * 0.6;
        let swell = 0.7 + 0.3 * (TAU * 0.125 * t).sin();
        ((a + b) * 0.12 + c * 0.08) * swell * loop_edge(t, secs)
    })
}

// 좌우 위치: 등전력 패닝. pan -1은 왼쪽 끝, 0은 가운데, 1은 오른쪽 끝.
// 반환은 (왼쪽 배율, 오른쪽 배율). 가운데에서도 두 채널 합의 세기가 같게 맞춘다.
pub fn pan_gains(pan: f32) -> (f32, f32) {
    let p = pan.clamp(-1.0, 1.0);
    let ang = (p + 1.0) * FRAC_PI_4;
    (ang.cos(), ang.sin())
}

// 모노 샘플을 좌우 두 채널 재생 데이터로 바꾼다. 값은 -1~1로 자른다.
// kira 0.12.6 docs.rs의 Frame 구조체는 pub left, pub right 필드를 갖는다(확인됨).
pub fn to_stereo(mono: &[f32], pan: f32) -> StaticSoundData {
    let (l, r) = pan_gains(pan);
    let frames: Vec<Frame> = mono
        .iter()
        .map(|s| Frame {
            left: (*s * l).clamp(-1.0, 1.0),
            right: (*s * r).clamp(-1.0, 1.0),
        })
        .collect();
    StaticSoundData {
        sample_rate: RATE,
        frames: Arc::from(frames),
        settings: StaticSoundSettings::new(),
        slice: None,
    }
}

// 샘플의 가장 큰 절댓값(클리핑 검사용)
pub fn peak(v: &[f32]) -> f32 {
    v.iter().fold(0.0_f32, |m, s| m.max(s.abs()))
}

#[cfg(test)]
#[path = "tests_sfxgen2.rs"]
mod tests;
