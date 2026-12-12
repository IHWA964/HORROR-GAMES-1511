//! 4호. 침구를 처음 만들 때 각 정점에 호흡/마찰/잡힌 옷자락의 가중치를 붙인다.
use super::{Panel, Shell, pad, show, tone};
use raylib::prelude::*;
use std::sync::OnceLock;

// 발치의 밝은 띠 바로 위에서 손끝과 천 주름이 만난다.
const GRIP_Z: f32 = -0.65;

fn ease(a: f32, b: f32, t: f32) -> f32 {
    let t = ((t - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

#[derive(Clone, Copy)]
struct Motion {
    breath: f32,
    grasp: f32,
    drag: f32,
    release: f32,
}

impl Motion {
    fn at(t: f32) -> Self {
        let first = ease(0., 0.88, t) - ease(0.92, 1.91, t);
        let last = ease(1.90, 2.83, t) - ease(3.14, 3.7, t);
        Self {
            breath: 0.183 * first + 0.245 * last,
            grasp: ease(5.68, 6.55, t) - ease(7.16, 7.97, t),
            drag: ease(6.60, 7.51, t) - ease(7.73, 8.8, t),
            release: ease(7.12, 7.93, t) - ease(7.96, 8.61, t),
        }
    }
}

#[derive(Clone, Copy)]
struct Weight {
    chest: f32,
    gather: f32,
    fold: f32,
}

impl Weight {
    fn at(p: Vector3) -> Self {
        // 침대 한쪽에만 누운 사람의 흉곽, 어깨 쪽은 더 가파르게 떨어진다.
        let chest = (-((p.x - 0.202) / 0.239).powi(2) - ((p.z + 0.054) / 0.38).powi(2)).exp()
            * (1. - ease(0.17, 0.297, p.z));
        let gather = ease(0.11, 0.558, p.x) * (-((p.z - GRIP_Z) / 0.313).powi(2)).exp();
        let fold = ((p.z - GRIP_Z) * 34. + (p.x - 0.543) * 9.).sin() * gather;
        Self {
            chest,
            gather,
            fold,
        }
    }
    fn move_point(self, p: Vector3, m: Motion) -> Vector3 {
        let g = self.gather;
        let x = p.x + g * (0.898 - p.x) * m.drag;
        let z = p.z + g * (GRIP_Z - p.z) * (m.grasp * 0.43 + m.drag * 0.23);
        // 먼저 옆으로 밀고, 매트리스 모서리를 넘어가면서 아래로 당긴다.
        let over = ease(0.693, 0.804, x);
        let y = p.y
            + self.chest * m.breath
            + g * 0.065 * m.grasp
            + 0.042 * self.fold * (m.grasp + m.drag * 0.59)
            - (p.y - 0.201) * m.release * over * g;
        Vector3::new(x, y, z)
    }
}

pub(super) struct Cloth(Vec<[Weight; 4]>);
impl Cloth {
    pub(super) fn bind(panels: &[Panel]) -> Self {
        Self(panels.iter().map(|(p, _)| p.map(Weight::at)).collect())
    }
    pub(super) fn len(&self) -> usize {
        self.0.len()
    }
    pub(super) fn draw<D: RaylibDraw3D>(
        &self,
        d: &mut D,
        quilt: &[Panel],
        world: impl Fn(Vector3) -> Vector3,
        shade: impl Fn(Color) -> Color,
        t: f32,
    ) {
        let m = Motion::at(t);
        for ((pts, col), weights) in quilt.iter().zip(&self.0) {
            let [a, b, c, e] = std::array::from_fn(|i| world(weights[i].move_point(pts[i], m)));
            let shadow = weights[0].gather * m.grasp * 0.35;
            let ridge = weights[0].fold * m.grasp * 0.19 + weights[0].chest * m.breath * 1.40;
            let color = shade(tone(*col, 1. - shadow + ridge));
            d.draw_triangle3D(a, b, c, color);
            d.draw_triangle3D(a, c, e, color);
        }
        if (4.0..8.8).contains(&t) {
            hand(d, world, shade, t);
        }
    }
}

fn hand<D: RaylibDraw3D>(
    d: &mut D,
    world: impl Fn(Vector3) -> Vector3,
    shade: impl Fn(Color) -> Color,
    t: f32,
) {
    let out = ease(4., 4.53, t) - ease(8.25, 8.8, t);
    let lift = ease(4.43, 5.42, t) - ease(7.23, 8.27, t);
    let reach = ease(5.12, 5.97, t) - ease(6.6, 7.54, t);
    let curl = ease(5.73, 6.56, t) - ease(7.82, 8.34, t);
    let x = 0.364 + 0.491 * out;
    let base = Vector3::new(x, 0.066, GRIP_Z + 0.119);
    let wrist = Vector3::new(x - 0.074 * reach, 0.073 + lift * 0.559, GRIP_Z);
    let skin = |v| shade(tone(Color::new(229, 225, 211, 255), v));
    let bone = |d: &mut D, a, b, ra, rb, c| d.draw_cylinder_ex(world(a), world(b), ra, rb, 9, c);
    let joint = |d: &mut D, p, r, c| d.draw_sphere_ex(world(p), r, 5, 8, c);
    // 침대 아래에서 팔꿈치가 올라온다. 손목에는 빛바랜 검은 실팔찌.
    bone(
        d,
        Vector3::new(0.29, 0.056, GRIP_Z + 0.32),
        base,
        0.05,
        0.059,
        skin(0.49),
    );
    bone(d, base, wrist, 0.059, 0.046, skin(0.82));
    joint(d, base, 0.059, skin(0.64));
    let along = |f: f32| base + (wrist - base) * f;
    bone(
        d,
        along(0.857),
        along(0.892),
        0.051,
        0.051,
        shade(Color::new(67, 34, 38, 255)),
    );
    joint(d, wrist, 0.048, skin(0.93));
    // 손바닥이 프레임 아래에서는 바닥과 평행하고 바깥으로 빠지면 선다.
    let a = 1.235 * (ease(5.21, 5.99, t) - ease(7.03, 7.74, t)) - 1.55 * (1. - ease(0.47, 1., out));
    let axis = |angle: f32| Vector3::new(-angle.sin(), angle.cos(), 0.);
    let dorsal = |angle: f32| Vector3::new(angle.cos(), angle.sin(), 0.);
    let scale: f32 = 1.50;
    let advance = |s: f32, h: f32, z: f32| {
        wrist + (axis(a) * s + dorsal(a) * h + Vector3::new(0., 0., z)) * scale
    };
    // 손등의 납작한 곡면과 중수골, 엄지와 길이가 다른 네 손가락.
    static HAND: OnceLock<Shell> = OnceLock::new();
    let palm = HAND.get_or_init(|| {
        let mut p = Shell::new();
        pad(
            &mut p,
            false,
            true,
            Color::new(221, 220, 203, 255),
            |x, y, z| Vector3::new(x * 0.057 + 0.055, y * 0.029, z * (0.046 + 0.011 * x)),
        );
        p
    });
    show(d, palm, |p| world(advance(p.x, p.y, -p.z)), &shade);
    for (i, length) in [0.98, 1.08, 1.0, 0.83].into_iter().enumerate() {
        let offset = (i as f32 - 1.5) * 0.025;
        let knuckle = advance(0.096 + length * 0.012, 0.007, offset);
        bone(
            d,
            advance(0.019, 0.021, offset * 0.5),
            knuckle,
            0.004,
            0.009,
            skin(1.03),
        );
        let mut p = knuckle;
        let bend = curl * (0.94 + 0.035 * i as f32);
        for (j, (len, bias)) in [(0.046, 0.34), (0.031, 1.23), (0.023, 1.82)]
            .into_iter()
            .enumerate()
        {
            let angle = a + 0.17 * reach + bias * bend;
            let q = p
                + axis(angle) * (len * length * scale)
                + Vector3::new(0., 0., offset * 0.32 * (1. - bend));
            let r = (0.013 - 0.0012 * j as f32) * scale;
            joint(d, p, r + 0.001, skin(0.86));
            bone(d, p, q, r, r - 0.001, skin(1.07));
            if j == 2 {
                joint(d, q, r - 0.001, skin(1.02));
                let nail = dorsal(angle) * (0.007 * scale);
                bone(
                    d,
                    p + nail + axis(angle) * 0.007,
                    q + nail,
                    0.006 * scale,
                    0.005 * scale,
                    shade(Color::new(124, 113, 110, 255)),
                );
            }
            p = q;
        }
    }
    let thumb = advance(0.058, -0.013, -0.048);
    let tip = advance(0.089, -0.022 - 0.027 * curl, -0.073 + 0.02 * curl);
    bone(
        d,
        advance(0.021, 0., -0.022),
        thumb,
        0.031,
        0.023,
        skin(0.87),
    );
    joint(d, thumb, 0.024, skin(0.89));
    bone(d, thumb, tip, 0.023, 0.018, skin(0.98));
    joint(d, tip, 0.018, skin(0.96));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quilt_breathes_stops_then_follows_the_fingers() {
        let chest = Vector3::new(0.20, 0.53, -0.05);
        let hem = Vector3::new(0.645, 0.53, GRIP_Z);
        let at = |p: Vector3, t| Weight::at(p).move_point(p, Motion::at(t));
        assert!(at(chest, 0.91).y > 0.69);
        assert!(at(chest, 3.0).y > at(chest, 0.91).y);
        assert_eq!(at(chest, 3.7), chest);
        assert_eq!(at(hem, 4.0), hem);
        assert!(at(hem, 6.6).y > hem.y);
        assert!(at(hem, 7.5).x > hem.x + 0.2);
        assert!(at(hem, 7.95).y < 0.3);
        assert_eq!(at(hem, 8.8), hem);
    }

    #[test]
    fn only_fourth_quilt_moves_and_all_stitches_stay_in_one_cell() {
        for house in 1..=crate::map::HOUSE_COUNT {
            let bed = super::super::prepare(house, true);
            assert_eq!(bed.cloth.is_some(), house == 4);
            if let Some(cloth) = bed.cloth {
                let panels = &bed.mesh[bed.mesh.len() - cloth.len()..];
                for t in [0., 0.9, 3.1, 4.2, 6.6, 7.51, 7.92, 8.24, 9.] {
                    let motion = Motion::at(t);
                    for ((points, _), weights) in panels.iter().zip(&cloth.0) {
                        for (p, w) in points.iter().zip(weights) {
                            let q = w.move_point(*p, motion);
                            assert!(q.x.abs() < 1. && q.z.abs() < 1. && (0.1..0.9).contains(&q.y));
                        }
                    }
                }
            }
        }
    }
}
