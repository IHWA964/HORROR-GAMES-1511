//! 유리는 벽의 방 쪽 면에만 붙인다. 충돌은 기존 W/m 칸 그대로다.
use crate::{
    game::GameState,
    map::{self, CELL},
    scare,
};
use raylib::prelude::*;

pub struct Pane {
    pub cell: (usize, usize),
    pub center: Vector3,
    mirror: bool,
    house: usize,
    half_w: f32,
    half_h: f32,
}

pub fn load(rl: &mut RaylibHandle, thread: &RaylibThread) -> Option<Shader> {
    let shader = rl.load_shader(thread, Some("assets/shaders/glass.vs"), Some("assets/shaders/glass.fs"));
    (shader.is_shader_valid() && shader.get_shader_location("uPane") >= 0).then_some(shader)
}

pub fn surface_target(cx: usize, cy: usize) -> (f32, f32) {
    ((cx as f32 + 0.5) * CELL, (cy + 1) as f32 * CELL + 0.048)
}

pub fn nearby(s: &GameState) -> Vec<Pane> {
    if s.map_id != crate::world::MapId::House {
        return Vec::new();
    }
    let mut panes = Vec::with_capacity(4);
    let p = &s.player;
    for (cy, row) in s.map.cells.iter().enumerate() {
        for (cx, &kind) in row.iter().enumerate() {
            if !matches!(kind, 'W' | 'm') {
                continue;
            }
            let (x, z) = surface_target(cx, cy);
            if p.z <= z || (p.x - x).powi(2) + (p.z - z).powi(2) > 14.0 * 14.0 {
                continue;
            }
            let mirror = kind == 'm';
            panes.push(Pane {
                cell: (cx, cy),
                center: Vector3::new(x, 1.54, z),
                mirror,
                house: map::house_at(cx, cy).unwrap_or_default(),
                half_w: if mirror { 0.49 } else { 0.77 },
                half_h: if mirror { 0.51 } else { 0.62 },
            });
        }
    }
    panes
}

impl Pane {
    pub fn frame<D: RaylibDraw3D>(&self, d: &mut D, shade: impl Fn(Color) -> Color) {
        let (w, h) = (self.half_w, self.half_h);
        let mut part = |x, y, z, width, height, depth, rgb: [u8; 3]| {
            let [r, g, b] = rgb;
            let pos = self.center + Vector3::new(x, y, z);
            d.draw_cube(pos, width, height, depth, shade(Color::new(r, g, b, 255)));
        };
        let enamel = if self.mirror { [126, 137, 133] } else { [179, 173, 153] };
        let dark = [42, 43, 39];
        let steel = [213, 218, 207];
        let trim = if self.mirror { 0.032 } else { 0.07 };
        // 벽과 닿는 어두운 틈, 유리 뒷판(셰이더를 못 읽을 때도 남는다), 고무 패킹, 금속 틀.
        part(0., -0.016, -0.037, 2. * (w + trim + 0.025), 2. * (h + trim + 0.025), 0.021, dark);
        part(0., 0., -0.017, 2. * w, 2. * h, 0.022, if self.mirror { [132, 156, 159] } else { [63, 90, 114] });
        for sign in [-1., 1.] {
            let edge = sign * (w + trim * 0.5);
            part(edge, 0., 0., trim, 2. * (h + trim), 0.077, enamel);
            part(0., sign * (h + trim * 0.5), 0., 2. * w, trim, 0.077, enamel);
            part(sign * w, 0., 0.016, 0.018, 2. * h, 0.044, dark);
            part(0., sign * h, 0.016, 2. * w, 0.018, 0.044, dark);
            part(sign * (w + 0.012), 0., 0.040, 0.008, 2. * h, 0.006, steel);
        }
        // 걸림돌이 없도록 돌출부를 플레이어 충돌 반경 안에 둔다.
        part(0., -h - trim - 0.022, 0.052, 2. * (w + trim + 0.038), 0.044, 0.18, enamel);
        part(0., -h - trim - 0.039, 0.144, 2. * (w + trim + 0.038), 0.012, 0.006, dark);
        if self.mirror {
            // 유리 선반과 비누 펌프
            let y = -h - trim;
            part(0., y + 0.004, 0.131, 1.05, 0.008, 0.028, [147, 195, 182]);
            part(-0.36, y + 0.078, 0.085, 0.085, 0.14, 0.070, [102, 139, 128]);
            part(-0.36, y + 0.076, 0.121, 0.072, 0.062, 0.003, [203, 195, 166]);
            part(-0.36, y + 0.166, 0.085, 0.030, 0.036, 0.030, steel);
            part(-0.34, y + 0.188, 0.085, 0.074, 0.012, 0.015, steel);
        } else {
            // 서로 다른 깊이의 미닫이 레일 두 줄과 잠금쇠
            part(0.0, 0., 0.037, 0.095, 2. * h, 0.075, dark);
            part(-0.022, 0., 0.060, 0.049, 2. * h, 0.043, enamel);
            part(0.026, 0., 0.045, 0.030, 2. * h, 0.065, [105, 102, 94]);
            part(-0.041, 0., 0.083, 0.008, 2. * h, 0.004, steel);
            part(0., -h - 0.018, 0.064, 2. * w, 0.015, 0.026, dark);
            part(0., -0.064, 0.092, 0.063, 0.163, 0.027, dark);
            part(0., -0.064, 0.109, 0.053, 0.151, 0.017, [141, 138, 125]);
            part(0., -0.014, 0.13, 0.040, 0.035, 0.033, steel);
            part(0.061, -0.014, 0.143, 0.15, 0.025, 0.022, steel);
            part(0.14, -0.014, 0.14, 0.046, 0.036, 0.028, dark);
            if self.house != 3 {
                // 침실 한쪽으로 걷힌 정지 커튼. 욕실에는 달지 않는다.
                part(0., h + 0.117, 0.114, 1.94, 0.033, 0.032, [127, 114, 103]);
                for i in 0..7 {
                    let fold = i % 2 == 0;
                    part(
                        -0.936 + 0.046 * i as f32,
                        -0.134,
                        if fold { 0.14 } else { 0.114 },
                        0.052,
                        1.73 + 0.005 * (i % 3) as f32,
                        0.034,
                        if fold { [145, 114, 106] } else { [92, 70, 68] },
                    );
                }
            }
        }
    }

    pub fn bind(&self, sh: &mut Shader, s: &GameState, cam: Camera3D, time: f32) {
        let live = &s.setpiece_live;
        let lag = if self.mirror && self.house == 4 && live.active == Some(3) {
            let past = live.yaw_lag.at(s.clock_s).unwrap_or(s.player.yaw);
            0.33 * (past - s.player.yaw).sin()
        } else {
            crate::visual_fx::reflect_lag_m(1.0, time)
        };
        let ghost = if self.mirror && self.house == 3 { scare::mirror_strength(s) } else { 0.0 };
        let mode = if self.mirror { -1.0 } else { self.house as f32 };
        let loc = sh.get_shader_location("uPane");
        sh.set_shader_value(loc, Vector4::new(self.center.x, self.center.y, self.center.z, mode));
        let loc = sh.get_shader_location("uEye");
        sh.set_shader_value(loc, cam.position);
        let loc = sh.get_shader_location("uTorch");
        sh.set_shader_value(loc, if s.flashlight_on { cam.target - cam.position } else { Vector3::zero() });
        let loc = sh.get_shader_location("uEffect");
        sh.set_shader_value(loc, Vector3::new(crate::game::light_scale(s), lag, ghost));
    }

    // 유리 셰이더가 없는 장치에서도 한 번뿐인 형상은 같은 거울 위에 그린다.
    pub fn fallback<D: RaylibDraw3D>(&self, d: &mut D, s: &GameState) {
        let strength = scare::mirror_strength(s);
        if !self.mirror || self.house != 3 || strength <= 0.0 {
            return;
        }
        let color = Color::new(16, 18, 20, (240.0 * strength) as u8);
        for (y, rx, ry) in [(0.11, 0.112, 0.153), (-0.24, 0.261, 0.257)] {
            let center = self.center + Vector3::new(0., y, 0.001);
            let point = |i| {
                let (sin, cos) = (i as f32 * std::f32::consts::TAU / 24.).sin_cos();
                center + Vector3::new(rx * cos, ry * sin, 0.)
            };
            for i in 0..24 {
                d.draw_triangle3D(center, point(i), point(i + 1), color);
            }
        }
    }

    pub fn surface<D: RaylibDraw3D>(&self, d: &mut D, color: Color) {
        let at = |x, y| self.center + Vector3::new(self.half_w * x, self.half_h * y, 0.);
        let [a, b, c, e] = [at(-1., -1.), at(1., -1.), at(1., 1.), at(-1., 1.)];
        d.draw_triangle3D(a, b, c, color);
        d.draw_triangle3D(a, c, e, color);
    }
}
