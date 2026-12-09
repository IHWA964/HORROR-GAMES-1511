// sfxgen3.rs 단위 테스트 조각(audio_assets). 중첩 mod 안에 넣어 쓴다.
// 길이, 클리핑 없음, 같은 씨앗이면 같은 샘플, 드론 루프의 끝 맞춤을 확인한다.
use super::*;

#[test]
fn house_tones_have_length() {
    for h in 1..=5u8 {
        assert_eq!(room_tone(h).len(), sfxgen::count(8.0));
    }
}

#[test]
fn fridge_variants_have_length() {
    for v in 0..3u8 {
        assert_eq!(fridge_hum(v).len(), sfxgen::count(5.0));
    }
}

#[test]
fn short_sounds_have_length() {
    assert_eq!(footstep_bath(1).len(), sfxgen::count(0.5));
    assert_eq!(footstep_carpet(1).len(), sfxgen::count(0.3));
    assert_eq!(footstep_kitchen(1).len(), sfxgen::count(0.45));
    assert_eq!(tap_drip(1).len(), sfxgen::count(1.4));
    assert_eq!(drain_gurgle(1).len(), sfxgen::count(1.8));
    assert_eq!(paper_soak(1).len(), sfxgen::count(2.2));
    assert_eq!(cup_drop(1).len(), sfxgen::count(1.0));
    assert_eq!(walk_on_water(1).len(), sfxgen::count(0.7));
    assert_eq!(hair_rustle(1).len(), sfxgen::count(0.7));
    assert_eq!(cloth_rustle(1).len(), sfxgen::count(0.9));
    assert_eq!(key_click(1).len(), sfxgen::count(0.08));
    assert_eq!(phone_vibrate_variant(1).len(), sfxgen::count(0.35));
    assert_eq!(elevator_chime().len(), sfxgen::count(1.6));
    assert_eq!(stair_echo(1).len(), sfxgen::count(2.0));
    assert_eq!(pipe_ring(1).len(), sfxgen::count(2.0));
    assert_eq!(radio_static(1).len(), sfxgen::count(3.0));
    assert_eq!(radio_crackle(1).len(), sfxgen::count(1.0));
    assert_eq!(fade_tone().len(), sfxgen::count(6.0));
}

#[test]
fn loops_have_length() {
    assert_eq!(fridge_hum(0).len(), sfxgen::count(5.0));
    assert_eq!(flooded_muffle(1).len(), sfxgen::count(6.0));
    assert_eq!(elevator_machine(1).len(), sfxgen::count(4.0));
    assert_eq!(elevator_hall(1).len(), sfxgen::count(7.0));
    assert_eq!(boiler_hiss(1).len(), sfxgen::count(3.2));
    assert_eq!(rooftop_wind(1).len(), sfxgen::count(10.0));
    assert_eq!(distant_city(1).len(), sfxgen::count(10.0));
    assert_eq!(clock_loop(1).len(), sfxgen::count(10.0));
    assert_eq!(drone_low().len(), sfxgen::count(8.0));
    assert_eq!(drone_mid().len(), sfxgen::count(8.0));
    assert_eq!(drone_dissonant().len(), sfxgen::count(8.0));
}

#[test]
fn all_extra_sounds_do_not_clip() {
    let all = [
        room_tone(3),
        fridge_hum(1),
        footstep_bath(2),
        footstep_carpet(2),
        footstep_kitchen(2),
        tap_drip(2),
        drain_gurgle(2),
        paper_soak(2),
        cup_drop(2),
        walk_on_water(2),
        flooded_muffle(2),
        hair_rustle(2),
        cloth_rustle(2),
        phone_vibrate_variant(2),
        key_click(2),
        elevator_machine(2),
        elevator_chime(),
        elevator_hall(2),
        stair_echo(2),
        boiler_hiss(2),
        pipe_ring(2),
        rooftop_wind(2),
        distant_city(2),
        radio_static(2),
        radio_crackle(2),
        clock_loop(2),
        drone_low(),
        drone_mid(),
        drone_dissonant(),
        fade_tone(),
    ];
    for v in &all {
        assert!(peak(v) <= 1.0, "클리핑: {}", peak(v));
    }
}

#[test]
fn same_seed_same_samples() {
    assert_eq!(room_tone(2), room_tone(2));
    assert_eq!(footstep_bath(7), footstep_bath(7));
    assert_eq!(drain_gurgle(7), drain_gurgle(7));
    assert_eq!(radio_static(7), radio_static(7));
}

#[test]
fn houses_differ() {
    assert_ne!(room_tone(1), room_tone(2));
    assert_ne!(clock_loop(1), clock_loop(5));
    assert_ne!(fridge_hum(0), fridge_hum(1));
}

#[test]
fn quiet_sounds_stay_quiet() {
    assert!(peak(&room_tone(1)) < 0.2);
    assert!(peak(&radio_static(1)) < 0.2);
    assert!(peak(&fade_tone()) <= 0.1 + 1e-4);
}

#[test]
fn fade_tone_ends_silent() {
    let v = fade_tone();
    let tail = &v[v.len() - 100..];
    assert!(peak(tail) < 0.001);
}

#[test]
fn loop_edges_start_and_end_near_zero() {
    let v = drone_low();
    assert!(v[0].abs() < 1e-3);
    assert!(v[v.len() - 1].abs() < 1e-3);
}
