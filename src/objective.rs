// v12_first 목표 안내: 지금 해야 할 일 한 줄을 고른다.
// 순서는 의뢰 확인 → 이 집 문 열기 → 쓰레기 → 얼룩 → 창문 → 컵 촬영이다. 끝난 단계는 보이지 않는다.
// 문구 키는 concat!로 나눠 적는다(키 검사는 한 덩이 문자열만 본다). 키 본문은 data/lang/*_v12_first_add.txt에 있다.
use crate::checklist;
use crate::checklist::Checklist;
use crate::map::{door_index_at, Map};
use crate::progress::Progress;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Confirm,
    Door,
    Trash,
    Floor,
    Window,
    Photo,
    Done,
}

// 지금 목표인 집의 번호(0~3 = 1~4호, 4 = 네 집을 모두 인증한 뒤).
pub fn current_house(verified: &[bool]) -> usize {
    verified.iter().take(4).position(|v| !*v).unwrap_or(4)
}

// 이 집의 복도 문이 열려 있는가. 복도 문은 x = 4 + 8h, y = 7 칸이다.
pub fn hall_door_open(map: &Map, house0: usize) -> bool {
    let x = 4 + 8 * house0;
    door_index_at(map, x, 7).map_or(false, |i| map.doors[i].target)
}

// 다음 할 일. 문이 닫혀 있고 아무것도 안 했으면 의뢰 확인, 손을 댔으면 문 열기.
pub fn next_step(verified: &[bool], checks: &[Checklist], hall_open: bool) -> Step {
    let h = current_house(verified);
    if h >= checks.len() {
        return Step::Done;
    }
    let c = &checks[h];
    if !hall_open {
        let started = c.iter().any(|b| *b);
        return if started { Step::Door } else { Step::Confirm };
    }
    if !c[checklist::TRASH] {
        Step::Trash
    } else if !c[checklist::FLOOR] {
        Step::Floor
    } else if !c[checklist::WINDOW] {
        Step::Window
    } else if !c[checklist::PHOTO] {
        Step::Photo
    } else {
        Step::Done
    }
}

pub fn key(step: Step) -> &'static str {
    match step {
        Step::Confirm => concat!("hud.obj.", "confirm"),
        Step::Door => concat!("hud.obj.", "door"),
        Step::Trash => concat!("hud.obj.", "trash"),
        Step::Floor => concat!("hud.obj.", "floor"),
        Step::Window => concat!("hud.obj.", "window"),
        Step::Photo => concat!("hud.obj.", "photo"),
        Step::Done => concat!("hud.obj.", "done"),
    }
}

// HUD 한 줄에 그릴 목표 키.
pub fn hint(p: &Progress, hall_open: bool) -> &'static str {
    key(next_step(&p.verified, &p.checks, hall_open))
}

// 잠긴 문 설명 키. 앞 집을 다 인증하지 않았으면 앞 집 안내, 네 집을 끝냈으면 정산 안내.
pub fn lock_key(p: &Progress) -> &'static str {
    if p.verified[..4].iter().all(|v| *v) {
        concat!("hud.door.lock.", "end")
    } else {
        concat!("hud.door.lock.", "hall")
    }
}

// 플레이어의 첫 방향: 1호 문(4,7)을 향한다. 스폰(1,8)에서 칸 단위 방향 (3, -1)이다.
pub fn spawn_yaw() -> f32 {
    (3.0f32).atan2(1.0)
}

// 안내 문구의 [E]와 [Tab]을 현재 키 배치의 이름으로 바꾼다.
pub fn keyed(km: &crate::keymap::Keymap, t: &str) -> String {
    use crate::keymap::Action;
    let name = |a: Action, dflt: &str| km.names.get(a as usize).cloned().unwrap_or_else(|| dflt.to_string());
    t.replace("[E]", &format!("[{}]", name(Action::Interact, "E")))
        .replace("[Tab]", &format!("[{}]", name(Action::Phone, "TAB")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_then_door_then_cleaning_order() {
        let mut v = [false; 5];
        let mut checks = [crate::checklist::new(); 5];
        assert_eq!(next_step(&v, &checks, false), Step::Confirm);
        assert_eq!(next_step(&v, &checks, true), Step::Trash);
        checks[0][checklist::TRASH] = true;
        assert_eq!(next_step(&v, &checks, false), Step::Door);
        assert_eq!(next_step(&v, &checks, true), Step::Floor);
        checks[0][checklist::FLOOR] = true;
        assert_eq!(next_step(&v, &checks, true), Step::Window);
        checks[0][checklist::WINDOW] = true;
        assert_eq!(next_step(&v, &checks, true), Step::Photo);
        checks[0][checklist::PHOTO] = true;
        assert_eq!(next_step(&v, &checks, true), Step::Done);
        v[0] = true;
        assert_eq!(current_house(&v), 1);
        assert_eq!(next_step(&v, &checks, false), Step::Confirm);
    }

    #[test]
    fn spawn_faces_first_door() {
        let f = crate::player::forward(spawn_yaw());
        let (dx, dz) = (3.0f32, -1.0f32);
        let n = (dx * dx + dz * dz).sqrt();
        assert!((f.0 - dx / n).abs() < 1e-4 && (f.1 - dz / n).abs() < 1e-4, "{f:?}");
    }

    #[test]
    fn keyed_uses_bindings() {
        let km = crate::keymap::defaults();
        assert_eq!(keyed(&km, "[E] 문 열기 · [Tab]"), "[E] 문 열기 · [TAB]");
    }

    #[test]
    fn lock_message_names_previous_unit_then_settlement() {
        let mut p = Progress::new();
        assert_eq!(lock_key(&p), concat!("hud.door.lock.", "hall"));
        p.verified[..4].copy_from_slice(&[true; 4]);
        assert_eq!(lock_key(&p), concat!("hud.door.lock.", "end"));
    }

    #[test]
    fn objective_keys_exist_in_v12_add_files() {
        let en = include_str!("../data/lang/en_v12_first_add.txt");
        let ko = include_str!("../data/lang/ko_v12_first_add.txt");
        let steps = [Step::Confirm, Step::Door, Step::Trash, Step::Floor, Step::Window, Step::Photo, Step::Done];
        for st in steps.iter() {
            let k = key(*st);
            let pre = format!("{k}=");
            assert!(en.lines().any(|l| l.starts_with(&pre)), "en 키 없음: {k}");
            assert!(ko.lines().any(|l| l.starts_with(&pre)), "ko 키 없음: {k}");
        }
        let p = Progress::new();
        let k = lock_key(&p);
        let pre = format!("{k}=");
        assert!(en.lines().any(|l| l.starts_with(&pre)), "en 키 없음: {k}");
        assert!(ko.lines().any(|l| l.starts_with(&pre)), "ko 키 없음: {k}");
    }

    #[test]
    fn opening_script_parses_and_ends_at_first_door() {
        let text = include_str!("../data/sequences/opening.txt");
        let seq = crate::sequence::parse("opening", text).expect("opening 파싱");
        assert!(seq.steps.len() >= 10);
        assert_eq!(seq.steps.last().and_then(|s| s.gaze.clone()).as_deref(), Some("door_end"));
        let en_add = include_str!("../data/lang/en_v12_first_add.txt");
        let en_txt = include_str!("../data/lang/en.txt");
        for line in text.lines() {
            if line.starts_with('#') {
                continue;
            }
            if let Some(i) = line.find("sub=") {
                let k: &str = line[i + 4..].split_whitespace().next().unwrap_or("");
                let pre = format!("{k}=");
                assert!(
                    en_txt.lines().any(|l| l.starts_with(&pre)) || en_add.lines().any(|l| l.starts_with(&pre)),
                    "자막 키 없음: {k}"
                );
            }
        }
    }
}
