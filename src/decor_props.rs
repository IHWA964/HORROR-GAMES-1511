// v11 생활 소품 그리기. 큐브 조합으로 냉장고, 세탁기, 변기, 책장 같은 물건을 만든다.
// decor.rs의 draw_item이 새 종류를 만나면 여기로 넘긴다. 칸 좌표와 거리 컬링은 decor.rs의 draw가 맡는다.
use raylib::prelude::*;

use crate::decor::{Item, Kind};
use crate::map::CELL;

#[allow(clippy::too_many_arguments)]
fn cube<D: RaylibDraw3D>(d3: &mut D, b: &mut usize, x: f32, y: f32, z: f32, w: f32, h: f32, dz: f32, c: Color) {
    if *b == 0 {
        return;
    }
    *b -= 1;
    d3.draw_cube(Vector3::new(x, y, z), w, h, dz, c);
}

fn mul(c: Color, k: f32) -> Color {
    let s = |v: u8| (v as f32 * k).clamp(0.0, 255.0) as u8;
    Color::new(s(c.r), s(c.g), s(c.b), 255)
}

// 남쪽을 보는 거실 벽의 목판화. 액자 안에 그린 2차원 도형에도 방 조명을 그대로 적용한다.
pub(super) fn landscape<D: RaylibDraw3D>(d: &mut D, budget: &mut usize, it: &Item, shade: impl Fn(Color) -> Color) {
    let (x, y, z) = (it.x * CELL, it.yb + it.ht * 0.5, it.y * CELL);
    let (w, h, depth) = (it.w * CELL, it.ht, it.d * CELL);
    let tint = |r, g, b| shade(Color::new(r, g, b, 255));
    let front = z + depth * 0.5;
    cube(d, budget, x, y, z, w, h, depth, tint(84, 47, 29));
    cube(d, budget, x, y, front, w - 0.052, h - 0.052, 0.008, tint(177, 124, 63));
    cube(d, budget, x, y, front + 0.004, w - 0.075, h - 0.075, 0.008, tint(63, 39, 24));
    cube(d, budget, x, y, front + 0.008, w - 0.096, h - 0.096, 0.008, tint(231, 219, 188));
    if *budget < 10 {
        return;
    }
    *budget -= 10;
    let (iw, ih) = (w * 0.86, h * 0.69);
    let p = |u: f32, v: f32, layer: f32| Vector3::new(x + (u - 0.5) * iw, y + (v - 0.5) * ih, front + 0.015 + 0.002 * layer);
    let band = |d: &mut D, a, b, bottom, left, right, layer, col| {
        d.draw_triangle3D(p(a, bottom, layer), p(b, bottom, layer), p(b, right, layer), col);
        d.draw_triangle3D(p(a, bottom, layer), p(b, right, layer), p(a, left, layer), col);
    };
    band(d, 0., 1., 0., 1., 1., 0., tint(213, 183, 144));
    band(d, 0., 1., 0., 0.33, 0.33, 1., tint(72, 143, 152));
    let sun = |i: usize| {
        let (s, c) = (std::f32::consts::TAU * i as f32 / 24.).sin_cos();
        p(0.687 + c * 0.21 * ih / iw, 0.68 + s * 0.21, 1.)
    };
    for i in 0..24 {
        d.draw_triangle3D(p(0.687, 0.68, 1.), sun(i), sun(i + 1), tint(237, 85, 37));
    }
    // 겹친 산줄기, 은은한 물결, 그 앞의 짙은 소나무.
    for (layer, col, ridge) in [
        (2., tint(95, 129, 127), [0.61, 0.79, 0.64, 0.84, 0.66, 0.69, 0.49, 0.39, 0.52, 0.67, 0.61, 0.78, 0.68]),
        (3., tint(43, 80, 88), [0.51, 0.58, 0.71, 0.54, 0.46, 0.54, 0.42, 0.37, 0.33, 0.39, 0.59, 0.49, 0.62]),
    ] {
        for (i, pair) in ridge.windows(2).enumerate() {
            band(d, i as f32 / 12., (i + 1) as f32 / 12., 0.33, pair[0], pair[1], layer, col);
        }
    }
    for (u, v, len) in [(0.62, 0.275, 0.13), (0.66, 0.19, 0.09), (0.59, 0.125, 0.12), (0.35, 0.225, 0.18)] {
        band(d, u, u + len, v, v + 0.024, v + 0.024, 2., tint(232, 183, 118));
    }
    let ink = tint(25, 42, 47);
    band(d, 0., 0.57, 0., 0.28, 0.015, 4., ink);
    for (u, tip) in [(0.05, 0.72), (0.115, 0.93), (0.2, 0.67), (0.24, 0.56), (0.305, 0.46)] {
        d.draw_triangle3D(p(u - 0.043, 0.14, 5.), p(u + 0.043, 0.14, 5.), p(u, tip, 5.), ink);
    }
}

// 조사 문구 read.house*.item18의 단서. 소품의 기준 달은 2026년 12월, 3호만 전년도다.
pub(super) fn calendar<D: RaylibDraw3D>(d: &mut D, b: &mut usize, it: &Item, fine: bool, shade: impl Fn(Color) -> Color) {
    let sign = if it.x.fract() < 0.5 { 1. } else { -1. };
    let (x, z, w, h) = (it.x.round() * CELL + sign * 0.015, it.y * CELL, it.d * CELL, it.ht);
    let page = shade(it.col);
    let dark = shade(Color::new(43, 46, 54, 255));
    let red = shade(Color::new(182, 34, 21, 255));
    let blue = shade(Color::new(31, 63, 102, 255));
    cube(d, b, x, it.yb + h * 0.5, z, 0.017, h, w, page);
    cube(d, b, x, it.yb + h, z, 0.024, 0.023, w * 1.02, dark);
    let cost = if fine { 60 } else { 7 };
    if *b < cost {
        return;
    }
    *b -= cost;
    let p = |u: f32, v: f32, k: f32| Vector3::new(x + sign * (0.012 + 0.002 * k), it.yb + v * h, z + sign * (0.5 - u) * w);
    let mut rect = |u: f32, v: f32, a: f32, t: f32, k: f32, color| {
        d.draw_triangle3D(p(u, v, k), p(u + a, v, k), p(u + a, v + t, k), color);
        d.draw_triangle3D(p(u, v, k), p(u + a, v + t, k), p(u, v + t, k), color);
    };
    rect(0., 0.77, 1., 0.212, 0., red);
    // 멀리서는 날짜를 작은 활자 덩어리로만 그린다.
    let first = if it.house == 3 { 1 } else { 2 };
    let date = |day: usize| {
        let i = day - 1 + first;
        (0.104 + (i % 7) as f32 * 0.132, 0.674 - (i / 7) as f32 * 0.145, i % 7)
    };
    if !fine {
        for day in 1..=31 {
            let (u, v, col) = date(day);
            rect(u - 0.022, v - 0.024, 0.044, 0.048, 0., if col == 0 { red } else { dark });
        }
        return;
    }
    let mut digit = |n: usize, u: f32, v: f32, size: f32, color| {
        let mask = [0x3f, 0x06, 0x5b, 0x4f, 0x66, 0x6d, 0x7d, 0x07, 0x7f, 0x6f][n];
        let strokes = [
            (0., 7., 3., 1.),
            (2., 4., 1., 4.),
            (2., 0., 1., 4.),
            (0., 0., 3., 1.),
            (0., 0., 1., 4.),
            (0., 4., 1., 4.),
            (0., 3.5, 3., 1.),
        ];
        for (i, (a, t, w, h)) in strokes.into_iter().enumerate() {
            if mask & (1 << i) != 0 {
                rect(u + a * size, v + t * size, w * size, h * size, 1., color);
            }
        }
    };
    for (i, n) in [2, 0, 2, if it.house == 3 { 5 } else { 6 }].into_iter().enumerate() {
        digit(n, 0.047 + i as f32 * 0.047, 0.82, 0.011, page);
    }
    digit(1, 0.799, 0.807, 0.016, page);
    digit(2, 0.874, 0.807, 0.016, page);
    for day in 1..=31 {
        let (u, v, col) = date(day);
        let ink = match col {
            0 => red,
            6 => blue,
            _ => dark,
        };
        if day >= 10 {
            digit(day / 10, u - 0.033, v - 0.033, 0.009, ink);
        }
        digit(day % 10, u + if day >= 10 { 0.006 } else { -0.014 }, v - 0.033, 0.009, ink);
    }
    if it.house == 5 {
        // 마지막 날 아래 붉은 펜으로 쓴 '내일'.
        let (u, v, _) = date(31);
        for (a, t, w, h) in [
            (0, 0, 1, 6),
            (0, 0, 3, 1),
            (3, 0, 1, 7),
            (4, 3, 1, 1),
            (5, 0, 1, 7),
            (7, 4, 1, 3),
            (7, 4, 3, 1),
            (7, 6, 3, 1),
            (9, 4, 1, 3),
            (11, 4, 1, 3),
            (7, 3, 5, 1),
            (11, 2, 1, 1),
            (7, 1, 5, 1),
            (7, 0, 1, 1),
            (7, 0, 5, 1),
        ] {
            rect(u - 0.074 + a as f32 * 0.012, v - 0.091 + t as f32 * 0.008, w as f32 * 0.012, h as f32 * 0.008, 2., red);
        }
    }
    for day in 1..=31 {
        let (u, v, col) = date(day);
        let ink = match it.house {
            1 if col == 1 => red,
            2 if col == 2 => shade(Color::new(180, 131, 111, 255)),
            4 if day % 5 == 0 => shade(Color::new(130, 126, 106, 255)),
            _ => continue,
        };
        let ring = |i: usize, r: f32| {
            let (s, c) = (std::f32::consts::TAU * i as f32 / 12.).sin_cos();
            let r = if it.house == 4 { r * (0.93 + 0.14 * (s * 5.).sin()) } else { r };
            p(u + 0.054 * c * r, v + 0.063 * s * r + 0.007 * c, 2.)
        };
        let inner = if it.house == 4 { 0.59 } else { 0.81 };
        for i in 0..12 {
            d.draw_triangle3D(ring(i, 1.), ring(i + 1, 1.), ring(i, inner), ink);
            d.draw_triangle3D(ring(i, inner), ring(i + 1, 1.), ring(i + 1, inner), ink);
        }
        if it.house == 2 {
            // 지운 자리에 겹친 두 번째 펜 자국은 일부만 남는다.
            for i in 2..9 {
                d.draw_triangle3D(ring(i, 0.77), ring(i + 1, 0.77), ring(i, 0.67), ink);
                d.draw_triangle3D(ring(i, 0.67), ring(i + 1, 0.77), ring(i + 1, 0.67), ink);
            }
        }
    }
}

// 방 쪽 면의 바깥 위치(벽에 붙은 얇은 물건용). 얇은 것이 x 방향이면 서쪽(x-), 아니면 남쪽(z+).
fn face(w: f32, dz: f32) -> (f32, f32) {
    if w < dz {
        (-w * 0.5 - 0.004, 0.0)
    } else {
        (0.0, dz * 0.5 + 0.004)
    }
}

// 방 쪽 면에 붙은 얇은 판(작은 액자)
#[allow(clippy::too_many_arguments)]
fn front_plate<D: RaylibDraw3D>(d3: &mut D, b: &mut usize, x: f32, y: f32, z: f32, w: f32, h: f32, dp: f32, fx: f32, fz: f32, c: Color) {
    if fx != 0.0 {
        cube(d3, b, x + fx, y, z, 0.006, h * 0.55, dp * 0.6, c);
    } else {
        cube(d3, b, x, y, z + fz, w * 0.6, h * 0.55, 0.006, c);
    }
}

// 장식 한 개를 그린다. c는 이미 밝기가 곱해진 색, f는 밝기 배수다.
pub fn draw_extra<D: RaylibDraw3D>(d3: &mut D, b: &mut usize, it: &Item, c: Color, f: f32) {
    let x = it.x * CELL;
    let z = it.y * CELL;
    let w = it.w * CELL;
    let dp = it.d * CELL;
    let y0 = it.yb;
    let h = it.ht;
    let mid = y0 + h * 0.5;
    let (fx, fz) = face(w, dp);
    let dark = mul(c, 0.35);
    match it.kind {
        Kind::Toilet => {
            cube(d3, b, x, 0.45, z - dp * 0.35, w * 0.9, 0.3, dp * 0.3, c);
            cube(d3, b, x, 0.22, z + dp * 0.12, w, 0.44, dp * 0.6, c);
            cube(d3, b, x, 0.455, z + dp * 0.12, w * 0.8, 0.02, dp * 0.5, mul(c, 0.8));
        }
        Kind::Basin => {
            cube(d3, b, x, mid, z, w, h, dp, c);
            cube(d3, b, x, y0 + h + 0.005, z, w * 0.55, 0.01, dp * 0.55, dark);
            cube(d3, b, x, y0 + h + 0.07, z - dp * 0.3, 0.02, 0.12, 0.02, Color::new(200, 204, 212, 255));
        }
        Kind::Washer => {
            cube(d3, b, x, mid, z, w, h, dp, c);
            cube(d3, b, x, mid, z + dp * 0.5 + 0.004, w * 0.62, h * 0.62, 0.008, mul(c, 0.55));
            cube(d3, b, x, y0 + h + 0.003, z, w, 0.006, dp, mul(c, 0.8));
        }
        Kind::Rack => {
            for (sx, sz) in [(-0.45, -0.45), (0.45, -0.45), (-0.45, 0.45), (0.45, 0.45)] {
                cube(d3, b, x + sx * w, y0 + h * 0.5, z + sz * dp, 0.025, h, 0.025, c);
            }
            for i in 0..3 {
                let t = 0.3 + 0.3 * i as f32;
                cube(d3, b, x, y0 + h * t, z, w * 0.92, 0.012, dp * 0.9, mul(c, 0.9));
            }
        }
        Kind::Towel => {
            cube(d3, b, x, mid, z, w, h, dp, c);
            cube(d3, b, x, y0 + h * 0.2, z, w * 1.02, h * 0.12, dp * 1.02, mul(c, 1.3));
        }
        Kind::Bottle => {
            cube(d3, b, x, y0 + h * 0.5, z, w, h, dp, c);
            cube(d3, b, x, y0 + h + 0.01, z, w * 0.6, 0.02, dp * 0.6, dark);
        }
        Kind::Basket => {
            cube(d3, b, x, mid, z, w, h, dp, c);
            cube(d3, b, x, y0 + h + 0.005, z, w * 0.88, 0.01, dp * 0.88, mul(c, 0.6));
        }
        Kind::Trash => {
            cube(d3, b, x, y0 + h * 0.5, z, w, h, dp, c);
            cube(d3, b, x + w * 0.2, y0 + h * 0.4, z - dp * 0.2, w * 0.6, h * 0.7, dp * 0.6, mul(c, 1.25));
            cube(d3, b, x, y0 + h * 0.95, z, w * 0.3, h * 0.2, dp * 0.3, mul(c, 0.8));
        }
        Kind::Fridge => {
            cube(d3, b, x, mid, z, w, h, dp, c);
            cube(d3, b, x, y0 + h * 0.62, z + dp * 0.5 + 0.004, w * 0.98, 0.012, 0.008, dark);
            cube(d3, b, x + w * 0.36, y0 + h * 0.75, z + dp * 0.5 + 0.02, 0.03, h * 0.25, 0.03, mul(c, 0.5));
        }
        Kind::Cabinet => {
            cube(d3, b, x, mid, z, w, h, dp, c);
            cube(d3, b, x, mid, z + dp * 0.5 + 0.004, 0.008, h * 0.9, 0.008, dark);
        }
        Kind::Powerstrip => {
            cube(d3, b, x, mid, z, w, h, dp, c);
            cube(d3, b, x, y0 + h + 0.002, z, w * 0.2, 0.003, dp * 0.2, Color::new(90, 255, 130, 255));
        }
        Kind::Cable => {
            cube(d3, b, x, y0 + 0.008, z, w, 0.016, dp, c);
            cube(d3, b, x + w * 0.3, y0 + 0.008, z + dp * 0.25, w * 0.4, 0.016, dp * 0.5, c);
        }
        Kind::Noodle => {
            cube(d3, b, x, mid, z, w, h, dp, c);
            cube(d3, b, x, y0 + h + 0.004, z, w * 0.9, 0.008, dp * 0.9, mul(c, 1.2));
        }
        Kind::Mug => {
            cube(d3, b, x, mid, z, w, h, dp, c);
            cube(d3, b, x + w * 0.62, mid, z, 0.02, h * 0.5, 0.035, c);
        }
        Kind::Newspaper => {
            for i in 0..4 {
                let k = i as f32;
                cube(d3, b, x + k * 0.002, y0 + k * 0.012 + 0.006, z - k * 0.002, w, 0.012, dp, mul(c, 1.0 - 0.05 * k));
            }
        }
        Kind::Bookshelf => {
            cube(d3, b, x - w * 0.45, mid, z, w * 0.1, h, dp, c);
            cube(d3, b, x + w * 0.45, mid, z, w * 0.1, h, dp, c);
            for i in 0..4 {
                cube(d3, b, x, y0 + h * (i as f32 / 3.0), z, w * 0.9, 0.02, dp, c);
            }
            let books = [Color::new(120, 40, 40, 255), Color::new(60, 90, 70, 255), Color::new(200, 190, 150, 255), Color::new(50, 60, 100, 255)];
            for s in 0..3 {
                let sy = y0 + h * (s as f32 / 3.0) + 0.02;
                for j in 0..5 {
                    let bx = x - w * 0.3 + j as f32 * w * 0.15;
                    cube(d3, b, bx, sy + 0.1, z, w * 0.1, 0.2, dp * 0.7, books[((s * 5 + j) % 4) as usize]);
                }
            }
        }
        Kind::Remote => {
            cube(d3, b, x, mid, z, w, h, dp, c);
            cube(d3, b, x, y0 + h + 0.003, z, w * 0.5, 0.004, dp * 0.3, mul(c, 1.6));
        }
        Kind::Parcel => {
            cube(d3, b, x, mid, z, w, h, dp, c);
            cube(d3, b, x, y0 + h + 0.003, z, w * 0.12, 0.006, dp, mul(c, 0.7));
            cube(d3, b, x, y0 + h + 0.003, z, w, 0.006, dp * 0.12, mul(c, 0.7));
            cube(d3, b, x + w * 0.2, mid, z + dp * 0.5 + 0.004, w * 0.3, h * 0.4, 0.006, Color::new(235, 235, 225, 255));
        }
        Kind::Umbrella => {
            cube(d3, b, x, mid, z, 0.02, h, 0.02, dark);
            cube(d3, b, x, y0 + h * 0.7, z, w * 0.9, h * 0.3, dp * 0.9, mul(c, 1.1));
            cube(d3, b, x, y0 + 0.03, z, 0.04, 0.06, 0.04, dark);
        }
        Kind::Plant => {
            if *b < 26 {
                return;
            }
            *b -= 26;
            let radius = w.min(dp) * 0.24;
            let stem = Vector3::new(x, y0 + h * 0.415, z);
            d3.draw_cylinder(Vector3::new(x, y0, z), radius, radius * 0.68, h * 0.39, 16, c);
            d3.draw_cylinder(Vector3::new(x, y0 + h * 0.38, z), radius * 1.1, radius * 1.1, h * 0.047, 16, mul(c, 1.16));
            d3.draw_cylinder(stem, radius * 0.92, radius * 0.92, h * 0.014, 16, dark);
            // 12장의 잎을 양면으로 접어 잎맥을 사이에 둔 밝기 차이를 낸다.
            for i in 0..12 {
                let (s, co) = (i as f32 * 2.4).sin_cos();
                let rise = 0.34 + 0.025 * i as f32;
                let reach = 0.49 - 0.029 * i as f32;
                let leaf = |length: f32, width: f32, high: f32| {
                    Vector3::new(x + w * (co * length - s * width), stem.y + h * high, z + dp * (s * length + co * width))
                };
                let rib = leaf(reach * 0.48, 0., rise * 0.78);
                let tip = leaf(reach, 0., rise);
                for side in [-1., 1.] {
                    let edge = leaf(reach * 0.49, side * 0.092, rise * 0.58);
                    let green = mul(Color::new(85, 135, 73, 255), f * (0.84 + side * 0.17));
                    for (a, b) in [(stem, rib), (rib, tip)] {
                        d3.draw_triangle3D(a, b, edge, green);
                        d3.draw_triangle3D(b, a, edge, green);
                    }
                }
            }
        }
        Kind::Blind => {
            for i in 0..6 {
                let t = (i as f32 + 0.5) / 6.0;
                cube(d3, b, x, y0 + h * t, z, w, h / 6.0 * 0.85, dp, mul(c, 0.9 + 0.02 * i as f32));
            }
        }
        Kind::Frame => {
            cube(d3, b, x, mid, z, w, h, dp, c);
            front_plate(d3, b, x, mid, z, w, h, dp, fx, fz, Color::new(92, 112, 120, 255));
        }
        Kind::Wardrobe => {
            cube(d3, b, x, mid, z, w, h, dp, c);
            cube(d3, b, x, mid, z + dp * 0.5 + 0.004, 0.008, h * 0.95, 0.008, dark);
            cube(d3, b, x - 0.04, y0 + h * 0.5, z + dp * 0.5 + 0.02, 0.02, 0.15, 0.02, Color::new(200, 200, 190, 255));
            cube(d3, b, x + 0.04, y0 + h * 0.5, z + dp * 0.5 + 0.02, 0.02, 0.15, 0.02, Color::new(200, 200, 190, 255));
        }
        _ => {}
    }
}
