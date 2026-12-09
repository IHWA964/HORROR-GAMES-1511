// 점프스케어 3회. 각각 한 번만 나오고, 총 3회를 넘지 않는다. 상태는 GameState.scare에 기록한다.
// 번쩍임과 실루엣은 HUD 레이어(창 해상도)에 반투명 사각형으로 그린다. 후처리 셰이더는 건드리지 않는다.
// v8: 접근성 '점프스케어 약화'가 켜지면 투명도를 절반으로 줄인다(access.rs).
use raylib::prelude::*;

use crate::game::GameState;
use crate::map::{cell_of, house_at_pos};

pub const JUMP_COUNT: usize = 3;
// 3호 욕실 안 칸(로컬 (2,2)). 맵 (18,2)이며 바로 위 (17,1)에 거울 m이 있다.
pub const MIRROR_CELL: (usize, usize) = (18, 2);

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Flash,    // 2호 출구 번쩍임
    Mirror,   // 3호 거울 실루엣
    DoorSlit, // 4호 정산 후 복도 끝 문 틈
}

pub struct Scare {
    pub last_house: Option<usize>, // 마지막으로 들어가 있던 집
    pub house2_t: f32,             // 2호에 처음 들어간 뒤 흐른 시간(-1이면 아직 없음)
    pub used: [bool; JUMP_COUNT],  // 1,2,3번 스케어를 이미 냈는지
    pub shots_seen: usize,         // 확인한 인증샷 수
    pub effect: Option<(Kind, f32)>, // 지금 보이는 효과와 남은 시간
}

impl Scare {
    pub fn new() -> Scare {
        Scare {
            last_house: None,
            house2_t: -1.0,
            used: [false; JUMP_COUNT],
            shots_seen: 0,
            effect: None,
        }
    }
}

fn duration(kind: Kind) -> f32 {
    match kind {
        Kind::Flash => 0.3,
        Kind::Mirror => 0.5,
        Kind::DoorSlit => 0.6,
    }
}

// 스케어 한 번을 시작한다. used를 먼저 세우므로 같은 스케어는 다시 나오지 않는다.
// v8: 소리를 함께 낸다. 거울은 고음 스팅어, 나머지는 저음 스팅어.
fn start(s: &mut GameState, idx: usize, kind: Kind) {
    s.scare.used[idx] = true;
    s.scare.effect = Some((kind, duration(kind)));
    if let Some(a) = s.audio.as_mut() {
        a.play_stinger(kind == Kind::Mirror);
    }
}

// 매 프레임 호출. 2호 시간, 2호 출구, 3호 거울, 4호 인증샷을 확인한다.
pub fn update(s: &mut GameState, dt: f32) {
    if let Some((kind, left)) = s.scare.effect {
        let nt = left - dt;
        s.scare.effect = if nt > 0.0 { Some((kind, nt)) } else { None };
    }
    if s.scare.house2_t >= 0.0 {
        s.scare.house2_t += dt;
    }

    // 1) 2호에서 복도로 나올 때 번쩍임 (문이 살짝 열렸다 닫히는 소리)
    let cur = house_at_pos(s.player.x, s.player.z);
    match cur {
        Some(h) => {
            if h == 2 && s.scare.house2_t < 0.0 {
                s.scare.house2_t = 0.0;
            }
            s.scare.last_house = Some(h);
        }
        None => {
            if s.scare.last_house == Some(2) {
                s.scare.last_house = None;
                if !s.scare.used[0] {
                    start(s, 0, Kind::Flash);
                    if let Some(a) = s.audio.as_mut() {
                        a.play_door();
                    }
                }
            }
        }
    }

    // 2) 3호 욕실 칸에 닿으면 거울 실루엣
    if !s.scare.used[1]
        && cur == Some(3)
        && cell_of(s.player.x, s.player.z) == Some(MIRROR_CELL)
    {
        start(s, 1, Kind::Mirror);
    }

    // 3) 4호 정산 후 4호에서 인증샷을 찍으면 복도 끝 문 틈
    let n = s.phone.shots.len();
    if n > s.scare.shots_seen {
        s.scare.shots_seen = n;
        let last_house = s.phone.shots.last().map(|sh| sh.house).unwrap_or(0);
        if last_house == 4 && s.progress.paid && !s.scare.used[2] {
            start(s, 2, Kind::DoorSlit);
        }
    }
}

// HUD 레이어에 효과를 그린다. main에서 render::draw 다음에 부른다.
// 접근성 옵션(점프스케어 약화)이 켜져 있으면 투명도에 절반을 곱한다.
pub fn draw_overlay(d: &mut RaylibDrawHandle<'_>, s: &GameState) {
    let Some((kind, left)) = s.scare.effect else {
        return;
    };
    let sw = s.screen_w;
    let sh = s.screen_h;
    let a = (left / duration(kind)).clamp(0.0, 1.0) * s.access.scare_scale();
    match kind {
        Kind::Flash => {
            d.draw_rectangle(0, 0, sw, sh, Color::new(235, 235, 255, (200.0 * a) as u8));
        }
        Kind::Mirror => {
            // 거울 속 어두운 사람 실루엣(머리와 몸통, 사각형으로 그림)
            let alpha = (170.0 * a) as u8;
            let cx = sw * 6 / 10;
            d.draw_rectangle(cx - 36, sh / 4, 72, 72, Color::new(0, 0, 0, alpha));
            d.draw_rectangle(cx - 60, sh / 4 + 80, 120, sh / 2, Color::new(0, 0, 0, alpha));
        }
        Kind::DoorSlit => {
            // 복도 끝 문이 열린 틈: 밝은 세로 띠
            let w = sw / 14;
            let x = sw / 2 + sw / 5;
            d.draw_rectangle(x, sh / 6, w, sh * 2 / 3, Color::new(255, 240, 200, (190.0 * a) as u8));
        }
    }
}
