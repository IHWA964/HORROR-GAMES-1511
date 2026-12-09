// v11_arch: 복도 건축 디테일과 가벽(시각). 큐브/얇은 박스만 쓴다. 그리기 목록만 만들고 render.rs 가 draw_cube 로 그린다.
// 거리 컬링(CULL_R) + 프레임당 상한(MAX_BOXES)을 코드로 보장한다.
// 가벽 칸은 map::hall_shell_blocked 가 정하며 충돌(player.rs solid)과 같은 칸 집합이다.
use raylib::prelude::*;

use crate::game::GameState;
use crate::map::{hall_shell_blocked, is_solid_char, DoorKind, CELL, WALL_H};

pub const CULL_R: f32 = 11.0; // 이 거리 밖의 칸은 그리지 않는다(미터)
pub const MAX_BOXES: usize = 400; // 프레임당 건축 큐브 상한

pub type Box3 = (Vector3, Vector3, Color);

fn hash(cx: i32, cy: i32, k: i32) -> i32 {
    (cx * 31 + cy * 17 + k * 7).rem_euclid(13)
}

pub fn arch_boxes(s: &GameState, px: f32, pz: f32) -> Vec<Box3> {
    let m = &s.map;
    let mut out: Vec<Box3> = Vec::with_capacity(MAX_BOXES);
    let r = (CULL_R / CELL).ceil() as i32 + 1;
    let pcx = (px / CELL) as i32;
    let pcy = (pz / CELL) as i32;
    let base = Color::new(74, 66, 56, 255);
    let trim = Color::new(92, 84, 72, 255);
    let red = Color::new(120, 30, 26, 255);
    let grey = Color::new(96, 98, 100, 255);
    let duct = Color::new(70, 70, 68, 255);
    let frame = Color::new(104, 92, 78, 255);
    let green = Color::new(40, 150, 70, 255);
    let plate = Color::new(200, 196, 180, 255);
    let drain = Color::new(30, 30, 30, 255);
    let lamp = Color::new(220, 220, 200, 255);
    let cab = Color::new(88, 78, 64, 255);
    for cy in (pcy - r).max(0)..(pcy + r).min(m.h as i32) {
        for cx in (pcx - r).max(0)..(pcx + r).min(m.w as i32) {
            if out.len() >= MAX_BOXES {
                return out;
            }
            let wx = cx as f32 * CELL + CELL * 0.5;
            let wz = cy as f32 * CELL + CELL * 0.5;
            let dx = wx - px;
            let dz = wz - pz;
            if dx * dx + dz * dz > CULL_R * CULL_R {
                continue;
            }
            let c = m.cells[cy as usize][cx as usize];
            if is_solid_char(c) {
                let faces: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
                for (k, (nx, nz)) in faces.iter().enumerate() {
                    let ncx = cx + nx;
                    let ncy = cy + nz;
                    if ncx < 0 || ncy < 0 || ncx >= m.w as i32 || ncy >= m.h as i32 {
                        continue;
                    }
                    if is_solid_char(m.cells[ncy as usize][ncx as usize]) {
                        continue;
                    }
                    let face_x = if *nx > 0 { (cx + 1) as f32 * CELL } else if *nx < 0 { cx as f32 * CELL } else { wx };
                    let face_z = if *nz > 0 { (cy + 1) as f32 * CELL } else if *nz < 0 { cy as f32 * CELL } else { wz };
                    let ox = *nx as f32 * 0.02;
                    let oz = *nz as f32 * 0.02;
                    let along_x = *nz != 0;
                    if along_x {
                        out.push((Vector3::new(wx, 0.06, face_z + oz), Vector3::new(CELL, 0.12, 0.04), base));
                        out.push((Vector3::new(wx, WALL_H - 0.05, face_z + oz * 2.0), Vector3::new(CELL, 0.1, 0.08), trim));
                    } else {
                        out.push((Vector3::new(face_x + ox, 0.06, wz), Vector3::new(0.04, 0.12, CELL), base));
                        out.push((Vector3::new(face_x + ox * 2.0, WALL_H - 0.05, wz), Vector3::new(0.08, 0.1, CELL), trim));
                    }
                    let h = hash(cx, cy, k as i32);
                    let obj = if h == 0 {
                        let p = if along_x { Vector3::new(wx + 0.4, 0.9, face_z + oz * 3.0) } else { Vector3::new(face_x + ox * 3.0, 0.9, wz + 0.4) };
                        Some((p, Vector3::new(0.14, 0.34, 0.12), red)) // 소화기
                    } else if h == 5 {
                        let p = if along_x { Vector3::new(wx - 0.5, 1.25, face_z + oz * 3.0) } else { Vector3::new(face_x + ox * 3.0, 1.25, wz - 0.5) };
                        Some((p, Vector3::new(0.36, 0.26, 0.08), grey)) // 우편함
                    } else if h == 7 {
                        let p = if along_x { Vector3::new(wx, 1.7, face_z + oz * 2.0) } else { Vector3::new(face_x + ox * 2.0, 1.7, wz) };
                        Some((p, Vector3::new(0.22, 0.12, 0.02), plate)) // 호수 표찰
                    } else if h == 11 {
                        let p = if along_x { Vector3::new(wx, 2.3, face_z + oz * 3.0) } else { Vector3::new(face_x + ox * 3.0, 2.3, wz) };
                        Some((p, Vector3::new(0.3, 0.12, 0.06), green)) // 비상구 표시등
                    } else {
                        None
                    };
                    if let Some((p, sz, col)) = obj {
                        out.push((p, sz, col));
                    }
                }
            } else {
                // 가벽 칸: 바깥 쪽 면에서 안쪽으로 2.3m 높이 수납장 판과 윗 몰딩
                if hall_shell_blocked(m, cx as usize, cy as usize) {
                    let cz = if cy == 8 { (cy as f32 + 1.0) * CELL - 0.3 } else { cy as f32 * CELL + 0.3 };
                    out.push((Vector3::new(wx, 1.15, cz), Vector3::new(CELL, 2.3, 0.6), cab));
                    out.push((Vector3::new(wx, 2.3, cz), Vector3::new(CELL, 0.08, 0.62), trim));
                    continue;
                }
                let hh = hash(cx, cy, 9);
                if hh == 3 {
                    out.push((Vector3::new(wx, WALL_H - 0.1, wz), Vector3::new(CELL * 0.8, 0.16, 0.3), duct));
                }
                if hh == 6 {
                    out.push((Vector3::new(wx, WALL_H - 0.22, wz), Vector3::new(CELL * 0.7, 0.04, 0.5), frame));
                    out.push((Vector3::new(wx, WALL_H - 0.24, wz), Vector3::new(CELL * 0.5, 0.02, 0.3), lamp));
                }
                if hh == 10 {
                    out.push((Vector3::new(wx, 0.005, wz), Vector3::new(0.3, 0.01, 0.3), drain));
                }
                if hh == 1 || hh == 12 {
                    out.push((Vector3::new(wx, WALL_H - 0.03, wz - CELL * 0.5 + 0.06), Vector3::new(CELL, 0.06, 0.12), trim));
                }
            }
        }
    }
    out
}

// 문틀: 복도 문(Hall)만. 방 사이 문(Room)은 틀을 그리지 않는다. 기둥은 칸 가장자리에 있고,
// 상인방은 문 판(높이 WALL_H*0.95 = 2.66)보다 위(2.68~2.80)에 둬서 열림 애니메이션과 겹치지 않는다.
pub fn door_frames(s: &GameState) -> Vec<Box3> {
    let fr = Color::new(104, 92, 78, 255);
    let mut v: Vec<Box3> = Vec::new();
    for d in s.map.doors.iter().filter(|d| d.kind == DoorKind::Hall) {
        let wx = d.cx as f32 * CELL + CELL * 0.5;
        let wz = d.cy as f32 * CELL + CELL * 0.5;
        let along_x = is_solid_char(s.map.cells[d.cy][d.cx.saturating_sub(1)]) && is_solid_char(s.map.cells[d.cy][d.cx + 1]);
        if along_x {
            v.push((Vector3::new(wx - CELL * 0.5 + 0.06, WALL_H * 0.5, wz), Vector3::new(0.12, WALL_H, 0.14), fr));
            v.push((Vector3::new(wx + CELL * 0.5 - 0.06, WALL_H * 0.5, wz), Vector3::new(0.12, WALL_H, 0.14), fr));
            v.push((Vector3::new(wx, WALL_H - 0.06, wz), Vector3::new(CELL, 0.12, 0.14), fr));
        } else {
            v.push((Vector3::new(wx, WALL_H * 0.5, wz - CELL * 0.5 + 0.06), Vector3::new(0.14, WALL_H, 0.12), fr));
            v.push((Vector3::new(wx, WALL_H * 0.5, wz + CELL * 0.5 - 0.06), Vector3::new(0.14, WALL_H, 0.12), fr));
            v.push((Vector3::new(wx, WALL_H - 0.06, wz), Vector3::new(0.14, 0.12, CELL), fr));
        }
    }
    v
}
