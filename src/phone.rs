// 폰: Tab으로 열고 닫는다. 열면 앱 목록이 먼저 나온다.
// 앱은 숫자키 1~7 또는 마우스 클릭으로 연다. 앱 안에서는 마우스 휠로 스크롤하고,
// Backspace 또는 아래 왼쪽 「뒤로」 칸으로 목록에 돌아간다.
// 인증샷 앱(7번)에서는 마우스 왼쪽 클릭이 셔터다. 폰이 열려 있으면 이 파일이 입력을 모두 받는다.
// 그리기는 phone_apps.rs, 앱별 규칙은 phone_rules.rs, 윤서 채팅은 phone_chat.rs, 줄바꿈은 phone_wrap.rs.
use raylib::prelude::*;

use crate::checklist;
use crate::cinema; // v9: 영화 연출(폰 들기, 셔터)
use crate::game::GameState;
use crate::map::{cell_of, door_index_at, house_at_pos, is_solid_char, Map, PropKind, CELL};
use crate::messages::{self, Feed};
use crate::phone_chat::{self, Answer, Chat};
use crate::phone_rules::{self, App, APPS};
use crate::player::{self, Player, EYE_H};
use crate::progress;
use crate::steam;
use crate::phone_skin;

pub const MAX_SHOT_DIST: f32 = 4.0; // 인증 가능한 최대 거리(m)
pub const VIEW_COS: f32 = 0.82; // 수평 시야 약 35도 안
pub const VIEW_PITCH: f32 = 0.6; // 위아래 허용 각(라디안)
pub const BATTERY_SECS: f32 = 900.0; // 폰을 여는 동안 15분에 배터리가 다 닳는다
pub const PHONE_W: i32 = 360; // v14: 명세 2-1 패널 폭
pub const PHONE_H: i32 = 640; // v14: 명세 2-1 패널 높이
pub const SCROLL_MAX: f32 = 4000.0; // 스크롤 위쪽 한계(픽셀). 그리기 쪽에서 한 번 더 줄인다.
const WHEEL_STEP: f32 = 24.0; // 휠 한 칸의 스크롤 양(픽셀)
const WATER_HEIGHT: f32 = 0.1; // 컵 윗부분 높이(카메라 목표점)

// 숫자키 1~7. 순서는 phone_rules::APPS와 같다.
const DIGIT_KEYS: [KeyboardKey; 8] = [
    KeyboardKey::KEY_ONE,
    KeyboardKey::KEY_TWO,
    KeyboardKey::KEY_THREE,
    KeyboardKey::KEY_FOUR,
    KeyboardKey::KEY_FIVE,
    KeyboardKey::KEY_SIX,
    KeyboardKey::KEY_SEVEN,
    KeyboardKey::KEY_EIGHT, // v12: 8은 인증샷(APPS 여덟 번째)
];

pub struct Shot {
    pub house: usize,
    pub clock: String,
}

pub struct Phone {
    pub open: bool,
    pub battery: f32, // 1.0 ~ 0.0
    pub status: Feed,
    pub shots: Vec<Shot>,
    pub app: Option<App>, // None이면 앱 목록
    pub scroll: f32,      // 앱 안 스크롤 위치(픽셀)
    pub chat: Chat,       // 윤서 채팅의 답 기록(세이브에는 아직 안 들어간다)
    pub sel: usize,       // v14: 목록에서 고른 줄(위·아래 키로 옮긴다)
    pub app_s: f32,       // v14: 폰을 열거나 앱을 연 게임 시각(타자기와 켜짐 효과의 기준)
}

impl Phone {
    pub fn new() -> Phone {
        Phone {
            open: false,
            battery: 1.0,
            status: Feed::new(),
            shots: Vec::new(),
            app: None,
            scroll: 0.0,
            chat: Chat::default(),
            sel: 0,
            app_s: 0.0,
        }
    }
}

// 폰 창의 왼쪽 위 모서리(화면 픽셀). 그리기와 클릭 판정이 같이 쓴다.
pub fn frame_origin(sw: i32, sh: i32) -> (i32, i32) {
    (sw - PHONE_W - 64, (sh - PHONE_H) / 2)
}

pub fn toggle(s: &mut GameState) {
    s.phone.open = !s.phone.open;
    s.phone.app = None; // 열 때마다 목록부터
    s.phone.app_s = s.clock_s; // v14: 켜짐 효과 시작
    s.phone.scroll = 0.0;
    cinema::set_phone_raised(&mut s.cin, s.phone.open); // v9: 폰을 들면 화면이 조금 올라간다
}

// 폰이 열려 있는 동안 매 프레임: 배터리와 상태 문구 시간만 센다.
// 게임 시계와 움직임은 그대로 간다(v7과 같다). 폰 때문에 멈추지 않는다.
pub fn update(s: &mut GameState, dt: f32) {
    if s.phone.open {
        s.phone.battery = (s.phone.battery - dt / BATTERY_SECS).max(0.0);
    }
    s.phone.status.tick(dt);
}

// 폰이 열려 있을 때의 입력 전부. game.rs는 폰이 열린 프레임에 이것만 부른다.
// 같은 프레임에 E 상호작용과 얼룩 닦기는 game.rs에서 막는다(폰이 열리면 쓰지 않는다).
pub fn input(s: &mut GameState, rl: &RaylibHandle) {
    if !s.phone.open {
        return;
    }
    // [menus_ux] 근무 기록에서 루프 4회 이후 선택: 1 계속 근무, 2 근무 종료
    if s.phone.app == Some(App::Log) && crate::phone_log::end_offered(s.progress.loops) {
        if rl.is_key_pressed(KeyboardKey::KEY_ONE) {
            pick_log_choice(s, 0);
            return;
        }
        if rl.is_key_pressed(KeyboardKey::KEY_TWO) {
            pick_log_choice(s, 1);
            return;
        }
    }
    // 숫자키: 앱 전환(목록이든 앱 안이든)
    for (i, key) in DIGIT_KEYS.iter().enumerate() {
        if rl.is_key_pressed(*key) {
            open_app(s, APPS[i]);
        }
    }
    // v14: 목록에서 위·아래로 줄을 고르고 Enter로 연다
    if s.phone.app.is_none() {
        if rl.is_key_pressed(KeyboardKey::KEY_DOWN) {
            s.phone.sel = (s.phone.sel + 1) % APPS.len();
        }
        if rl.is_key_pressed(KeyboardKey::KEY_UP) {
            s.phone.sel = (s.phone.sel + APPS.len() - 1) % APPS.len();
        }
        if rl.is_key_pressed(KeyboardKey::KEY_ENTER) {
            open_app(s, APPS[s.phone.sel]);
        }
    }
    if rl.is_key_pressed(KeyboardKey::KEY_BACKSPACE) {
        close_app(s);
    }
    // 휠: 앱 안에서만 스크롤한다
    let wheel = rl.get_mouse_wheel_move();
    if s.phone.app.is_some() && wheel != 0.0 {
        s.phone.scroll = (s.phone.scroll - wheel * WHEEL_STEP).clamp(0.0, SCROLL_MAX);
    }
    // 마우스 왼쪽 클릭
    if rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT) {
        let m = rl.get_mouse_position();
        click(s, m.x as i32, m.y as i32);
    }
}

// [menus_ux] 근무 기록 선택: 0은 계속 근무(폰을 닫는다), 1은 근무 종료(크레딧 시퀀스를 튼다)
fn pick_log_choice(s: &mut GameState, i: usize) {
    toggle(s);
    if i == 1 {
        crate::game::start_sequence(s, crate::sequence::credits());
    }
}

// 클릭 한 번을 처리한다. (mx, my)는 화면 픽셀.
fn click(s: &mut GameState, mx: i32, my: i32) {
    let (x0, y0) = frame_origin(s.screen_w, s.screen_h);
    // 뒤로 칸(앱 안에서만 보인다)
    if s.phone.app.is_some() && hit(mx, my, back_rect(x0, y0)) {
        close_app(s);
        return;
    }
    match s.phone.app {
        None => {
            if let Some(i) = list_row_at(mx, my, x0, y0) {
                open_app(s, APPS[i]);
            }
        }
        Some(App::Camera) => take_shot(s), // 인증샷 앱: 클릭이 셔터
        Some(App::Chat) => {
            if phone_chat::choice_visible(&s.phone.chat, day_of(s)) {
                if hit(mx, my, choice_rect(x0, y0, 0)) {
                    answer_chat(s, Answer::Yes);
                } else if hit(mx, my, choice_rect(x0, y0, 1)) {
                    answer_chat(s, Answer::No);
                }
            }
        }
        Some(App::Log) => {
            // [menus_ux] 근무 기록의 선택 두 칸
            if crate::phone_log::end_offered(s.progress.loops) {
                if hit(mx, my, choice_rect(x0, y0, 0)) {
                    pick_log_choice(s, 0);
                } else if hit(mx, my, choice_rect(x0, y0, 1)) {
                    pick_log_choice(s, 1);
                }
            }
        }
        Some(_) => {}
    }
}

// 목록 칸 위치(왼쪽 위 기준). 칸 i는 앱 APPS[i].
pub fn list_row_rect(x0: i32, y0: i32, i: usize) -> (i32, i32, i32, i32) {
    (x0 + 24, y0 + phone_skin::STATUS_H + 40 + i as i32 * phone_skin::ROW_H, PHONE_W - 48, phone_skin::ROW_H)
}

// 목록에서 클릭한 칸 번호. 칸이 없거나 아직 열 수 없는 앱이면 None.
fn list_row_at(mx: i32, my: i32, x0: i32, y0: i32) -> Option<usize> {
    (0..APPS.len()).find(|&i| hit(mx, my, list_row_rect(x0, y0, i)))
}

// 뒤로 칸: 아래 왼쪽
pub fn back_rect(x0: i32, y0: i32) -> (i32, i32, i32, i32) {
    (x0 + 12, y0 + PHONE_H - 44, 90, 32)
}

// 채팅 선택지 칸(0: 예, 1: 아니오). 아래쪽 두 줄.
pub fn choice_rect(x0: i32, y0: i32, i: usize) -> (i32, i32, i32, i32) {
    (x0 + 12, y0 + PHONE_H - 160 + i as i32 * 36, PHONE_W - 24, 30)
}

pub fn hit(mx: i32, my: i32, r: (i32, i32, i32, i32)) -> bool {
    mx >= r.0 && mx < r.0 + r.2 && my >= r.1 && my < r.1 + r.3
}

// 지금 게임 날(1~5). 날 값이 범위를 벗어나도 1~5로 맞춘다.
pub fn day_of(s: &GameState) -> usize {
    (s.progress.day as usize).clamp(1, 5)
}

// 앱을 연다. 아직 목록에 없는 앱(날짜 조건)이면 아무 일도 없다.
pub fn open_app(s: &mut GameState, app: App) {
    if !phone_rules::app_visible(app, day_of(s)) {
        return;
    }
    s.phone.app = Some(app);
    s.phone.scroll = 0.0;
    s.phone.app_s = s.clock_s; // v14: 타자기 시작
}

pub fn close_app(s: &mut GameState) {
    s.phone.app = None;
    s.phone.scroll = 0.0;
}

// 채팅 답을 기록한다. 답은 한 번만 받는다. 이야기 가지는 바뀌지 않는다.
fn answer_chat(s: &mut GameState, a: Answer) {
    phone_chat::answer(&mut s.phone.chat, a);
}

// 인증샷 앱이 지금 열려 있는지(game.rs는 이 값과 상관없이 폰 입력을 한 곳에서 받는다)
#[allow(dead_code)] // 아직 입력 분기에서 직접 안 쓴다. 입력 분기에 연결하면 이 줄을 지운다
pub fn camera_open(s: &GameState) -> bool {
    s.phone.open && s.phone.app == Some(App::Camera)
}

// 인증샷: 기록은 항상 남기고, 물 컵이 보이고 필수 항목이 끝났으면 인증한다
pub fn take_shot(s: &mut GameState) {
    let Some(house) = house_at_pos(s.player.x, s.player.z) else {
        s.phone.status.push("phone.status.need_water", messages::TOAST_SECS);
        return;
    };
    // v10: 세트피스 B8 동안 폰 시계가 3분 거꾸로 간다(setpiece::clock_shown)
    let clock = crate::setpiece::clock_text(crate::setpiece::clock_shown(s.clock_min, s.setpiece_live.active == Some(7)));
    s.phone.shots.push(Shot { house, clock });
    cinema::on_shutter(&mut s.cin, s.clock_s); // v9: 셔터 손 흔들림과 플래시
    if let Some(a) = s.audio.as_mut() {
        a.play_shutter(); // 셔터 소리
    }
    s.phone.status.push("phone.status.saved", 2.0);

    if cup_reason(&s.map, &s.player, house).is_none() {
        let idx = house - 1;
        if !s.progress.verified[idx] && !checklist::ready_for_photo(&s.progress.checks[idx]) {
            s.phone.status.push(phone_rules::missing_required(&s.progress.checks[idx]).unwrap_or("chk.need"), 2.5); // 남은 필수 항목 하나를 이름으로 알린다
            return;
        }
        s.phone.status.push("phone.status.verified", 2.5);
        if !s.progress.verified[idx] {
            if let Some(ev) = progress::mark_verified(s, house) {
                messages::on_event(s, ev);
            }
        }
    } else {
        steam::unlock("ACH_EMPTY_SHOT"); // 집 안에서 컵이 안 보이는 사진
        let reason = cup_reason(&s.map, &s.player, house).unwrap_or("phone.status.need_water");
        s.phone.status.push(reason, 2.5);
    }
}

// 같은 집의 물 컵이 카메라 방향, 거리, 가림 없이 화면 안에 있는지. 있으면 None, 없으면 이유 키.
pub(crate) fn cup_reason(map: &Map, p: &Player, house: usize) -> Option<&'static str> {
    let Some(pr) = map
        .props
        .iter()
        .find(|pr| pr.kind == PropKind::Water && pr.house() == house)
    else {
        return Some("phone.status.need_water");
    };
    let wx = pr.cx as f32 * CELL + CELL * 0.5;
    let wz = pr.cy as f32 * CELL + CELL * 0.5;
    let (dx, dz) = (wx - p.x, wz - p.z);
    let dist = (dx * dx + dz * dz).sqrt();
    let (fx, fz) = player::forward(p.yaw);
    let cos = if dist < 0.01 { 0.0 } else { (dx * fx + dz * fz) / dist };
    let want_pitch = (WATER_HEIGHT - EYE_H).atan2(dist.max(0.01));
    let pitch_err = (p.pitch - want_pitch).abs();
    let blocked = sight_blocked(map, p.x, p.z, dx, dz, dist);
    view_reason(dist, cos, pitch_err, blocked)
}

// 조준 판정의 실패 이유. 순서가 곧 우선순위다: 거리, 좌우, 높이, 가림. 모두 맞으면 None.
pub fn view_reason(dist: f32, cos: f32, pitch_err: f32, blocked: bool) -> Option<&'static str> {
    if dist > MAX_SHOT_DIST {
        return Some("phone.shot.far");
    }
    if dist < 0.01 {
        return Some("phone.shot.near");
    }
    if cos < VIEW_COS {
        return Some("phone.shot.side");
    }
    if pitch_err > VIEW_PITCH {
        return Some("phone.shot.pitch");
    }
    if blocked {
        return Some("phone.shot.blocked");
    }
    None
}

// 카메라에서 컵까지 0.1m 간격으로 시선을 따라가며 가리는 것이 있는지
fn sight_blocked(map: &Map, px: f32, pz: f32, dx: f32, dz: f32, dist: f32) -> bool {
    let steps = (dist / 0.1) as i32;
    (1..steps).any(|i| {
        let t = i as f32 / steps as f32;
        blocks_sight(map, px + dx * t, pz + dz * t)
    })
}

// 시야 가림 판정. 폰 화면은 세계 안에 아무것도 놓지 않으므로 이 함수는 폰과 상관없이 그대로 둔다.
fn blocks_sight(map: &Map, x: f32, z: f32) -> bool {
    let Some((cx, cy)) = cell_of(x, z) else {
        return true;
    };
    if cx >= map.w || cy >= map.h {
        return true;
    }
    match map.cells[cy][cx] {
        'D' | 'I' => door_index_at(map, cx, cy).map_or(true, |i| map.doors[i].open < 0.5),
        c => is_solid_char(c),
    }
}

#[cfg(test)]
mod v12_tests {
    use super::*;
    use crate::phone_rules::APPS;

    #[test]
    fn shot_reason_order_and_keys() {
        assert_eq!(view_reason(5.0, 1.0, 0.0, false), Some("phone.shot.far"));
        assert_eq!(view_reason(0.001, 1.0, 0.0, false), Some("phone.shot.near"));
        assert_eq!(view_reason(1.0, 0.5, 0.0, false), Some("phone.shot.side"));
        assert_eq!(view_reason(1.0, 1.0, 1.0, false), Some("phone.shot.pitch"));
        assert_eq!(view_reason(1.0, 1.0, 0.0, true), Some("phone.shot.blocked"));
        assert_eq!(view_reason(1.0, 1.0, 0.0, false), None);
        // 멀고 가려져 있으면 거리 이유가 먼저다
        assert_eq!(view_reason(5.0, 0.0, 0.0, true), Some("phone.shot.far"));
    }

    #[test]
    fn digit_keys_cover_all_apps() {
        assert_eq!(DIGIT_KEYS.len(), APPS.len());
        assert_eq!(APPS.len(), 8);
    }

    #[test]
    fn v12_phone_keys_in_both_languages() {
        let en = include_str!("../data/lang/en_phone_v12_add.txt");
        let ko = include_str!("../data/lang/ko_phone_v12_add.txt");
        for k in ["phone.shot.far", "phone.shot.near", "phone.shot.side", "phone.shot.pitch", "phone.shot.blocked", "chk.need.trash", "chk.need.floor", "chk.need.window"] {
            assert!(en.contains(&format!("{k}=")), "en 빠진 키 {k}");
            assert!(ko.contains(&format!("{k}=")), "ko 빠진 키 {k}");
        }
    }
}

// 게임 안 시각 HH:MM
pub fn clock_text(min: f32) -> String {
    let m = (min as i64).rem_euclid(24 * 60);
    format!("{:02}:{:02}", m / 60, m % 60)
}
