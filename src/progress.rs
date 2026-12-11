// 하루 진행(1~5일차), 집 인증, 정산, 복도 끝 문, 다섯 번째 집 루프, 머리카락 개수, 집별 체크리스트.
use crate::checklist::{self, Checklist};
use crate::days;
use crate::game::GameState;
use crate::map::{CELL, HOUSE_COUNT};
use crate::props;
use crate::sequence; // v9: 장면 시퀀스(정산)
use crate::steam;

pub const DAY_MAX: u8 = 5;

// 진행 중에 일어나는 큰 사건. 메시지 표시는 messages.rs가 맡는다.
#[derive(Clone, Copy, PartialEq)]
pub enum Event {
    EnterHouse(usize), // 처음 들어간 집(2~4호만 메시지가 있다)
    Paid,              // 4호 정산
    LoopEnd,           // 다섯 번째 집 인증, 루프 시작
}

pub struct Progress {
    pub day: u8,                         // 1~5
    pub verified: [bool; HOUSE_COUNT],   // 집 n(인덱스 n-1)을 인증했는지
    pub visited: [bool; HOUSE_COUNT],    // 처음 들어간 집인지
    pub hair_picked: [i32; HOUSE_COUNT], // 그 집에서 집은 머리카락 수
    pub hair_extra: [i32; HOUSE_COUNT],  // 앞 집에서 집은 만큼 늘어난 수
    pub paid: bool,                      // 4호 정산 완료
    pub loops: u32,                      // 다섯 번째 집 인증 횟수
    pub checks: [Checklist; HOUSE_COUNT], // 집마다 체크리스트 8항목
}

impl Progress {
    pub fn new() -> Progress {
        Progress {
            day: 1,
            verified: [false; HOUSE_COUNT],
            visited: [false; HOUSE_COUNT],
            hair_picked: [0; HOUSE_COUNT],
            hair_extra: [0; HOUSE_COUNT],
            paid: false,
            loops: 0,
            checks: [checklist::new(); HOUSE_COUNT],
        }
    }
}

// 5호 인증은 루프에 이미 집계됐고, 복도에 복귀할 때 PHOTO를 지운다.
pub fn loop_pending(p: &Progress) -> bool {
    p.loops > 0 && !p.verified[HOUSE_COUNT - 1] && p.checks[HOUSE_COUNT - 1][checklist::PHOTO]
}

// 문 번호(0~4, 복도 문)가 열려 있는지. 0번은 1호, 1~3번은 앞 집 인증 후, 4번(복도 끝 문)은 정산 후.
pub fn door_unlocked(p: &Progress, door: usize) -> bool {
    match door {
        0 => true,
        1..=3 => p.verified[door - 1],
        _ => p.paid,
    }
}

// 이 집에 지금 남은 머리카락 수 = 기본 + 앞 집에서 집은 만큼 - 이 집에서 집은 만큼
pub fn hair_count(p: &Progress, house: usize, base: i32) -> i32 {
    (base + p.hair_extra[house - 1] - p.hair_picked[house - 1]).max(0)
}

// 머리카락을 집으면 이 집 수는 줄고, 다음 집 수는 한 올 늘어난다
pub fn pick_hair(p: &mut Progress, house: usize) {
    p.hair_picked[house - 1] += 1;
    if house < HOUSE_COUNT {
        p.hair_extra[house] += 1;
    }
}

// 날짜: 1~3호 인증 수만큼 2~4일차, 4호 정산 후 5일차. 날짜는 줄어들지 않는다.
fn update_day(p: &mut Progress) {
    let early = p.verified[..3].iter().filter(|v| **v).count() as u8;
    let mut day = 1 + early;
    if p.paid {
        day = DAY_MAX;
    }
    if day > p.day {
        p.day = day.min(DAY_MAX);
    }
}

// 집 인증이 성공했을 때 호출. 일어난 사건이 있으면 돌려준다.
pub fn mark_verified(s: &mut GameState, house: usize) -> Option<Event> {
    if house == HOUSE_COUNT && loop_pending(&s.progress) {
        return None;
    }
    let first_pay = house == 4 && !s.progress.paid;
    if first_pay {
        s.progress.paid = true; // 날짜 계산 전에 정산을 기록한다
    }
    s.progress.verified[house - 1] = true;
    checklist::complete(&mut s.progress.checks[house - 1], checklist::PHOTO);

    let before = s.progress.day;
    update_day(&mut s.progress);
    if s.progress.day != before {
        props::new_day(s); // 날이 바뀌면 얼룩을 다시 놓는다
        let now = s.progress.day;
        apply_day_range(s, before, now);
        // 하루가 끝나는 지점: 날이 바뀌면 하루 끝 연출을 튼다. 첫 정산(first_pay)은 settle이 대신하므로 뺀다
        if !first_pay {
            crate::game::start_sequence(s, sequence::day_end());
        } // 건너뛴 날까지 날 변화(칸, 물, 머리카락, 잠금, 조명)를 맵에 얹는다
    }

    if house == 1 {
        steam::unlock("ACH_FIRST_VERIFY");
    }
    if first_pay {
        steam::unlock("ACH_PAID");
        crate::game::start_sequence(s, sequence::settle()); // v9: 정산 장면
        return Some(Event::Paid);
    }
    if house == HOUSE_COUNT {
        s.progress.loops += 1;
        if s.progress.loops >= 3 {
            steam::unlock("ACH_LOOP_3");
        }
        s.progress.verified[house - 1] = false; // 다시 인증할 수 있게 비운다
        s.phone.open = false;
        crate::game::start_sequence(s, sequence::ending_cut()); // v12_p0: 엔딩 컷이 끝나면 finish_loop가 복도로 돌리고 루프를 잇는다
        if !s.seq.as_ref().is_some_and(|r| r.seq.name == "ending" && !r.done) {
            finish_loop(s); // 컷을 읽지 못해도 루프가 멈추지 않게 한다
        }
        return Some(Event::LoopEnd);
    }
    None
}

// 날이 바뀌면 건너뛴 날까지 차례로 적용한다. 예: 3호 인증 없이 4호를 정산하면 4일차 변화도 먼저 적용한다.
// 맵을 처음부터 다시 읽지 않는다. 다시 읽으면 이미 치운 쓰레기가 되살아나고 문 상태가 사라진다.
// (이어하기에서는 main.rs가 days::build_day_map으로 1일차부터 다시 적용한다. 같은 결과가 나와야 한다.)
fn apply_day_range(s: &mut GameState, from: u8, to: u8) {
    for n in (from + 1)..=to {
        match days::load_day(n as usize) {
            Ok(d) => {
                if let Err(e) = days::apply(&mut s.map, &d) {
                    eprintln!("경고: {n}일차 날 변화를 적용하지 못했습니다: {e}");
                }
                // 날 변화로 치운 쓰레기와 얼룩은 기준 목록에서 뺀다. 그래야 날이 바뀔 때 다시 놓이지 않는다.
                for set in d.sets.iter().filter(|st| st.ch == '.') {
                    s.home.trash.retain(|&c| c != (set.x, set.y));
                    s.home.stains.retain(|&c| c != (set.x, set.y));
                }
                s.day_data = Some(d);
            }
            Err(e) => eprintln!("경고: {n}일차 날 파일을 읽지 못했습니다: {e}"),
        }
    }
    // 머리카락 기본 수도 새 맵 값으로 다시 잡는다(시작할 때 맵 값에서 한 번 읽는다)
    s.hair_base = [0; HOUSE_COUNT];
    for pr in &s.map.props {
        if pr.kind == crate::map::PropKind::Hair {
            s.hair_base[pr.house() - 1] = pr.amount as i32;
        }
    }
}

// 다섯 번째 집 인증 후: 복도 끝 문 앞으로 돌아가고, 문은 닫힌 채 다시 나온다
// v9: 루프가 다시 시작하면 검은 화면에서 밝아진다. 엔딩 컷은 검은 단계로 끝나므로 이것이 없으면 화면이 검게 남는다.
fn start_loop_fade(s: &mut GameState) {
    let seq = sequence::Seq {
        name: "loop_fade".to_string(),
        skip: true,
        steps: vec![sequence::Step { kind: sequence::Kind::FadeIn, secs: 2.0, sound: None, sub: None, gaze: None }],
    };
    s.seq = Some(sequence::start(seq));
    s.seq_last = usize::MAX;
}

// v12_p0: 엔딩 컷이 끝난 뒤(검은 화면) 5호를 처음으로 돌리고 복도로 보낸 다음 밝힌다.
pub fn finish_loop(s: &mut GameState) {
    if !loop_pending(&s.progress) {
        return;
    }
    props::reset_house(s, HOUSE_COUNT);
    reset_to_corridor(s);
    start_loop_fade(s);
}

fn reset_to_corridor(s: &mut GameState) {
    s.player.x = 36.0 * CELL + CELL * 0.5;
    s.player.z = 8.0 * CELL + CELL * 0.5;
    s.player.yaw = 0.0;
    s.player.pitch = 0.0;
    if let Some(d) = s.map.doors.get_mut(HOUSE_COUNT - 1) {
        d.target = false;
        d.open = 0.0;
    }
    s.cur_house = 0;
    s.scare.last_house = None;
    s.phone.open = false;
    crate::cinema::set_phone_raised(&mut s.cin, false); // v9: 폰을 닫았으니 연출도 내린다
}


// ---------- 엔딩 루프 변화 연결(v9 ending) ----------

// 루프 변화의 물 단계 추가량(0~1). 물 줄 하나가 한 단계(0.25)를 더한다. 상한은 ending.rs가 자른다.
// game.rs의 update_audio가 물 높이(water_level)에 이 값을 더한다.
pub fn water_level_extra(p: &Progress) -> f32 {
    crate::ending::water_extra(crate::ending::all(), p.loops) as f32 * 0.25
}

// 루프 변화의 무음 연장 초. game.rs가 silence_cut을 시작할 때 이 값을 더한다.
pub fn silence_extra_secs(p: &Progress) -> f32 {
    crate::ending::silence_extra(crate::ending::all(), p.loops)
}
