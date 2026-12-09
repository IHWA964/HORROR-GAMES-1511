// 와이어링 테스트(wire_visuals): 가장자리 계산, 쏟은 자리 번짐, 5호 입장 문구 키.
use crate::visual_fx as vf;

#[test]
fn edge_is_zero_in_center_and_full_at_border() {
    assert_eq!(vf::edge_of_view(0.0, 0.5), 0.0);
    assert!((vf::edge_of_view(0.5, 0.5) - 1.0).abs() < 1e-6);
}

#[test]
fn spill_bleed_starts_at_zero_and_grows() {
    assert_eq!(vf::water_bleed(0.0), 0.0);
    assert!(vf::water_bleed(1.0) > vf::water_bleed(0.5));
}

#[test]
fn house5_entry_key_in_both_languages() {
    let en = include_str!("../data/lang/en_wire_visuals_add.txt");
    let ko = include_str!("../data/lang/ko_wire_visuals_add.txt");
    assert!(en.contains(&format!("msg.client.house{}.1=", 5)));
    assert!(ko.contains(&format!("msg.client.house{}.1=", 5)));
}
