// v14 HUD: 평소에는 거의 보이지 않고, 상황이 생겼을 때만 페이드로 나타난다.
// 명세: /rooms/4ziht2kz/files/v14_ui/ui_spec.md 1절(목표 줄, 상호작용 안내, 자막, 알림), 4절(닦기 막대), 5절(레티클).
// 박스는 그리지 않는다. 글꼴은 text::draw_mono(모노)와 text::draw_serif(세리프), 색은 ui_theme 팔레트를 쓴다.
// HudState는 tick이 게임 업데이트마다 갱신하고, draw는 읽기만 한다.
use raylib::prelude::*;

use crate::doors;
use crate::game::GameState;
use crate::i18n::{self, Texts};
use crate::inspect;
use crate::interact;
use crate::map::{PropKind, CELL};
use crate::objective;
use crate::player::forward;
use crate::props;
use crate::render;
use crate::text::{self, UiFont};
use crate::ui_theme;
use crate::world::MapId;

pub const OBJ_HOLD: f32 = 5.0; // 목표 줄이 떠 있는 시간(초)
pub const FADE_IN: f32 = 0.25; // 나타나는 시간(초)
pub const FADE_OUT: f32 = 0.4; // 사라지는 시간(초)
pub const WIPE_HOLD: f32 = 1.5; // 닦기를 멈춘 뒤 막대가 남는 시간(초)
const PROMPT_FADE: f32 = 0.25; // 상호작용 안내와 레티클 전환 시간(초)
const HIDDEN: f32 = 1.0e9; // 숨김 상태의 시간
const SHADOW: u32 = 180; // 그림자 알파. spec 0절

// 화면 상태. GameState.hud에 둔다.
pub struct HudState {
    pub obj_key: Option<&'static str>, // 지금 목표 문구 키
    pub job: usize,
    pub remaining: usize,
    pub obj_t: f32,                    // 목표가 바뀐 뒤 흐른 시간(초)
    pub phone_was: bool,               // 지난 프레임의 폰 열림 상태(Tab 감지)
    pub prompt: Option<&'static str>,  // 마지막으로 보인 상호작용 문구 키(사라지는 동안에도 남는다)
    pub prompt_a: f32,                 // 상호작용 안내와 레티클의 전환 값 0~1
    pub wipe_t: f32,                   // 닦기 막대가 남은 시간(초)
}

impl Default for HudState {
    fn default() -> Self {
        HudState { job: 0, remaining: 0, obj_key: None, obj_t: HIDDEN, phone_was: false, prompt: None, prompt_a: 0.0, wipe_t: 0.0 }
    }
}

// 화면 배치(720p 기준 px를 높이 비율로 바꾼다). spec 0절과 1절.
pub struct Layout {
    pub fs: i32,       // 본문 글자 크기(14px @720)
    pub fs_small: i32, // 알림 글자 크기(13px @720)
    pub left: i32,     // 안전 영역 왼쪽(64px @720)
    pub right: i32,    // 안전 영역 오른쪽 끝
    pub obj_y: i32,    // 목표 줄과 알림의 위(40px @720)
    pub prompt_y: i32, // 상호작용 안내 위(600px @720)
    pub toast_y: i32,  // 행동 문구 위
    pub avail: i32,    // 왼쪽 또는 오른쪽 절반의 글자 폭
    pub bar: (i32, i32, i32, i32), // 닦기 막대 x, y, 폭, 높이
}

pub fn layout(sw: i32, sh: i32) -> Layout {
    let k = sh as f32 / 720.0;
    let px = |v: f32| (v * k).round() as i32;
    let left = px(64.0);
    let right = sw - px(64.0);
    let bw = px(200.0).max(60);
    Layout {
        fs: px(14.0).max(10),
        fs_small: px(13.0).max(9),
        left,
        right,
        obj_y: px(40.0),
        prompt_y: px(600.0),
        toast_y: px(560.0),
        avail: sw / 2 - left - 16,
        bar: (right - bw, px(600.0), bw, px(4.0).max(2)),
    }
}

// 시간에 따른 불투명도. hold초 동안 보이고 FADE_OUT 동안 사라진다. reduce면 즉시.
pub fn fade_alpha(t: f32, hold: f32, reduce: bool) -> f32 {
    if t < 0.0 {
        return 0.0;
    }
    if reduce {
        return if t < hold { 1.0 } else { 0.0 };
    }
    if t < hold {
        (t / FADE_IN).min(1.0)
    } else if t < hold + FADE_OUT {
        1.0 - (t - hold) / FADE_OUT
    } else {
        0.0
    }
}

// 전환 값을 목표 쪽으로 옮긴다. reduce면 바로 목표.
fn approach(a: f32, target: f32, dt: f32, secs: f32, reduce: bool) -> f32 {
    if reduce {
        return target;
    }
    let step = dt / secs;
    if a < target {
        (a + step).min(target)
    } else {
        (a - step).max(target)
    }
}

fn alpha_u8(a: f32) -> u8 {
    (a.clamp(0.0, 1.0) * 255.0) as u8
}

// 글자 폭이 avail 안에 들도록 줄이고 ..을 붙인다(모노스페이스 어림).
pub fn fit_mono(s: &str, avail: i32, size: i32) -> String {
    if ui_theme::est_mono_width(s, size) <= avail {
        return s.to_string();
    }
    let dots = ui_theme::est_mono_width("..", size);
    let mut out = String::new();
    for c in s.chars() {
        let mut t = out.clone();
        t.push(c);
        if ui_theme::est_mono_width(&t, size) + dots > avail {
            break;
        }
        out.push(c);
    }
    out.push_str("..");
    out
}

// "[E] 문 열기"를 키 부분과 설명 부분으로 나눈다. 대괄호가 없으면 키 부분은 비어 있다.
pub fn split_prompt(s: &str) -> (&str, &str) {
    if s.starts_with('[') {
        if let Some(i) = s.find(']') {
            let (a, b) = s.split_at(i + 1);
            return (a, b.trim_start());
        }
    }
    ("", s)
}

// 글자 하나의 그림자와 본문. rgb는 본문 색, alpha는 0~255.
fn shade(d: &mut RaylibDrawHandle<'_>, font: &UiFont, s: &str, x: i32, y: i32, size: i32, rgb: [u8; 3], alpha: u8, serif: bool) {
    if alpha == 0 || s.is_empty() {
        return;
    }
    let shadow = Color::new(14, 13, 12, ((SHADOW * alpha as u32) / 255) as u8);
    let main = Color::new(rgb[0], rgb[1], rgb[2], alpha);
    if serif {
        text::draw_serif(d, font, s, x + 1, y + 1, size, shadow);
        text::draw_serif(d, font, s, x, y, size, main);
    } else {
        text::draw_mono(d, font, s, x + 1, y + 1, size, shadow);
        text::draw_mono(d, font, s, x, y, size, main);
    }
}

// 자막 한 줄(하단 중앙, 세리프, 그림자 1px, 최대 폭 60%). ux_subs가 줄마다 부른다.
pub fn subtitle_line(d: &mut RaylibDrawHandle<'_>, font: &UiFont, s: &str, sw: i32, y: i32, px: i32, alpha: u8) {
    let t = ui_theme::theme();
    let line = ui_theme::fit_text(s, sw * 6 / 10, px);
    let x = (sw - ui_theme::est_width(&line, px)) / 2;
    shade(d, font, &line, x, y, px, t.bone, alpha, true);
}

// 현관이 닫혀도 실내에 있으면 청소 안내를 유지한다. 복도에서는 다음 호수를 알려 준다.
fn task(s: &GameState) -> Option<(&'static str, usize, usize)> {
    if crate::last_call::guide(s) { return None; }
    if s.map_id != MapId::House || crate::progress::loop_pending(&s.progress) {
        return None;
    }
    let house = objective::current_house(&s.progress.verified) + 1;
    if crate::map::house_at_pos(s.player.x, s.player.z) != Some(house) {
        let key = if house == 1 && !s.progress.visited[0] {
            "job.first"
        } else if house == 5 && s.progress.loops > 0 && !s.phone.shots.is_empty() {
            "job.return"
        } else { "job.enter" };
        return Some((key, house, 0));
    }
    if house == 1 {
        let key = if crate::first_print::ready(s) {
            if crate::phone::cup_reason(&s.map, &s.player, 1).is_none() { "job.camera" }
            else { "first.sofa" }
        } else if s.witness.watched < 0.38 && !crate::state_props::has(&s.props, 1, "cup_full") {
            "witness.first"
        } else {
            "first.paper"
        };
        return Some((key, house, 0));
    }
    let left = |cells: &[(usize,usize)], kind| cells.iter()
        .filter(|&&(x,y)| crate::map::house_at(x,y) == Some(house) && s.map.cells[y][x] == kind)
        .count();
    let (key, count) = match objective::next_step(&s.progress.verified, &s.progress.checks, true) {
        objective::Step::Trash => ("job.trash", left(&s.home.trash, 't')),
        objective::Step::Floor => ("job.stain", left(&s.home.stains, 's')),
        objective::Step::Window => ("job.window", 0),
        objective::Step::Photo => ("job.camera", 0),
        _ => return None,
    };
    Some((key, house, count))
}

// 플레이어가 대상을 향하고 있는가(정면 약 53도 안). 머리카락처럼 거리로 고르는 대상에 쓴다.
fn ahead(s: &GameState, wx: f32, wz: f32) -> bool {
    let (fx, fz) = forward(s.player.yaw);
    let dx = wx - s.player.x;
    let dz = wz - s.player.z;
    let d = (dx * dx + dz * dz).sqrt();
    d > 1e-4 && (dx * fx + dz * fz) / d > 0.6
}

// 지금 레티클이 가리키는 상호작용 문구 키. 우선순위는 interact::on_interact와 같다: 문 > 미확인 창문·거울 > 조사 > 소품 > 머리카락.
pub fn prompt_key(s: &GameState) -> Option<&'static str> {
    if let Some(k) = crate::witness::prompt(s) { return Some(k); }
    if s.map_id==MapId::House && crate::map::house_at_pos(s.player.x,s.player.z)==Some(1)
        && crate::phone::cup_reason(&s.map,&s.player,1).is_none() && s.witness.focus < 0.2
        && !interact::pickup_first(s) { return Some("witness.focus"); }
    if let Some(k) = crate::last_call::prompt(s) { return Some(k); }
    if let Some(i) = doors::door_in_front(&s.map, &s.player) {
        let locked = !doors::unlocked(&s.map, &s.progress, i) || (s.map_id == MapId::House && doors::day_locked(&s.map, &s.day_data, i));
        return Some(if locked {
            objective::lock_key(&s.progress)
        } else if s.map.doors[i].target {
            "hud.interact.close"
        } else {
            "hud.interact.open"
        });
    }
    if interact::pending_glass(s) || interact::pickup_first(s) {
        return render::prop_hint(s);
    }
    if s.map_id == MapId::House && s.player.pitch < -0.18 &&
        matches!(props::target(&s.map, &s.player), Some((_, _, 's'))) {
        return Some("job.hold");
    }
    if inspect::aimed(&s.inspect_targets, s.progress.day as u32, s.progress.loops, s.player.x / CELL, s.player.z / CELL, s.player.yaw).is_some() {
        return Some("hud.inspect.read");
    }
    if s.map_id != MapId::House { return None; }
    if let Some(k) = render::prop_hint(s) {
        return Some(k);
    }
    if let Some(pi) = interact::nearest_prop(s) {
        let pr = s.map.props[pi];
        if pr.kind == PropKind::Hair && ahead(s, pr.cx as f32 * CELL + CELL * 0.5, pr.cy as f32 * CELL + CELL * 0.5) {
            return Some("hud.interact.pick");
        }
    }
    None
}

// 매 프레임 상태를 갱신한다(그리기 전). 목표 바뀜, Tab 열기, 안내 전환, 닦기 막대.
pub fn tick(s: &mut GameState, dt: f32) {
    let reduce = s.cin.reduce_motion;
    let (obj, job, remaining) = task(s).map_or((None, 0, 0), |(key, n, count)| (Some(key), n, count));
    let phone_open = s.phone.open;
    let pk = prompt_key(s);
    let wiping = s.wipe_hold > 0.0;
    let h = &mut s.hud;
    if obj != h.obj_key || remaining != h.remaining || job != h.job {
        h.job = job;
        h.remaining = remaining;
        h.obj_key = obj;
        h.obj_t = 0.0;
    }
    if phone_open != h.phone_was || s.seq.as_ref().is_some_and(crate::sequence::input_locked) {
        h.obj_t = 0.0; // Tab을 열면 목표를 다시 보여 준다
    }
    h.phone_was = phone_open;
    h.obj_t += dt;
    let target = if pk.is_some() { 1.0 } else { 0.0 };
    h.prompt_a = approach(h.prompt_a, target, dt, PROMPT_FADE, reduce);
    if pk.is_some() {
        h.prompt = pk;
    }
    h.wipe_t = if wiping { WIPE_HOLD } else { (h.wipe_t - dt).max(0.0) };
}

// HUD 그리기(글자 해상도 창 위, 2D 블록 안).
pub fn draw(d: &mut RaylibDrawHandle<'_>, s: &GameState, texts: &Texts, font: &UiFont) {
    let sw = s.screen_w;
    let sh = s.screen_h;
    let lay = layout(sw, sh);
    let h = &s.hud;
    let t = ui_theme::theme();
    let reduce = s.cin.reduce_motion;

    if s.witness.focus > 0.65 && !s.phone.open && s.map_id == MapId::House { return; }
    // 목표 줄(좌상단, 모노, 뼈색)
    if !s.phone.open && let Some(key) = h.obj_key {
        let a = fade_alpha(h.obj_t, OBJ_HOLD, reduce);
        let goal = i18n::t(texts, key).replace("{n}", &h.job.to_string()).replace("{left}", &h.remaining.to_string());
        let text = fit_mono(&objective::keyed(&s.keys, &goal), lay.avail, lay.fs);
        shade(d, font, &text, lay.left, lay.obj_y, lay.fs, t.bone, alpha_u8(a), false);
    }

    // 알림(우상단, 한 줄, 모노 작게). 기간은 의뢰 메시지 창의 Feed가 정한다.
    if !s.phone.open && let Some(k) = s.client_msgs.current() {
        let text = fit_mono(&objective::keyed(&s.keys, &i18n::t(texts, k)), lay.avail, lay.fs_small);
        let x = lay.right - text::width_mono(font, &text, lay.fs_small);
        shade(d, font, &text, x, lay.obj_y, lay.fs_small, t.bone, 200, false);
    }

    // 행동 문구(하단 중앙 위)
    if !s.phone.open && let Some(k) = s.toast.current() {
        let text = i18n::t(texts, k);
        let x = (sw - text::width_mono(font, &text, lay.fs)) / 2;
        shade(d, font, &text, x, lay.toast_y, lay.fs, t.bone, 255, false);
    }

    if s.phone.open || s.inspect_win.open_key.is_some() {
        return;
    }

    // 상호작용 안내(하단 중앙). 키는 뼈색, 설명은 비활성 색.
    if let Some(k) = h.prompt {
        let a = alpha_u8(h.prompt_a);
        if a > 0 {
            let full = fit_mono(&objective::keyed(&s.keys, &i18n::t(texts, k)), sw - 2 * (lay.left + lay.bar.2 + 16), lay.fs);
            let (kp, rest) = split_prompt(&full);
            let x = (sw - text::width_mono(font, &full, lay.fs)) / 2;
            shade(d, font, kp, x, lay.prompt_y, lay.fs, t.bone, a, false);
            let rest_x = if kp.is_empty() { x } else { x + text::width_mono(font, &format!("{kp} "), lay.fs) };
            shade(d, font, rest, rest_x, lay.prompt_y, lay.fs, t.bone, a, false);
        }
    }

    // 닦기 진행 막대(우하단). 닦는 동안과 멈춘 뒤 1.5초만 보인다.
    if h.wipe_t > 0.0 && s.wipe_hold > 0. {
        let (bx, by, bw, bh) = lay.bar;
        let fill = (s.wipe_hold / props::WIPE_SECS).clamp(0.0, 1.0);
        d.draw_rectangle(bx, by, bw, bh, ui_theme::dim(102));
        d.draw_rectangle(bx, by, (bw as f32 * fill) as i32, bh, ui_theme::bone(255));
    }

    // 레티클(중앙 점). 상호작용 가능하면 3px 밝게, 아니면 2px 비활성 색.
    let a = h.prompt_a;
    let mix = |p: u8, q: u8| (p as f32 + (q as f32 - p as f32) * a) as u8;
    let c = Color::new(mix(t.dim[0], t.bone[0]), mix(t.dim[1], t.bone[1]), mix(t.dim[2], t.bone[2]), (89.0 + 166.0 * a) as u8);
    d.draw_circle(sw / 2, sh / 2, 1.0 + 0.5 * a, c);
}

#[cfg(test)]
mod tests {
    use super::*;

    // 나타남 0.25초, 유지, 0.4초 페이드 아웃. reduce면 즉시.
    #[test]
    fn fade_timing_matches_spec() {
        assert_eq!(fade_alpha(0.0, OBJ_HOLD, false), 0.0);
        assert!((fade_alpha(0.25, OBJ_HOLD, false) - 1.0).abs() < 1e-6);
        assert!((fade_alpha(3.0, OBJ_HOLD, false) - 1.0).abs() < 1e-6);
        assert!((fade_alpha(5.2, OBJ_HOLD, false) - 0.5).abs() < 1e-3);
        assert!(fade_alpha(5.5, OBJ_HOLD, false) < 1e-6);
        assert_eq!(fade_alpha(1.0, OBJ_HOLD, true), 1.0);
        assert_eq!(fade_alpha(6.0, OBJ_HOLD, true), 0.0);
    }

    // 전환 값은 목표 쪽으로만 움직이고 넘지 않는다.
    #[test]
    fn approach_moves_toward_target_and_stops() {
        assert!((approach(0.0, 1.0, 0.1, 0.25, false) - 0.4).abs() < 1e-5);
        assert_eq!(approach(0.9, 1.0, 1.0, 0.25, false), 1.0);
        assert_eq!(approach(0.5, 0.0, 1.0, 0.25, false), 0.0);
        assert_eq!(approach(0.0, 1.0, 0.0, 0.25, true), 1.0);
    }

    // 긴 문구도 주어진 폭 안에 든다.
    #[test]
    fn fit_mono_stays_in_width() {
        let long = "Settlement first. Check the work log on the phone. And more words here.";
        for size in [10, 14, 21] {
            let s = fit_mono(long, 300, size);
            assert!(ui_theme::est_mono_width(&s, size) <= 300, "{s}");
            assert!(s.ends_with(".."));
        }
        assert_eq!(fit_mono("짧다", 300, 14), "짧다");
    }

    // 대괄호 키와 설명을 나눈다.
    #[test]
    fn prompt_splits_key_from_label() {
        assert_eq!(split_prompt("[E] Open door"), ("[E]", "Open door"));
        assert_eq!(split_prompt("[E]  열기"), ("[E]", "열기"));
        assert_eq!(split_prompt("Press E to read"), ("", "Press E to read"));
    }

    // 작은 창(640x360)부터 1920x1080까지 목표, 알림, 안내, 막대가 서로 겹치지 않는다.
    #[test]
    fn hud_rects_do_not_overlap_in_small_window() {
        for (sw, sh) in [(640, 360), (1280, 720), (1920, 1080)] {
            let l = layout(sw, sh);
            let obj = fit_mono("Settlement first. Check the work log on the phone. Long line here to test.", l.avail, l.fs);
            let obj_right = l.left + ui_theme::est_mono_width(&obj, l.fs);
            assert!(obj_right <= sw / 2, "목표 줄이 왼쪽 절반을 넘음 {sw}x{sh}");
            let prompt = fit_mono("[E] Settlement first. Check the work log on the phone.", sw - 2 * (l.left + l.bar.2 + 16), l.fs);
            let pw = ui_theme::est_mono_width(&prompt, l.fs);
            let px = (sw - pw) / 2;
            let (bx, by, bw, bh) = l.bar;
            let overlap_x = px < bx + bw && bx < px + pw;
            let overlap_y = l.prompt_y < by + bh && by < l.prompt_y + l.fs;
            assert!(!(overlap_x && overlap_y), "안내와 막대가 겹침 {sw}x{sh}");
            assert!(l.toast_y + l.fs <= l.prompt_y, "행동 문구가 안내와 겹침 {sw}x{sh}");
            assert!(l.prompt_y + l.fs <= sh - l.fs, "안내가 화면 아래를 넘음 {sw}x{sh}");
        }
    }
}
