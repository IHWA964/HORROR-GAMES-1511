// sfxgen2.rs 단위 테스트: 길이, 클리핑 없음, 결정성, 패닝 값.
use super::*;

#[test]
fn pipe_length_matches() {
    assert_eq!(pipe_clank(1).len(), sfxgen::count(3.0));
}

#[test]
fn upstairs_length_matches() {
    assert_eq!(upstairs_step(2).len(), sfxgen::count(0.6));
}

#[test]
fn scrape_length_matches() {
    assert_eq!(wall_scrape(3).len(), sfxgen::count(2.5));
}

#[test]
fn breath_length_matches() {
    assert_eq!(breath(4).len(), sfxgen::count(2.4));
}

#[test]
fn tinnitus_length_matches() {
    assert_eq!(tinnitus(5).len(), sfxgen::count(4.0));
}

#[test]
fn drone_length_matches() {
    assert_eq!(drone_loop(6).len(), sfxgen::count(8.0));
}

#[test]
fn all_layers_do_not_clip() {
    let all = [
        pipe_clank(1),
        upstairs_step(2),
        wall_scrape(3),
        breath(4),
        tinnitus(5),
        drone_loop(6),
    ];
    for v in &all {
        assert!(peak(v) <= 1.0, "클리핑: {}", peak(v));
    }
}

#[test]
fn tinnitus_stays_very_quiet() {
    assert!(peak(&tinnitus(5)) < 0.05);
}

#[test]
fn same_seed_same_samples() {
    assert_eq!(pipe_clank(7), pipe_clank(7));
    assert_eq!(upstairs_step(7), upstairs_step(7));
    assert_eq!(wall_scrape(7), wall_scrape(7));
    assert_eq!(breath(7), breath(7));
    assert_eq!(drone_loop(7), drone_loop(7));
}

#[test]
fn different_seed_changes_noise() {
    assert_ne!(breath(1), breath(2));
    assert_ne!(wall_scrape(1), wall_scrape(2));
}

#[test]
fn pan_center_is_equal_power() {
    let (l, r) = pan_gains(0.0);
    assert!((l - r).abs() < 1e-5);
    assert!((l * l + r * r - 1.0).abs() < 1e-5);
}

#[test]
fn pan_edges_pick_one_side() {
    let (l, r) = pan_gains(-1.0);
    assert!((l - 1.0).abs() < 1e-5 && r.abs() < 1e-5);
    let (l2, r2) = pan_gains(1.0);
    assert!(l2.abs() < 1e-5 && (r2 - 1.0).abs() < 1e-5);
}
