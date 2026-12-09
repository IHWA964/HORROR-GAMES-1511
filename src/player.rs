use raylib::prelude::*;

use crate::map::{door_index_at, is_solid_char, Map, CELL};

pub const RADIUS: f32 = 0.25;
pub const EYE_H: f32 = 1.6;
const WALK_SPEED: f32 = 2.2;
const DEG: f32 = std::f32::consts::PI / 180.0;

pub struct Player {
    pub x: f32,
    pub z: f32,
    pub yaw: f32,   // 좌우 회전(라디안). 0이면 -Z 방향을 본다
    pub pitch: f32, // 위아래 회전(라디안)
}

impl Player {
    pub fn new(x: f32, z: f32) -> Player {
        Player { x, z, yaw: 0.0, pitch: 0.0 }
    }
}

// 보고 있는 방향의 바닥 평면 벡터 (x, z)
pub fn forward(yaw: f32) -> (f32, f32) {
    (yaw.sin(), -yaw.cos())
}

pub fn update(p: &mut Player, map: &Map, rl: &RaylibHandle, dt: f32, sens: f32) {
    // 마우스 시점 (get_mouse_delta: 프레임 사이 마우스 이동량, docs.rs 확인)
    let md = rl.get_mouse_delta();
    p.yaw += md.x * sens * DEG;
    p.pitch = (p.pitch - md.y * sens * DEG).clamp(-1.2, 1.2);

    // 이동 입력 (WASD, is_key_down: 누르고 있는 동안 true, docs.rs 확인)
    let (fx, fz) = forward(p.yaw);
    let (rx, rz) = (-fz, fx); // 오른쪽 방향
    let mut mx = 0.0f32;
    let mut mz = 0.0f32;
    if rl.is_key_down(KeyboardKey::KEY_W) {
        mx += fx;
        mz += fz;
    }
    if rl.is_key_down(KeyboardKey::KEY_S) {
        mx -= fx;
        mz -= fz;
    }
    if rl.is_key_down(KeyboardKey::KEY_D) {
        mx += rx;
        mz += rz;
    }
    if rl.is_key_down(KeyboardKey::KEY_A) {
        mx -= rx;
        mz -= rz;
    }

    let len = (mx * mx + mz * mz).sqrt();
    if len > 0.0 {
        let step = WALK_SPEED * dt;
        let dx = mx / len * step;
        let dz = mz / len * step;
        // 축별로 따로 검사해서 벽을 따라 미끄러지게 한다
        if !blocked(map, p.x + dx, p.z) {
            p.x += dx;
        }
        if !blocked(map, p.x, p.z + dz) {
            p.z += dz;
        }
    }
}

// 원(반지름 RADIUS)이 벽, 창문, 가구, 가구류, 닫힌 문(D, I)과 겹치는지 검사
pub fn blocked(map: &Map, x: f32, z: f32) -> bool {
    let x0 = ((x - RADIUS) / CELL).floor() as i32;
    let x1 = ((x + RADIUS) / CELL).floor() as i32;
    let z0 = ((z - RADIUS) / CELL).floor() as i32;
    let z1 = ((z + RADIUS) / CELL).floor() as i32;
    for cz in z0..=z1 {
        for cx in x0..=x1 {
            if solid(map, cx, cz) {
                return true;
            }
        }
    }
    false
}

fn solid(map: &Map, cx: i32, cz: i32) -> bool {
    if cx < 0 || cz < 0 || (cx as usize) >= map.w || (cz as usize) >= map.h {
        return true; // 맵 밖은 벽
    }
    let (ux, uy) = (cx as usize, cz as usize);
    let c = map.cells[uy][ux];
    if is_solid_char(c) {
        return true;
    }
    if crate::map::hall_shell_blocked(map, ux, uy) {
        return true; // v11_arch: 복도 가벽 칸
    }
    match c {
        // 복도 문과 방 사이 문: 절반 이상 열려야 통과(닫힌 I는 막는다)
        'D' | 'I' => match door_index_at(map, ux, uy) {
            Some(i) => map.doors[i].open < 0.5,
            None => true,
        },
        _ => false,
    }
}