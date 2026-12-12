//! 1호 거실. 소파 끝에 남은 아이의 자리. 장식은 컵과 신문 앞을 침범하지 않는다.
use super::rgb;
use crate::game::GameState;
use raylib::prelude::*;
use std::{
    f32::consts::{PI, TAU},
    sync::OnceLock,
};

type Panel = ([Vector3; 4], Color);
type Fabric = Vec<Panel>;
const THREAD: u32 = 0xe7d5ae;
const FUR: u32 = 0xc6ad8a;
const DARK: u32 = 0x3d302a;
const BLUE: u32 = 0x426980;
const HONEY: u32 = 0xd4a456;
const RED: u32 = 0xa35240;

fn shade(c: u32, strength: f32) -> Color {
    let c = rgb(c);
    Color::new(
        (c.r as f32 * strength) as u8,
        (c.g as f32 * strength) as u8,
        (c.b as f32 * strength) as u8,
        255,
    )
}

// 낡은 기모 담요가 등받이를 넘어 좌판 모서리에서 늘어진다. (높이, 깊이)
const PROFILE: &[(f32, f32)] = &[
    (0.512, 3.319),
    (0.714, 3.329),
    (0.779, 3.385),
    (0.787, 3.448),
    (0.781, 3.581),
    (0.757, 3.639),
    (0.673, 3.693),
    (0.511, 3.744),
    (0.394, 3.792),
    (0.364, 3.875),
    (0.368, 3.969),
    (0.409, 4.025),
    (0.396, 4.086),
    (0.361, 4.175),
    (0.367, 4.351),
    (0.359, 4.488),
    (0.339, 4.54),
    (0.305, 4.578),
    (0.256, 4.593),
    (0.216, 4.608),
    (0.191, 4.614),
    (0.173, 4.613),
    (0.144, 4.609),
    (0.13, 4.606),
];
const WIDTH: usize = 32;
fn drape(i: usize, j: usize) -> Vector3 {
    let u = i as f32 / WIDTH as f32;
    let v = j as f32 / (PROFILE.len() - 1) as f32;
    let (y, z) = PROFILE[j];
    let fold = (23.3 * u + 4. * v).sin() * 0.012 + (13. * u - 6. * v).cos() * 0.016 + 0.011;
    let slope: f32 = if j <= 1 {
        -1.
    } else if j < 5 {
        0.
    } else if j < 9 || j >= 16 {
        1.
    } else {
        0.
    };
    let x = 9.334 + 0.674 * u + 0.027 * (4.4 * v + u).sin() - 0.081 * v;
    let hem = (0.072 * u + (u * 7.6).sin() * 0.028) * v.powi(9);
    Vector3::new(x, y + fold * (1. - slope.abs()) + hem, z + slope * fold)
}

fn throw(mesh: &mut Fabric) {
    for j in 0..PROFILE.len() - 1 {
        for i in 0..WIDTH {
            let pts = [drape(i, j), drape(i, j + 1), drape(i + 1, j + 1), drape(i + 1, j)];
            let vertical = matches!(i % 11, 3 | 4);
            let horizontal = matches!(j, 1 | 2 | 7 | 8 | 12 | 13 | 19 | 20);
            let dye = if matches!(j, 21 | 22) || matches!(i, 0 | 31) {
                0x6f4335
            } else if horizontal && vertical {
                0xf7e3bf
            } else if matches!(i % 11, 6) || matches!(j, 5 | 10 | 16 | 18) {
                0x95543c
            } else if horizontal || vertical {
                0xe1b783
            } else {
                0xbe7c57
            };
            let fiber = if (i + j) % 2 == 0 { 1.02 } else { 0.977 };
            let creases = ((pts[0].y - pts[3].y) + (pts[0].z - pts[3].z)) * 4.;
            mesh.push((pts, shade(dye, fiber + creases)));
        }
    }
    // 짧은 술이 한쪽으로 조금씩 엉켜 있다.
    for i in 0..WIDTH {
        let a = drape(i, PROFILE.len() - 1);
        let b = drape(i + 1, PROFILE.len() - 1);
        let end = a + Vector3::new((i as f32 * 1.3).sin() * 0.019, -0.046 - 0.009 * (i % 3) as f32, 0.01);
        mesh.push((
            [a, end, end + Vector3::new(0.007, 0., 0.), a + (b - a) * 0.62],
            shade(THREAD, 0.78 + (i % 3) as f32 * 0.087),
        ));
    }
}

// 솜 인형의 납작한 타원 단면. 고개와 귀가 같은 방향으로 기울지 않도록 각도를 따로 준다.
fn oval(mesh: &mut Fabric, center: Vector3, size: [f32; 3], tilt: f32, c: u32) {
    let (s, r) = tilt.sin_cos();
    let p = |i: usize, j: usize| {
        let (sy, rr) = (PI * (j as f32 / 8. - 0.5)).sin_cos();
        let (sz, cx) = (TAU * (i % 14) as f32 / 14.).sin_cos();
        let (x, y) = (size[0] * rr * cx, size[1] * sy);
        center + Vector3::new(x * r - y * s, x * s + y * r, size[2] * rr * sz)
    };
    for j in 0..8 {
        for i in 0..14 {
            let light = 0.72 + 0.048 * j as f32 + ((i * 31 + j * 13) % 5) as f32 * 0.013;
            mesh.push(([p(i, j), p(i, j + 1), p(i + 1, j + 1), p(i + 1, j)], shade(c, light)));
        }
    }
}

fn bunny(mesh: &mut Fabric) {
    let p = |x: f32, y: f32, z: f32| Vector3::new(8.927 + x, 0.339 + y, 4.159 + z);
    oval(mesh, p(0., 0.004, 0.029), [0.157, 0.009, 0.15], 0., 0x333933);
    oval(mesh, p(0., 0.111, 0.), [0.091, 0.117, 0.08], -0.05, BLUE);
    for side in [-1., 1.] {
        oval(
            mesh,
            p(0.093 * side, 0.118, 0.053),
            [0.034, 0.081, 0.042],
            side * 0.34,
            FUR,
        );
        oval(
            mesh,
            p(0.066 * side, 0.042, 0.091),
            [0.052, 0.045, 0.075],
            -side * 0.25,
            FUR,
        );
        oval(mesh, p(0.067 * side, 0.047, 0.158), [0.028, 0.026, 0.01], 0., 0xc8826d);
        let droop = side > 0.;
        let ear = if droop {
            p(0.097, 0.339, 0.012)
        } else {
            p(-0.048, 0.395, -0.036)
        };
        let tilt = if droop { -0.94 } else { 0.14 };
        oval(mesh, ear, [0.035, 0.105, 0.028], tilt, FUR);
        oval(
            mesh,
            ear + Vector3::new(0., 0., 0.022),
            [0.019, 0.083, 0.009],
            tilt,
            0xd39383,
        );
        oval(mesh, p(side * 0.036, 0.147, 0.074), [0.011, 0.011, 0.008], 0., HONEY);
    }
    oval(mesh, p(0.009, 0.255, 0.), [0.105, 0.097, 0.089], -0.19, 0xddc9a3);
    oval(mesh, p(0.006, 0.231, 0.075), [0.057, 0.034, 0.021], -0.13, THREAD);
    oval(mesh, p(0.006, 0.239, 0.095), [0.012, 0.009, 0.006], 0., 0x694436);
    for side in [-1., 1.] {
        let eye = p(0.011 + side * 0.042, 0.268 - side * 0.008, 0.081);
        oval(mesh, eye, [0.009, 0.01, 0.007], 0., DARK);
        oval(mesh, eye + Vector3::new(-0.003, 0.003, 0.006), [0.0027; 3], 0., THREAD);
    }
}

fn wall<D: RaylibDraw3D>(d: &mut D) {
    let p = |x: f32, y: f32, z: f32| Vector3::new(x, y, z);
    let line = |d: &mut D, a, b, r, c| d.draw_cylinder_ex(a, b, r, r, 6, rgb(c));
    // 벽에 아이 키를 재 둔 자국과 날짜 옆에 붙여 둔 별 스티커.
    d.draw_cube(p(10.43, 0.879, 2.029), 0.129, 1.488, 0.017, rgb(0xbda372));
    for j in 0..29 {
        let y = 0.193 + j as f32 * 0.05;
        let w = if j % 2 == 0 { 0.043 } else { 0.026 };
        d.draw_cube(p(10.47 - w * 0.5, y, 2.041), w, 0.005, 0.006, rgb(DARK));
    }
    for (j, y) in [0.841, 0.955, 1.044, 1.12, 1.194].into_iter().enumerate() {
        let x = 10.43 + (j as f32 * 1.45).sin() * 0.014;
        line(
            d,
            p(x - 0.06, y - 0.006, 2.045),
            p(x + 0.092, y + 0.005, 2.045),
            0.006,
            RED,
        );
    }
    for (x, y, r, col) in [
        (10.43, 1.556, 0.071, HONEY),
        (10.322, 1.732, 0.042, RED),
        (10.514, 1.845, 0.029, BLUE),
        (10.237, 1.614, 0.023, THREAD),
    ] {
        let center = p(x, y, 2.053);
        let point = |i: usize| {
            let a = i as f32 * TAU / 10. + 0.13;
            let r = if i % 2 == 0 { r } else { r * 0.43 };
            center + Vector3::new(a.sin() * r, a.cos() * r, 0.)
        };
        for i in 0..10 {
            d.draw_triangle3D(center, point(i + 1), point(i), rgb(col));
        }
    }
}

fn toys<D: RaylibDraw3D>(d: &mut D) {
    // 리모컨 옆 나무 자동차와 남은 블록 두 개. 상판 높이 44.4cm.
    let p = |x: f32, y: f32, z: f32| Vector3::new(10.721 + x, 0.444 + y, 4.291 + z);
    d.draw_cube(p(0., 0.038, 0.), 0.196, 0.045, 0.085, rgb(RED));
    d.draw_cube(p(-0.016, 0.079, 0.), 0.116, 0.044, 0.081, rgb(RED));
    for sign in [-1., 1.] {
        for x in [-0.04, 0.009] {
            d.draw_cube(p(x, 0.077, sign * 0.041), 0.038, 0.027, 0.004, rgb(0x93afae));
        }
        for x in [-0.058, 0.06] {
            let wheel = |z| p(x, 0.025, sign * z);
            d.draw_cylinder_ex(wheel(0.039), wheel(0.055), 0.025, 0.025, 12, rgb(0x2e2825));
            d.draw_cylinder_ex(wheel(0.054), wheel(0.058), 0.012, 0.012, 10, rgb(THREAD));
        }
    }
    for (x, y, z, col) in [
        (0.082, 0.04, -0.151, HONEY),
        (0.094, 0.12, -0.146, BLUE),
        (-0.013, 0.04, -0.175, 0x718b66),
    ] {
        d.draw_cube(p(x, y, z), 0.08, 0.08, 0.08, rgb(col));
        d.draw_cylinder_ex(p(x, y, z + 0.04), p(x, y, z + 0.042), 0.02, 0.02, 10, rgb(THREAD));
    }
}

// 1호 현관. 벽을 따라 수납하고 크레용 종이와 문 사이의 대각선을 비워 둔다.
fn cabinet<D: RaylibDraw3D>(d: &mut D) {
    let p = |u, y, v| Vector3::new(11.759 + u, y, 10.068 + v);
    let piece = |d: &mut D, x, y, z, w, h, l, c| d.draw_cube(p(x, y, z), w, h, l, rgb(c));
    // 바닥을 띄운 오래된 원목 신발장. 두 짝 미닫이와 매입 손잡이.
    piece(d, 0., 0.056, 0., 0.262, 0.106, 1.074, 0x433329);
    piece(d, 0.142, 0.49, 0., 0.023, 0.801, 1.159, 0x382b22);
    for sign in [-1., 1.] {
        piece(d, 0., 0.49, sign * 0.576, 0.343, 0.8, 0.026, 0x8d6747);
        piece(d, -0.164, 0.58, sign * 0.279, 0.033, 0.599, 0.553, 0xe2d1ae);
        piece(d, -0.183, 0.66, sign * 0.096, 0.014, 0.111, 0.027, 0x856843);
        piece(d, -0.192, 0.66, sign * 0.096, 0.009, 0.087, 0.013, 0x3a2b21);
        for y in [0.372, 0.395, 0.418] {
            piece(d, -0.181, y, sign * 0.279, 0.004, 0.007, 0.396, 0x896c52);
        }
    }
    for y in [0.104, 0.265] {
        piece(d, 0., y, 0., 0.355, 0.024, 1.166, 0xa87c51);
    }
    piece(d, 0., 0.895, 0., 0.397, 0.034, 1.224, 0x765339);
    piece(d, -0.183, 0.898, 0., 0.034, 0.007, 1.211, 0xd5ac79);
    // 우편물 두 장과 엄지손가락만 한 붉은 가죽 열쇠고리.
    for (x, y, z, c) in [(0.016, 0.916, 0.273, 0xc5b89b), (-0.005, 0.922, 0.286, 0xe6d9b8)] {
        piece(d, x, y, z, 0.134, 0.006, 0.244, c);
    }
    piece(d, 0.025, 0.927, 0.208, 0.043, 0.004, 0.041, BLUE);
    for i in 0..4 {
        piece(d, -0.046 + i as f32 * 0.012, 0.926, 0.341, 0.004, 0.003, 0.077, DARK);
    }
    let key = |j: i32| {
        let a = j as f32 * TAU / 12.;
        p(-0.086 + 0.023 * a.cos(), 0.917, 0.041 + 0.023 * a.sin())
    };
    for j in 0..12 {
        d.draw_cylinder_ex(key(j), key(j + 1), 0.003, 0.003, 5, rgb(0xccc3a4));
    }
    piece(d, -0.08, 0.919, 0.091, 0.041, 0.012, 0.065, RED);
    piece(d, -0.039, 0.917, 0.04, 0.063, 0.008, 0.014, 0xc9a764);
    piece(d, -0.017, 0.917, 0.046, 0.011, 0.008, 0.025, 0xc9a764);
}

fn umbrella<D: RaylibDraw3D>(d: &mut D) {
    // 우산 끝 고무는 현관 바닥, 굽은 손잡이는 벽에 닿는다.
    let p = |y: f32| Vector3::new(8.347 - 0.352 * y, y, 10.444 + 0.178 * y);
    let rod = |d: &mut D, a, b, r, t, c| d.draw_cylinder_ex(p(a), p(b), r, t, 12, rgb(c));
    rod(d, 0.004, 0.074, 0.013, 0.009, 0x242526);
    rod(d, 0.066, 0.818, 0.009, 0.009, 0xb4ad98);
    // 접어 묶인 천은 살마다 넓이가 번갈아 달라지고 밑단에 가는 크림색 띠가 돈다.
    let edge = |i: usize, y: f32, r: f32| {
        let a = (i % 18) as f32 * TAU / 18. + y * 0.48;
        let k = if i % 2 == 0 { r } else { r * 0.71 };
        p(y) + Vector3::new(a.cos(), a.cos() * 0.352 - a.sin() * 0.178, a.sin()) * k
    };
    for i in 0..18 {
        let tip = 0.739 + (i as f32 * 2.19).sin() * 0.009;
        let rows = [
            (0.083, 0.013),
            (0.194, 0.031),
            (0.486, 0.054),
            (0.556, 0.042),
            (0.694, 0.073),
            (0.707, 0.078),
            (tip, 0.081),
        ];
        for (j, s) in rows.windows(2).enumerate() {
            let side = |a, b: usize| edge(a, s[b].0, s[b].1);
            let (a, b, c, e) = (side(i, 0), side(i + 1, 0), side(i + 1, 1), side(i, 1));
            let dye = if j == 4 {
                THREAD
            } else if i % 2 == 0 {
                0x4b6482
            } else {
                0x304460
            };
            d.draw_triangle3D(a, e, c, rgb(dye));
            d.draw_triangle3D(a, c, b, rgb(dye));
        }
    }
    rod(d, 0.549, 0.578, 0.047, 0.05, 0x23304a);
    rod(d, 0.705, 0.734, 0.064, 0.064, 0x223349);
    rod(d, 0.766, 0.795, 0.019, 0.019, 0xb98958);
    rod(d, 0.794, 0.818, 0.017, 0.017, 0x603522);
    let hook = |i: usize| {
        let a = (i as f32 / 16.) * 3.52;
        p(0.818) + Vector3::new(-0.026 * a.sin(), 0.068 * a.sin(), 0.068 * (1. - a.cos()))
    };
    for i in 0..16 {
        d.draw_cylinder_ex(hook(i), hook(i + 1), 0.017, 0.017, 9, rgb(0x985935));
    }
    d.draw_sphere_ex(hook(16), 0.017, 6, 9, rgb(0x74422a));
}

// 신발 뒤꿈치와 앞코, 고무 밑창을 서로 다른 윤곽으로 쌓는다.
fn sneaker(mesh: &mut Fabric, x: f32, y: f32, z: f32, angle: f32, scale: f32, col: u32) {
    let start = mesh.len();
    let p = Vector3::new;
    let ring = |i: usize, w: f32, h: f32, b: f32, l: f32, slope: f32| {
        let (s, c) = (TAU * (i % 20) as f32 / 20.).sin_cos();
        p(
            c.signum() * c.abs().powf(0.71) * w * (1. + 0.075 * s),
            h - slope * s,
            b + l * s,
        )
    };
    let rows = [
        (0.055, 0.001, 0., 0.144, 0., 0x252321),
        (0.056, 0.007, 0., 0.146, 0., 0x382e28),
        (0.057, 0.024, 0., 0.146, 0., THREAD),
        (0.055, 0.029, 0., 0.144, 0., 0x897862),
        (0.053, 0.051, 0., 0.139, 0.004, col),
        (0.049, 0.078, -0.012, 0.115, 0.023, col),
        (0.043, 0.094, -0.052, 0.077, 0.015, col),
        (0.036, 0.105, -0.072, 0.056, 0.008, THREAD),
        (0.029, 0.102, -0.072, 0.048, 0.008, 0xbaab95),
        (0.014, 0.032, -0.072, 0.017, 0., 0x302a29),
    ];
    for pair in rows.windows(2) {
        for i in 0..20 {
            let pt = |a, b: usize| {
                let (w, h, v, l, k, _) = pair[b];
                ring(a, w, h, v, l, k)
            };
            mesh.push(([pt(i, 0), pt(i, 1), pt(i + 1, 1), pt(i + 1, 0)], rgb(pair[1].5)));
        }
    }
    for j in 0..4 {
        let z = j as f32 * 0.016;
        let pt = |x: f32, v: f32| p(x, 0.091 - z * 0.28 - x.abs() * 0.19, z + v + x * 0.13);
        for side in [-1., 1.] {
            let a = side * 0.029;
            let mut pts = [pt(0., 0.), pt(0., 0.006), pt(a, 0.006), pt(a, 0.)];
            if a < 0. {
                pts.reverse();
            }
            mesh.push((pts, rgb(THREAD)));
        }
    }
    for (quad, _) in &mut mesh[start..] {
        for v in quad {
            let (s, c) = angle.sin_cos();
            *v = p(x, y, z) + p(c * v.x - s * v.z, v.y, s * v.x + c * v.z) * scale;
        }
    }
}

fn foyer<D: RaylibDraw3D>(d: &mut D) {
    cabinet(d);
    umbrella(d);
    static SHOES: OnceLock<Fabric> = OnceLock::new();
    let shoes = SHOES.get_or_init(|| {
        let mut m = Fabric::new();
        // 성인 운동화 한 켤레와 벗어 던진 작은 빨강 운동화, 신발장 아래 칸의 실내화.
        sneaker(&mut m, 10.91, 0.004, 13.189, 0.08, 1., 0x3a4749);
        sneaker(&mut m, 11.057, 0.004, 13.16, -0.092, 1., 0x3a4749);
        sneaker(&mut m, 11.245, 0.004, 13.197, 0.23, 0.704, 0xbd513e);
        sneaker(&mut m, 11.409, 0.004, 13.073, -0.585, 0.704, 0xbd513e);
        for z in [9.77, 9.915, 10.22, 10.369] {
            sneaker(
                &mut m,
                11.732,
                0.116,
                z,
                PI * 0.5,
                0.887,
                if z < 10. { 0x917156 } else { 0x656358 },
            );
        }
        m
    });
    for &([a, b, c, e], col) in shoes {
        d.draw_triangle3D(a, b, c, col);
        d.draw_triangle3D(a, c, e, col);
    }
}

pub(super) fn draw<D: RaylibDraw3D>(d: &mut D, s: &GameState) {
    if (s.player.x - 10.).hypot(s.player.z - 11.5) < 8.8 {
        foyer(d);
    }
    // 사진을 들여다보는 동안에만 자리 이동. 두 위치에 동시에 그리지 않는다.
    static COUCH: OnceLock<Fabric> = OnceLock::new();
    static ENTRY: OnceLock<Fabric> = OnceLock::new();
    let entry = s.witness.toy_at_door;
    let cache = if entry { &ENTRY } else { &COUCH };
    let panels = cache.get_or_init(|| {
        let mut fabric = Vec::new();
        throw(&mut fabric);
        let start = fabric.len();
        bunny(&mut fabric);
        if entry {
            let (sn, cs) = (-2.88f32).sin_cos();
            let (x, z) = crate::witness::TOY;
            for (points, _) in &mut fabric[start..] {
                for point in points {
                    let q = *point - Vector3::new(8.927, 0.339, 4.159);
                    *point = Vector3::new(x + cs * q.x + sn * q.z, 0.008 + q.y, z - sn * q.x + cs * q.z);
                }
            }
        }
        fabric
    });
    for &([a, b, c, e], col) in panels {
        d.draw_triangle3D(a, b, c, col);
        d.draw_triangle3D(a, c, e, col);
    }
    wall(d);
    if (s.player.x - 10.72).hypot(s.player.z - 4.29) < 6.0 {
        toys(d);
    }
}
