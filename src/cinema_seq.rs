// v12_cinema: 연출 시퀀스 목록. 글은 컴파일할 때 넣고, 발동 연결은 LINKS(setpiece 형식 줄)가 맡는다.
// setpiece.rs 의 발동 이벤트(do=seq:이름)가 이 이름을 찾으면 여기 글로 시퀀스를 시작한다.
// 컴파일 확인 안 됨(이 환경에는 cargo가 없다). std 와 sequence, setpiece 모듈만 쓴다.

// 발동 연결 줄(setpiece 이벤트 형식). game.rs 가 세트피스 데이터 뒤에 이어 읽는다.
pub const LINKS: &str = include_str!("../data/director/events_cinema_seq.txt");

// 시퀀스 이름 목록(LINKS 의 do=seq: 이름과 같아야 한다)
pub const NAMES: [&str; 16] = [
    "cin_door_breath",
    "cin_hall_end_breath",
    "cin_cup_found",
    "cin_cup_freeze",
    "cin_mirror_fixed",
    "cin_phone_notify",
    "cin_day_turn_clock",
    "cin_lobby_elevator",
    "cin_basement_stairs",
    "cin_rooftop_wind",
    "cin_house5_enter",
    "cin_hall_end_loop",
    "cin_silence_end",
    "cin_ceiling_hold",
    "cin_loop_return",
    "cin_hair_floor",
];

// 이 이름이 연출 시퀀스인지
pub fn is_name(name: &str) -> bool {
    NAMES.contains(&name)
}

// 시퀀스 글. 모르는 이름이면 None.
pub fn text(name: &str) -> Option<&'static str> {
    match name {
        "cin_door_breath" => Some(include_str!("../data/sequences/cin_door_breath.txt")),
        "cin_hall_end_breath" => Some(include_str!("../data/sequences/cin_hall_end_breath.txt")),
        "cin_cup_found" => Some(include_str!("../data/sequences/cin_cup_found.txt")),
        "cin_cup_freeze" => Some(include_str!("../data/sequences/cin_cup_freeze.txt")),
        "cin_mirror_fixed" => Some(include_str!("../data/sequences/cin_mirror_fixed.txt")),
        "cin_phone_notify" => Some(include_str!("../data/sequences/cin_phone_notify.txt")),
        "cin_day_turn_clock" => Some(include_str!("../data/sequences/cin_day_turn_clock.txt")),
        "cin_lobby_elevator" => Some(include_str!("../data/sequences/cin_lobby_elevator.txt")),
        "cin_basement_stairs" => Some(include_str!("../data/sequences/cin_basement_stairs.txt")),
        "cin_rooftop_wind" => Some(include_str!("../data/sequences/cin_rooftop_wind.txt")),
        "cin_house5_enter" => Some(include_str!("../data/sequences/cin_house5_enter.txt")),
        "cin_hall_end_loop" => Some(include_str!("../data/sequences/cin_hall_end_loop.txt")),
        "cin_silence_end" => Some(include_str!("../data/sequences/cin_silence_end.txt")),
        "cin_ceiling_hold" => Some(include_str!("../data/sequences/cin_ceiling_hold.txt")),
        "cin_loop_return" => Some(include_str!("../data/sequences/cin_loop_return.txt")),
        "cin_hair_floor" => Some(include_str!("../data/sequences/cin_hair_floor.txt")),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_name_has_text_and_parses() {
        for name in NAMES.iter() {
            let t = text(name).expect("글 없음");
            let r = crate::sequence::parse(name, t);
            assert!(r.is_ok(), "시퀀스 오류 {}: {:?}", name, r.err());
        }
    }

    #[test]
    fn link_lines_load_and_name_known_sequences() {
        let (events, errs) = crate::setpiece::load_text(LINKS);
        assert!(errs.is_empty(), "발동 연결 오류: {:?}", errs);
        assert_eq!(events.len(), 19);
        for name in NAMES.iter() {
            assert!(LINKS.contains(&format!("do=seq:{}", name)), "연결 없음: {}", name);
        }
    }

    #[test]
    fn cinema_events_file_loads_without_errors() {
        let (evs, errs) = crate::director::load_text(include_str!("../data/director/events_cinema.txt"));
        assert!(errs.is_empty(), "events_cinema 오류: {:?}", errs);
        assert_eq!(evs.len(), 10);
    }
}
