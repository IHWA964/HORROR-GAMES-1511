// v12 단위 테스트: 이름으로 된 소리(named_samples)의 길이, 클리핑, 결정성, 거리 감쇠, 패닝.
// 오디오 장치 없이 돈다.
use crate::audio::sfxgen2::{pan_gains, peak};
use crate::audio::spatial::{dist_db, named_samples};

const NAMES: [&str; 14] = [
    "paper_soak",
    "hair_rustle",
    "cloth_rustle",
    "key_click",
    "phone_vibrate",
    "stair_echo",
    "pipe_ring",
    "radio_static",
    "radio_crackle",
    "drain_gurgle",
    "walk_on_water",
    "elevator_chime",
    "fade_tone",
    "drone_dissonant",
];

#[test]
fn every_named_sound_exists_and_is_not_empty() {
    for n in NAMES {
        let s = named_samples(n, 1).unwrap_or_else(|| panic!("missing {n}"));
        assert!(!s.is_empty(), "{n} is empty");
    }
    assert!(named_samples("no_such_sound", 1).is_none());
}

#[test]
fn named_sounds_do_not_clip() {
    for n in NAMES {
        for h in 1..=5u8 {
            let s = named_samples(n, h).unwrap();
            assert!(peak(&s) <= 1.0, "{n} house {h} clips: {}", peak(&s));
        }
    }
}

#[test]
fn named_sounds_are_deterministic() {
    for n in NAMES {
        assert_eq!(named_samples(n, 3), named_samples(n, 3), "{n} differs between runs");
    }
}

#[test]
fn key_click_variants_differ() {
    let a = named_samples("key_click", 0).unwrap();
    let b = named_samples("key_click", 1).unwrap();
    assert_ne!(a, b);
}

#[test]
fn distance_attenuation_is_zero_at_zero_and_falls() {
    assert!(dist_db(0.0).abs() < 1e-6);
    let near = dist_db(1.0);
    let far = dist_db(4.0);
    assert!(near < 0.0 && far < near, "near {near} far {far}");
    assert!(dist_db(-3.0).abs() < 1e-6, "negative distance must act as 0");
}

#[test]
fn pan_is_centered_and_sides_are_one_sided() {
    let (l, r) = pan_gains(0.0);
    assert!((l - r).abs() < 1e-5, "center must be balanced");
    let (l2, r2) = pan_gains(-1.0);
    assert!(l2 > 0.99 && r2.abs() < 1e-5, "left end {l2} {r2}");
    let (l3, r3) = pan_gains(1.0);
    assert!(r3 > 0.99 && l3.abs() < 1e-5, "right end {l3} {r3}");
}
