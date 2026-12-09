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

// 방 쪽 면의 바깥 위치(벽에 붙은 얇은 물건용). 얇은 것이 x 방향이면 서쪽(x-), 아니면 남쪽(z+).
fn face(w: f32, dz: f32) -> (f32, f32) {
    if w < dz {
        (-w * 0.5 - 0.004, 0.0)
    } else {
        (0.0, dz * 0.5 + 0.004)
    }
}

// 방 쪽 면에 붙은 얇은 판(그림, 달력 자리)
#[allow(clippy::too_many_arguments)]
fn front_plate<D: RaylibDraw3D>(d3: &mut D, b: &mut usize, x: f32, y: f32, z: f32, w: f32, h: f32, dp: f32, fx: f32, fz: f32, c: Color) {
    if fx != 0.0 {
        cube(d3, b, x + fx, y, z, 0.006, h * 0.55, dp * 0.6, c);
    } else {
        cube(d3, b, x, y, z + fz, w * 0.6, h * 0.55, 0.006, c);
    }
}

// 장식 한 개(새 종류)를 그린다. c는 이미 밝기가 곱해진 색. _f는 밝기 배수(여기서는 쓰지 않는다).
pub fn draw_extra<D: RaylibDraw3D>(d3: &mut D, b: &mut usize, it: &Item, c: Color, _f: f32) {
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
        Kind::Calendar => {
            cube(d3, b, x, mid, z, w, h, dp, c);
            front_plate(d3, b, x, y0 + h * 0.5, z, w, h, dp, fx, fz, mul(c, 1.6));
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
            cube(d3, b, x, y0 + h * 0.2, z, w * 0.7, h * 0.4, dp * 0.7, c);
            cube(d3, b, x, y0 + h * 0.4 + 0.005, z, w * 0.6, 0.01, dp * 0.6, dark);
            let leaf = Color::new(64, 112, 60, 255);
            for (ox, oy, oz, sz) in [(0.0, 0.0, 0.0, 0.55), (0.3, 0.25, 0.1, 0.4), (-0.3, 0.2, -0.1, 0.4), (0.1, 0.1, -0.3, 0.35), (-0.15, 0.35, 0.25, 0.3)] {
                cube(d3, b, x + ox * w, y0 + h * 0.6 + oy * h * 0.5, z + oz * dp, w * sz, h * 0.35 * sz, dp * sz, leaf);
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
