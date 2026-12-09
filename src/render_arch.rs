// v11_arch: 복도 건축 디테일. 큐브/얇은 박스만 쓴다. 그리기 목록만 만들고 render.rs 가 draw_cube 로 그린다.
// 거리 컬링(CULL_R) + 프레임당 상한(MAX_BOXES)을 코드로 보장한다. 충돌에는 아무 영향이 없다(시각 전용).
use raylib::prelude::*;

use crate::game::GameState;
use crate::map::{is_solid_char, CELL, WALL_H};

pub const CULL_R: f32 = 11.0; // 이 거리 밖의 칸은 그리지 않는다(미터)
pub const MAX_BOXES: usize = 400; // 프레임당 건축 큐브 상한

pub type Box3 = (Vector3, Vector3, Color);

fn hash(cx: i32, cy: i32, k: i32) -> i32 {
    (cx * 31 + cy * 17 + k * 7).rem_euclid(13)
}

// 칸 바닥/벽 면마다 걸레받이와 몰딩, 드물게 소화기, 우편함, 덕트, 호수 표찰, 비상구 표시등, 형광등 틀, 배수구를 만든다.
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
                    let (p_obj, sz_obj, col_obj) = if h == 0 {
                        // 소화기
                        let p = if along_x { Vector3::new(wx + 0.4, 0.9, face_z + oz * 3.0) } else { Vector3::new(face_x + ox * 3.0, 0.9, wz + 0.4) };
                        (p, Vector3::new(0.14, 0.34, 0.12), red)
                    } else if h == 5 {
                        // 우편함
                        let p = if along_x { Vector3::new(wx - 0.5, 1.25, face_z + oz * 3.0) } else { Vector3::new(face_x + ox * 3.0, 1.25, wz - 0.5) };
                        (p, Vector3::new(0.36, 0.26, 0.08), grey)
                    } else if h == 7 {
                        // 호수 표찰(벽에 붙는 작은 판)
                        let p = if along_x { Vector3::new(wx, 1.7, face_z + oz * 2.0) } else { Vector3::new(face_x + ox * 2.0, 1.7, wz) };
                        (p, Vector3::new(0.22, 0.12, 0.02), plate)
                    } else if h == 11 {
                        // 비상구 표시등(초록)
                        let p = if along_x { Vector3::new(wx, 2.3, face_z + oz * 3.0) } else { Vector3::new(face_x + ox * 3.0, 2.3, wz) };
                        (p, Vector3::new(0.3, 0.12, 0.06), green)
                    } else {
                        (Vector3::new(0.0, -10.0, 0.0), Vector3::new(0.0, 0.0, 0.0), base)
                    };
                    if sz_obj.x > 0.0 {
                        out.push((p_obj, sz_obj, col_obj));
                    }
                }
            } else {
                // 바닥 칸: 천장 덕트(드묾), 형광등 틀(천장 상자보다 약간 내려온 틀), 바닥 배수구(드묾)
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
                    // 천장 몰딩(칸 가장자리 한 줄)
                    out.push((Vector3::new(wx, WALL_H - 0.03, wz - CELL * 0.5 + 0.06), Vector3::new(CELL, 0.06, 0.12), trim));
                }
            }
        }
    }
    out
}

// 문틀: 문 칸 좌우 기둥과 위 상인방(문 방향에 맞춰). 문은 칸 가운데 있다고 본다.
pub fn door_frames(s: &GameState) -> Vec<Box3> {
    let fr = Color::new(104, 92, 78, 255);
    let mut v = Vec::new();
    for d in s.map.doors.iter() {
        let wx = d.cx as f32 * CELL + CELL * 0.5;
        let wz = d.cy as f32 * CELL + CELL * 0.5;
        let (jx, jz) = (0.0f32, 0.0f32);
        let _ = (jx, jz);
        v.push((Vector3::new(wx - CELL * 0.5 + 0.06, WALL_H * 0.5, wz), Vector3::new(0.12, WALL_H, 0.14), fr));
        v.push((Vector3::new(wx + CELL * 0.5 - 0.06, WALL_H * 0.5, wz), Vector3::new(0.12, WALL_H, 0.14), fr));
        v.push((Vector3::new(wx, WALL_H - 0.12, wz), Vector3::new(CELL, 0.22, 0.14), fr));
    }
    v
}
