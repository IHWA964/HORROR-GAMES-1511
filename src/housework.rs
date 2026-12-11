//! 청소 판정은 props가 담당한다. 여기서는 남아 있는 칸에만 흔적을 그린다.
use raylib::prelude::*;
use std::f32::consts::TAU;

pub fn draw<D: RaylibDraw3D>(d: &mut D, mut floor: Vector3, kind: char, wiped: f32, shade: impl Fn(Color) -> Color) {
    let kitchen = floor.x.rem_euclid(crate::map::HOUSE_COLS as f32 * crate::map::CELL) < 6.;
    let seed = floor.x + 2.1 * floor.z;
    if kind == 's' {
        if kitchen {
            // 냉장고 옆, 바구니 앞에 드러난 장판.
            floor += Vector3::new(0.42, 0., 0.35);
        }
        let scale = if kitchen { 0.56 } else { 1. };
        stain(d, floor, scale, seed, wiped.clamp(0., 1.), &shade);
    } else if kind == 't' {
        if kitchen {
            floor += Vector3::new(0.54, 0., 0.32);
        } else if floor.z > 5. * crate::map::CELL {
            // 현관의 신발장과 휴지통 사이. 세 번째 집부터 생기는 신발 상자도 피한다.
            floor += Vector3::new(0.40, 0., -0.70);
        } else {
            floor.x -= 0.22;
        }
        rubbish(d, floor, seed, &shade);
    }
}

fn quad<D: RaylibDraw3D>(d: &mut D, [a, b, c, e]: [Vector3; 4], col: Color) {
    d.draw_triangle3D(a, b, c, col);
    d.draw_triangle3D(a, c, e, col);
}

// 얼룩을 얇은 띠로 나눈다. 한 띠씩 장판이 드러나며 닦은 경계에 잠시 젖은 윤기가 남는다.
fn stain<D: RaylibDraw3D>(d: &mut D, o: Vector3, scale: f32, seed: f32, wiped: f32, shade: &impl Fn(Color) -> Color) {
    let p = |x: f32, y: f32, z: f32| o + Vector3::new(x * scale, y, z * scale);
    let edge = |i: i32| {
        let t = i as f32 / 24. - 1.;
        let a = 9. * t + seed;
        let r = (1. - t * t).max(0.).sqrt() * (0.32 + 0.042 * a.sin() + 0.019 * (4. * a).cos());
        let z = t * 0.12 + 0.035 * (a * 0.55).sin();
        (t * 0.56, z, r, r * (1. + 0.13 * (a * 1.4).sin() - 0.11 * t))
    };
    let left = wiped * 1.66 - 0.83;
    let weight = |x: f32| (0.5 + (x - left) / 0.20).clamp(0., 1.);
    let mut next = edge(0);
    for i in 1..=48 {
        let prev = next;
        next = edge(i);
        let (x0, z0, a0, b0) = prev;
        let (x1, z1, a1, b1) = next;
        let x = (x0 + x1) * 0.5;
        let alpha = weight(x);
        if alpha == 0. {
            continue;
        }
        let mut band = |u: f32, v: f32, y: f32, c: Color| {
            let at = |z: f32, a: f32, b: f32, t: f32| z + if t < 0. { t * a } else { t * b };
            quad(
                d,
                [
                    p(x0, y, at(z0, a0, b0, u)),
                    p(x0, y, at(z0, a0, b0, v)),
                    p(x1, y, at(z1, a1, b1, v)),
                    p(x1, y, at(z1, a1, b1, u)),
                ],
                shade(c),
            );
        };
        let tint = |r, g, b, a: f32| Color::new(r, g, b, (a * alpha) as u8);
        band(-1.08, 1.08, 0.0010, tint(88, 42, 23, 61.));
        band(-1., 1., 0.0015, tint(43, 18, 10, 118.));
        band(-0.92, 0.93, 0.0020, tint(122, 57, 33, 92.));
        band(-0.62, 0.35, 0.0025, tint(44, 17, 12, 65. + 44. * (x * 12. + seed).sin()));
        let sheen = 4. * alpha * (1. - alpha);
        if sheen > 0. {
            band(-0.89, 0.87, 0.0030, Color::new(142, 151, 135, (sheen * 70.) as u8));
        }
    }
    // 얼룩 가장자리의 불규칙한 방울. 같은 칸에서는 시선을 바꿔도 위치가 고정된다.
    for i in 0..21 {
        let a = seed + i as f32 * 2.4;
        let x = a.cos() * (0.58 + 0.1 * (3. * a).sin());
        let z = a.sin() * (0.44 + 0.1 * (7. * a).cos()) + x * 0.2;
        let r = (0.012 + 0.01 * (i % 4) as f32) * scale;
        let color = shade(Color::new(60, 24, 14, (weight(x) * 172.) as u8));
        if color.a != 0 {
            d.draw_cylinder(p(x, 0.0007, z), r, r, 0.0005, 8, color);
        }
    }
}

fn rubbish<D: RaylibDraw3D>(d: &mut D, o: Vector3, seed: f32, shade: &impl Fn(Color) -> Color) {
    let (s, c) = (0.55 * seed.sin()).sin_cos();
    let p = |x: f32, y: f32, z: f32| o + Vector3::new(x * c - z * s, y, x * s + z * c) * 0.01;
    let paper = shade(Color::new(228, 218, 189, 255));
    let ink = shade(Color::new(66, 56, 49, 255));
    let shadow = shade(Color::new(19, 15, 12, 110));
    // 반쯤 접힌 영수증과 바코드.
    quad(d, [p(-24., 0.1, -12.), p(-24., 0.1, 21.), p(-7., 0.1, 21.), p(-7., 0.1, -12.)], shadow);
    for (z0, y0, z1, y1) in [(-13., 2., -6., 0.3), (-6., 0.3, 1., 3.), (1., 3., 6., 0.3), (6., 0.3, 20., 0.3)] {
        quad(d, [p(-22., y0, z0), p(-22., y1, z1), p(-8., y1, z1), p(-8., y0, z0)], paper);
    }
    for i in 0..8 {
        let x = -20.5 + i as f32 * 1.3;
        let w = if i % 3 == 0 { 1. } else { 0.5 };
        quad(d, [p(x, 0.4, 14.), p(x, 0.4, 18.), p(x + w, 0.4, 18.), p(x + w, 0.4, 14.)], ink);
    }
    for z in [8., 10., 12.] {
        quad(d, [p(-21., 0.4, z), p(-21., 0.4, z + 0.55), p(-10., 0.4, z + 0.55), p(-10., 0.4, z)], ink);
    }
    // 구겨진 포장지. 낮은 점을 바닥에 붙이고 위는 불규칙한 접힌 면으로 나눈다.
    for (x, z, r) in [(1., 14., 9.), (-4., -18., 6.), (24., 15., 5.5)] {
        d.draw_cylinder(p(x - 1., 0.1, z), r * 0.011, r * 0.011, 0.001, 9, shadow);
        let edge = |i: usize| {
            let a = seed + (i % 11) as f32 * TAU / 11.;
            let radius = r * (0.88 + 0.19 * (3. * a).sin());
            p(x + radius * a.cos(), r * (0.27 + 0.25 * (5. * a).sin()), z + radius * a.sin())
        };
        for i in 0..11 {
            let c = if i % 3 == 1 { shade(Color::new(178, 154, 126, 255)) } else { paper };
            d.draw_triangle3D(edge(i), p(x + 1., r, z - 1.), edge(i + 1), c);
            d.draw_triangle3D(edge(i), edge(i + 1), p(x, 0., z), c);
        }
    }
    // 찌그러진 빈 음료 캔. 뚜껑에 열린 캔 구멍과 당김 고리가 있다.
    let metal = shade(Color::new(190, 193, 180, 255));
    let label = shade(Color::new(38, 117, 129, 255));
    d.draw_cylinder(p(11., 0.1, -7.), 0.065, 0.065, 0.001, 12, shadow);
    for (y, h, a, b, col) in [
        (0., 1.5, 4., 5., metal),
        (1.5, 9., 5., 4.2, label),
        (10.5, 3., 4.2, 5., label),
        (13.5, 1., 5., 4., metal),
        (14.5, 0.4, 4.3, 4.3, paper),
    ] {
        d.draw_cylinder(p(12., y, -7.), b * 0.01, a * 0.01, h * 0.01, 16, col);
    }
    d.draw_cylinder(p(12., 15., -5.5), 0.014, 0.014, 0.0006, 10, ink);
    d.draw_cylinder(p(12., 15., -8.), 0.011, 0.011, 0.002, 10, metal);
}
