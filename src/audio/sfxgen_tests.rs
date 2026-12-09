// 단위 테스트 조각. 오디오 장치 없이 돌아간다(StaticSoundData는 메모리에서만 만든다).
// 붙이는 법: src/audio/sfxgen.rs 맨 아래에 아래 세 줄을 넣고, 이 파일을 src/audio/sfxgen_tests.rs 로 복사한다.
//   #[cfg(test)]
//   #[path = "sfxgen_tests.rs"]
//   mod tests;
// 실행: cargo test sfxgen
use super::*;

// 가장 큰 절댓값
fn peak(v: &[f32]) -> f32 {
    v.iter().fold(0.0f32, |m, s| m.max(s.abs()))
}

// 모든 효과음 목록(변형 포함)
fn every_sound() -> Vec<(&'static str, Vec<f32>)> {
    vec![
        ("footstep wood", footstep(Surface::Wood, 3)),
        ("footstep mat", footstep(Surface::Mat, 3)),
        ("footstep concrete v0", footstep(Surface::Concrete, 0)),
        ("footstep concrete v3", footstep(Surface::Concrete, 3)),
        ("door heavy open", door(true, true, 1)),
        ("door heavy close", door(true, false, 1)),
        ("door light open", door(false, true, 1)),
        ("door light close", door(false, false, 1)),
        ("water drop v0", water_drop(0, 1)),
        ("water drop v1", water_drop(1, 1)),
        ("water drop v2", water_drop(2, 1)),
        ("water near", water_near(1)),
        ("shutter", shutter(1)),
        ("vibrate", vibrate()),
        ("notify", notify()),
        ("paper crumple", paper_crumple(1)),
        ("wipe loop", wipe_loop(1)),
        ("bathroom knock", bathroom_knock(1)),
        ("tv static loop", tv_static_loop(1)),
        ("fluorescent flicker", fluorescent_flicker(1)),
        ("stinger low", stinger_low(1)),
        ("stinger high", stinger_high(1)),
        ("distant door", distant_door(1)),
    ]
}

#[test]
fn sample_counts_match_seconds() {
    assert_eq!(count(1.0), 44100);
    assert_eq!(count(0.5), 22050);
    assert_eq!(footstep(Surface::Wood, 1).len(), count(0.32));
    assert_eq!(door(true, true, 1).len(), count(1.2));
    assert_eq!(door(false, false, 1).len(), count(0.7));
    assert_eq!(water_drop(0, 1).len(), count(0.5));
    assert_eq!(water_near(1).len(), count(2.0));
    assert_eq!(shutter(1).len(), count(0.16));
    assert_eq!(vibrate().len(), count(0.6));
    assert_eq!(notify().len(), count(0.5));
    assert_eq!(paper_crumple(1).len(), count(0.9));
    assert_eq!(wipe_loop(1).len(), count(2.0));
    assert_eq!(bathroom_knock(1).len(), count(1.0));
    assert_eq!(tv_static_loop(1).len(), count(3.0));
    assert_eq!(fluorescent_flicker(1).len(), count(0.8));
    assert_eq!(stinger_low(1).len(), count(0.8));
    assert_eq!(stinger_high(1).len(), count(0.9));
    // 멀리서 문: 앞 0.3초 빈 시간 + 복도 문 1.2초
    assert_eq!(distant_door(1).len(), count(0.3) + count(1.2));
}

#[test]
fn no_clipping_and_all_finite() {
    for (name, v) in every_sound() {
        assert!(peak(&v) <= 1.0, "클리핑: {name} 피크 {}", peak(&v));
        assert!(v.iter().all(|s| s.is_finite()), "NaN/무한대: {name}");
    }
}

#[test]
fn same_input_same_sound() {
    assert_eq!(footstep(Surface::Concrete, 5), footstep(Surface::Concrete, 5));
    assert_eq!(water_drop(1, 2), water_drop(1, 2));
    assert_eq!(wipe_loop(4), wipe_loop(4));
}

#[test]
fn footsteps_differ_per_step() {
    assert_ne!(footstep(Surface::Concrete, 5), footstep(Surface::Concrete, 6));
    assert_ne!(footstep(Surface::Wood, 0), footstep(Surface::Mat, 0));
}

#[test]
fn loops_start_and_end_quiet() {
    for v in [wipe_loop(1), tv_static_loop(1), water_near(1)] {
        assert!(v[0].abs() < 1e-3, "루프 시작 끊김");
        assert!(v[v.len() - 1].abs() < 1e-3, "루프 끝 끊김");
    }
}

#[test]
fn door_open_and_close_differ() {
    assert_ne!(door(true, true, 1), door(true, false, 1));
    assert_ne!(door(false, true, 1), door(true, true, 1));
}

#[test]
fn fade_curve_bounds_and_order() {
    assert!((fade_gain(0.0) - 1.0).abs() < 1e-6);
    assert!(fade_gain(1.0).abs() < 1e-6);
    assert!(fade_gain(0.5) > fade_gain(0.8));
    assert!((fade_gain(-1.0) - 1.0).abs() < 1e-6); // 범위 밖은 자른다
}

#[test]
fn to_sound_clamps_and_keeps_length() {
    let s = to_sound(vec![2.0, -2.0, 0.5]);
    assert_eq!(s.frames.len(), 3);
    assert_eq!(s.sample_rate, RATE);
    assert!((s.frames[0].left - 1.0).abs() < 1e-6);
    assert!((s.frames[1].left + 1.0).abs() < 1e-6);
}
