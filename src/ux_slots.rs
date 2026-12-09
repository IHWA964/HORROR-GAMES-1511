// 세이브 슬롯 3개. 슬롯마다 파일 이름 앞부분(접두)만 다르다.
// save.rs는 고치지 않는다. 호출하는 쪽이 save::PATH 대신 slot_path(번호)를 넘기는 방식이다(hooks_menus_ux.md 참고).
// 슬롯 0은 기존 save.txt를 그대로 쓴다. 그래서 예전 저장이 첫 슬롯에 그대로 남는다.
pub const SLOT_COUNT: usize = 3;

// 슬롯 번호(0~2)의 세이브 파일 이름
pub fn slot_path(slot: usize) -> String {
    if slot == 0 {
        "save.txt".to_string()
    } else {
        format!("save_slot{}.txt", slot + 1)
    }
}

// 슬롯의 임시 파일 이름(save::write가 쓰는 규칙과 같다: 이름 뒤에 .tmp)
pub fn slot_tmp(slot: usize) -> String {
    format!("{}.tmp", slot_path(slot))
}

// 슬롯에 저장이 있는지
pub fn slot_exists(slot: usize) -> bool {
    std::path::Path::new(&slot_path(slot)).exists()
}

// 슬롯 줄 번호에서 쓰는 상태: 0~2는 슬롯, 3은 뒤로
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SlotOut {
    Stay,
    Pick(usize), // 고른 슬롯 번호
    Back,
}

// 슬롯 줄 입력. 빈 슬롯은 이어하기에서 못 고르게 enabled로 막는다.
// save_mode가 true면 빈 슬롯도 고를 수 있다(일시정지에서 저장할 때).
pub fn enabled_for(save_mode: bool) -> [bool; SLOT_COUNT + 1] {
    let mut e = [true; SLOT_COUNT + 1];
    if !save_mode {
        for (i, slot) in e.iter_mut().enumerate().take(SLOT_COUNT) {
            *slot = slot_exists(i);
        }
    }
    e
}

// 슬롯 파일 이름 검사(테스트용): 서로 같은 이름이 없어야 한다.
pub fn names_unique() -> bool {
    let mut seen = std::collections::HashSet::new();
    (0..SLOT_COUNT).all(|i| seen.insert(slot_path(i)))
}
