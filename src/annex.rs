//! 추가 의뢰의 시설. 장비 본체는 F 칸 안쪽, 조작면은 접근 방향(+Z)에 둔다.
use crate::{game::GameState, last_call::Step, map::CELL, world::MapId};
use raylib::prelude::*;
use std::f32::consts::TAU;

const PILOT: u32 = 0x35ffde;
const FLUORESCENT: u32 = 0xc2f9ff;
const ALARM: u32 = 0xff4223;
const BLACK: u32 = 0x161d20;
const IRON: u32 = 0x586463;
const STEEL: u32 = 0xb9bfaf;
const CREAM: u32 = 0xe9d9aa;
const RUBBER: u32 = 0x292925;
const BRASS: u32 = 0xb99751;
const RUST: u32 = 0x884e33;
const RED: u32 = 0xc94527;
const TILE: u32 = 0x497875;
const GUIDE: u32 = 0x68b5ad;
const EDGE: u32 = 0x5c7076;
type P = [f32; 3];
type Cell = (usize, usize);

fn terminals(map: MapId) -> &'static [Cell] {
    match map {
        MapId::House => &[],
        MapId::Lobby => &[(4, 2)],
        MapId::Basement => &[(12, 2), (30, 2)],
        MapId::Rooftop => &[(4, 3)],
    }
}

// 실내의 상호작용 칸은 기계함 바로 앞이며 옥상은 탱크 자체를 가리킨다.
fn support(map: MapId, (cx, cy): Cell) -> Cell {
    (cx, if map == MapId::Rooftop { cy } else { cy - 1 })
}

fn rgb(v: u32) -> Color {
    Color::new((v >> 16) as u8, (v >> 8) as u8, v as u8, 255)
}

struct Set<'a, D> {
    d: &'a mut D,
    x: f32,
    z: f32,
}

impl<D: RaylibDraw3D> Set<'_, D> {
    fn at(&mut self, x: f32, z: f32) {
        self.x = x;
        self.z = z;
    }

    fn pt(&self, [x, y, z]: P) -> Vector3 {
        Vector3::new(self.x + x, y, self.z + z)
    }

    fn block(&mut self, p: P, [w, h, depth]: P, c: u32) {
        self.d.draw_cube(self.pt(p), w, h, depth, rgb(c));
    }

    fn tube(&mut self, a: P, b: P, r: f32, c: u32) {
        self.d.draw_cylinder_ex(self.pt(a), self.pt(b), r, r, 10, rgb(c));
    }

    fn dial(&mut self, x: f32, y: f32, z: f32, r: f32, c: u32) {
        self.d.draw_cylinder_ex(self.pt([x, y, z - 0.022]), self.pt([x, y, z]), r, r, 24, rgb(c));
    }

    fn room_number(&mut self, y: f32) {
        // 감긴 전화선과 수화기에 남은 유일한 호수.
        self.block([0., y, 0.029], [0.82, 0.284, 0.046], BLACK);
        for (i, mask) in [0x4f, 0x3f, 0x5b].into_iter().enumerate() {
            let x = (i as f32 - 1.) * 0.198;
            for (k, (dx, dy)) in [(0, 1), (1, 0), (1, -1), (0, -1), (-1, -1), (-1, 0), (0, 0)].into_iter().enumerate() {
                if mask & (1 << k) == 0 {
                    continue;
                }
                let side = dx != 0;
                let h = if side { 0.092 } else { 0.021 };
                let w = if side { 0.019 } else { 0.127 };
                self.block(
                    [x + dx as f32 * 0.056, y + dy as f32 * 0.096 + if side { 0.048 } else { 0. }, 0.056],
                    [w, h, 0.012],
                    CREAM,
                );
            }
        }
    }

    fn cabinet(&mut self, live: bool) {
        // 2m 깊이의 기계함. 앞면만 조금 돌출되고 옆에서 봐도 벽까지 이어진다.
        self.block([0., 1.18, -1.], [1.98, 2.36, 1.994], IRON);
        self.block([0., 0.445, -0.003], [1.86, 0.84, 0.026], 0x354140);
        self.block([0., 1.5, 0.005], [1.77, 1.26, 0.026], 0x7c887e);
        for side in [-1., 1.] {
            self.block([side * 0.92, 1.19, 0.007], [0.052, 2.32, 0.047], STEEL);
            self.block([side * 0.55, 0.46, 0.017], [0.52, 0.59, 0.024], IRON);
            for j in 0..6 {
                self.block([side * 0.55, 0.31 + j as f32 * 0.066, 0.033], [0.41, 0.029, 0.008], BLACK);
            }
        }
        self.block([0., 2.24, 0.015], [1.56, 0.167, 0.083], BLACK);
        self.block([0., 2.24, 0.065], [1.46, 0.089, 0.024], if live { PILOT } else { 0x526560 });
        for i in [-1., 1.] {
            self.block([i * 0.71, 1.96, 0.03], [0.193, 0.116, 0.021], CREAM);
            self.block([i * 0.71, 1.987, 0.044], [0.158, 0.032, 0.009], RED);
        }
    }

    fn receiver(&mut self) {
        let x = -0.58;
        self.block([x, 1.414, 0.045], [0.277, 0.758, 0.055], 0x364141);
        // 양쪽이 두꺼운 베이클라이트 수화기와 바닥으로 처진 전화선.
        self.tube([x, 1.164, 0.112], [x, 1.672, 0.112], 0.053, RUBBER);
        self.block([x - 0.029, 1.42, 0.16], [0.011, 0.397, 0.009], IRON);
        for y in [1.153, 1.673] {
            self.dial(x, y, 0.104, 0.11, BLACK);
            self.dial(x, y, 0.126, 0.094, IRON);
            self.dial(x, y, 0.147, 0.082, BLACK);
            for i in -2..=2 {
                self.block([x, y + i as f32 * 0.024, 0.15], [0.102, 0.008, 0.008], IRON);
            }
        }
        let mut last = [x, 1.101, 0.113];
        for i in 1..=24 {
            let t = i as f32 / 24.;
            let p = [x + 0.42 * t, 1.101 - 0.33 * (t * TAU * 0.5).sin(), 0.113 + 0.032 * (t * TAU * 6.).sin()];
            self.tube(last, p, 0.015, BLACK);
            last = p;
        }
    }

    fn tape(&mut self, live: bool, time: f32) {
        // 관리실에서는 녹음의 호수 단서를 미리 보여 주지 않는다.
        self.block([0., 1.947, 0.029], [0.82, 0.215, 0.046], BLACK);
        for i in 0..14 {
            let x = -0.352 + i as f32 * 0.054;
            let height = 0.038 + 0.101 * (i as f32 * 2.3 + time * 1.7).sin().powi(2);
            let color = if !live {
                IRON
            } else if i > 11 {
                RED
            } else {
                GUIDE
            };
            self.block([x, 1.873 + height * 0.5, 0.056], [0.033, height, 0.012], color);
        }
        self.receiver();
        self.block([0.138, 1.442, 0.043], [0.928, 0.706, 0.044], 0x333935);
        self.block([0.138, 1.508, 0.076], [0.72, 0.389, 0.045], CREAM);
        self.block([0.138, 1.647, 0.101], [0.71, 0.026, 0.007], RED);
        self.block([0.138, 1.51, 0.10], [0.615, 0.217, 0.019], BLACK);
        for s in [-1., 1.] {
            let x = 0.138 + s * 0.19;
            self.dial(x, 1.51, 0.12, 0.094, IRON);
            self.dial(x, 1.51, 0.135, 0.067, CREAM);
            self.dial(x, 1.51, 0.145, 0.029, BLACK);
            for i in 0..3 {
                let a = i as f32 * TAU / 3. + if live { time * 0.82 } else { 0. };
                self.dial(x + 0.045 * a.cos(), 1.51 + 0.045 * a.sin(), 0.147, 0.011, BLACK);
            }
        }
        for i in 0..6 {
            self.block(
                [-0.194 + i as f32 * 0.134, 1.213, 0.091],
                [0.112, 0.109, 0.064],
                if i == 0 { RED } else { STEEL },
            );
        }
        for i in 0..13 {
            self.block([0.725, 1.255 + i as f32 * 0.039, 0.034], [0.145, 0.016, 0.021], BLACK);
        }
    }

    fn reel(&mut self, step: Step) {
        if step != Step::Office {
            self.room_number(1.947);
        }
        if matches!(step, Step::Office | Step::Reel) {
            self.receiver();
        } else {
            // 수화기를 가져간 자리에 빈 고리와 잭을 남긴다.
            self.block([-0.58, 1.414, 0.045], [0.277, 0.758, 0.055], 0x364141);
            for y in [1.16, 1.67] {
                self.block([-0.58, y, 0.102], [0.184, 0.045, 0.092], BRASS);
            }
            self.dial(-0.58, 1.405, 0.097, 0.039, BLACK);
        }
        self.block([0.188, 1.404, 0.045], [0.872, 0.82, 0.06], BLACK);
        self.dial(0.188, 1.403, 0.081, 0.377, BRASS);
        for i in 0..8 {
            self.dial(
                0.188,
                1.403,
                0.088 + i as f32 * 0.005,
                0.344 - i as f32 * 0.021,
                if i % 2 == 0 { BLACK } else { IRON },
            );
        }
        for i in 0..4 {
            let a = i as f32 * TAU / 4. + 0.41;
            self.tube([0.188, 1.403, 0.132], [0.188 + a.cos() * 0.34, 1.403 + a.sin() * 0.34, 0.132], 0.026, BRASS);
        }
        self.dial(0.188, 1.403, 0.161, 0.103, RUST);
        self.dial(0.188, 1.403, 0.169, 0.052, STEEL);
        self.block([0.78, 1.277, 0.043], [0.134, 0.51, 0.07], RUST);
        self.dial(0.78, 1.418, 0.095, 0.05, BLACK);
    }

    fn pressure(&mut self, readings: [i32; 3]) {
        for i in -1..=1 {
            let x = i as f32 * 0.55;
            let value = readings[(i + 1) as usize];
            self.tube([x, 0.153, 0.064], [x, 1.525, 0.064], 0.068, if i == 1 { RUST } else { BRASS });
            for y in [0.31, 0.84, 1.42] {
                self.block([x, y, 0.073], [0.181, 0.056, 0.15], IRON);
            }
            self.dial(x, 1.735, 0.091, 0.232, BLACK);
            self.dial(x, 1.735, 0.112, 0.205, STEEL);
            self.dial(x, 1.735, 0.125, 0.173, CREAM);
            // 급수반 화면과 같은 눈금. 월드에서 위쪽은 +Y다.
            let angle = |pressure: f32| -(145. + pressure * 12.5).to_radians();
            for j in 0..=8 {
                let a = angle(j as f32 * 2.5);
                let start = if j % 2 == 0 { 0.118 } else { 0.136 };
                self.tube(
                    [x + start * a.cos(), 1.735 + start * a.sin(), 0.13],
                    [x + 0.159 * a.cos(), 1.735 + 0.159 * a.sin(), 0.13],
                    0.009,
                    if j >= 7 { RED } else { BLACK },
                );
            }
            let a = angle(value as f32);
            self.tube([x, 1.735, 0.14], [x + 0.137 * a.cos(), 1.735 + 0.137 * a.sin(), 0.14], 0.012, RED);
            self.dial(x, 1.735, 0.15, 0.028, BLACK);
            self.dial(x, 1.615, 0.141, 0.023, BLACK);
            self.dial(x, 1.615, 0.147, 0.016, if value == 10 { PILOT } else { IRON });
            let rim = |j: i32| {
                let t = j as f32 * TAU / 16.;
                [x + 0.152 * t.cos(), 1.11 + 0.152 * t.sin(), 0.165]
            };
            for j in 0..16 {
                self.tube(rim(j), rim(j + 1), 0.025, RED);
                if j % 4 == 0 {
                    self.tube([x, 1.11, 0.165], rim(j), 0.013, RED);
                }
            }
            self.dial(x, 1.11, 0.185, 0.044, STEEL);
        }
    }

    fn transmitter(&mut self, live: bool) {
        self.block([0., 1.42, -0.31], [1.23, 1.63, 0.62], IRON);
        self.block([0., 1.42, 0.02], [1.174, 1.55, 0.064], STEEL);
        for sign in [-1., 1.] {
            let x = sign * 0.528;
            for y in [0.724, 1.427, 2.026] {
                self.dial(x, y, 0.061, 0.023, IRON);
                self.dial(x, y, 0.068, 0.016, STEEL);
                self.block([x, y, 0.069], [0.024, 0.005, 0.003], BLACK);
            }
        }
        self.block([0., 1.706, 0.056], [0.967, 0.68, 0.024], IRON);
        self.block([0., 1.706, 0.067], [0.94, 0.654, 0.041], BLACK);
        self.block([0., 1.706, 0.089], [0.86, 0.56, 0.008], 0x192e2d);
        let lamp = if live { PILOT } else { TILE };
        for y in [1.491, 1.897] {
            self.block([0., y, 0.095], [0.73, 0.006, 0.004], TILE);
        }
        // 전파 세기와 발신 파형, 금속판에 실크 인쇄한 잔눈금.
        for j in 0..5 {
            let h = 0.062 * (j + 1) as f32;
            self.block([-0.315 + 0.076 * j as f32, 1.529 + h * 0.5, 0.098], [0.049, h, 0.014], lamp);
        }
        for (j, h) in [1., 3., 8., 5., 2., 4., 6., 2., 1.].into_iter().enumerate() {
            self.block([0.097 + j as f32 * 0.031, 1.687, 0.098], [0.015, h * 0.029, 0.013], lamp);
        }
        for i in 0..=28 {
            let h = if i % 7 == 0 { 0.024 } else { 0.012 };
            self.block([-0.35 + i as f32 * 0.025, 1.897 + h * 0.5, 0.095], [0.005, h, 0.004], TILE);
        }
        for x in [-0.316, 0., 0.316] {
            self.block([x, 1.292, 0.056], [0.122, 0.023, 0.011], IRON);
            self.dial(x, 1.128, 0.076, 0.131, IRON);
            self.dial(x, 1.128, 0.086, 0.121, BLACK);
            self.dial(x, 1.128, 0.123, 0.088, if x == 0. { RED } else { IRON });
            if x != 0. {
                self.block([x, 1.172, 0.126], [0.015, 0.061, 0.009], CREAM);
            }
        }
        self.block([0., 1.292, 0.064], [0.097, 0.012, 0.007], lamp);
        self.block([0., 2.175, 0.04], [1.244, 0.085, 0.163], lamp);
        self.tube([-0.433, 2.21, -0.092], [-0.433, 3.51, -0.092], 0.022, STEEL);
        for y in [2.66, 2.99, 3.27] {
            self.tube([-0.681, y, -0.092], [-0.186, y, -0.092], 0.014, IRON);
        }
    }
}

pub fn alarm(s: &GameState) -> bool {
    s.map_id == MapId::Basement
        && !s.access.reduce_flicker
        && s.call.step == Step::Escape
        && s.call.chase % crate::last_call::CYCLE >= crate::last_call::HUSH
}

fn interiors<D: RaylibDraw3D>(a: &mut Set<D>, s: &GameState, active: Option<Cell>) {
    let lobby = s.map_id == MapId::Lobby;
    let z = if lobby { 15. } else { 13. };
    a.at(41., z);
    // 천장 보강재와 조명. 지하 난방 배관은 단열재가 묶인 곳마다 녹슨 이음새를 둔다.
    a.block([0., 0.004, 0.], [78., 0.006, 0.185], if lobby { GUIDE } else { BRASS });
    a.block([0., 0.004, 0.177], [78., 0.006, 0.029], if lobby { TILE } else { RUST });
    if !lobby {
        for (off, r, col) in [(-1.712, 0.184, RUST), (-1.14, 0.123, TILE), (1.97, 0.13, IRON)] {
            a.tube([-39., 2.45, off], [39., 2.45, off], r, col);
        }
        a.tube([-39., 0.46, 2.88], [39., 0.46, 2.88], 0.092, BRASS);
        a.tube([-39., 0.72, 2.88], [39., 0.72, 2.88], 0.079, RUST);
    }
    for i in 0..13 {
        let x = 5. + 6. * i as f32;
        a.at(x, z);
        let red = alarm(s) && i % 2 == 0;
        a.block([0., 2.697, 0.], [2.14, 0.168, 0.463], BLACK);
        for v in [-0.109, 0.109] {
            a.tube([-0.942, 2.585, v], [0.942, 2.585, v], 0.062, if red { ALARM } else { FLUORESCENT });
        }
        if !lobby && i % 2 == 0 {
            a.block([0., 1.887, 2.905], [0.399, 0.239, 0.196], BLACK);
            a.tube([-0.119, 1.887, 2.801], [0.119, 1.887, 2.801], 0.073, ALARM);
        }
        if (s.player.x - x).abs() > 29. {
            continue;
        }
        if lobby && x != 41. {
            // 벽체와 하나인 로비 기둥. 벽면에서 20cm 안으로만 나온다.
            a.block([0., 1.38, 6.929], [0.629, 2.76, 0.14], TILE);
            a.block([0., 1.43, 6.878], [0.413, 2.734, 0.12], 0x999b86);
            a.block([0., 0.16, 6.9], [0.726, 0.32, 0.18], IRON);
            a.block([0., 1.05, 6.88], [5.99, 0.103, 0.066], TILE);
            a.block([0., 2.74, 2.], [0.216, 0.116, 9.99], IRON);
        } else if !lobby {
            a.block([0., 2.24, -1.451], [0.108, 0.063, 1.13], STEEL);
            for v in [-1.944, -0.96] {
                a.block([0., 2.53, v], [0.037, 0.548, 0.039], STEEL);
            }
            a.tube([0.325, 2.45, -1.712], [0.46, 2.45, -1.712], 0.223, IRON);
            a.tube([0.325, 2.45, -1.14], [0.46, 2.45, -1.14], 0.157, BRASS);
            a.block([0., 0.591, 2.924], [0.144, 0.69, 0.121], IRON);
        }
    }
    let entries = if lobby {
        [(7., 12., Some((4, 2))), (73., 12., None)]
    } else {
        [(27., 10., Some((12, 2))), (59., 10., Some((30, 2)))]
    };
    for (x, z0, target) in entries {
        a.at(x, z0);
        a.block([0., 0.006, (z - z0) / 2.], [0.187, 0.009, z - z0], if lobby { GUIDE } else { BRASS });
        for side in [-1., 1.] {
            a.block([side * 0.933, 1.287, 0.], [0.122, 2.574, 0.138], IRON);
            a.block([side * 0.934, 1.4, 0.085], [0.072, 0.913, 0.049], if lobby { TILE } else { BRASS });
        }
        a.block([0., 2.571, 0.], [1.987, 0.28, 0.2], BLACK);
        let lamp = if active.is_some() && active == target { PILOT } else { GUIDE };
        a.block([0., 2.54, 0.11], [0.91, 0.088, 0.061], lamp);
        a.block([0., 2.71, -2.601], [1.94, 0.139, 0.365], FLUORESCENT);
    }
    for (cy, row) in s.map.cells.iter().enumerate() {
        for (cx, &ch) in row.iter().enumerate() {
            if ch != 'F' || terminals(s.map_id).iter().any(|&cell| support(s.map_id, cell) == (cx, cy)) {
                continue;
            }
            let x = (cx as f32 + 0.5) * CELL;
            let z = (cy as f32 + 0.5) * CELL;
            a.at(x, z);
            a.block([0., 1.107, 0.], [1.99, 2.214, 1.986], if lobby { IRON } else { 0x635339 });
            if (s.player.x - x).hypot(s.player.z - z) > 11. {
                continue;
            }
            if lobby {
                for row in 0..4 {
                    for col in -1..=1 {
                        let u = 0.637 * col as f32;
                        let y = 0.654 + row as f32 * 0.407;
                        a.block([u, y, 1.], [0.614, 0.379, 0.043], if (cx + row) % 4 == 0 { TILE } else { 0x8a9185 });
                        a.block([u, y + 0.06, 1.026], [0.464, 0.043, 0.014], BLACK);
                        a.block([u - 0.138, y - 0.055, 1.032], [0.194, 0.072, 0.012], CREAM);
                        if (cx + row) % 5 == 0 {
                            a.block([u + 0.038, y + 0.119, 1.062], [0.287, 0.086, 0.046], 0xc4b58e);
                        }
                    }
                }
            } else {
                for i in 0..3 {
                    let y = 0.355 + 0.732 * i as f32;
                    a.block([0., y, 0.998], [1.995, 0.025, 0.045], BLACK);
                    a.block([-0.29, y + 0.188, 1.006], [0.367, 0.189, 0.043], CREAM);
                    a.block([0.298, y, 1.015], [0.201, 0.673, 0.039], 0x927747);
                }
            }
        }
    }
}

fn roof<D: RaylibDraw3D>(a: &mut Set<D>) {
    // 4칸의 물탱크와 지지대, 점검용 사다리.
    a.at(10., 6.);
    a.block([0., 0.132, 0.], [3.98, 0.264, 3.98], IRON);
    a.d.draw_cylinder_ex(a.pt([0., 0.264, 0.]), a.pt([0., 3.71, 0.]), 1.871, 1.871, 36, rgb(0x477478));
    for y in [0.386, 1.138, 1.89, 2.642, 3.394, 3.705] {
        a.d.draw_cylinder_ex(a.pt([0., y, 0.]), a.pt([0., y + 0.078, 0.]), 1.918, 1.918, 36, rgb(0x939f91));
    }
    a.tube([0., 3.758, 0.], [0., 3.963, 0.], 0.646, BLACK);
    for x in [0.275, 0.858] {
        a.tube([x, 0.238, 1.957], [x, 4.05, 1.957], 0.043, IRON);
        for y in [0.463, 2.2, 3.657] {
            a.tube([x, y, 1.957], [x, y, 1.574], 0.032, IRON);
        }
    }
    for i in 0..11 {
        let y = 0.438 + i as f32 * 0.334;
        a.tube([0.271, y, 1.957], [0.859, y, 1.957], 0.027, BRASS);
    }
    a.tube([1.674, 0.2, 1.435], [1.674, 2.726, 1.435], 0.133, RUST);
    a.tube([1.674, 2.712, 1.435], [0.769, 2.712, 1.435], 0.133, RUST);
    a.at(0., 0.);
    for z in [2., 22.] {
        a.tube([2., 1.117, z], [62., 1.117, z], 0.06, EDGE);
        for i in 0..=7 {
            let x = 3. + i as f32 * 8.;
            a.block([x, 1.189, z], [0.167, 0.29, 0.191], IRON);
            a.block([x, 1.375, z], [0.147, 0.117, 0.17], if i % 3 == 0 { ALARM } else { FLUORESCENT });
        }
    }
    // 갈수록 높아지는 아파트 실루엣. 창은 건물에 고정하고 깜빡이지 않는다.
    for i in 0..21 {
        let x = (i % 9) as f32 * 9. - 6.;
        let z = if i < 9 { -6. } else { 30. };
        let h = 3.3 + ((i * 17 + 3) % 11) as f32 * 0.88;
        let west = i >= 18;
        a.at(if west { -9. } else { x }, if west { (i - 18) as f32 * 11. } else { z });
        a.block([0., h / 2., 0.], [7.26, h, 7.26], 0x19242d);
        a.block([0., h + 0.47, 0.], [2.516, 0.94, 2.87], 0x18212b);
        for floor in 0..((h - 1.) / 1.7) as i32 {
            for j in -2..=2 {
                let k = (i * 31 + floor * 11 + (j + 3) * 19) % 13;
                if k > 4 {
                    continue;
                }
                let across = j as f32 * 1.23;
                let y = h - 0.88 - floor as f32 * 1.7;
                let p = if west { [3.64, y, across] } else { [across, y, if i < 9 { 3.64 } else { -3.64 }] };
                let size = if west { [0.047, 0.616, 0.788] } else { [0.788, 0.616, 0.047] };
                a.block(p, size, if k < 2 { 0xffc686 } else { 0x92bacb });
            }
        }
    }
}

pub fn draw<D: RaylibDraw3D>(d: &mut D, s: &GameState, time: f32, active: Option<Cell>) {
    let mut a = Set { d, x: 0., z: 0. };
    if s.map_id == MapId::House {
        return;
    }
    if s.map_id == MapId::Rooftop {
        roof(&mut a);
    } else {
        interiors(&mut a, s, active);
    }
    for &(cx, cy) in terminals(s.map_id) {
        let (base_x, base_y) = support(s.map_id, (cx, cy));
        let x = (base_x as f32 + 0.5) * CELL;
        let z = (base_y + 1) as f32 * CELL;
        let live = active == Some((cx, cy));
        a.at(x, z);
        if s.map_id == MapId::Rooftop {
            a.transmitter(live);
            continue;
        }
        a.cabinet(live);
        if (s.player.x - x).hypot(s.player.z - z) > 15. {
            continue;
        }
        match (cx, cy) {
            (4, 2) => a.tape(live, if s.cin.reduce_motion || !live { 0. } else { time }),
            (12, 2) => a.reel(s.call.step),
            (30, 2) => {
                let solved = matches!(s.call.step, Step::Escape | Step::Tower) || s.call.step.complete();
                a.pressure(if solved { [10; 3] } else { s.call.panel.readings() });
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_terminal_has_a_solid_back_and_clear_approach() {
        for id in [MapId::Lobby, MapId::Basement, MapId::Rooftop] {
            let map = crate::map::load(id.file().unwrap()).unwrap();
            for &cell in terminals(id) {
                let (x, y) = support(id, cell);
                assert_eq!(map.cells[y][x], 'F', "{id:?} {cell:?}");
                assert!(!crate::player::blocked(&map, (x as f32 + 0.5) * CELL, (y as f32 + 1.5) * CELL));
            }
        }
    }
}
