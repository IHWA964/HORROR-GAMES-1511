// 조사물 시스템: 집과 공용 구역의 읽을거리 목록을 읽고, 가까운 대상과 조사 창 상태를 다룬다.
// 문구는 키(read.*)로만 쓰고, 실제 글은 en/ko 키 파일에서 가져온다. 그리기는 text.rs와 phone_wrap.rs를 쓴다.
use std::collections::HashSet;

use crate::text::UiFont;
use raylib::prelude::*;

pub const REACH: f32 = 1.6; // 이 거리(칸) 안의 대상을 가까운 것으로 본다
pub const WINDOW_H: i32 = 150; // 조사 창 높이(픽셀)

// 조사 대상 한 개. 좌표는 맵 절대 칸(집은 집 안 칸에 집 오프셋을 더한 값).
#[derive(Clone, Debug, PartialEq)]
pub struct Target {
    pub key: String,
    pub cx: usize,
    pub cy: usize,
    pub wall: bool,
    pub cond: Cond,
    pub photo: bool,
}

// 조건: 항상, 날짜가 N 이상, 루프가 N 이상.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cond {
    Always,
    Day(u32),
    Loop(u32),
}

// 조사 창 상태. 한 번에 한 개만 연다.
#[derive(Default)]
pub struct Window {
    pub open_key: Option<String>,
    pub read_keys: HashSet<String>,
}

// 데이터 한 줄 "키|x|y|종류|조건|사진첩"을 읽는다. 형식이 틀리면 None.
pub fn parse_line(line: &str, house_off: usize) -> Option<Target> {
    let l = line.trim();
    if l.is_empty() || l.starts_with(';') {
        return None;
    }
    let p: Vec<&str> = l.split('|').map(|s| s.trim()).collect();
    if p.len() != 6 {
        return None;
    }
    let x: usize = p[1].parse().ok()?;
    let y: usize = p[2].parse().ok()?;
    let wall = match p[3] {
        "wall" => true,
        "floor" => false,
        _ => return None,
    };
    let cond = parse_cond(p[4])?;
    let photo = match p[5] {
        "1" => true,
        "0" => false,
        _ => return None,
    };
    Some(Target { key: p[0].to_string(), cx: x + house_off, cy: y, wall, cond, photo })
}

// 조건 글: always, day>=N, loop>=N.
pub fn parse_cond(s: &str) -> Option<Cond> {
    if s == "always" {
        return Some(Cond::Always);
    }
    if let Some(n) = s.strip_prefix("day>=") {
        return n.parse().ok().map(Cond::Day);
    }
    if let Some(n) = s.strip_prefix("loop>=") {
        return n.parse().ok().map(Cond::Loop);
    }
    None
}

// 파일 본문 전체를 대상 목록으로 바꾼다. 잘못된 줄은 건너뛴다.
pub fn parse_all(text: &str, house_off: usize) -> Vec<Target> {
    text.lines().filter_map(|l| parse_line(l, house_off)).collect()
}

// 조건이 지금 날과 루프에서 참인지.
pub fn cond_holds(c: Cond, day: u32, loop_no: u32) -> bool {
    match c {
        Cond::Always => true,
        Cond::Day(n) => day >= n,
        Cond::Loop(n) => loop_no >= n,
    }
}

// 플레이어 칸(cx, cy)에서 가장 가까운 조건 맞는 대상의 번호. REACH 밖이면 None.
pub fn nearest(targets: &[Target], day: u32, loop_no: u32, px: f32, pz: f32) -> Option<usize> {
    let mut best: Option<(f32, usize)> = None;
    for (i, t) in targets.iter().enumerate() {
        if !cond_holds(t.cond, day, loop_no) {
            continue;
        }
        let dx = t.cx as f32 + 0.5 - px;
        let dy = t.cy as f32 + 0.5 - pz;
        let d = (dx * dx + dy * dy).sqrt();
        if d <= REACH && best.map_or(true, |(bd, _)| d < bd) {
            best = Some((d, i));
        }
    }
    best.map(|(_, i)| i)
}

// v12_first: 바라보는 방향 안(약 60도)의 가장 가까운 대상. 등 뒤나 옆의 물건은 E로 집히지 않는다.
pub fn aimed(targets: &[Target], day: u32, loop_no: u32, px: f32, pz: f32, yaw: f32) -> Option<usize> {
    let (fx, fz) = (yaw.sin(), -yaw.cos());
    let mut best: Option<(f32, usize)> = None;
    for (i, t) in targets.iter().enumerate() {
        if !cond_holds(t.cond, day, loop_no) {
            continue;
        }
        let dx = t.cx as f32 + 0.5 - px;
        let dz = t.cy as f32 + 0.5 - pz;
        let d = (dx * dx + dz * dz).sqrt();
        if d > REACH {
            continue;
        }
        let facing = if d > 1e-4 { (dx * fx + dz * fz) / d } else { 1.0 };
        if facing < 0.5 {
            continue;
        }
        if best.map_or(true, |(bd, _)| d < bd) {
            best = Some((d, i));
        }
    }
    best.map(|(_, i)| i)
}

#[cfg(test)]
mod aimed_tests {
    use super::*;
    fn t(key: &str, cx: usize, cy: usize) -> Target {
        Target { key: key.to_string(), cx, cy, wall: false, cond: Cond::Always, photo: false }
    }
    #[test]
    fn behind_is_not_aimed_and_front_is() {
        let east = std::f32::consts::FRAC_PI_2;
        assert_eq!(aimed(&[t("back", 1, 5)], 1, 0, 2.5, 5.5, east), None);
        assert_eq!(aimed(&[t("front", 3, 5)], 1, 0, 2.5, 5.5, east), Some(0));
    }
}

// E를 눌러 조사 창을 열거나 닫는다. 창이 열려 있으면 닫고, 아니면 대상 키를 연다.
pub fn toggle(win: &mut Window, key: Option<&str>) {
    if win.open_key.is_some() {
        win.open_key = None;
        return;
    }
    if let Some(k) = key {
        win.read_keys.insert(k.to_string());
        win.open_key = Some(k.to_string());
    }
}

// 조사 창 아래 반투명 상자 그리기. 글은 phone_wrap::wrap으로 줄을 나눈다.
pub fn draw_window(d: &mut RaylibDrawHandle<'_>, font: &UiFont, text: &str, sw: i32, sh: i32) {
    let margin = 24;
    let top = sh - WINDOW_H - margin;
    d.draw_rectangle(margin, top, sw - margin * 2, WINDOW_H, Color::new(0, 0, 0, 170));
    let lines = crate::phone_wrap::wrap(font, text, 26, sw - margin * 4);
    for (i, line) in lines.iter().take(4).enumerate() {
        crate::text::draw(d, font, line, margin * 2, top + 16 + i as i32 * 32, 26, Color::WHITE);
    }
}
