// 합성 효과음 라이브러리. 음원 파일이 없을 때 코드로 샘플을 만든다.
// 규칙: 같은 입력(씨앗, 변형 번호)이면 항상 같은 샘플이 나온다. 난수는 샘플 번호로 해시한다.
// 출력은 44.1kHz 모노 f32 샘플 벡터다. 오디오 장치를 열지 않으므로 단위 테스트에서 바로 검사할 수 있다.
// 재생 쪽(spatial.rs)은 to_sound()로 kira StaticSoundData로 바꾸고, 처음 쓸 때 한 번만 만든다(지연 생성).
use std::f32::consts::TAU;
use std::sync::Arc;

use kira::{
    Frame,
    sound::static_sound::{StaticSoundData, StaticSoundSettings},
};

pub const RATE: u32 = 44100;
const RATE_F: f32 = 44100.0;
const EDGE_SECS: f32 = 0.03; // 루프 소리 양 끝 페이드 길이(끊김 방지)

// 발소리가 나는 바닥 종류
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Surface {
    Wood,     // 나무 바닥
    Mat,      // 장판
    Concrete, // 복도 콘크리트(씨앗 % 4로 변형 4개 중 하나)
}

// 초 단위 길이를 샘플 수로 바꾼다. 길이 계산은 이 한 곳에서만 한다.
pub fn count(secs: f32) -> usize {
    (secs * RATE_F).round() as usize
}

// 샘플 번호와 씨앗으로 -1~1 난수를 만든다. 같은 입력이면 같은 값이다.
fn rnd(seed: u32, i: usize) -> f32 {
    let mut x = (i as u32) ^ seed.wrapping_mul(0x9E37_79B9);
    x = x.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 13;
    x = x.wrapping_mul(0xC2B2_AE35);
    x ^= x >> 16;
    (x as f32 / u32::MAX as f32) * 2.0 - 1.0
}

// 시간 t(초)와 샘플 번호를 받아 샘플을 하나씩 만든다.
fn fill(secs: f32, mut f: impl FnMut(f32, usize) -> f32) -> Vec<f32> {
    (0..count(secs)).map(|i| f(i as f32 / RATE_F, i)).collect()
}

// 1차 저역 통과 필터. 상태 y는 호출하는 쪽이 들고 있다.
fn lp(y: &mut f32, x: f32, hz: f32) -> f32 {
    let a = 1.0 - (-TAU * hz / RATE_F).exp();
    *y += a * (x - *y);
    *y
}

// 1차 고역 통과 필터 = 원래 값에서 저역 값을 뺀 것
fn hp(y: &mut f32, x: f32, hz: f32) -> f32 {
    x - lp(y, x, hz)
}

// 시작이 튀지 않게 짧게 올라오는 엔벨로프
fn attack(t: f32, secs: f32) -> f32 {
    (t / secs).clamp(0.0, 1.0)
}

// 루프용: 소리의 처음과 끝을 짧게 줄여서 이어 붙일 때 끊김을 줄인다
fn loop_edge(t: f32, total: f32) -> f32 {
    (t / EDGE_SECS).min((total - t) / EDGE_SECS).clamp(0.0, 1.0)
}

// 짧은 사인파 음 하나. 시작 시각 at부터 빠르게 줄어든다.
fn note(t: f32, at: f32, hz: f32, amp: f32) -> f32 {
    let d = t - at;
    if d < 0.0 {
        return 0.0;
    }
    (TAU * hz * d).sin() * amp * (-d * 18.0).exp() * attack(d, 0.005)
}

// 정해진 길이만큼 울리는 웅 소리(진동용). 끝에서 짧게 줄어든다.
fn buzz(t: f32, at: f32, len: f32, hz: f32, amp: f32) -> f32 {
    let d = t - at;
    if d < 0.0 || d > len {
        return 0.0;
    }
    let env = attack(d, 0.01) * ((len - d) / 0.03).clamp(0.0, 1.0);
    (TAU * hz * d).sin() * amp * env
}

// 찰칵 한 번: 고역 잡음 n과 짧은 사인 몸통
fn click(t: f32, at: f32, n: f32) -> f32 {
    let d = t - at;
    if d < 0.0 {
        return 0.0;
    }
    (n * 0.5 + (TAU * 220.0 * d).sin() * 0.3) * (-d * 70.0).exp()
}

// 욕실 노크 한 번: 빈 문이 울리는 낮은 사인파와 짧은 고역 잡음
fn knock(t: f32, at: f32, hz: f32, n: f32) -> f32 {
    let d = t - at;
    if d < 0.0 {
        return 0.0;
    }
    (TAU * hz * d).sin() * 0.4 * (-d * 35.0).exp() + n * 0.2 * (-d * 200.0).exp()
}

// 물방울 떨어진 뒤 작은 똑 소리 하나(근처 물소리용)
fn tick_at(t: f32, at: f32, hz: f32) -> f32 {
    let d = t - at;
    if d < 0.0 {
        return 0.0;
    }
    (TAU * hz * d).sin() * 0.06 * (-d * 90.0).exp()
}

// 발소리 한 걸음. 바닥 종류마다 음색이 다르고, 씨앗마다 크기가 조금 달라진다.
// 길이 0.32초, 몸통 사인파(저역) + 필터 잡음(거친 결).
pub fn footstep(surface: Surface, seed: u32) -> Vec<f32> {
    let secs: f32 = 0.32;
    let vary = 0.9 + 0.1 * rnd(seed, 1).abs();
    // (몸통 주파수, 몸통 크기, 몸통 감쇠, 잡음 필터 Hz, 잡음 크기, 잡음 감쇠)
    let (body_hz, body_amp, body_decay, noise_hz, noise_amp, noise_decay): (f32, f32, f32, f32, f32, f32) =
        match surface {
            Surface::Wood => (90.0, 0.45, 18.0, 1200.0, 0.35, 28.0),
            Surface::Mat => (60.0, 0.25, 22.0, 700.0, 0.22, 40.0),
            Surface::Concrete => {
                // 콘크리트 변형 4개: 음높이를 조금씩 다르게
                let m = [1.0, 1.08, 0.92, 1.15][(seed % 4) as usize];
                (140.0 * m, 0.30, 30.0, 2000.0, 0.30, 35.0)
            }
        };
    let mut y = 0.0;
    fill(secs, |t, i| {
        let n = lp(&mut y, rnd(seed, i), noise_hz);
        let body = (TAU * body_hz * t).sin() * body_amp * (-t * body_decay).exp();
        let grit = n * noise_amp * (-t * noise_decay).exp();
        attack(t, 0.002) * (body + grit) * vary
    })
}

// 문 열림/닫힘. heavy=true는 복도 문(무겁고 긴 울림), false는 가벼운 방 문.
// 경첩 삐걱은 떨리는 사인파, 걸쇠 딸깍은 고역 잡음 한 번.
// 열 때는 딸깍이 처음에, 닫을 때는 문이 닿는 중간쯤에 난다.
pub fn door(heavy: bool, opening: bool, seed: u32) -> Vec<f32> {
    let (secs, body_hz, body_amp, creak_hz, creak_amp): (f32, f32, f32, f32, f32) = if heavy {
        (1.2, 70.0, 0.5, 300.0, 0.10)
    } else {
        (0.7, 130.0, 0.3, 520.0, 0.14)
    };
    let click_at = if opening { 0.0 } else { secs * 0.45 };
    let vary = 0.92 + 0.08 * rnd(seed, 2).abs();
    let mut y = 0.0;
    fill(secs, |t, i| {
        let body = (TAU * body_hz * t).sin() * body_amp * (-t * 6.0).exp();
        let d = t - click_at;
        let latch = if d >= 0.0 {
            hp(&mut y, rnd(seed, i), 2000.0) * (-d * 150.0).exp() * 0.4
        } else {
            0.0
        };
        // 삐걱: 문이 움직이는 동안만(0.1초 뒤부터, 끝나기 0.2초 전까지) 들리고 빠르게 떤다
        let window = ((t - 0.1) / 0.1).clamp(0.0, 1.0) * ((secs - 0.1 - t) / 0.2).clamp(0.0, 1.0);
        let stutter = (TAU * 11.0 * t).sin().abs();
        let creak = (TAU * creak_hz * t).sin() * creak_amp * window * stutter;
        (body + latch + creak) * vary
    })
}

// 물 한 방울. 변형 0~2는 음높이와 울림이 다르다. 음은 처음에 조금 높다가 떨어진다.
// 길이 0.5초. 씨앗은 음높이를 3% 안에서만 흔든다.
pub fn water_drop(variant: u8, seed: u32) -> Vec<f32> {
    let (f0, decay, amp): (f32, f32, f32) = match variant % 3 {
        0 => (1900.0, 14.0, 0.35),
        1 => (1400.0, 10.0, 0.30),
        _ => (2400.0, 18.0, 0.25),
    };
    let f = f0 * (1.0 + 0.03 * rnd(seed, 3));
    let secs: f32 = 0.5;
    let mut y = 0.0;
    fill(secs, |t, i| {
        // 위상: 주파수는 f * (1 + 0.5 * e^(-30t))
        let phase = TAU * (f * t + f * 0.5 * (1.0 - (-30.0 * t).exp()) / 30.0);
        let tone = phase.sin() * amp * (-t * decay).exp();
        let splash = hp(&mut y, rnd(seed, i), 3000.0) * 0.04 * (-t * 60.0).exp();
        attack(t, 0.001) * (tone + splash)
    })
}

// 물컵 근처의 미세한 물소리: 아주 작은 물결 잡음(저역)과 드문 똑 두 번. 2초, 한 번만 재생한다.
pub fn water_near(seed: u32) -> Vec<f32> {
    let secs: f32 = 2.0;
    let mut y = 0.0;
    fill(secs, |t, i| {
        let swell = 0.5 + 0.5 * (TAU * 0.25 * t).sin();
        let wash = lp(&mut y, rnd(seed, i), 900.0) * 0.03 * swell;
        let ticks = tick_at(t, 0.9, 1600.0) + tick_at(t, 1.4, 1300.0);
        (wash + ticks) * loop_edge(t, secs)
    })
}

// 폰 셔터: 찰칵 두 번(기계 소리 + 고역 잡음). 0.16초.
pub fn shutter(seed: u32) -> Vec<f32> {
    let secs: f32 = 0.16;
    let mut y = 0.0;
    fill(secs, |t, i| {
        let n = hp(&mut y, rnd(seed, i), 1500.0);
        (click(t, 0.0, n) + click(t, 0.06, n)) * 0.5
    })
}

// 폰 진동: 170Hz 웅 소리 두 번. 항상 같은 소리(씨앗 없음). 0.6초.
pub fn vibrate() -> Vec<f32> {
    let secs: f32 = 0.6;
    fill(secs, |t, _| buzz(t, 0.0, 0.22, 170.0, 0.3) + buzz(t, 0.3, 0.22, 170.0, 0.3))
}

// 알림음: 1320Hz, 1760Hz 두 음을 짧게 잇는다. 0.5초.
pub fn notify() -> Vec<f32> {
    let secs: f32 = 0.5;
    fill(secs, |t, _| note(t, 0.0, 1320.0, 0.3) + note(t, 0.14, 1760.0, 0.3))
}

// 종이 구김: 고역 잡음이 1/60초마다 세기가 바뀌며 뭉개진다. 0.9초.
pub fn paper_crumple(seed: u32) -> Vec<f32> {
    let secs: f32 = 0.9;
    let mut y = 0.0;
    fill(secs, |t, i| {
        let chunk = (t * 60.0) as usize;
        let g = 0.4 + 0.6 * rnd(seed, chunk).abs();
        let n = hp(&mut y, rnd(seed, i), 1200.0);
        n * g * (-t * 3.0).exp() * attack(t, 0.01) * 0.5
    })
}

// 얼룩 닦기: 천 문지르는 소리(중역 잡음). 2초에 두 번 왕복하는 리듬.
// 2Hz × 2초 = 정수 주기라서 이어 반복해도 리듬이 맞는다.
pub fn wipe_loop(seed: u32) -> Vec<f32> {
    let secs: f32 = 2.0;
    let mut y1 = 0.0;
    let mut y2 = 0.0;
    fill(secs, |t, i| {
        let a = lp(&mut y1, rnd(seed, i), 2500.0);
        let b = hp(&mut y2, a, 300.0);
        let stroke = 0.5 + 0.5 * (TAU * 2.0 * t).sin();
        b * 0.4 * stroke * loop_edge(t, secs)
    })
}

// 욕실 똑똑: 빈 문을 세 번 두드린다. 두드릴 때마다 음높이가 조금 다르다. 1초.
pub fn bathroom_knock(seed: u32) -> Vec<f32> {
    let secs: f32 = 1.0;
    let mut y = 0.0;
    fill(secs, |t, i| {
        let n = hp(&mut y, rnd(seed, i), 1500.0);
        knock(t, 0.0, 220.0, n) + knock(t, 0.28, 230.0, n) + knock(t, 0.52, 215.0, n)
    })
}

// 옆집 TV 잡음: 치직거리는 잡음(저역 필터), 1초 주기로 세기가 출렁이고, 드문 튀는 소리, 60Hz 웅.
// 3초 루프: 1Hz × 3초, 60Hz × 3초 모두 정수 주기.
pub fn tv_static_loop(seed: u32) -> Vec<f32> {
    let secs: f32 = 3.0;
    let mut y = 0.0;
    fill(secs, |t, i| {
        let hiss = lp(&mut y, rnd(seed, i), 3000.0);
        let swell = 0.6 + 0.4 * (TAU * 1.0 * t).sin();
        let spike = if rnd(seed ^ 0x7F, i) > 0.9994 { 0.5 } else { 0.0 };
        let hum = (TAU * 60.0 * t).sin() * 0.03;
        (hiss * 0.25 * swell + spike + hum) * loop_edge(t, secs)
    })
}

// 형광등 깜빡임과 지지직: 100Hz 험이 두 번 빠지고, 1/40초마다 잡음이 탁 튄다. 0.8초.
pub fn fluorescent_flicker(seed: u32) -> Vec<f32> {
    let secs: f32 = 0.8;
    let mut y = 0.0;
    fill(secs, |t, i| {
        let dip = if (0.30..0.36).contains(&t) || (0.58..0.61).contains(&t) { 0.35 } else { 1.0 };
        let hum = (TAU * 100.0 * t).sin() * 0.06 * dip;
        let chunk = t * 40.0;
        let on = rnd(seed, chunk as usize) > 0.2;
        let frac = chunk.fract();
        let n = hp(&mut y, rnd(seed, i), 2500.0);
        let crackle = if on { n * 0.12 * (-frac * 12.0).exp() } else { 0.0 };
        hum + crackle
    })
}

// 점프스케어 스팅어 1(저음 충격): 42Hz 쿵 + 아주 낮은 잡음. 0.8초, 피크 1 아래.
pub fn stinger_low(seed: u32) -> Vec<f32> {
    let secs: f32 = 0.8;
    let mut y = 0.0;
    fill(secs, |t, i| {
        let n = lp(&mut y, rnd(seed, i), 150.0);
        let thump = (TAU * 42.0 * t).sin() * 0.7 * (-t * 6.0).exp();
        let rumble = n * 0.3 * (-t * 10.0).exp();
        attack(t, 0.003) * (thump + rumble)
    })
}

// 점프스케어 스팅어 2(고음 긁힘): 고역 잡음이 튀며 줄고, 2700Hz 떨림이 겹친다. 0.9초, 피크 0.6 근처.
pub fn stinger_high(seed: u32) -> Vec<f32> {
    let secs: f32 = 0.9;
    let mut y = 0.0;
    fill(secs, |t, i| {
        let n = hp(&mut y, rnd(seed, i), 3500.0);
        let scratch = n * 0.35 * (-t * 5.0).exp() * (0.6 + 0.4 * (TAU * 35.0 * t).sin());
        let whine = (TAU * 2700.0 * t).sin() * 0.2 * (-t * 4.0).exp() * (0.5 + 0.5 * (TAU * 9.0 * t).sin());
        attack(t, 0.01) * (scratch + whine)
    })
}

// 무음 직전 '소리가 빠지는' 곡선. progress 0은 지금 그대로, 1은 무음.
// 처음에는 천천히 줄고 끝에서 빠르게 줄어든다(1 - p²). 룸톤 음량에 곱해서 쓴다.
pub fn fade_gain(progress: f32) -> f32 {
    let p = progress.clamp(0.0, 1.0);
    1.0 - p * p
}

// 멀리서 문 닫히는 소리: 복도 문 닫힘을 400Hz 이하로 거르고 작게 줄인다. 앞에 0.3초 빈 시간을 둔다. 1.5초.
pub fn distant_door(seed: u32) -> Vec<f32> {
    let base = door(true, false, seed);
    let mut out: Vec<f32> = vec![0.0; count(0.3)];
    let mut y = 0.0;
    out.extend(base.iter().map(|s| lp(&mut y, *s, 400.0) * 0.35));
    out
}

// 샘플 벡터를 kira 재생 데이터로 바꾼다. 값은 -1~1로 자른다(클리핑 방지 안전장치).
pub fn to_sound(samples: Vec<f32>) -> StaticSoundData {
    let frames: Vec<Frame> = samples
        .iter()
        .map(|s| Frame::from_mono((*s).clamp(-1.0, 1.0)))
        .collect();
    StaticSoundData {
        sample_rate: RATE,
        frames: Arc::from(frames),
        settings: StaticSoundSettings::new(),
        slice: None,
    }
}

#[cfg(test)]
#[path = "sfxgen_tests.rs"]
mod tests;
