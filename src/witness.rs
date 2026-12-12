//! 한 번 일어난 사건만 기억한다. 시선·연출 시간은 저장된 게임으로 넘기지 않는다.
use crate::{game::GameState, map, phone_chat::Answer, player, world::MapId};
mod art;
pub use art::{attachment, floor_picture, overlay, scene, sink};

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Paper {
    #[default]
    Missing,
    Pocket,
    Torn,
}
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Visitor {
    #[default]
    Outside,
    ShutOut,
    Inside,
}
pub struct Witness {
    pub paper: Paper,
    pub visitor: Visitor,
    pub diverted: bool,
    pub toy_at_door: bool,
    pub bed: f32,
    pub tap: f32,
    pub card: f32,
    pub focus: f32,
    pub watched: f32,
    unseen: f32,
    pub footsteps: f32,
    pub knock: f32,
    pub glass: f32,
    called: bool,
    heard: bool,
    drips: f32,
    still: f32,
    walked: f32,
}
impl Default for Witness {
    fn default() -> Self {
        Self {
            paper: Paper::Missing,
            visitor: Visitor::Outside,
            diverted: false,
            toy_at_door: false,
            bed: -1.,
            tap: -1.,
            card: 0.,
            focus: 0.,
            watched: 0.,
            unseen: 0.,
            footsteps: -1.,
            knock: -1.,
            glass: -1.,
            called: false,
            heard: false,
            drips: 0.,
            still: 0.,
            walked: 0.,
        }
    }
}
impl Witness {
    pub fn mark(&self) -> (Paper, Visitor, bool, bool) {
        (self.paper, self.visitor, self.diverted, self.toy_at_door)
    }
}
pub fn encode(s: &GameState) -> String {
    let w = &s.witness;
    [
        match w.paper {
            Paper::Missing => "-",
            Paper::Pocket => "kept",
            Paper::Torn => "torn",
        },
        match w.visitor {
            Visitor::Outside => "-",
            Visitor::ShutOut => "shut",
            Visitor::Inside => "inside",
        },
        match s.phone.chat.answer {
            Some(Answer::Yes) => "lock",
            Some(Answer::No) => "quiet",
            _ => "-",
        },
        if w.diverted { "helped" } else { "-" },
        if w.bed >= 9. { "bed" } else { "-" },
        if w.footsteps >= 0. { "steps" } else { "-" },
        if w.called { "called" } else { "-" },
        if w.toy_at_door { "toy" } else { "-" },
    ]
    .join(",")
}

pub fn restore(s: &mut GameState, value: &str) {
    let w = &mut s.witness;
    *w = Default::default();
    let mut keys = value.split(',');
    w.paper = match keys.next() {
        Some("kept") => Paper::Pocket,
        Some("torn") => Paper::Torn,
        _ => Paper::Missing,
    };
    w.visitor = match keys.next() {
        Some("shut") => Visitor::ShutOut,
        Some("inside") => Visitor::Inside,
        _ => Visitor::Outside,
    };
    s.phone.chat.answer = match keys.next() {
        Some("lock") => Some(Answer::Yes),
        Some("quiet") => Some(Answer::No),
        _ => None,
    };
    w.diverted = keys.next() == Some("helped");
    if keys.next() == Some("bed") {
        w.bed = 9.;
    }
    if keys.next() == Some("steps") {
        w.footsteps = 8.;
    }
    w.called = keys.next() == Some("called");
    w.toy_at_door = keys.next() == Some("toy");
    if w.paper != Paper::Missing && s.progress.checks[4][crate::checklist::WINDOW] {
        w.glass = 1.;
    }
}

pub fn reply(s: &GameState) -> &'static str {
    match s.witness.paper {
        Paper::Pocket => "witness.reply_kept",
        Paper::Torn => "witness.reply_torn",
        Paper::Missing => "call.good2",
    }
}

pub fn can_jog(s: &GameState) -> bool {
    matches!(s.map_id, MapId::Lobby | MapId::Rooftop | MapId::Basement)
        && crate::last_call::enabled(s)
        && !s.phone.open
        && s.inspect_win.open_key.is_none()
}

fn facing(s: &GameState, x: f32, z: f32, reach: f32, dot: f32) -> bool {
    let (fx, fz) = player::forward(s.player.yaw);
    let (dx, dz) = (x - s.player.x, z - s.player.z);
    let d = dx.hypot(dz);
    d < reach && fx * dx + fz * dz > dot * d
}

pub const TOY: (f32, f32) = (9.61, 12.96);

pub fn prompt(s: &GameState) -> Option<&'static str> {
    if s.map_id != MapId::House || s.inspect_win.open_key.is_some() {
        return None;
    }
    if s.witness.knock >= 0.
        && s.witness.visitor == Visitor::Outside
        && s.map.doors.get(4).is_some_and(|d| d.target)
        && (s.player.x - 73.).abs() < 1.6
        && s.player.z <= 13.74
        && facing(s, 73., 15., 3.6, 0.72)
    {
        return Some("witness.shut");
    }
    if s.witness.toy_at_door
        && map::house_at_pos(s.player.x, s.player.z) == Some(1)
        && s.player.pitch < -0.35
        && facing(s, TOY.0, TOY.1, 2.55, 0.915)
    {
        return Some("first.tag");
    }
    if crate::doors::door_in_front(&s.map, &s.player).is_some() {
        return None;
    }
    match crate::props::target(&s.map, &s.player)? {
        (5, 5, 't') => Some("witness.take"),
        (17, 4, 'k') => Some(if s.witness.tap < 0. {
            "witness.turn"
        } else {
            "witness.off"
        }),
        _ => None,
    }
}

pub fn interact(s: &mut GameState, click: bool) -> bool {
    match prompt(s) {
        Some("first.tag") if !click => {
            crate::inspect::toggle(&mut s.inspect_win, Some("first.name"));
        }
        Some("witness.take") => {
            if !crate::props::on_interact(s) {
                return false;
            }
            s.witness.paper = if click { Paper::Torn } else { Paper::Pocket };
            s.witness.card = 4.6;
        }
        Some("witness.shut") if !click => {
            if !crate::doors::interact(&mut s.map, 4, &s.player) {
                return false;
            }
            close(s);
            if let Some(a) = s.audio.as_mut() {
                a.play_door_kind(true, false);
            }
        }
        Some("witness.turn" | "witness.off") if !click => {
            let turn = s.witness.tap < 0.;
            s.witness.tap = if turn { 0. } else { -1. };
            crate::checklist::complete(&mut s.progress.checks[2], crate::checklist::SINK);
            if turn && !s.witness.heard {
                s.toast.push("witness.pipe", 3.6);
                s.witness.heard = true;
            }
            if let Some(a) = s.audio.as_mut() {
                a.play_named("key_click", -16.);
                if turn {
                    a.play_water_near();
                } else {
                    a.play_tap_drip();
                }
            }
        }
        _ => return false,
    }
    true
}

pub fn window(s: &mut GameState) -> bool {
    let key = match s.witness.paper {
        Paper::Pocket => "witness.glass_kept",
        Paper::Torn => "witness.glass_torn",
        Paper::Missing => return false,
    };
    s.witness.glass = 0.;
    s.toast.push(key, 4.5);
    if let Some(a) = s.audio.as_mut() {
        a.play_crumple();
    }
    true
}

fn close(s: &mut GameState) {
    s.witness.visitor = Visitor::ShutOut;
    s.toast.push("witness.outside", 3.);
}

fn door(s: &mut GameState, dt: f32) {
    if s.witness.visitor != Visitor::Outside || s.progress.loops > 0 {
        return;
    }
    let Some(d) = s.map.doors.get(4) else { return };
    if s.witness.knock < 0. {
        if !d.target || s.player.z > 13.65 || (s.player.x - 73.).abs() > 1.6 {
            return;
        }
        s.witness.knock = 0.;
        s.toast.push("witness.bell", 2.6);
        if let Some(a) = s.audio.as_mut() {
            a.play_elevator_bell();
        }
    }
    if !d.target {
        close(s);
        return;
    }
    let t = s.witness.knock;
    s.witness.knock += dt;
    if let Some(a) = s.audio.as_mut() {
        for beat in [1.35, 2.84, 4.16] {
            if t < beat && s.witness.knock >= beat {
                a.play_carpet_step();
            }
        }
    }
    // 무리하게 문을 닫거나 카메라를 돌리지 않는다. 시선을 놓친 순간 방 안에 발자국이 생긴다.
    if s.witness.knock >= 5. && !facing(s, 73., 16.4, 8., 0.56) {
        s.witness.visitor = Visitor::Inside;
        s.toast.push("witness.inside", 3.);
        if let Some(a) = s.audio.as_mut() {
            a.play_bath_step();
        }
    }
}

pub fn bed_z(s: &GameState) -> Option<f32> {
    if s.map_id != MapId::House {
        return None;
    }
    (5..=6)
        .find(|&y| s.map.cells.get(y).and_then(|r| r.get(31)) == Some(&'b'))
        .map(|y| (y as f32 + 0.5) * map::CELL)
}

// 보조 조작이다. 줌을 쓰지 않아도 컵을 보고 뒤돌면 사건이 발생한다.
pub fn focus(s: &mut GameState, held: bool, dt: f32) {
    if s.map_id != MapId::House || s.phone.open || s.inspect_win.open_key.is_some() {
        s.witness.focus = 0.;
        return;
    }
    let goal = if held { 1. } else { 0. };
    let rate = if s.cin.reduce_motion {
        1.
    } else {
        1. - (-dt * 10.).exp()
    };
    s.witness.focus += (goal - s.witness.focus) * rate;
}

fn first_cup(s: &mut GameState, dt: f32) {
    if crate::state_props::has(&s.props, 1, "cup_full") || s.progress.verified[0] {
        return;
    }
    if crate::phone::cup_reason(&s.map, &s.player, 1).is_none() {
        let just_heard = s.witness.watched < 1.15 && s.witness.watched + dt >= 1.15;
        if just_heard && !crate::first_print::ready(s) {
            if let Some(a) = s.audio.as_mut() {
                a.play_crumple();
            }
            s.toast.push("first.hint", 2.75);
        }
        s.witness.watched += dt;
        s.witness.unseen = 0.;
        return;
    }
    if s.witness.watched < 0.38 {
        s.witness.watched = 0.;
        return;
    }
    // 1호의 실제 소품을 기준으로 화면 가장자리를 벗어날 때까지 기다린다.
    let Some(cup) = s
        .map
        .props
        .iter()
        .find(|p| p.kind == map::PropKind::Water && p.house() == 1)
    else {
        return;
    };
    let (x, z) = crate::setpiece::cell_center(cup.cx, cup.cy);
    let (dx, dz) = (x - s.player.x, z - s.player.z);
    let (fx, fz) = player::forward(s.player.yaw);
    let eye = player::EYE_H - 0.08;
    let (sin, cos) = s.player.pitch.sin_cos();
    let fwd = dx * fx + dz * fz;
    let depth = fwd * cos - eye * sin;
    let height = (0.5 * (s.fov + s.cin.out_fov).clamp(40., 100.).to_radians()).tan() * depth;
    let width = height * s.screen_w as f32 / s.screen_h.max(1) as f32;
    if depth > 0.
        && (fx * dz - fz * dx).abs() < width + 0.64
        && (eye * cos + fwd * sin).abs() < height + 0.64
    {
        s.witness.unseen = 0.;
        return;
    }
    s.witness.unseen += dt;
    if s.witness.unseen >= 0.32 {
        crate::state_props::apply(&mut s.props, 1, "cup_full");
        if let Some(a) = s.audio.as_mut() {
            a.play_water();
        }
        s.toast.push("witness.pour", 3.4);
    }
}

pub fn tick(s: &mut GameState, dt: f32, moved: f32) {
    if s.map_id != MapId::House {
        return;
    }
    let house = map::house_at_pos(s.player.x, s.player.z);
    s.witness.card = (s.witness.card - dt).max(0.);
    if s.witness.glass >= 0. {
        s.witness.glass += dt;
    }
    if house != Some(3) {
        s.witness.tap = -1.;
    }
    if house != Some(5) {
        s.witness.knock = -1.;
    }
    if s.phone.open || s.inspect_win.open_key.is_some() {
        return;
    }
    match house {
        Some(1) => first_cup(s, dt),
        Some(2) => {
            // 두 번째 발소리는 걷는 중에는 섞여 들리다가 멈춘 뒤에도 두 걸음 더 난다.
            let w = &mut s.witness;
            if w.footsteps < 0. && !s.progress.verified[1] {
                if moved > 0.001 {
                    w.walked += moved;
                    w.still = 0.;
                } else {
                    w.still += dt;
                }
                if w.walked > 1.6 && w.still > 0.28 {
                    w.footsteps = 0.;
                }
            }
            if (0.0..8.0).contains(&w.footsteps) {
                let prev = w.footsteps;
                w.footsteps += dt;
                for beat in [0.14, 0.88] {
                    if prev < beat && w.footsteps >= beat {
                        if let Some(a) = s.audio.as_mut() {
                            a.play_bath_step();
                        }
                        if beat > 0.5 {
                            s.toast.push("witness.steps", 3.);
                        }
                    }
                }
            }
        }
        Some(3) => {
            if !s.witness.called && s.phone.chat.answer.is_none() {
                s.witness.called = true;
                crate::messages::notify(s, "witness.chat", 6.);
            }
            if s.witness.tap >= 0. {
                s.witness.tap += dt;
            }
            if facing(s, 35., 9., 4.2, 0.25) {
                s.witness.drips -= dt;
                if s.witness.drips <= 0. {
                    if let Some(a) = s.audio.as_mut() {
                        a.play_tap_drip();
                    }
                    s.witness.drips = if s.witness.tap >= 0. { 0.46 } else { 1.65 };
                }
            }
        }
        Some(4) if s.witness.bed < 9. => {
            let seen = s.player.x >= 62. && bed_z(s).is_some_and(|z| facing(s, 63., z, 3.5, 0.72));
            if s.witness.bed < 0. && seen {
                s.witness.bed = 0.;
                if let Some(a) = s.audio.as_mut() {
                    a.play_mat_step();
                }
            }
            if s.witness.bed >= 0. {
                let prev = s.witness.bed;
                s.witness.bed += if seen { dt } else { dt * 1.6 };
                if prev < 4.1
                    && s.witness.bed >= 4.1
                    && let Some(a) = s.audio.as_mut()
                {
                    a.play_crumple();
                }
                if prev < 7.25 && s.witness.bed >= 7.25 {
                    if let Some(a) = s.audio.as_mut() {
                        a.play_mat_step();
                    }
                    if seen {
                        s.toast.push("witness.bed", 3.4);
                    }
                }
            }
        }
        Some(5) => door(s, dt),
        _ => {}
    }
}
