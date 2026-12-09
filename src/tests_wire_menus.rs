// [menus_ux] 연결 테스트: 슬롯 0은 예전 save.txt, 기본 키와 기본 설정은 예전 동작과 같다.
use crate::keymap::{self, Action};
use crate::ux_options;
use crate::ux_slots;

#[test]
fn slot0_is_old_save_file() {
    assert_eq!(ux_slots::slot_path(0), "save.txt");
}

#[test]
fn default_keys_match_old_bindings() {
    let km = keymap::defaults();
    assert_eq!(km.names[Action::Flashlight as usize], "F");
    assert_eq!(km.names[Action::Phone as usize], "TAB");
    assert_eq!(km.names[Action::Interact as usize], "E");
    assert_eq!(km.names[Action::Skip as usize], "SPACE");
}

#[test]
fn loud_limit_is_off_by_default() {
    assert!(!ux_options::defaults().loud_limit);
}
