// 추가 합성 소리 묶음 3(audio_assets). 집 룸톤, 발소리 보강, 물소리, 머리카락과 천, 폰과 키보드,
// 승강기와 계단, 보일러실, 옥상, 도시, 라디오 잡음, 시계, 음악 층(드론)을 만든다.
// 규칙: 같은 씨앗(또는 같은 번호)이면 항상 같은 샘플이 나온다. 난수는 샘플 번호로 해시한다.
// 모든 함수는 모노 샘플(-1~1)을 돌려준다. 길이는 sfxgen::count로 정한다.
// 재생은 spatial.rs의 play_slot과 sfxgen::to_sound를 그대로 쓴다(지연 생성). 이 파일은 kira를 직접 부르지 않는다.
// 라디오는 음정 있는 말을 흉내 내지 않는다. 주파수 스윕과 잡음 위의 약한 사인 신호음만 쓴다.
use std::f32::consts::{PI, TAU};

use super::sfxgen;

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

// 시각 d(초) 뒤에 시작하는 짧은 잡음 덩어리. 같은 씨앗이면 같은 덩어리가 된다.
fn burst(d: f32, seed: u32, decay: f32) -> f32 {
    if d < 0.0 {
        return 0.0;
    }
    rnd(seed, (d * RATE_F) as usize) * (-d * decay).exp()
}

// 사인파 울림 하나: 시각 d부터 hz로 울리고 k만큼 빨리 줄어든다.
fn ring(d: f32, hz: f32, k: f32) -> f32 {
    if d < 0.0 {
        return 0.0;
    }
    (TAU * hz * d).sin() * (-d * k).exp() * attack(d, 0.002)
}

// 물방울이 닿는 맑은 똑 소리 하나(수도꼭지용)
fn drop_ping(d: f32, hz: f32) -> f32 {
    if d < 0.0 {
        return 0.0;
    }
    (TAU * hz * d).sin() * (-d * 35.0).exp() * attack(d, 0.001)
}

// 한 번 울리고 끝나는 짧은 발소리 하나(계단, 욕실 등에서 반복해 쓴다)
fn step_tap(d: f32, seed: u32) -> f32 {
    if d < 0.0 {
        return 0.0;
    }
    burst(d, seed, 30.0) * 0.3 + burst(d - 0.12, seed + 9, 40.0) * 0.12 + (TAU * 95.0 * d).sin() * (-d * 25.0).exp() * 0.25
}

// 0~1 값: 집 번호(1~5)를 안전하게 0~4 칸으로 바꾼다
fn house_index(house: u8) -> f32 {
    (house.clamp(1, 5) - 1) as f32
}

// 집마다 다른 룸톤(8초 루프). 집 번호가 오를수록 낮은 음이 조금씩 올라간다.
// 1호~5호 기본 음은 38, 42.5, 47, 51.5, 56Hz 근처다. 같은 음이라도 잡음 결이 다르다.
pub fn room_tone(house: u8) -> Vec<f32> {
    let secs: f32 = 8.0;
    let h = house_index(house);
    let base = 38.0 + h * 4.5;
    let seed = 100 + house as u32;
    let mut y = 0.0;
    fill(secs, |t, i| {
        let n = lp(&mut y, rnd(seed, i), 90.0 + h * 15.0);
        let main = (TAU * base * t).sin() * 0.05;
        let overtone = (TAU * (base * 1.5 + h * 0.7) * t).sin() * 0.02;
        (main + overtone + n * 0.08) * loop_edge(t, secs)
    })
}

// 냉장고 소리 변주(5초 루프). 변주 0~2는 모터 음 높이와 압축기 켜짐 리듬이 다르다.
pub fn fridge_hum(variant: u8) -> Vec<f32> {
    let secs: f32 = 5.0;
    let v = (variant % 3) as f32;
    let hz = 50.0 + v * 3.0;
    let cycle = 0.15 + 0.05 * v;
    fill(secs, |t, _| {
        let motor = (TAU * hz * t).sin() * 0.05 + (TAU * hz * 2.0 * t).sin() * 0.015;
        let swell = 0.6 + 0.4 * (TAU * cycle * t).sin();
        motor * swell * loop_edge(t, secs)
    })
}

// 욕실 타일 발소리(0.5초): 짧은 찰박 뒤에 타일 벽에서 세 번 되돌아오는 반향
pub fn footstep_bath(seed: u32) -> Vec<f32> {
    let secs: f32 = 0.5;
    fill(secs, |t, _| {
        let hit = burst(t, seed, 60.0) * 0.4
            + burst(t - 0.018, seed + 1, 70.0) * 0.25
            + burst(t - 0.041, seed + 2, 90.0) * 0.15
            + burst(t - 0.07, seed + 3, 120.0) * 0.08;
        hit * attack(t, 0.001)
    })
}

// 침실 카펫 발소리(0.3초): 저역 잡음이 부드럽게 눌린다. 고역이 거의 없다.
pub fn footstep_carpet(seed: u32) -> Vec<f32> {
    let secs: f32 = 0.3;
    let mut y = 0.0;
    fill(secs, |t, i| {
        let n = lp(&mut y, rnd(seed, i), 400.0) * 0.3 * (-t * 25.0).exp() * attack(t, 0.01);
        let body = (TAU * 45.0 * t).sin() * 0.12 * (-t * 20.0).exp();
        n + body
    })
}

// 주방 장판 발소리(0.45초): 바닥에 붙었다 떨어지는 끈적한 뒤끝(주파수가 내려가는 소리)
pub fn footstep_kitchen(seed: u32) -> Vec<f32> {
    let secs: f32 = 0.45;
    let mut y = 0.0;
    fill(secs, |t, i| {
        let n = lp(&mut y, rnd(seed, i), 900.0) * 0.2 * (-t * 18.0).exp();
        // 위상 식 90t - 40t^2 의 순간 주파수는 90 - 80t 로 내려간다
        let squelch = (TAU * (90.0 * t - 40.0 * t * t)).sin() * 0.15 * (-t * 12.0).exp();
        (n + squelch) * attack(t, 0.003)
    })
}

// 수도꼭지 똑똑(1.4초): 물방울 두 번. 두 번째가 첫 번째보다 조금 낮고 약하다.
pub fn tap_drip(seed: u32) -> Vec<f32> {
    let secs: f32 = 1.4;
    let _ = seed;
    fill(secs, |t, _| drop_ping(t, 820.0) * 0.35 + drop_ping(t - 0.55, 760.0) * 0.3)
}

// 배수구 꼬르륵(1.8초): 낮은 소리가 점점 올라가며 공기방울이 터진다
pub fn drain_gurgle(seed: u32) -> Vec<f32> {
    let secs: f32 = 1.8;
    let mut y = 0.0;
    fill(secs, |t, i| {
        // 위상 식 120t + 70t^2/1.8 의 순간 주파수는 120 + 140t/1.8 로 올라간다
        let sweep = (TAU * (120.0 * t + 70.0 * t * t / secs)).sin() * 0.25;
        let bubble = 0.5 + 0.5 * (TAU * 9.0 * t).sin();
        let bub = lp(&mut y, rnd(seed, i), 700.0) * 0.04;
        let end = ((secs - t) / 0.2).clamp(0.0, 1.0);
        (sweep * bubble + bub) * attack(t, 0.05) * end
    })
}

// 물이 신문지에 스미는 소리(2.2초): 느리게 퍼지는 쉿 잡음과 종이가 젖으며 나는 작은 탁탁
pub fn paper_soak(seed: u32) -> Vec<f32> {
    let secs: f32 = 2.2;
    let mut y = 0.0;
    fill(secs, |t, i| {
        let hiss = lp(&mut y, rnd(seed, i), 1500.0) * 0.2 * attack(t, 0.4) * ((secs - t) / 0.6).clamp(0.0, 1.0);
        let c = rnd(seed ^ 0x51, (t * RATE_F / 40.0) as usize);
        let crack = if c > 0.93 { 0.08 * c } else { 0.0 };
        hiss + crack
    })
}

// 물컵에 물이 떨어지는 소리(1.0초): 맑은 유리 울림 두 개와 튀김 잡음
pub fn cup_drop(seed: u32) -> Vec<f32> {
    let secs: f32 = 1.0;
    fill(secs, |t, _| {
        let splash = burst(t, seed, 400.0) * 0.2;
        let glass = ring(t, 2100.0, 9.0) * 0.25 + ring(t - 0.12, 2600.0, 11.0) * 0.12;
        let body = ring(t, 1400.0, 14.0) * 0.1;
        splash + glass + body
    })
}

// 물 위를 걷는 소리(0.7초): 첨벙 한 번, 그 뒤 물결이 두 번 퍼진다
pub fn walk_on_water(seed: u32) -> Vec<f32> {
    let secs: f32 = 0.7;
    fill(secs, |t, _| {
        let splash = burst(t, seed, 30.0) * 0.3 * attack(t, 0.003);
        let ripple = ring(t, 240.0, 6.0) * 0.12 + ring(t - 0.15, 300.0, 5.0) * 0.08;
        splash + ripple
    })
}

// 물이 가득 찬 방의 먹먹함(6초 루프): 아주 낮게 눌린 잡음과 느린 저음 맥박
pub fn flooded_muffle(seed: u32) -> Vec<f32> {
    let secs: f32 = 6.0;
    let mut y = 0.0;
    fill(secs, |t, i| {
        let n = lp(&mut y, rnd(seed, i), 180.0) * 0.25;
        let pulse = (TAU * 48.0 * t).sin() * 0.05 * (0.5 + 0.5 * (TAU * 0.5 * t).sin());
        (n + pulse) * loop_edge(t, secs)
    })
}

// 머리카락 스치는 소리(0.7초): 아주 얇은 고역 잡음이 바스락 하고 사라진다
pub fn hair_rustle(seed: u32) -> Vec<f32> {
    let secs: f32 = 0.7;
    let mut y = 0.0;
    fill(secs, |t, i| {
        let n = hp(&mut y, rnd(seed, i), 4000.0);
        n * 0.12 * attack(t, 0.02) * (-t * 6.0).exp()
    })
}

// 천 스치는 소리(0.9초): 중간 대역 잡음이 크게 올랐다가 내려간다
pub fn cloth_rustle(seed: u32) -> Vec<f32> {
    let secs: f32 = 0.9;
    let mut y1 = 0.0;
    let mut y2 = 0.0;
    fill(secs, |t, i| {
        let n = lp(&mut y1, rnd(seed, i), 2500.0);
        let band = hp(&mut y2, n, 300.0);
        band * 0.35 * (PI * t / secs).sin()
    })
}

// 폰 진동 변주(0.35초). 변주 0~2는 울림 높이가 다르다(170, 190, 215Hz).
pub fn phone_vibrate_variant(variant: u8) -> Vec<f32> {
    let secs: f32 = 0.35;
    let hz = [170.0_f32, 190.0, 215.0][(variant % 3) as usize];
    fill(secs, |t, _| {
        let env = attack(t, 0.01) * ((secs - t) / 0.03).clamp(0.0, 1.0);
        ((TAU * hz * t).sin() * 0.25 + (TAU * hz * 2.0 * t).sin() * 0.05) * env
    })
}

// 키보드 소리 변주(0.08초). 변주 0~3은 찰칵의 높이와 잔향이 다르다.
pub fn key_click(variant: u8) -> Vec<f32> {
    let secs: f32 = 0.08;
    let v = (variant % 4) as f32;
    let hz = 260.0 + 40.0 * (v % 3.0);
    let decay = 60.0 + 15.0 * v;
    let mut y = 0.0;
    fill(secs, |t, i| {
        let n = hp(&mut y, rnd(seed_of(variant), i), 1500.0) * 0.3 * (-t * decay).exp();
        let body = (TAU * hz * t).sin() * 0.15 * (-t * 50.0).exp();
        n + body
    })
}

// 키 소리 씨앗: 변주마다 다른 잡음을 쓴다
fn seed_of(variant: u8) -> u32 {
    0x4B45_0000 + variant as u32
}

// 승강기 기계음(4초 루프): 낮은 구동음, 6Hz 맥동, 케이블이 끌리는 잡음
pub fn elevator_machine(seed: u32) -> Vec<f32> {
    let secs: f32 = 4.0;
    let mut y = 0.0;
    fill(secs, |t, i| {
        let rumble = (TAU * 60.0 * t).sin() * 0.08;
        let pulse = (TAU * 6.0 * t).sin() * 0.04 * (0.5 + 0.5 * (TAU * 0.25 * t).sin());
        let cable = hp(&mut y, rnd(seed, i), 2000.0) * 0.01 * (0.5 + 0.5 * (TAU * 0.5 * t).sin());
        (rumble + pulse + cable) * loop_edge(t, secs)
    })
}

// 승강기 도착 종(1.6초): 880Hz 다음 660Hz. 두 번째 음이 조금 늦게 난다.
pub fn elevator_chime() -> Vec<f32> {
    let secs: f32 = 1.6;
    fill(secs, |t, _| ring(t, 880.0, 3.0) * 0.25 + ring(t - 0.35, 660.0, 3.0) * 0.2)
}

// 엘리베이터 홀 공간음(7초 루프): 넓은 방의 낮은 잡음과 형광등 웅웅 소리
pub fn elevator_hall(seed: u32) -> Vec<f32> {
    let secs: f32 = 7.0;
    let mut y = 0.0;
    fill(secs, |t, i| {
        let air = lp(&mut y, rnd(seed, i), 250.0) * 0.06;
        let fluor = (TAU * 110.0 * t).sin() * 0.02;
        (air + fluor) * loop_edge(t, secs)
    })
}

// 계단 반향(2.0초): 발소리 세 번이 콘크리트 계단 벽에 부딪혀 돌아온다
pub fn stair_echo(seed: u32) -> Vec<f32> {
    let secs: f32 = 2.0;
    fill(secs, |t, _| {
        step_tap(t, seed) + step_tap(t - 0.52, seed + 4) * 0.8 + step_tap(t - 1.0, seed + 8) * 0.6
    })
}

// 보일러실 압력 쉬익(3.2초 루프): 고역 잡음이 천천히 세졌다 약해지고, 1.4초에 밸브가 한 번 튄다
pub fn boiler_hiss(seed: u32) -> Vec<f32> {
    let secs: f32 = 3.2;
    let mut y = 0.0;
    fill(secs, |t, i| {
        let hiss = hp(&mut y, rnd(seed, i), 1200.0) * 0.12 * (0.7 + 0.3 * (TAU * 0.8 * t).sin());
        let valve = ring(t - 1.4, 1300.0, 25.0) * 0.1;
        (hiss + valve) * loop_edge(t, secs)
    })
}

// 파이프 울림(2.0초): 쇠 파이프를 한 번 두드린 뒤 140Hz와 210Hz가 남는다
pub fn pipe_ring(seed: u32) -> Vec<f32> {
    let secs: f32 = 2.0;
    let hz = 140.0 * (1.0 + 0.005 * rnd(seed, 0));
    fill(secs, |t, _| {
        (TAU * hz * t).sin() * 0.15 * (-t * 2.0).exp() + (TAU * 210.0 * t).sin() * 0.06 * (-t * 2.5).exp()
    }
    )
}

// 옥상 바람(10초 루프): 저역 잡음이 느리게 밀려왔다 간다. 바람이 세지는 주기는 0.1Hz다.
pub fn rooftop_wind(seed: u32) -> Vec<f32> {
    let secs: f32 = 10.0;
    let mut y1 = 0.0;
    let mut y2 = 0.0;
    fill(secs, |t, i| {
        let gust = 0.5 + 0.5 * (TAU * 0.1 * t + 1.3 * (TAU * 0.03 * t).sin()).sin();
        let body = lp(&mut y1, rnd(seed, i), 500.0) * 0.25 * gust;
        let low = lp(&mut y2, rnd(seed ^ 0x77, i), 120.0) * 0.2;
        (body + low) * loop_edge(t, secs)
    })
}

// 멀리 도시 소리(10초 루프): 아주 낮은 웅성거림. 6초쯤 희미한 경적이 2.5초 들린다.
pub fn distant_city(seed: u32) -> Vec<f32> {
    let secs: f32 = 10.0;
    let mut y = 0.0;
    fill(secs, |t, i| {
        let murmur = lp(&mut y, rnd(seed, i), 300.0) * 0.10;
        let h = t - 6.0;
        let horn = if (0.0..2.5).contains(&h) {
            (TAU * 330.0 * t).sin() * 0.008 * attack(h, 0.5) * ((2.5 - h) / 0.5).clamp(0.0, 1.0)
        } else {
            0.0
        };
        (murmur + horn) * loop_edge(t, secs)
    })
}

// 라디오 잡음(3초): 고역 잡음 위에 1000Hz 근처 약한 사인 신호음과 주파수 스윕. 말이나 숫자를 흉내 내지 않는다.
pub fn radio_static(seed: u32) -> Vec<f32> {
    let secs: f32 = 3.0;
    let mut y = 0.0;
    fill(secs, |t, i| {
        let hiss = hp(&mut y, rnd(seed, i), 2000.0) * 0.10;
        // 순간 주파수 400 + 2000t/3 Hz 로 올라가는 스윕(위상 식 400t + 1000t^2/3)
        let sweep = (TAU * (400.0 * t + 1000.0 * t * t / secs)).sin() * 0.03;
        let carrier = (TAU * 1000.0 * t).sin() * 0.02 * (0.5 + 0.5 * (TAU * 0.7 * t).sin());
        (hiss + sweep + carrier) * attack(t, 0.1) * ((secs - t) / 0.1).clamp(0.0, 1.0)
    })
}

// 라디오 딱딱 잡음(1.0초): 튀는 잡음 소리. 간격은 샘플 번호 해시로 정해 규칙적인 리듬이 생기지 않게 한다.
pub fn radio_crackle(seed: u32) -> Vec<f32> {
    let secs: f32 = 1.0;
    fill(secs, |_t, i| {
        // 샘플 64개마다 한 번씩 튈 기회가 있고, 씨앗 난수가 큰 경우에만 튄다
        let block = (i / 64) as usize;
        let c = rnd(seed, block);
        if c > 0.97 {
            rnd(seed ^ 0x5A5A, i) * 0.25
        } else {
            0.0
        }
    })
}

// 시계 초침(10초 루프): 집마다 한 박자 주기가 다르다(1.0000초에서 집 번호당 0.0004초씩 늘어남)
pub fn clock_loop(house: u8) -> Vec<f32> {
    let secs: f32 = 10.0;
    let period = 1.0 + 0.0004 * house_index(house);
    let seed = 300 + house as u32;
    fill(secs, |t, _| {
        let d = t - period * (t / period).floor();
        (TAU * 2600.0 * d).sin() * 0.2 * (-d * 300.0).exp() + burst(d, seed, 500.0) * 0.1
    })
}

// 긴장도 1 드론(8초 루프): 41.25Hz와 61.875Hz(완전 5도). 둘 다 8초에 정수 번 돌아 끊김이 없다.
pub fn drone_low() -> Vec<f32> {
    let secs: f32 = 8.0;
    fill(secs, |t, _| {
        ((TAU * 41.25 * t).sin() + (TAU * 61.875 * t).sin() * 0.6) * 0.08 * loop_edge(t, secs)
    })
}

// 긴장도 2 드론(8초 루프): 56.25Hz, 59.375Hz, 84.375Hz. 8초에 모두 정수 번 돈다.
pub fn drone_mid() -> Vec<f32> {
    let secs: f32 = 8.0;
    fill(secs, |t, _| {
        let a = (TAU * 56.25 * t).sin();
        let b = (TAU * 59.375 * t).sin() * 0.7;
        let c = (TAU * 84.375 * t).sin() * 0.4;
        (a + b + c) * 0.06 * loop_edge(t, secs)
    })
}

// 이상 현상 불협 텍스처(8초 루프): 55Hz 와 57.5Hz 가 맞지 않게 떨리고 62.5Hz 가 얹힌다. 모두 8초에 정수 번 돈다.
pub fn drone_dissonant() -> Vec<f32> {
    let secs: f32 = 8.0;
    fill(secs, |t, _| {
        let a = (TAU * 55.0 * t).sin();
        let b = (TAU * 57.5 * t).sin();
        let c = (TAU * 62.5 * t).sin() * 0.5;
        (a + b + c) * 0.05 * loop_edge(t, secs)
    })
}

// 무음 직전 사라지는 톤(6초, 루프 아님): 50Hz가 점점 작아지다 0이 된다
pub fn fade_tone() -> Vec<f32> {
    let secs: f32 = 6.0;
    fill(secs, |t, _| {
        let k = (1.0 - t / secs).max(0.0);
        (TAU * 50.0 * t).sin() * 0.1 * k * k * attack(t, 1.0)
    })
}

// 샘플의 가장 큰 절댓값(클리핑 검사용)
pub fn peak(v: &[f32]) -> f32 {
    v.iter().fold(0.0_f32, |m, s| m.max(s.abs()))
}

#[cfg(test)]
#[path = "tests_sfxgen3.rs"]
mod tests;
