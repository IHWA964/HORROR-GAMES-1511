// 연출 조명·시각 장치 테스트 조각 (cargo test). 창과 소리 장치를 열지 않고 순수 계산만 확인한다.
// 컴파일 확인 안 됨. [실패 가능] 표시는 데이터 파일이 있어야 통과한다.

use crate::access::Access;
use crate::lighting_patterns as lp;
use crate::light_visual as lv;
use crate::postfx;
use crate::visual_fx as vf;

#[test]
fn pattern_text_parses_without_errors() {
    let text = "steady 0 1.0\nflick 2.0 1.0,0.3,1.0\n; 주석만 있는 줄\n\n";
    let (items, errors) = lp::parse(text);
    assert!(errors.is_empty());
    assert_eq!(items.len(), 2);
}

#[test]
fn pattern_values_are_clamped_to_range() {
    let (items, errors) = lp::parse("hot 1.0 0.2,9.0,-3.0");
    assert!(errors.is_empty());
    for v in &items[0].values {
        assert!(*v >= 0.0 && *v <= 1.5);
    }
}

#[test]
fn bad_pattern_lines_are_reported() {
    let (_, e1) = lp::parse("a 1.0");
    assert_eq!(e1.len(), 1);
    let (_, e2) = lp::parse("b x 1.0");
    assert_eq!(e2.len(), 1);
    let (_, e3) = lp::parse("c 999 1.0");
    assert_eq!(e3.len(), 1);
}

#[test]
fn unknown_pattern_name_is_rejected() {
    let (items, _) = lp::parse("steady 0 1.0");
    assert!(lp::value_at(&items, "nope", 0.0).is_none());
    assert!(lp::value_at(&items, "steady", 0.0).is_some());
}

#[test]
fn duplicate_pattern_name_is_rejected() {
    let (items, errors) = lp::parse("steady 0 1.0\nsteady 1.0 0.5");
    assert_eq!(items.len(), 1);
    assert_eq!(errors.len(), 1);
}

#[test]
fn pattern_sample_cycles_through_values() {
    let (items, _) = lp::parse("pair 2.0 1.0,0.0");
    let p = &items[0];
    assert_eq!(lp::sample(p, 0.0), 1.0);
    assert_eq!(lp::sample(p, 0.6), 0.0);
    assert_eq!(lp::sample(p, 1.0), 1.0);
}

#[test]
fn patterns_file_on_disk_parses() {
    // [실패 가능] 실행 위치가 프로젝트 루트여야 한다.
    let (items, errors) = lp::load(lp::PATTERN_PATH).expect("패턴 파일 읽기");
    assert!(errors.is_empty(), "{:?}", errors);
    assert!(!items.is_empty());
}

#[test]
fn tints_parse_and_default_to_white() {
    let (items, errors) = lv::parse_tints("house=1 rgb=ffd7a0\nhouse=9 rgb=000000\n");
    assert_eq!(items.len(), 1);
    assert_eq!(errors.len(), 1);
    assert_eq!(lv::tint_for(&items, 3), [1.0, 1.0, 1.0]);
    let warm = lv::tint_for(&items, 1);
    assert!(warm[2] < warm[0]);
}

#[test]
fn tint_multiplier_stays_in_range() {
    let c = lv::tint_mul([0.0, 0.5, 1.0]);
    for v in c {
        assert!(v >= 0.0 && v <= 1.5);
    }
}

#[test]
fn cut_dims_cells_in_order() {
    // 칸 1은 시작 직후, 칸 4는 구간 끝에 어두워진다.
    assert_eq!(lv::cut_dim(1, 0.0, 0.0, 4.0, 1, 4), lv::CUT_DIM);
    assert_eq!(lv::cut_dim(4, 1.0, 0.0, 4.0, 1, 4), 1.0);
    assert_eq!(lv::cut_dim(9, 10.0, 0.0, 4.0, 1, 4), 1.0);
}

#[test]
fn water_glint_only_near_water() {
    let water = [(5usize, 5usize)];
    assert_eq!(lv::water_glint(2, 2, &water, 1.0), 0.0);
    let g = lv::water_glint(6, 5, &water, 1.0);
    assert!(g >= 0.0 && g <= lv::GLINT_MAX);
}

#[test]
fn edge_shadow_range_and_scare_reduction() {
    let normal = Access::from_config(false, false);
    let reduced = Access::from_config(true, false);
    for i in 0..50 {
        let t = i as f32 * 0.37;
        let a = vf::edge_shadow_alpha(1.0, t, normal);
        assert!(a >= 0.0 && a <= vf::EDGE_SHADOW_MAX);
        let b = vf::edge_shadow_alpha(1.0, t, reduced);
        assert!(b <= a + 1e-6);
    }
}

#[test]
fn door_gap_closed_and_open_are_dark_free() {
    assert_eq!(vf::door_gap_dark(0.0), 0.0);
    assert_eq!(vf::door_gap_dark(0.5), 0.0);
    assert!(vf::door_gap_dark(0.1) > 0.0);
    assert!(vf::door_gap_dark(0.1) <= vf::DOOR_GAP_MAX);
}

#[test]
fn reflection_lag_is_tiny() {
    let lag = vf::reflect_lag_m(1.0, 3.0);
    assert!(lag >= 0.0 && lag <= vf::REFLECT_LAG_M);
    assert_eq!(vf::reflect_lag_m(0.0, 3.0), 0.0);
}

#[test]
fn water_bleed_grows_then_caps() {
    assert_eq!(vf::water_bleed(0.0), 0.0);
    assert!(vf::water_bleed(5.0) > 0.0);
    assert_eq!(vf::water_bleed(1.0e6), vf::BLEED_MAX);
}

#[test]
fn postfx_constants_in_range() {
    for v in [postfx::CHROMA, postfx::DARK_BLEED, postfx::DREAD_MAX] {
        assert!(v >= 0.0 && v <= 1.5);
    }
}
