// v11 소품 데이터 검사: 소품 줄이 모두 읽히는지, 집 소품이 벽 칸에 있지 않은지, 복도에 생활 소품만 있는지.
use crate::decor::parse;

const MAP_TEXT: &str = include_str!("../data/maps/house.txt");
const DATA_TEXT: &str = include_str!("../data/decor/rooms.txt");

#[test]
fn decor_every_item_line_parses() {
    let lines = DATA_TEXT
        .lines()
        .filter(|l| l.split(';').next().unwrap_or("").trim_start().starts_with("item "))
        .count();
    let d = parse(DATA_TEXT);
    assert_eq!(d.items.len(), lines, "알 수 없는 종류의 장식 줄이 있다");
}

#[test]
fn decor_v11_house_props_sit_on_floor_cells() {
    let rows: Vec<&str> = MAP_TEXT.lines().filter(|l| l.len() == 41 && !l.starts_with(';')).collect();
    assert_eq!(rows.len(), 12);
    let new_kinds = [
        "toilet", "basin", "washer", "rack", "towel", "bottle", "basket", "trash", "fridge", "cabinet", "powerstrip",
        "cable", "noodle", "mug", "newspaper", "calendar", "bookshelf", "remote", "parcel", "umbrella", "plant", "blind",
        "frame", "wardrobe",
    ];
    let d = parse(DATA_TEXT);
    for it in d.items.iter().filter(|i| i.house > 0) {
        let name = format!("{:?}", it.kind).to_lowercase();
        if !new_kinds.contains(&name.as_str()) {
            continue;
        }
        let cx = it.x.floor() as usize;
        let cy = it.y.floor() as usize;
        let ch = rows[cy].as_bytes()[cx] as char;
        assert_ne!(ch, '#', "소품이 벽 칸에 있다: {} at {}, {}", name, it.x, it.y);
    }
}

#[test]
fn decor_v11_hallway_has_only_life_props() {
    let allowed = [
        "shoes", "trash", "parcel", "umbrella", "skirting", "molding", "doorframe", "lamp", "plate", "notice",
        "mailbox", "extinguisher", "exitlight", "stain", "shoebox",
    ];
    let d = parse(DATA_TEXT);
    for it in d.items.iter().filter(|i| i.house == 0) {
        let name = format!("{:?}", it.kind).to_lowercase();
        assert!(allowed.contains(&name.as_str()), "복도에 허용되지 않은 소품: {}", name);
    }
}
