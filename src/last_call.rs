//! 5호 이후의 통화. 원래 청소 루프와 별개로, 풀어 둔 장비와 마지막 선택만 저장한다.
use crate::{
    game::GameState,
    map, player,
    world::{self, MapId, MapId::*},
};
use KeyboardKey::*;
use raylib::prelude::*;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub enum Step {
    #[default]
    Office,
    Reel,
    Valves,
    Escape,
    Tower,
    Warned,
    Erased,
    Confessed,
}
use Step::*;

impl Step {
    pub fn id(self) -> &'static str {
        match self {
            Office => "office",
            Reel => "reel",
            Valves => "valves",
            Escape => "escape",
            Tower => "tower",
            Warned => "warned",
            Erased => "erased",
            Confessed => "confessed",
        }
    }
    pub fn parse(id: Option<&str>) -> Self {
        [Reel, Valves, Escape, Tower, Warned, Erased, Confessed]
            .into_iter()
            .find(|a| Some(a.id()) == id)
            .unwrap_or_default()
    }
    pub fn complete(self) -> bool {
        matches!(self, Warned | Erased | Confessed)
    }
    pub fn site(self) -> MapId {
        match self {
            Office => Lobby,
            Reel | Valves | Escape => Basement,
            Tower | Warned | Erased | Confessed => Rooftop,
        }
    }
}
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub enum Modal {
    #[default]
    None,
    Deck,
    Panel,
    Choice,
    Ending,
}

#[derive(Default)]
pub struct Call {
    pub step: Step,
    pub negatives: crate::film::Roll,
    pub evidence: u8,
    pub noticed: u8,
    pub photo: Option<usize>,
    pub mode: Modal,
    pub deck: crate::switchboard::Deck,
    pub panel: crate::pressure::Panel,
    pub chase: f32,
    pub caught: f32,
    pub noise: f32,
    pub erase: bool,
    pub originals: bool,
    pub hold: f32,
    pub end_time: f32,
}
pub const HOLD: f32 = 1.25;
pub const CYCLE: f32 = 6.6;
pub const HUSH: f32 = 4.55;
pub const WARN: f32 = 3.4;
type Tile = (usize, usize);

pub fn restore(s: &mut GameState, step: Step) {
    s.call = Call::default();
    if s.progress.loops > 0 {
        s.call.step = step;
    }
    // 옛 슬롯의 새 장비 위치 또는 저장되지 않는 공용부 문 안에서 복귀하는 경우.
    if s.map_id == House || !player::blocked(&s.map, s.player.x, s.player.z) {
        return;
    }
    let mut best = f32::INFINITY;
    let (px, pz) = (s.player.x, s.player.z);
    for y in 0..s.map.h {
        for x in 0..s.map.w {
            let (wx, wz) = world::spawn_at(x, y);
            let dist = (px - wx).hypot(pz - wz);
            if dist < best && !player::blocked(&s.map, wx, wz) {
                best = dist;
                (s.player.x, s.player.z) = (wx, wz);
            }
        }
    }
}

pub fn enabled(s: &GameState) -> bool {
    s.progress.loops > 0 && !crate::progress::loop_pending(&s.progress)
}
pub fn guide(s: &GameState) -> bool {
    enabled(s)
        && !(s.map_id == House
            && (s.call.step.complete() || map::house_at_pos(s.player.x, s.player.z).is_some()))
}

pub fn active(s: &GameState) -> Option<Tile> {
    if !enabled(s) || s.map_id != s.call.step.site() {
        return None;
    }
    match s.call.step {
        Office => Some((4, 2)),
        Reel => Some((12, 2)),
        Valves => Some((30, 2)),
        Escape => None,
        Tower | Warned | Erased | Confessed => Some((4, 3)),
    }
}

pub fn next_map(s: &GameState) -> MapId {
    match s.map_id {
        House | Basement | Rooftop => Lobby,
        Lobby if s.call.step.complete() => House,
        Lobby => s.call.step.site(),
    }
}

pub fn exits(s: &GameState) -> impl Iterator<Item = world::Link> + '_ {
    s.links.iter().copied().filter(|l| {
        l.from == s.map_id
            && s.progress.day >= l.min_day
            && world::is_open(&s.unlock, l.to, s.progress.day)
    })
}

// 이동 표지와 장비가 같은 상호작용 판정을 공유한다. 발밑의 이동 표지는 내려다볼 필요가 없다.
fn reach(s: &GameState, (x, y): Tile, range: f32) -> bool {
    let (wx, wz) = world::spawn_at(x, y);
    let (dx, dz) = (wx - s.player.x, wz - s.player.z);
    let (fx, fz) = player::forward(s.player.yaw);
    let d = dx.hypot(dz);
    d < 1.05 || (d < range && (dx * fx + dz * fz) > 0.48 * d)
}

enum Action {
    Use,
    Travel(world::Link),
}
fn action(s: &GameState) -> Option<Action> {
    if !enabled(s) || s.call.caught > 0. || world::is_busy(&s.world) {
        return None;
    }
    if active(s).is_some_and(|tile| reach(s, tile, 2.95)) {
        return Some(Action::Use);
    }
    exits(s)
        .find(|l| reach(s, (l.x, l.y), 2.32))
        .map(Action::Travel)
}
pub fn prompt(s: &GameState) -> Option<&'static str> {
    Some(match action(s)? {
        Action::Use => match s.call.step {
            Office => "call.listen",
            Reel => "call.pick",
            Valves => "call.adjust",
            Tower => "call.send",
            Warned | Erased | Confessed => "call.revisit",
            Escape => return None,
        },
        Action::Travel(l) => match l.to {
            House => "call.house",
            Lobby => "call.lobby",
            Basement => "call.down",
            Rooftop => "call.up",
        },
    })
}
pub fn interact(s: &mut GameState) -> bool {
    let Some(a) = action(s) else { return false };
    match a {
        Action::Travel(l) => {
            if world::begin(&mut s.world, l.to, world::spawn_at(l.tx, l.ty)) {
                if let Some(a) = s.audio.as_mut() {
                    a.play_elevator_bell();
                }
            }
        }
        Action::Use => match s.call.step {
            Office => {
                s.call.mode = Modal::Deck;
                if let Some(a) = s.audio.as_mut() {
                    a.play_tv();
                }
            }
            Reel => {
                s.call.step = Valves;
                s.toast.push("call.voice", 6.);
                if let Some(a) = s.audio.as_mut() {
                    a.play_vibrate();
                    a.play_tv();
                }
            }
            Valves => s.call.mode = Modal::Panel,
            Tower => {
                s.call.hold = 0.;
                s.call.mode = Modal::Choice;
            }
            Warned | Erased | Confessed => {
                s.call.end_time = 0.;
                s.call.mode = Modal::Ending;
            }
            Escape => return false,
        },
    }
    true
}

pub fn panel_input(s: &mut GameState, rl: &RaylibHandle, dt: f32) {
    let c = &mut s.call;
    let press = |k| rl.is_key_pressed(k);
    if press(KEY_BACKSPACE) && c.mode != Modal::Ending {
        c.mode = Modal::None;
        return;
    }
    match c.mode {
        Modal::Deck => {
            let previous = c.deck.playing();
            if c.deck.input(rl, dt) {
                c.step = Reel;
                c.mode = Modal::None;
                s.toast.push("deck.echo", 5.);
                if let Some(a) = s.audio.as_mut() {
                    a.play_cup_drop();
                }
            } else if let Some(a) = s.audio.as_mut() {
                if press(KEY_SPACE) {
                    a.play_named("key_click", -18.);
                }
                if c.deck.playing() == Some(0) && previous != Some(0) {
                    a.play_vibrate();
                } else if c.deck.playing() != previous {
                    a.play_named("radio_crackle", -20.);
                }
            }
        }
        Modal::Panel => {
            let prime = c.panel.priming();
            if c.panel.input(rl, dt) {
                c.step = Escape;
                c.mode = Modal::None;
                if let Some(a) = s.audio.as_mut() {
                    a.play_far_door();
                    a.play_bath_step();
                }
            } else if [0.03, 0.35, 0.67]
                .into_iter()
                .any(|t| prime < t && c.panel.priming() >= t)
                && let Some(a) = s.audio.as_mut()
            {
                a.play_named("key_click", -14.);
                if prime > 0.5 {
                    a.play_water_near();
                }
            } else if [KEY_UP, KEY_DOWN, KEY_RIGHT, KEY_LEFT]
                .into_iter()
                .any(press)
                && let Some(a) = s.audio.as_mut()
            {
                a.play_named("key_click", -15.);
            }
        }
        Modal::Choice => {
            let before = (c.erase, c.originals);
            if c.evidence == 7 && press(KEY_SPACE) {
                c.originals = !c.originals;
            }
            if press(KEY_LEFT) {
                c.erase = false;
            }
            if press(KEY_RIGHT) {
                c.erase = true;
            }
            if (c.erase, c.originals) != before
                || !(rl.is_key_down(KEY_ENTER) || rl.is_key_down(KEY_KP_ENTER))
            {
                c.hold = 0.;
            } else {
                c.hold += dt;
            }
            if c.hold >= HOLD {
                c.step = if c.erase {
                    Erased
                } else if c.evidence == 7 && !c.originals {
                    Confessed
                } else {
                    Warned
                };
                c.mode = Modal::Ending;
                c.end_time = 0.;
                if let Some(a) = s.audio.as_mut() {
                    if c.erase {
                        a.play_crumple();
                    } else {
                        a.play_notify();
                    }
                }
            }
        }
        Modal::Ending => {
            let before = c.end_time;
            c.end_time += dt;
            if before < 2.5
                && c.end_time >= 2.5
                && let Some(a) = s.audio.as_mut()
            {
                if c.step != Erased {
                    a.play_far_door();
                } else {
                    a.play_knock();
                }
            }
            if c.end_time >= 4.5 && press(KEY_R) {
                c.mode = Modal::Choice;
                c.originals = c.step == Warned;
                c.erase = false;
                c.hold = 0.;
                c.step = Tower;
                return;
            }
            if c.end_time >= 4.5 && (press(KEY_ENTER) || press(KEY_KP_ENTER)) {
                c.mode = Modal::None;
                s.player.yaw = 0.;
                s.player.pitch = 0.;
                world::begin(&mut s.world, House, world::spawn_at(36, 8));
                crate::game::start_sequence(s, crate::sequence::credits());
            }
        }
        Modal::None => {}
    }
}

// 첫 노크는 예고, 두 번째 뒤부터 정적. 시선만 돌리거나 벽에 기대면 소리가 나지 않는다.
pub fn tick(s: &mut GameState, dt: f32, moved: f32) {
    crate::echo::notice(s);
    let c = &mut s.call;
    if c.step != Escape || s.map_id != Basement {
        return;
    }
    if c.caught > 0. {
        c.caught = (c.caught - dt).max(0.);
        (s.player.x, s.player.z) = world::spawn_at(29, 5);
        s.player.yaw = -std::f32::consts::FRAC_PI_2;
        s.player.pitch = 0.;
        return;
    }
    let prev = c.chase % CYCLE;
    c.chase += dt;
    let beat = c.chase % CYCLE;
    if let Some(a) = s.audio.as_mut() {
        if prev < WARN && beat >= WARN {
            a.play_knock();
        }
        if prev < HUSH && beat >= HUSH {
            a.play_knock();
        }
        if beat < prev {
            a.play_bath_step();
        }
    }
    if beat >= HUSH && moved > 0.001 {
        c.noise += dt;
    } else {
        c.noise = (c.noise - dt * 1.5).max(0.);
    }
    if c.noise >= 0.55 {
        if s.phone.chat.answer == Some(crate::phone_chat::Answer::Yes) && !s.witness.diverted {
            s.witness.diverted = true;
            c.chase = 0.;
            c.noise = 0.;
            s.toast.push("witness.divert", 3.2);
            if let Some(a) = s.audio.as_mut() {
                a.play_far_door();
            }
            return;
        }
        c.caught = 1.6;
        c.chase = 0.;
        c.noise = 0.;
        s.inspect_win = Default::default();
        s.phone.open = false;
        crate::cinema::set_phone_raised(&mut s.cin, false);
        if let Some(a) = s.audio.as_mut() {
            a.play_stinger(false);
        }
    }
}
