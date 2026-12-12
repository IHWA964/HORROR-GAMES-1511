//! 침구와 소파는 같은 솜 단면을 쓴다. 조명은 매 프레임 적용하되 정점은 한 번만 만든다.
use raylib::prelude::*;
use std::{f32::consts::TAU, sync::OnceLock};
mod visitor;

type Panel = ([Vector3; 4], Color);
type Shell = Vec<Panel>;
const WOOD: Color = Color::new(104, 72, 53, 255);
const LINEN: Color = Color::new(218, 208, 187, 255);

fn tone(c: Color, a: f32) -> Color {
    Color::new(
        (c.r as f32 * a) as u8,
        (c.g as f32 * a) as u8,
        (c.b as f32 * a) as u8,
        c.a,
    )
}

fn show<D: RaylibDraw3D>(
    d: &mut D,
    mesh: &[Panel],
    at: impl Fn(Vector3) -> Vector3,
    shade: impl Fn(Color) -> Color,
) {
    for &(points, color) in mesh {
        let [a, b, c, e] = points.map(&at);
        let col = shade(color);
        d.draw_triangle3D(a, b, c, col);
        d.draw_triangle3D(a, c, e, col);
    }
}

// 둥근 직사각형 단면. 꼭짓점의 천이 모이는 쪽은 어둡게, 봉제선은 가늘게 솟게 한다.
fn pad(
    mesh: &mut Shell,
    fine: bool,
    soft: bool,
    color: Color,
    at: impl Fn(f32, f32, f32) -> Vector3,
) {
    let count = if fine { 32 } else { 12 };
    let sample = |i: usize, r: f32, y: f32| {
        let (s, c) = (TAU * (i % count) as f32 / count as f32).sin_cos();
        let edge = |v: f32| v.signum() * v.abs().powf(if soft { 0.49 } else { 0.21 }) * r;
        let (x, z) = (edge(c), edge(s));
        let dent = if y > 0.85 {
            let crease = (x * 10.0 + z * 4.0).sin() * 0.052 * r.powi(4);
            if soft {
                crease - 0.24 * (-5.0 * (x * x + z * z)).exp()
            } else {
                crease * 0.35
            }
        } else {
            0.0
        };
        at(x, y + dent, z)
    };
    let rings: &[(f32, f32, f32)] = if !fine {
        &[
            (0., -1., 0.5),
            (0.85, -0.87, 0.64),
            (1., 0., 0.78),
            (0.99, 0.62, 1.1),
            (0.81, 0.94, 1.1),
            (0.5, 1., 1.04),
            (0., 0.95, 0.95),
        ]
    } else if soft {
        &[
            (0., -1., 0.5),
            (0.65, -0.89, 0.62),
            (0.95, -0.28, 0.8),
            (1., -0.05, 0.68),
            (1.015, 0.06, 1.24),
            (0.95, 0.32, 0.94),
            (0.83, 0.78, 1.06),
            (0.62, 1., 1.1),
            (0.36, 1., 1.),
            (0.16, 1., 0.95),
            (0., 1., 0.89),
        ]
    } else {
        &[
            (0., -1., 0.5),
            (0.89, -1., 0.62),
            (0.99, -0.68, 0.76),
            (1., 0.53, 0.94),
            (1.009, 0.59, 0.59),
            (1.009, 0.72, 1.27),
            (0.95, 0.88, 1.04),
            (0.84, 0.97, 1.09),
            (0.47, 1., 1.03),
            (0., 0.95, 0.97),
        ]
    };
    for pair in rings.windows(2) {
        let ((ra, ya, _), (rb, yb, light)) = (pair[0], pair[1]);
        for i in 0..count {
            mesh.push((
                [
                    sample(i, ra, ya),
                    sample(i, rb, yb),
                    sample(i + 1, rb, yb),
                    sample(i + 1, ra, ya),
                ],
                tone(color, light),
            ));
        }
    }
}

pub fn sofa<D: RaylibDraw3D>(d: &mut D, pos: Vector3, size: Vector3, color: Color, fine: bool) {
    static CACHE: [OnceLock<Shell>; 2] = [const { OnceLock::new() }; 2];
    let mesh = CACHE[fine as usize].get_or_init(|| {
        let mut m = Shell::new();
        for side in [-1., 1.] {
            // 두 좌판 사이를 움푹 비우고, 등받이는 뒤로 기울인다.
            pad(&mut m, fine, false, Color::WHITE, |x, y, z| {
                Vector3::new(
                    side * 0.451 + x * 0.443,
                    0.25 + 0.088 * y,
                    0.094 + z * 0.465,
                )
            });
            pad(
                &mut m,
                fine,
                false,
                Color::new(223, 223, 223, 255),
                |x, y, z| {
                    Vector3::new(
                        side * 0.463 + x * 0.453,
                        0.486 - 0.284 * z,
                        -0.421 + y * 0.14 + z * 0.058,
                    )
                },
            );
            pad(
                &mut m,
                fine,
                false,
                Color::new(202, 202, 202, 255),
                |x, y, z| {
                    Vector3::new(
                        side * 1.017 + x * 0.122,
                        0.323 + 0.213 * y,
                        z * 0.552 - 0.025,
                    )
                },
            );
        }
        m
    });
    let (wide, deep) = (size.x.max(size.z) / 2.4, size.x.min(size.z) / 1.4);
    show(
        d,
        mesh,
        |p| {
            let (x, z) = if size.x < size.z {
                (p.z * deep, -p.x * wide)
            } else {
                (p.x * wide, p.z * deep)
            };
            Vector3::new(pos.x + x, pos.y + p.y * size.y / 0.6, pos.z + z)
        },
        |c| tone(color, c.r as f32 / 189.0),
    );
}

pub fn cushion<D: RaylibDraw3D>(d: &mut D, pos: Vector3, size: Vector3, color: Color, fine: bool) {
    static CACHE: [OnceLock<Shell>; 2] = [const { OnceLock::new() }; 2];
    let mesh = CACHE[fine as usize].get_or_init(|| {
        let mut m = Shell::new();
        pad(
            &mut m,
            fine,
            true,
            Color::new(192, 192, 192, 255),
            Vector3::new,
        );
        // 쿠션 끝에 짙은 파이핑과 엷은 띠를 둘러 베개와 구별한다.
        for (points, col) in &mut m {
            if points[1].y.abs() < 0.1 {
                *col = tone(*col, 0.55);
            } else if points[1].y > 0.7
                && points[1].y < 0.82
                && points[1].x.hypot(points[1].z) > 0.65
            {
                *col = tone(*col, 0.82);
            }
        }
        m
    });
    // 소파 팔걸이에 비스듬히 기댄 쿠션. 등받이 방향 모서리가 뒤로 내려간다.
    show(
        d,
        mesh,
        |p| {
            Vector3::new(
                pos.x + size.x * (0.44 * p.x - 0.061 * p.z + 0.22),
                pos.y + size.y * 0.69 * p.y + 0.164 - size.x * 0.18 * p.x - size.z * 0.14 * p.z,
                pos.z + size.z * (0.44 * p.z + 0.061 * p.x),
            )
        },
        |c| tone(color, c.r as f32 / 192.0),
    );
}

struct Bed {
    mesh: Shell,
    cloth: Option<visitor::Cloth>,
}

fn prepare(house: usize, fine: bool) -> Bed {
    let mut mesh = Shell::new();
    pad(&mut mesh, fine, false, tone(LINEN, 0.87), |x, y, z| {
        Vector3::new(x * 0.696, 0.385 + y * 0.11, z * 0.889)
    });
    let phase = house as f32 * 1.43;
    let (s, c) = (0.097 * phase.sin()).sin_cos();
    if house == 4 {
        // 같은 자리에 남은 두 사람의 서로 다른 베개 자국.
        for side in [-1., 1.] {
            let color = if side < 0. {
                LINEN
            } else {
                Color::new(167, 185, 177, 255)
            };
            pad(&mut mesh, fine, true, color, |x, y, z| {
                Vector3::new(
                    side * 0.319 + 0.301 * x - 0.019 * side * z,
                    0.574 + 0.091 * y - if side > 0. { 0.027 * (1. - x * x) } else { 0. },
                    0.61 + 0.204 * z + 0.033 * x * side,
                )
            });
        }
    } else {
        pad(&mut mesh, fine, true, LINEN, |x, y, z| {
            Vector3::new(
                0.12 * phase.cos() + 0.44 * x * c - 0.212 * z * s,
                0.578 + 0.087 * y,
                0.6 + 0.212 * z * c + 0.44 * x * s,
            )
        });
    }
    let quilt_start = mesh.len();
    let quilt = [
        (146, 126, 153),
        (126, 145, 163),
        (146, 140, 117),
        (186, 137, 115),
        (107, 132, 135),
    ][house - 1];
    let cloth = Color::new(quilt.0, quilt.1, quilt.2, 255);
    let n = if fine { 24 } else { 12 };
    // 네 줄 누빔을 가로지르는 큰 주름. 좌우와 발치에서 매트리스 아래로 처진다.
    let point = |i: i32, j: i32| {
        let (u, v) = (
            i.clamp(0, n) as f32 / n as f32,
            j.clamp(0, n) as f32 / n as f32,
        );
        let side = (i - i.clamp(0, n)) as f32 / 3.;
        let foot = (-j).max(0) as f32 / 3.;
        let drop = side.abs().max(foot);
        let fold = (u * 12.0 + v * 3.8 + phase).sin();
        let puff = ((u * TAU * 2.).sin() * (v * TAU * 2.).sin()).abs();
        let x = (u - 0.5) * 1.29
            + side.signum() * side.abs().sqrt() * (0.133 + 0.014 * (v * 29.).sin());
        let z = -0.833 + v * (1.14 + fold * 0.04) - foot.sqrt() * (0.133 + fold * 0.009);
        let y = 0.535 + 0.042 * puff + 0.024 * fold + 0.010 * (11. * v + 5. * u).sin()
            - drop.powi(2) * (0.234 + 0.034 * fold)
            - (j - n).max(0) as f32 * 0.065;
        Vector3::new(x, y, z)
    };
    for j in -3..=n {
        for i in -3..n + 3 {
            let pts = [
                point(i, j),
                point(i, j + 1),
                point(i + 1, j + 1),
                point(i + 1, j),
            ];
            let relief = (pts[0].y - pts[2].y).clamp(-0.035, 0.035) * 4.4;
            let light = if j == n {
                0.68
            } else if j >= n - n / 12 {
                1.26
            } else if i < 0 || j < 0 || i >= n {
                0.80
            } else {
                1.04
            };
            let panel = match j {
                -2 => tone(LINEN, 1.03),
                -1 => tone(cloth, 0.81),
                _ => cloth,
            };
            mesh.push((pts, tone(panel, light + relief)));
        }
    }
    if fine {
        for k in [0, 6, 12, 18, 23] {
            for i in -3..n + 3 {
                for across in [true, false] {
                    if !across && i >= n {
                        continue;
                    }
                    let at = |a, b| if across { point(a, b) } else { point(b, a) };
                    let thread = |a, b| {
                        let mut p = at(a, b);
                        p.y += 0.002;
                        p
                    };
                    let edge = |i| {
                        let p = thread(i, k);
                        let q = thread(i, k + 1);
                        Vector3::new(
                            p.x + 0.13 * (q.x - p.x),
                            p.y + 0.13 * (q.y - p.y),
                            p.z + 0.13 * (q.z - p.z),
                        )
                    };
                    let mut pts = [thread(i, k), edge(i), edge(i + 1), thread(i + 1, k)];
                    if !across {
                        pts.reverse();
                    }
                    mesh.push((
                        pts,
                        tone(cloth, if k == 23 && across { 1.48 } else { 0.69 }),
                    ));
                }
            }
        }
    }
    let cloth = (house == 4).then(|| visitor::Cloth::bind(&mesh[quilt_start..]));
    Bed { mesh, cloth }
}

pub fn draw<D: RaylibDraw3D>(
    d: &mut D,
    x: f32,
    z: f32,
    house: usize,
    distance: f32,
    shade: impl Fn(Color) -> Color,
    phase: f32,
) {
    if distance > 14.0 {
        return;
    }
    let house = house.clamp(1, 5);
    let fine = distance < 5.4;
    static CACHE: [OnceLock<Bed>; 10] = [const { OnceLock::new() }; 10];
    let bed = CACHE[(house - 1) * 2 + fine as usize].get_or_init(|| prepare(house, fine));
    let mut plank = |dx, y, dz, w, h, depth, factor| {
        d.draw_cube(
            Vector3::new(x + dx, y, z + dz),
            w,
            h,
            depth,
            shade(tone(WOOD, factor)),
        );
    };
    for sign in [-1., 1.] {
        for end in [-1., 1.] {
            plank(0.634 * sign, 0.096, 0.825 * end, 0.09, 0.19, 0.09, 0.71);
        }
        plank(0.68 * sign, 0.52, 0.925, 0.08, 0.83, 0.08, 0.90);
    }
    plank(0., 0.211, 0., 1.458, 0.143, 1.824, 0.94);
    plank(0., 0.272, 0., 1.47, 0.025, 1.836, 1.36);
    plank(0., 0.6, 0.937, 1.32, 0.56, 0.053, 1.06);
    plank(0., 0.885, 0.932, 1.46, 0.062, 0.095, 1.29);
    plank(0., 0.716, 0.899, 1.22, 0.17, 0.021, 0.82);
    let world = |p: Vector3| Vector3::new(x + p.x, p.y, z + p.z);
    if let Some(cloth) = &bed.cloth
        && (0.0..9.0).contains(&phase)
    {
        let (fixed, quilt) = bed.mesh.split_at(bed.mesh.len() - cloth.len());
        show(d, fixed, world, &shade);
        cloth.draw(d, quilt, world, shade, phase);
    } else {
        show(d, &bed.mesh, world, shade);
    }
}

#[test]
fn bedding_does_not_extend_past_the_blocked_bed_cell() {
    let half = crate::map::CELL * 0.5;
    for house in 1..=crate::map::HOUSE_COUNT {
        let close = prepare(house, true).mesh;
        let far = prepare(house, false).mesh;
        assert!(far.len() * 2 < close.len());
        for (quad, _) in close.iter().chain(&far) {
            for p in quad {
                assert!(p.x.abs() < half && p.z.abs() < half, "house {house}: {p:?}");
                assert!((0.1..0.8).contains(&p.y), "house {house}: {p:?}");
            }
        }
    }
}
