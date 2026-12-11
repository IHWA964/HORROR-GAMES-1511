// v11_arch3: 복도 건축 디테일과 가벽. 큐브/얇은 박스 + 가벽은 벽 텍스처 모델(render.rs 가 shell_panels 로 그린다).
// 거리 컬링(CULL_R)과 프레임당 상한(MAX_BOXES)을 코드로 보장한다.
// 가벽 칸은 map::hall_shell_blocked 가 정하며 충돌(player.rs solid)과 같은 칸 집합이다.
use raylib::prelude::*;

use crate::game::GameState;
use crate::map::{hall_shell_blocked, house_at, is_solid_char, DoorKind, CELL, WALL_H};

pub const CULL_R: f32 = 11.0;
pub const MAX_BOXES: usize = 400;

pub type Box3 = (Vector3, Vector3, Color);

fn hash(cx: i32, cy: i32, k: i32) -> i32 {
    (cx * 31 + cy * 17 + k * 7).rem_euclid(13)
}

// 가벽 판의 중심 z. y 8 칸은 복도 쪽(+z)으로, y 10 칸은 복도 쪽(-z)으로 붙인다.
fn shell_z(cy: i32) -> f32 {
    if cy == 8 { (cy as f32 + 1.0) * CELL - 0.3 } else { cy as f32 * CELL + 0.3 }
}

fn in_range(m_w: usize, m_h: usize, cx: i32, cy: i32, px: f32, pz: f32) -> bool {
    let _ = (m_w, m_h);
    let wx = cx as f32 * CELL + CELL * 0.5;
    let wz = cy as f32 * CELL + CELL * 0.5;
    let dx = wx - px;
    let dz = wz - pz;
    dx * dx + dz * dz <= CULL_R * CULL_R
}

// 가벽 판(텍스처로 그린다): 위치, 크기, 칸 x, 칸 y
pub fn shell_panels(s: &GameState, px: f32, pz: f32) -> Vec<(Vector3, Vector3, usize, usize)> {
    let m = &s.map;
    let mut v = Vec::new();
    let r = (CULL_R / CELL).ceil() as i32 + 1;
    let pcx = (px / CELL) as i32;
    let pcy = (pz / CELL) as i32;
    for cy in (pcy - r).max(0)..(pcy + r).min(m.h as i32) {
        for cx in (pcx - r).max(0)..(pcx + r).min(m.w as i32) {
            if !in_range(m.w, m.h, cx, cy, px, pz) || !hall_shell_blocked(m, cx as usize, cy as usize) {
                continue;
            }
            let wx = cx as f32 * CELL + CELL * 0.5;
            v.push((Vector3::new(wx, 1.15, shell_z(cy)), Vector3::new(CELL, 2.3, 0.6), cx as usize, cy as usize));
        }
    }
    v
}

pub fn arch_boxes(s: &GameState, px: f32, pz: f32) -> Vec<Box3> {
    let m = &s.map;
    let mut out: Vec<Box3> = Vec::with_capacity(MAX_BOXES);
    let r = (CULL_R / CELL).ceil() as i32 + 1;
    let pcx = (px / CELL) as i32;
    let pcy = (pz / CELL) as i32;
    let base = Color::new(70, 74, 62, 255);
    let trim = Color::new(96, 100, 84, 255);
    let red = Color::new(120, 30, 26, 255);
    let grey = Color::new(96, 98, 100, 255);
    let duct = Color::new(70, 70, 68, 255);
    let frame = Color::new(104, 92, 78, 255);
    let green = Color::new(40, 150, 70, 255);
    let plate = Color::new(200, 196, 180, 255);
    let drain = Color::new(30, 30, 30, 255);
    let lamp = Color::new(220, 220, 200, 255);
    for cy in (pcy - r).max(0)..(pcy + r).min(m.h as i32) {
        for cx in (pcx - r).max(0)..(pcx + r).min(m.w as i32) {
            if out.len() >= MAX_BOXES {
                return out;
            }
            if !in_range(m.w, m.h, cx, cy, px, pz) {
                continue;
            }
            let wx = cx as f32 * CELL + CELL * 0.5;
            let wz = cy as f32 * CELL + CELL * 0.5;
            let c = m.cells[cy as usize][cx as usize];
            if is_solid_char(c) {
                let faces: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
                for (k, (nx, nz)) in faces.iter().enumerate() {
                    let ncx = cx + nx;
                    let ncy = cy + nz;
                    if ncx < 0 || ncy < 0 || ncx >= m.w as i32 || ncy >= m.h as i32 {
                        continue;
                    }
                    let nb = m.cells[ncy as usize][ncx as usize];
                    if is_solid_char(nb) {
                        continue;
                    }
                    // 방 안(집 칸)을 향한 벽 면에는 복도 설비를 달지 않는다
                    if house_at(ncx as usize, ncy as usize).is_some() {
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
                        Some((p, Vector3::new(0.14, 0.34, 0.12), red))
                    } else if h == 5 {
                        let p = if along_x { Vector3::new(wx - 0.5, 1.25, face_z + oz * 3.0) } else { Vector3::new(face_x + ox * 3.0, 1.25, wz - 0.5) };
                        Some((p, Vector3::new(0.36, 0.26, 0.08), grey))
                    } else if h == 7 {
                        let p = if along_x { Vector3::new(wx, 1.7, face_z + oz * 2.0) } else { Vector3::new(face_x + ox * 2.0, 1.7, wz) };
                        Some((p, Vector3::new(0.22, 0.12, 0.02), plate))
                    } else if h == 11 {
                        let p = if along_x { Vector3::new(wx, 2.3, face_z + oz * 3.0) } else { Vector3::new(face_x + ox * 3.0, 2.3, wz) };
                        Some((p, Vector3::new(0.3, 0.12, 0.06), green))
                    } else {
                        None
                    };
                    if let Some((p, sz, col)) = obj {
                        out.push((p, sz, col));
                    }
                }
            } else if hall_shell_blocked(m, cx as usize, cy as usize) {
                // 가벽 칸의 복도 쪽 면: 걸레받이, 상단 몰딩, 설비(판 자체는 shell_panels가 그린다)
                let cz = shell_z(cy);
                let sg = if cy == 8 { 1.0 } else { -1.0 };
                let fz = cz + sg * 0.31;
                out.push((Vector3::new(wx, 0.07, fz), Vector3::new(CELL, 0.14, 0.03), base));
                out.push((Vector3::new(wx, 2.3, fz), Vector3::new(CELL, 0.1, 0.05), trim));
                let h = hash(cx, cy, 3);
                if h == 0 {
                    out.push((Vector3::new(wx + 0.4, 0.9, fz + sg * 0.05), Vector3::new(0.14, 0.34, 0.12), red));
                } else if h == 5 {
                    out.push((Vector3::new(wx - 0.5, 1.25, fz + sg * 0.05), Vector3::new(0.36, 0.26, 0.05), grey));
                } else if h == 7 {
                    out.push((Vector3::new(wx, 1.7, fz + sg * 0.02), Vector3::new(0.22, 0.12, 0.02), plate));
                } else if h == 11 {
                    out.push((Vector3::new(wx, 2.0, fz + sg * 0.03), Vector3::new(0.3, 0.12, 0.04), green));
                }
            } else {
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

// 복도 문(Hall)만 문틀을 그린다. 방 사이 문(Room)은 틀이 없다.
// 기둥과 상인방 아래에 작은 램프, 기둥 앞면에 호수 표찰.
pub fn door_frames(s: &GameState) -> Vec<Box3> {
    let fr = Color::new(104, 92, 78, 255);
    let lamp = Color::new(220, 220, 190, 255);
    let plate = Color::new(200, 196, 180, 255);
    let mut v: Vec<Box3> = Vec::new();
    for d in s.map.doors.iter().filter(|d| d.kind == DoorKind::Hall) {
        let wx = d.cx as f32 * CELL + CELL * 0.5;
        let wz = d.cy as f32 * CELL + CELL * 0.5;
        let along_x = is_solid_char(s.map.cells[d.cy][d.cx - 1]) && is_solid_char(s.map.cells[d.cy][d.cx + 1]);
        if along_x {
            v.push((Vector3::new(wx - CELL * 0.5 + 0.06, WALL_H * 0.5, wz), Vector3::new(0.12, WALL_H, 0.14), fr));
            v.push((Vector3::new(wx + CELL * 0.5 - 0.06, WALL_H * 0.5, wz), Vector3::new(0.12, WALL_H, 0.14), fr));
            v.push((Vector3::new(wx, WALL_H - 0.06, wz), Vector3::new(CELL, 0.12, 0.14), fr));
            v.push((Vector3::new(wx, 0.012, wz), Vector3::new(CELL - 0.24, 0.024, 0.24), fr));
            v.push((Vector3::new(wx, WALL_H - 0.2, wz + 0.1), Vector3::new(0.35, 0.06, 0.14), lamp));
            v.push((Vector3::new(wx + CELL * 0.5 - 0.06, 1.7, wz + 0.08), Vector3::new(0.2, 0.12, 0.02), plate));
        } else {
            v.push((Vector3::new(wx, WALL_H * 0.5, wz - CELL * 0.5 + 0.06), Vector3::new(0.14, WALL_H, 0.12), fr));
            v.push((Vector3::new(wx, WALL_H * 0.5, wz + CELL * 0.5 - 0.06), Vector3::new(0.14, WALL_H, 0.12), fr));
            v.push((Vector3::new(wx, WALL_H - 0.06, wz), Vector3::new(0.14, 0.12, CELL), fr));
        }
    }
    v
}
