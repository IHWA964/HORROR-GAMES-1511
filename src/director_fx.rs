// 연출 동작을 실제 소리와 그리기로 잇는 곳.
// game.rs가 director에서 받은 Action을 여기 함수들로 넘긴다. 문구 키는 여기서 쓰지 않는다.
use std::f32::consts::TAU;

use raylib::prelude::*;

use crate::access::Access;
use crate::audio::spatial::Audio;
use crate::audio::sfxgen::Surface;
use crate::camera_shake::Shake;
use crate::director::ScreenFx;

pub const FX_SECS: f32 = 0.4; // 화면 효과 지속 시간(초)
const FLASH_ALPHA: f32 = 90.0; // 번쩍임 최대 투명도(0~255)
const VIGNETTE_ALPHA: f32 = 150.0; // 가장자리 어둠 최대 투명도
const SHAKE_YAW: f32 = 0.012; // 흔들림 좌우 최대 각(rad). 작게 둔다
const SHAKE_HZ: f32 = 22.0; // 흔들림 떨림 속도

// 무음 연출이 끝난 뒤 쉬는 시간. 정산 전은 3초, 정산 뒤는 8초(설계 3장: 6~10초).
pub const SILENCE_HOLD_NORMAL: f32 = 3.0;
pub const SILENCE_HOLD_PAID: f32 = 8.0;

// director의 소리 이름 전부. 여기 없는 이름은 play_sfx가 조용히 넘긴다.
// 테스트(tests_wiring.rs)가 SFX_NAMES와 이 목록이 같은지 확인한다.
#[cfg_attr(not(test), allow(dead_code))] // 테스트(wiring)에서만 쓴다
pub const MAPPED_SFX: [&str; 15] = [
    "paper_soak",
    "drain_gurgle",
    "stair_echo",
    "radio_static",
    "pipe_ring",
    "walk_on_water",
    "room_hum_lower",
    "hall_hum",
    "pulse_low",
    "drip_far",
    "knock_far",
    "hair_rustle",
    "silence_cut",
    "door_far",
    "tv_far",
];

// 연출 소리 이름을 소리 함수에 붙인다.
// room_hum_lower: 룸톤을 5% 낮춘다. hall_hum: 복도 웅웅. silence_cut: 소리가 빠졌다 돌아온다.
// pulse_low: 낮은 진동. drip_far: 물컵 근처 물소리. knock_far: 벽 똑똑. hair_rustle: 종이 구김 소리.
// door_far: 멀리서 문이 닫히는 소리.
pub fn play_sfx(a: &mut Audio, name: &str, paid: bool, extra_secs: f32) {
    match name {
        "room_hum_lower" => a.set_room_duck(0.95),
        "hall_hum" => a.play_hall_hum(),
        "silence_cut" => a.start_silence(silence_hold(paid) + extra_secs), // v9 ending: 루프 무음 연장
        "pulse_low" => a.play_vibrate(),
        "drip_far" => a.play_water_near(),
        "knock_far" => a.play_knock(),
        "hair_rustle" => a.play_crumple(),
        "door_far" => a.play_far_door(),
        "tv_far" => a.play_tv(),
        "cup_drop" => a.play_cup_drop(),
        "tap_drip" => a.play_tap_drip(),
        "elevator_bell" => a.play_elevator_bell(),
        "paper_soak" => a.play_named("paper_soak", -20.0),
        "cloth_rustle" => a.play_named("cloth_rustle", -22.0),
        "key_click" => a.play_named("key_click", -20.0),
        "stair_echo" => a.play_named("stair_echo", -16.0),
        "pipe_ring" => a.play_named("pipe_ring", -18.0),
        "radio_static" => a.play_named("radio_static", -26.0),
        "radio_crackle" => a.play_named("radio_crackle", -20.0),
        "drain_gurgle" => a.play_named("drain_gurgle", -16.0),
        "walk_on_water" => a.play_named("walk_on_water", -16.0),
        "phone_vibrate" => a.play_named("phone_vibrate", -14.0),
        "music_fade" => a.play_named("fade_tone", -20.0),
        "music_wrong" => a.play_named("drone_dissonant", -24.0),
        _ => {}
    }
}

// v10: 발밑 바닥 칸 종류. 0 기본, 1 욕실 타일, 2 침실 카펫, 3 주방 장판. 집 안 칸 좌표로 정한다.
// 집 n의 칸 x는 8(n-1)+1 ~ 8(n-1)+7 이다(house.txt). 욕실 x1~2 y1~2, 주방 x1~2 y4~6, 침실 x7.
pub fn ground_of(x: f32, z: f32) -> u8 {
    let Some(h) = crate::map::house_at_pos(x, z) else {
        return 0;
    };
    let Some((cx, cy)) = crate::map::cell_of(x, z) else {
        return 0;
    };
    let lx = cx.saturating_sub(8 * (h - 1));
    if lx <= 2 && cy <= 2 {
        1
    } else if lx == 7 {
        2
    } else if lx <= 2 && (4..=6).contains(&cy) {
        3
    } else {
        0
    }
}

// 무음이 완전히 머무는 시간. 정산 뒤에는 더 길게 한다.
pub fn silence_hold(paid: bool) -> f32 {
    if paid {
        SILENCE_HOLD_PAID
    } else {
        SILENCE_HOLD_NORMAL
    }
}

// 발소리 바닥 종류. 복도는 콘크리트, 집 안은 나무 바닥으로 둔다(기본값, 날 파일에 바닥 종류가 없다).
pub fn floor_of(in_house: bool) -> Surface {
    if in_house {
        Surface::Wood
    } else {
        Surface::Concrete
    }
}

// 화면 효과가 흔들림이면 카메라에 더할 흔들림 값. 그 밖에는 0.
pub fn shake_extra(fx: Option<(ScreenFx, f32)>, time: f32) -> Shake {
    match fx {
        Some((ScreenFx::Shake, left)) => {
            let a = (left / FX_SECS).clamp(0.0, 1.0);
            let w = (time * TAU * SHAKE_HZ).sin() * a;
            Shake {
                lift: 0.0,
                yaw: w * SHAKE_YAW,
                pitch: 0.0,
                roll: w * SHAKE_YAW * 0.5,
            }
        }
        _ => Shake::default(),
    }
}

// 번쩍임, 가장자리 어둠을 그린다(HUD 레이어, 창 해상도). 흔들림은 shake_extra가 맡는다.
// 접근성 옵션이 켜져 있으면 투명도를 절반으로 줄인다.
pub fn draw_screen(d: &mut RaylibDrawHandle<'_>, fx: Option<(ScreenFx, f32)>, sw: i32, sh: i32, acc: Access) {
    let Some((kind, left)) = fx else {
        return;
    };
    let a = (left / FX_SECS).clamp(0.0, 1.0) * acc.scare_scale();
    match kind {
        ScreenFx::Flash => {
            d.draw_rectangle(0, 0, sw, sh, Color::new(235, 235, 255, (FLASH_ALPHA * a) as u8));
        }
        ScreenFx::Vignette => {
            // 네 가장자리를 어둡게 칠한다. 가운데는 그대로 둔다.
            let t = sw / 7;
            let u = sh / 5;
            let c = Color::new(0, 0, 0, (VIGNETTE_ALPHA * a) as u8);
            d.draw_rectangle(0, 0, sw, u, c);
            d.draw_rectangle(0, sh - u, sw, u, c);
            d.draw_rectangle(0, 0, t, sh, c);
            d.draw_rectangle(sw - t, 0, t, sh, c);
        }
        ScreenFx::Shake => {}
    }
}
