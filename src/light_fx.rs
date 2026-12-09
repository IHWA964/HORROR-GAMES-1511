// v11_light: 빛 웅덩이, 접지 그림자, 벽 모서리 어둠 띠, 문틈 빛, 손전등 원뿔.
// 셰이더 없이 raylib 기본 3D 그리기(반투명 얇은 원반과 큐브)만 쓴다.
// render.rs 의 3D 블록 끝에서 한 번 호출한다. 큐브를 다 그린 뒤라서 반투명이 마지막에 놓인다.
// 거리 컬링: 플레이어 주변 cull 미터 안의 칸과 물건만 그린다. 값은 data/lighting/fx.txt.
use std::sync::OnceLock;

use raylib::prelude::*;

use crate::game::GameState;
use crate::light;
use crate::map::{house_at, is_solid_char, Map, CELL, WALL_H};
use crate::player::forward;

pub const DATA_PATH: &str = "data/lighting/fx.txt";

pub struct Fx {
    pub cull: f32,
    pub hall_every: usize,
    pub hall_off: usize,
    pub dead_every: usize,
    pub room_every: usize,
    pub pool_r: f32,
    pub max_pools: usize,
    pub band_alpha: u8,
    pub shadow_alpha: u8,
    pub cone_alpha: u8,
}

static FX: OnceLock<Fx> = OnceLock::new();

fn fx() -> &'static Fx {
    FX.get_or_init(|| parse(&std::fs::read_to_string(DATA_PATH).unwrap_or_default()))
}

// "이름 값" 줄을 찾는다. 없거나 틀리면 기본값을 쓴다.
pub fn parse(text: &str) -> Fx {
    let get = |k: &str, d: f32| -> f32 {
        text.lines()
            .filter_map(|l| {
                let body = l.split(';').next().unwrap_or("").trim();
                let mut it = body.split_whitespace();
                if it.next() == Some(k) {
                    it.next()?.parse::<f32>().ok()
                } else {
                    None
                }
            })
            .next()
            .unwrap_or(d)
    };
    Fx {
        cull: get("cull", 9.0).clamp(3.0, 20.0),
        hall_every: get("hall_every", 4.0).clamp(1.0, 20.0) as usize,
        hall_off: get("hall_off", 2.0).max(0.0) as usize,
        dead_every: get("dead_every", 7.0).max(0.0) as usize,
        room_every: get("room_every", 11.0).clamp(1.0, 60.0) as usize,
        pool_r: get("pool_r", 1.6).clamp(0.5, 4.0),
        max_pools: get("max_pools", 40.0).clamp(0.0, 120.0) as usize,
        band_alpha: get("band_alpha", 70.0).clamp(0.0, 255.0) as u8,
        shadow_alpha: get("shadow_alpha", 90.0).clamp(0.0, 255.0) as u8,
        cone_alpha: get("cone_alpha", 40.0).clamp(0.0, 255.0) as u8,
    }
}

// 집 번호별 빛 색(웅덩이). 0은 복도 형광등이다.
fn pool_rgb(house: usize) -> (u8, u8, u8) {
    match house {
        1 => (255, 200, 130), // 따뜻한 전구
        2 => (200, 225, 255), // 차가운 형광등
        3 => (170, 150, 120), // 꺼진 조명, 달빛
        4 => (120, 150, 215), // 깜빡임
        5 => (170, 255, 180), // 어긋난 빛
        _ => (225, 230, 215), // 복도
    }
}

// 같은 자리에 반지름이 줄어드는 얇은 원반 세 장을 겹친다. 가운데가 가장 밝다.
fn disc<D: RaylibDraw3D>(d: &mut D, wx: f32, wz: f32, r: f32, a: u8, rgb: (u8, u8, u8)) {
    d.draw_cylinder(
        Vector3::new(wx, 0.012, wz),
        r,
        r,
        0.004,
        12,
        Color::new(rgb.0, rgb.1, rgb.2, a),
    );
}

fn pool<D: RaylibDraw3D>(d: &mut D, wx: f32, wz: f32, r: f32, a: f32, rgb: (u8, u8, u8)) {
    let a3 = (a / 3.0).clamp(0.0, 255.0) as u8;
    disc(d, wx, wz, r, a3, rgb);
    disc(d, wx, wz, r * 0.66, a3, rgb);
    disc(d, wx, wz, r * 0.33, a3, rgb);
}

// 벽 바로 앞 바닥의 어두운 띠와 천장 가까운 벽 모서리의 어둠 띠.
fn wall_bands<D: RaylibDraw3D>(d: &mut D, m: &Map, cx: usize, cy: usize, f: &Fx) {
    let wx = cx as f32 * CELL + CELL * 0.5;
    let wz = cy as f32 * CELL + CELL * 0.5;
    let dirs: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    for (dx, dy) in dirs {
        let nx = cx as i32 + dx;
        let ny = cy as i32 + dy;
        if nx < 0 || ny < 0 || nx as usize >= m.w || ny as usize >= m.h {
            continue;
        }
        if is_solid_char(m.cells[ny as usize][nx as usize]) {
            continue;
        }
        let bx = wx + dx as f32 * (CELL * 0.5);
        let bz = wz + dy as f32 * (CELL * 0.5);
        let ax = dx as f32;
        let az = dy as f32;
        // 바닥 띠: 벽 면에서 바깥(바닥 쪽)으로 0.12만큼
        let (sx, sz) = if dx != 0 { (0.24, CELL) } else { (CELL, 0.24) };
        d.draw_cube(
            Vector3::new(bx + ax * 0.12, 0.008, bz + az * 0.12),
            sx,
            0.01,
            sz,
            Color::new(10, 8, 6, f.band_alpha),
        );
        // 천장 띠: 벽 면 위쪽 가장자리의 어두운 줄
        let (tx, tz) = if dx != 0 { (0.04, CELL) } else { (CELL, 0.04) };
        d.draw_cube(
            Vector3::new(bx + ax * 0.02, WALL_H - 0.12, bz + az * 0.02),
            tx,
            0.24,
            tz,
            Color::new(10, 8, 6, f.band_alpha),
        );
    }
}

// 시선 쪽 손전등 원뿔: 앞쪽으로 점점 넓고 흐린 사각 판 네 장.
fn flash_cone<D: RaylibDraw3D>(d: &mut D, s: &GameState, f: &Fx) {
    let p = &s.player;
    let (fx0, fz0) = forward(p.yaw);
    for i in 1..=4 {
        let dist = i as f32 * 1.6;
        let size = 0.5 + 0.35 * i as f32;
        let a = (f.cone_alpha as f32 / i as f32).clamp(0.0, 255.0) as u8;
        d.draw_cube(
            Vector3::new(p.x + fx0 * dist, 0.03, p.z + fz0 * dist),
            size,
            0.004,
            size,
            Color::new(230, 230, 200, a),
        );
    }
}

// 3D 블록 끝에서 호출한다. d는 begin_mode3D 안의 그리기 대상이다.
pub fn draw<D: RaylibDraw3D>(d: &mut D, s: &GameState, time: f32) {
    let f = fx();
    let p = &s.player;
    let m = &s.map;
    let reduce = s.access.reduce_flicker;
    let cull2 = f.cull * f.cull;
    let pcx = (p.x / CELL).max(0.0) as usize;
    let pcy = (p.z / CELL).max(0.0) as usize;
    let reach = (f.cull / CELL).ceil() as usize + 1;
    let x0 = pcx.saturating_sub(reach);
    let x1 = (pcx + reach).min(m.w.saturating_sub(1));
    let y0 = pcy.saturating_sub(reach);
    let y1 = (pcy + reach).min(m.h.saturating_sub(1));
    let mut pools = 0usize;

    for cy in y0..=y1 {
        for cx in x0..=x1 {
            let wx = cx as f32 * CELL + CELL * 0.5;
            let wz = cy as f32 * CELL + CELL * 0.5;
            let dx = wx - p.x;
            let dz = wz - p.z;
            if dx * dx + dz * dz > cull2 {
                continue;
            }
            if is_solid_char(m.cells[cy][cx]) {
                wall_bands(d, m, cx, cy, f);
                continue;
            }
            if pools >= f.max_pools {
                continue;
            }
            match house_at(cx, cy) {
                None => {
                    // 복도 형광등: hall_every 칸마다 하나. dead_every 번째 묶음은 꺼져 있다.
                    if cx % f.hall_every != f.hall_off % f.hall_every {
                        continue;
                    }
                    if f.dead_every > 0 && (cx / f.hall_every) % f.dead_every == 0 {
                        continue;
                    }
                    let fl = if reduce { 1.0 } else { light::corridor_flicker(cx, time) };
                    pool(d, wx, wz, f.pool_r, 70.0 * fl, pool_rgb(0));
                    pools += 1;
                }
                Some(h) => {
                    // 방 전구: 칸 위치로 정한 드문 자리에 하나씩.
                    if (cx * 7 + cy * 3) % f.room_every != 0 {
                        continue;
                    }
                    let a = match h {
                        1 => 60.0,
                        2 => 55.0,
                        3 => 22.0,
                        4 => {
                            if reduce { 35.0 } else { 15.0 + 40.0 * (0.5 + 0.5 * (time * 9.0).sin()) }
                        }
                        _ => 50.0,
                    };
                    pool(d, wx, wz, f.pool_r * 0.9, a, pool_rgb(h));
                    pools += 1;
                }
            }
        }
    }

    // 물건 아래 접지 그림자(얇은 어두운 판)
    for pr in &m.props {
        let wx = pr.cx as f32 * CELL + CELL * 0.5;
        let wz = pr.cy as f32 * CELL + CELL * 0.5;
        let dx = wx - p.x;
        let dz = wz - p.z;
        if dx * dx + dz * dz > cull2 {
            continue;
        }
        d.draw_cube(
            Vector3::new(wx, 0.006, wz),
            CELL * 0.7,
            0.004,
            CELL * 0.7,
            Color::new(0, 0, 0, f.shadow_alpha),
        );
    }

    // 문틈으로 새는 빛(조금 열린 문 칸에 가는 밝은 선)
    for door in &m.doors {
        if door.open <= 0.02 || door.open >= 0.98 {
            continue;
        }
        let wx = door.cx as f32 * CELL + CELL * 0.5;
        let wz = door.cy as f32 * CELL + CELL * 0.5;
        let dx = wx - p.x;
        let dz = wz - p.z;
        if dx * dx + dz * dz > cull2 {
            continue;
        }
        d.draw_cube(
            Vector3::new(wx, 0.02, wz),
            CELL * 0.9,
            0.01,
            0.05,
            Color::new(255, 235, 190, 160),
        );
    }

    if s.flashlight_on {
        flash_cone(d, s, f);
    }
}
