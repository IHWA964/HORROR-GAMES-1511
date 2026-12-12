// 폰 앱 그리기: 앱 목록, 의뢰 이력, 후기, 공지, 윤서 채팅, 사진첩, 체크리스트, 인증샷 목록.
// 글은 전부 키로 가져오고, 긴 글은 phone_wrap::wrap으로 줄을 나눈다.
// 앱 안의 글 줄은 스크롤(phone.scroll)만큼 위로 올라간다. 목록, 뒤로 칸, 선택지, 상태 문구는 움직이지 않는다.
#![allow(dead_code)]

use raylib::prelude::*;

use crate::checklist;
use crate::game::GameState;
use crate::i18n::{self, Texts};
use crate::phone::{self, PHONE_H, PHONE_W};
use crate::phone_chat;
use crate::phone_rules::{self, App, APPS};
use crate::phone_wrap;
use crate::phone_skin::{self, pt as text};
use crate::text::UiFont;

const LINE: i32 = 22; // v14: 줄 간격 22(명세 2-3) // 본문 한 줄의 높이(픽셀)
const BODY: i32 = 15; // v14: 본문 15 // 본문 글자 크기
const PAD: i32 = 24; // v14: 좌측 여백 24 // 안쪽 여백
const TOP: i32 = 52; // 앱 안 글이 시작하는 높이(폰 위쪽부터)
const BOTTOM: i32 = 96; // 아래쪽 칸(뒤로, 상태 문구)이 차지하는 높이

const HEAD_COL: Color = Color::new(255, 240, 200, 255);
const SENDER_COL: Color = Color::new(170, 200, 230, 255);
const DIM_COL: Color = Color::new(180, 180, 180, 255);
const SOFT_COL: Color = Color::new(230, 230, 240, 255);

type Lines = Vec<(String, Color)>;

// 폰 그리기 진입점. 폰이 닫혀 있으면 아무것도 그리지 않는다.
pub fn draw(d: &mut RaylibDrawHandle<'_>, thread: &RaylibThread, s: &GameState, texts: &Texts, font: &UiFont, fx: &crate::postfx::PostFx) {
    if !s.phone.open {
        return;
    }
    let (x0, y0, w, h) = phone::panel_rect(s.screen_w, s.screen_h, s.phone.app);
    phone_skin::draw_backdrop(d, s.screen_w, s.screen_h, s.phone.app);
    phone_skin::draw_frame(d, x0, y0, w, h);
    if h == PHONE_H {
        phone_skin::draw_status(d, font, x0, y0, w, s.phone.battery);
    }
    match s.phone.app {
        None => draw_list(d, s, texts, font, x0, y0),
        Some(app) => {
            draw_back(d, texts, font, x0, y0, h);
            if app == App::Album {
                crate::album::draw(d, thread, s, texts, font, x0, y0, h);
            } else if app == App::Camera {
                if h == PHONE_H {
                    draw_camera(d, thread, s, texts, font, x0, y0, fx);
                }
                draw_shutter(d, texts, font, x0, y0 + h - 44);
            } else {
                draw_app(d, s, app, texts, font, x0, y0);
            }
        }
    }
    // 상태 문구(셔터 문구 등). 목록에서도 보인다.
    let hint = || phone::camera_open(s).then(|| phone::aim_hint(s));
    if s.phone.app != Some(App::Album) && let Some(k) = s.phone.status.current().or_else(hint) {
        let msg = i18n::t(texts, k);
        for (i, line) in phone_wrap::wrap(font, &msg, BODY, w - PAD * 2).iter().enumerate() {
            text::draw(d, font, line, x0 + PAD, y0 + h - 84 + i as i32 * 18, BODY, HEAD_COL);
        }
    }
    // Tab의 켜짐 연출은 유지하되, 카메라로 넘어갈 때 셔터 안내까지 다시 가리지 않는다.
    let skip_power_on = s.cin.reduce_motion || phone::camera_open(s) || s.phone.app == Some(App::Album);
    phone_skin::draw_overlays(d, x0, y0, w, h, s.phone.battery, s.clock_s - s.phone.app_s, skip_power_on, s.access.reduce_flicker, s.clock_s);
}

// 배터리 칸(오른쪽 위). 낮으면 경고 문구를 왼쪽에 쓴다.
fn draw_battery(d: &mut RaylibDrawHandle<'_>, s: &GameState, texts: &Texts, font: &UiFont, x0: i32, y0: i32) {
    let frame = Color::new(220, 220, 220, 200);
    let bx = x0 + PHONE_W - 62;
    let by = y0 + 14;
    d.draw_rectangle_lines(bx, by, 44, 18, frame);
    let fill = (40.0 * s.phone.battery) as i32;
    let col = if s.phone.battery < 0.2 {
        Color::new(255, 120, 120, 230)
    } else {
        Color::new(200, 230, 200, 230)
    };
    d.draw_rectangle(bx + 2, by + 2, fill, 14, col);
    if s.phone.battery < 0.2 {
        let warn = Color::new(255, 120, 120, 255);
        text::draw(d, font, &i18n::t(texts, "phone.battery.low"), x0 + PAD, y0 + 12, 18, warn);
    }
}

// 앱 목록: 앱 칸 일곱 개. 날짜 조건에 안 맞는 앱은 흐리게 그리고 열리지 않는다.
fn draw_list(d: &mut RaylibDrawHandle<'_>, s: &GameState, texts: &Texts, font: &UiFont, x0: i32, y0: i32) {
    text::draw(d, font, &i18n::t(texts, "app.list.client"), x0 + PAD, y0 + phone_skin::STATUS_H + 12, 15, Color::WHITE);
    let day = phone::day_of(s);
    for (i, app) in APPS.iter().enumerate() {
        let (rx, ry, _rw, _rh) = phone::list_row_rect(x0, y0, i);
        let shown = phone_rules::app_visible(*app, day);
        let sel = i == s.phone.sel;
        let col = if sel && shown { Color::WHITE } else { Color::new(110, 110, 110, 255) };
        let mark = if sel { "> " } else { "  " };
        let label = format!("{}{}  {}", mark, i + 1, i18n::t(texts, app.name_key()));
        text::draw(d, font, &label, rx, ry + 10, 15, col);
    }
}

// 뒤로 칸(앱 안에서만)
fn draw_back(d: &mut RaylibDrawHandle<'_>, texts: &Texts, font: &UiFont, x0: i32, y0: i32, h: i32) {
    let (rx, ry, rw, rh) = phone::back_rect(x0, y0, h);
    d.draw_rectangle_lines(rx, ry, rw, rh, Color::new(220, 220, 220, 160));
    text::draw(d, font, &i18n::t(texts, "phone.app.back"), rx + 8, ry + 6, 18, Color::WHITE);
}

// 뒤로 칸 옆에 고정한다. 마우스의 왼쪽 버튼만 채워서 셔터 입력을 나타낸다.
fn draw_shutter(d: &mut RaylibDrawHandle<'_>, texts: &Texts, font: &UiFont, x0: i32, y: i32) {
    let x = x0 + 114;
    d.draw_rectangle_lines(x, y, PHONE_W - 126, 32, phone_skin::INK);
    d.draw_rectangle_lines(x + 12, y + 6, 14, 20, phone_skin::INK);
    d.draw_rectangle(x + 12, y + 6, 7, 9, phone_skin::INK);
    d.draw_rectangle(x + 19, y + 14, 7, 1, phone_skin::INK);
    text::draw(d, font, &i18n::t(texts, "chk.photo"), x + 36, y + 8, BODY, HEAD_COL);
}

// 앱 안 그림. 글 줄을 모두 만든 뒤 스크롤만큼 올려서, 보이는 범위 안 줄만 그린다.
fn draw_app(d: &mut RaylibDrawHandle<'_>, s: &GameState, app: App, texts: &Texts, font: &UiFont, x0: i32, y0: i32) {
    let day = phone::day_of(s);
    let loops = s.progress.loops;
    let wrap_w = PHONE_W - PAD * 2;
    let mut lines: Lines = Vec::new();
    match app {
        App::Client => client_lines(texts, day, loops, font, wrap_w, &mut lines),
        App::Review => review_lines(texts, day, loops, font, wrap_w, &mut lines),
        App::Notice => notice_lines(texts, day, loops, font, wrap_w, &mut lines),
        App::Chat => chat_lines(s, texts, day, loops, font, wrap_w, &mut lines),
        App::Album => return,
        App::Checklist => checklist_lines(s, texts, font, wrap_w, &mut lines),
        App::Log => log_lines(s, texts, &mut lines),
        App::Camera => return, // 라이브 프리뷰는 별도로 그린다.
    }
    let top = y0 + TOP;
    let bottom = if app==App::Chat && phone_chat::choice_visible(&s.phone.chat,day) {
        phone::choice_rect(x0,y0,0).1 - LINE
    } else { y0 + PHONE_H - BOTTOM };
    let mut y = top - s.phone.scroll as i32;
    let mut budget = phone_skin::type_budget(s.clock_s - s.phone.app_s, s.cin.reduce_motion);
    for (line, col) in &lines {
        let shown = phone_skin::typed_prefix(line, &mut budget); // v14: 타자기 출력
        if y >= top - LINE && y < bottom {
            text::draw(d, font, &shown, x0 + PAD, y, BODY, *col);
        }
        y += LINE;
    }
    if app == App::Log && crate::phone_log::end_offered(s.progress.loops) {
        // [menus_ux] 근무 기록의 선택 두 칸(계속 근무, 근무 종료)
        for (i, key) in crate::phone_log::choice_keys(s.progress.loops).iter().enumerate() {
            let (rx, ry, rw, rh) = phone::choice_rect(x0, y0, i);
            d.draw_rectangle_lines(rx, ry, rw, rh, Color::new(220, 220, 220, 160));
            text::draw(d, font, &i18n::t(texts, *key), rx + 8, ry + 5, 18, Color::WHITE);
        }
    }
    if app == App::Chat && phone_chat::choice_visible(&s.phone.chat, day) {
        draw_choices(d, texts, font, x0, y0);
    }
}

// 채팅 선택지 두 칸(예, 아니오). 답하면 사라진다.
fn draw_choices(d: &mut RaylibDrawHandle<'_>, texts: &Texts, font: &UiFont, x0: i32, y0: i32) {
    for (i, key) in phone_chat::CHOICE_KEYS.iter().enumerate() {
        let (rx, ry, rw, rh) = phone::choice_rect(x0, y0, i);
        d.draw_rectangle_lines(rx, ry, rw, rh, Color::new(220, 220, 220, 160));
        text::draw(d, font, &i18n::t(texts, key), rx + 8, ry + 5, 18, Color::WHITE);
    }
}

// 글 한 덩어리를 줄로 나눠 넣는다. 덩어리 뒤에 빈 줄 하나를 둔다.
fn push_text(out: &mut Lines, font: &UiFont, texts: &Texts, key: &str, width: i32, col: Color) {
    let body = i18n::t(texts, key);
    for line in phone_wrap::wrap(font, &body, BODY, width) {
        out.push((line, col));
    }
    out.push((String::new(), col));
}

// 제목 한 줄
fn push_head(out: &mut Lines, texts: &Texts, key: &str) {
    out.push((i18n::t(texts, key), HEAD_COL));
}

// 날짜 머리글 "[N일차]"
fn push_day(out: &mut Lines, texts: &Texts, day: usize) {
    let label = i18n::t(texts, "app.time.day").replace("{day}", &day.to_string());
    out.push((format!("[{label}]"), DIM_COL));
}

// 의뢰 이력: 날짜 머리글 아래에 그 날 메시지를 적힌 순서로 쓴다.
// 루프 조건 메시지는 맨 아래에 붙는다. 루프 3회 이후 발신은 관리실이다.
fn client_lines(texts: &Texts, day: usize, loops: u32, font: &UiFont, w: i32, out: &mut Lines) {
    push_head(out, texts, "app.client.title");
    for d in (1..=day).rev() {
        push_day(out, texts, d);
        for key in phone_rules::day_keys(phone_rules::CLIENT_RULES, d) {
            out.push((format!("{}:", i18n::t(texts, "msg.sender.client")), SENDER_COL));
            push_text(out, font, texts, key, w, Color::WHITE);
        }
    }
    for key in phone_rules::loop_keys(phone_rules::CLIENT_RULES, loops) {
        let sender = if loops >= 3 { "msg.sender.office" } else { "msg.sender.client" };
        out.push((format!("{}:", i18n::t(texts, sender)), SENDER_COL));
        push_text(out, font, texts, key, w, Color::WHITE);
    }
}

// 후기: 날짜 조건(집 후기, 익명 후기)과 루프 조건(문이 두 개)
fn review_lines(texts: &Texts, day: usize, loops: u32, font: &UiFont, w: i32, out: &mut Lines) {
    push_head(out, texts, "app.review.title");
    if day < 2 {
        push_text(out, font, texts, "app.empty.none", w, Color::WHITE);
        return;
    }
    for d in 1..=day {
        for key in phone_rules::day_keys(phone_rules::REVIEW_RULES, d) {
            push_text(out, font, texts, key, w, Color::WHITE);
        }
    }
    for key in phone_rules::loop_keys(phone_rules::REVIEW_RULES, loops) {
        push_text(out, font, texts, key, w, Color::WHITE);
    }
}

// 건물 공지(관리실): 날짜별 공지와 루프 조건 공지
fn notice_lines(texts: &Texts, day: usize, loops: u32, font: &UiFont, w: i32, out: &mut Lines) {
    push_head(out, texts, "app.notice.title");
    for d in 1..=day {
        for key in phone_rules::day_keys(phone_rules::NOTICE_RULES, d) {
            push_text(out, font, texts, key, w, Color::WHITE);
        }
    }
    for key in phone_rules::loop_keys(phone_rules::NOTICE_RULES, loops) {
        push_text(out, font, texts, key, w, Color::WHITE);
    }
}

// 윤서 채팅: 3일차부터. 선택지 칸은 draw_app 뒤에 따로 그린다.
fn chat_lines(s: &GameState, texts: &Texts, day: usize, loops: u32, font: &UiFont, w: i32, out: &mut Lines) {
    push_head(out, texts, "app.chat.title");
    if day < 3 {
        push_text(out, font, texts, "app.empty.none", w, Color::WHITE);
        return;
    }
    for key in phone_chat::lines(&s.phone.chat, day, loops) {
        // v14: 발신은 "나:", 수신(윤서)은 "상대:" 접두. 말풍선 없이 줄 목록.
        if key.starts_with("app.chat.yoon.reply.") && let Some(answer)=s.phone.chat.answer {
            let i = if answer == phone_chat::Answer::Yes { 0 } else { 1 };
            let me = format!("{} {}",i18n::t(texts,"phone.chat.me"),i18n::t(texts,phone_chat::CHOICE_KEYS[i]));
            for line in phone_wrap::wrap(font,&me,BODY,w) { out.push((line,HEAD_COL)); }
            out.push((String::new(),SOFT_COL));
        }
        let who="phone.chat.them";
        let body = format!("{} {}", i18n::t(texts, who), i18n::t(texts, key));
        for line in phone_wrap::wrap(font, &body, BODY, w) {
            out.push((line, SOFT_COL));
        }
        out.push((String::new(), SOFT_COL));
    }
}

// 근무 기록 앱: 루프, 닦은 얼룩, 주운 머리카락, 남은 집(phone_log::rows)
fn log_lines(s: &GameState, texts: &Texts, out: &mut Lines) {
    push_head(out, texts, "log.title");
    for row in crate::phone_log::rows(&s.stats) {
        out.push((format!("{}: {}", i18n::t(texts, row.key), row.value), SOFT_COL));
    }
    if crate::phone_log::end_offered(s.progress.loops) {
        out.push((i18n::t(texts, "log.note.loop4"), DIM_COL));
    }
}

// 인증샷 앱: 찍은 목록과 안내. 셔터는 마우스 왼쪽 클릭(phone.rs).
fn draw_camera(d: &mut RaylibDrawHandle<'_>, thread: &RaylibThread, s: &GameState, texts: &Texts, font: &UiFont,
               x0: i32, y0: i32, fx: &crate::postfx::PostFx) {
    let x = x0 + PAD;
    let w = PHONE_W - PAD * 2;
    let unit = |n: usize| i18n::t(texts, "phone.camera.unit").replace("{n}", &n.to_string());
    text::draw(d, font, &i18n::t(texts, "phone.button.photo"), x, y0 + 42, 20, HEAD_COL);
    let house = (s.map_id == crate::world::MapId::House).then(|| crate::map::house_at_pos(s.player.x, s.player.z)).flatten();
    if let Some(n) = house {
        text::draw(d, font, &unit(n), x+w-76, y0+45, BODY, HEAD_COL);
    }
    let dst = Rectangle::new(x as f32, (y0+78) as f32, w as f32, 188.);
    let frozen = if let Some(i) = crate::echo::index(s) {
        s.clock_s < s.call.negatives.until && crate::echo::print(d, thread, s, i, dst)
    } else { s.clock_s < s.phone.roll.until &&
        crate::album::print(d, thread, s, s.phone.shots.len().saturating_sub(1), dst, false) };
    if !frozen && let Some(view) = fx.finder {
        d.draw_texture_pro(&fx.target, view.preview(fx.th), dst, Vector2::zero(), 0., Color::new(222,255,222,255));
    }
    if crate::echo::index(s).is_some() {
        for (i,k) in ["call.lobby1","call.base1","call.roof1"].iter().enumerate() {
            let y = y0 + 282 + 67*i as i32;
            let rect = Rectangle::new(x as f32, y as f32, 91., 55.);
            if !crate::echo::print(d,thread,s,i,rect) {
                d.draw_rectangle_lines(x,y,91,55,phone_skin::INK_DIM);
            }
            text::draw(d,font,&i18n::t(texts,k), x+104,y+17,BODY,HEAD_COL);
        }
        text::draw(d,font,&i18n::t(texts,"call.aim"),x,y0+495,15,HEAD_COL);
        return;
    }
    let help = if s.phone.shots.is_empty() { "film.aim" } else { "film.open" };
    if !s.phone.shots.is_empty() && !frozen {
        let aim = i18n::t(texts, "film.aim");
        text::draw(d, font, &aim, x+w-crate::text::width_mono(font,&aim,14), y0+350, 14, HEAD_COL);
    }
    let label = i18n::t(texts,help);
    text::draw(d,font,&label,x+w-crate::text::width_mono(font,&label,14),y0+388,14,HEAD_COL);
    d.draw_rectangle_lines(x, y0+78, w, 188, phone_skin::INK_DIM);
    if let Some(n) = house {
        let rows = if n == 1 {
            [Some(("first.drawing", crate::first_print::ready(s))),
             Some(("first.photo", s.progress.verified[0])), None]
        } else {
            [checklist::TRASH, checklist::FLOOR, checklist::WINDOW].map(|i|
                Some((checklist::KEYS[i], s.progress.verified[n-1] || s.progress.checks[n-1][i])))
        };
        for (i, (key,done)) in rows.into_iter().flatten().enumerate() {
            let y = y0 + 286 + 24*i as i32;
            // 날짜 변경으로 다시 생긴 얼룩은 방금 완료한 인증 결과에서 제외한다.
            d.draw_rectangle_lines(x, y+2, 12, 12, phone_skin::INK);
            if done {
                d.draw_rectangle(x+3,y+5,6,6,phone_skin::INK);
            }
            text::draw(d, font, &i18n::t(texts, key), x+23, y, BODY,
                       if done { phone_skin::INK_DIM } else { HEAD_COL });
        }
    }
    d.draw_line(x, y0+371, x+w, y0+371, phone_skin::INK_DIM);
    text::draw(d, font, &i18n::t(texts, "phone.camera.recent"), x, y0+388, BODY, HEAD_COL);
    let count = s.phone.shots.len();
    let skip = ((s.phone.scroll / phone::SHOT_ROW_H as f32) as usize).min(count.saturating_sub(phone::SHOT_ROWS));
    for (i,shot) in s.phone.shots.iter().rev().skip(skip).take(phone::SHOT_ROWS).enumerate() {
        let y = y0+418+i as i32*phone::SHOT_ROW_H;
        text::draw(d, font, &unit(shot.house), x, y, BODY, SOFT_COL);
        text::draw(d, font, &shot.clock, x+w-57, y, BODY, SOFT_COL);
    }
}

// 체크리스트: 지금 집의 여덟 항목([x] 완료, [ ] 남음)
fn checklist_lines(s: &GameState, texts: &Texts, font: &UiFont, w: i32, out: &mut Lines) {
    push_head(out, texts, "chk.title");
    let idx = s.cur_house.saturating_sub(1).min(4);
    if idx == 0 {
        for (key, done) in [("first.drawing",crate::first_print::ready(s)), ("first.photo",s.progress.verified[0])] {
            let mark = if done { "[x]" } else { "[ ]" };
            let line = format!("{} {}", mark, i18n::t(texts,key));
            for part in phone_wrap::wrap(font, &line, BODY, w) { out.push((part, Color::WHITE)); }
        }
        push_text(out, font, texts, "first.only", w, DIM_COL);
        return;
    }
    let list = &s.progress.checks[idx];
    for (i, key) in checklist::KEYS.iter().enumerate() {
        let mark = if list[i] { "[x] " } else { "[ ] " };
        let line = format!("{}{}", mark, i18n::t(texts, key));
        for part in phone_wrap::wrap(font, &line, BODY, w) {
            out.push((part, Color::WHITE));
        }
    }
    push_text(out, font, texts, "chk.optional.hint", w, DIM_COL);
}
