//! 복도 쪽이 +Z. 호수와 하드웨어는 실제 문짝에 붙고 문틀과 문턱은 움직이지 않는다.
use crate::{
    doors,
    game::GameState,
    map::{CELL, Door, HOUSE_COLS, WALL_H},
};
use raylib::prelude::*;

const JAMB: f32 = 0.12; // lit::uDoorAperture 의 양쪽 여백
const HEAD: f32 = 2.36;
const STEEL: u32 = 0xc1c4b9;
const EDGE: u32 = 0x777e79;
const INK: u32 = 0x202324;
const IVORY: u32 = 0xfff3cc;

// 닫힌 문을 기준으로 한 이동량. 왼쪽 벽 안으로 밀어 넣어 손잡이와 숫자가 찌그러지지 않는다.
fn slide(open: f32) -> f32 {
    doors::panel_width(open) - CELL
}

// 5호 후기의 '바람도 없는데 흔들리는 5'. 윗부분에 걸린 숫자만 잠깐 흔들리고 멈춘다.
fn loose_digit(house: usize, paid: bool, reduce_motion: bool, time: f32) -> f32 {
    if house != 5 || !paid || reduce_motion {
        return 0.;
    }
    let t = (time.rem_euclid(7.5) / 1.8).min(1.);
    (t * std::f32::consts::TAU * 2.).sin() * (1. - t).powi(2) * 0.115
}

pub fn draw<D: RaylibDraw3D>(d: &mut D, s: &GameState, door: &Door, shade: impl Fn(Color) -> Color) {
    let x = (door.cx as f32 + 0.5) * CELL;
    let z = (door.cy as f32 + 0.5) * CELL;
    let house = door.cx / HOUSE_COLS + 1;
    let dist2 = (s.player.x - x).powi(2) + (s.player.z - z).powi(2);
    let color = |v: u32| shade(Color::new((v >> 16) as u8, (v >> 8) as u8, v as u8, 255));
    let paint = match house {
        1 => 0x788d86,
        2 => 0x73889a,
        3 => 0x99836e,
        4 => 0x837b78,
        _ => 0x596d70,
    };
    let mut frame = |u, y, v, w, h, depth, c| {
        d.draw_cube(Vector3::new(x + u, y, z + v), w, h, depth, color(c));
    };
    // 철제 상인방, 방화문틀, 고무 패킹. 문 위 등은 lit::collect의 실제 광원에 맞춘다.
    frame(0., (HEAD + WALL_H) / 2., 0., CELL, WALL_H - HEAD, 0.18, 0x555c58);
    frame(0., HEAD + 0.032, 0., CELL, 0.064, 0.29, 0x303632);
    for side in [-1., 1.] {
        let edge = side * (CELL - JAMB) / 2.;
        frame(edge, HEAD / 2., 0., JAMB, HEAD, 0.27, 0x454e49);
        frame(edge + side * 0.012, HEAD / 2., 0., 0.065, HEAD, 0.31, EDGE);
        frame(edge - side * 0.022, HEAD / 2., 0., 0.012, HEAD, 0.315, 0xa0a296);
        frame(edge - side * 0.049, HEAD / 2., 0., 0.020, HEAD, 0.24, INK);
    }
    frame(0., 0.012, 0., CELL - 2. * JAMB, 0.024, 0.25, EDGE);
    if dist2 < 144. {
        for v in [-0.095, -0.07, 0.07, 0.095] {
            frame(0., 0.025, v, CELL - 2. * JAMB, 0.005, 0.009, INK);
        }
        frame(0., WALL_H - 0.24, 0.126, 0.51, 0.105, 0.10, 0x2c3432);
        frame(0., WALL_H - 0.25, 0.17, 0.452, 0.066, 0.075, 0xe8eadb);
        frame(0., WALL_H - 0.251, 0.21, 0.418, 0.019, 0.008, 0xfffbe5);
        // 도어락은 문짝과, 초인종은 오른쪽 고정 문틀과 한 몸이다.
        frame(0.938, 1.508, 0.175, 0.103, 0.188, 0.052, INK);
        frame(0.938, 1.514, 0.201, 0.092, 0.173, 0.022, 0xcfcaaf);
        for y in [1.55, 1.568, 1.586] {
            frame(0.938, y, 0.213, 0.061, 0.008, 0.006, 0x45463e);
        }
        frame(0.938, 1.476, 0.214, 0.066, 0.065, 0.009, EDGE);
        frame(0.938, 1.476, 0.222, 0.05, 0.049, 0.014, 0xe9dfc8);
    }
    if doors::panel_width(door.open) <= JAMB {
        return;
    }
    let cx = x + slide(door.open);
    d.draw_cube(Vector3::new(cx, HEAD * 0.5, z), CELL, HEAD, 0.114, color(paint));
    if dist2 > 144. {
        return;
    }
    let hall = s.player.z >= z;
    let sign: f32 = if hall { 1. } else { -1. };
    let point = |u: f32, y: f32, v: f32| Vector3::new(cx + u, y, z + sign * v);
    let mut part = |u, y, v, w, h, depth, c| {
        d.draw_cube(point(u, y, v), w, h, depth, color(c));
    };
    // 좁은 보조 문짝과 프레스 가공된 중앙 패널. 홈 아래와 위의 명도를 다르게 둔다.
    part(-0.53, 1.18, 0.06, 0.026, 2.36, 0.012, INK);
    part(-0.56, 1.18, 0.066, 0.025, 2.36, 0.019, EDGE);
    for (y, h) in [(1.525, 1.39), (0.49, 0.45)] {
        part(0.045, y, 0.059, 0.965, h, 0.014, 0x3a4240);
        part(0.045, y - 0.003, 0.067, 0.926, h - 0.049, 0.016, paint);
        part(0.045, y + h / 2. - 0.03, 0.075, 0.922, 0.016, 0.006, 0xa3a79b);
    }
    part(-0.72, 1.232, 0.059, 0.162, 1.96, 0.012, 0x48504c);
    part(-0.72, 1.232, 0.064, 0.136, 1.922, 0.018, paint);
    part(0., 0.119, 0.060, 1.76, 0.15, 0.016, 0x535754);
    part(0., 0.196, 0.067, 1.76, 0.014, 0.012, 0x999b90);
    // 도어락 몸체와 복도 쪽 키패드. 안쪽에는 건전지 덮개와 수동 잠금 레버가 있다.
    let lock = 0.684;
    part(lock, 1.178, 0.062, 0.179, 0.512, 0.024, 0x373733);
    part(lock, 1.195, 0.092, 0.156, 0.483, 0.076, STEEL);
    part(lock, 1.26, 0.13, 0.139, 0.327, 0.018, INK);
    part(lock - 0.071, 1.195, 0.132, 0.014, 0.472, 0.008, 0xeee8d8);
    part(lock, 0.973, 0.131, 0.102, 0.012, 0.009, 0x737976);
    if hall {
        part(lock, 1.39, 0.141, 0.042, 0.01, 0.008, 0xb8c69c);
        for row in 0..4 {
            for col in -1..=1 {
                part(lock + col as f32 * 0.037, 1.33 - row as f32 * 0.044, 0.141, 0.022, 0.016, 0.008, 0xb5b6a9);
            }
        }
    } else {
        part(lock, 1.318, 0.141, 0.123, 0.167, 0.02, 0x444741);
        part(lock, 1.168, 0.167, 0.092, 0.022, 0.057, STEEL);
    }
    let mut plate_x = 0.046;
    let plate_y = 1.913;
    if hall {
        // 5호만 옛 고정 자국이 드러난다. 루프 뒤에는 명판이 반대쪽으로 옮겨 붙는다.
        if house == 5 {
            part(plate_x, plate_y, 0.077, 0.467, 0.297, 0.009, 0x403d35);
            plate_x += if s.progress.loops == 0 { -0.038 } else { 0.038 };
        }
        part(plate_x, plate_y - 0.018, 0.081, 0.452, 0.308, 0.018, INK);
        part(plate_x, plate_y, 0.093, 0.446, 0.297, 0.025, 0xcdbc93);
        part(plate_x, plate_y, 0.108, 0.418, 0.269, 0.009, 0x203238);
        // 검침 스티커. 5호는 날짜 칸 위로 봉인 띠를 붙였다가 일부만 떼었다.
        let y = 1.46 - (house % 3) as f32 * 0.067;
        part(-0.708, y, 0.076, 0.195, 0.127, 0.006, 0xd5c694);
        part(-0.708, y + 0.046, 0.081, 0.19, 0.031, 0.006, 0x9f3927);
        for j in 0..3 {
            part(-0.708, y + 0.006 - j as f32 * 0.024, 0.081, 0.162, 0.007, 0.005, 0x5a5447);
        }
        if house == 4 {
            // 정산을 기다리는 집의 접힌 영수증. 위쪽에만 테이프가 남았다.
            part(-0.232, 1.331, 0.078, 0.165, 0.274, 0.008, 0xcfc6a9);
            part(-0.234, 1.464, 0.083, 0.112, 0.032, 0.005, 0x90886f);
            for (i, width) in [0.091_f32, 0.134, 0.117, 0.106, 0.124, 0.075].into_iter().enumerate() {
                part(-0.299 + width / 2., 1.423 - i as f32 * 0.026, 0.084, width, 0.008, 0.005, 0x625445);
            }
            part(-0.232, 1.221, 0.085, 0.165, 0.049, 0.013, 0xada48d);
        } else if house == 5 {
            part(-0.661, y - 0.013, 0.087, 0.056, 0.169, 0.004, 0xad452f);
        }
    }
    // 신발과 열쇠가 자주 닿는 부분에만 페인트가 벗겨진 흔적을 둔다.
    for i in 0..8 {
        let u = ((i * 23 + house * 17) % 37) as f32 / 37.;
        part(0.32 + u * 0.46, 0.08 + 0.011 * i as f32, 0.07, 0.024 + 0.064 * u, 0.006, 0.005, 0xa09277);
        part(0.615 + u * 0.146, 0.907 - i as f32 * 0.014, 0.06, u * 0.031 + 0.006, 0.007, 0.009, 0x654e3b);
    }
    // 레버의 원형 축, 손에 닿는 둥근 봉과 위쪽의 반사선.
    let mut stud = |u, y, v, depth, r, c| {
        d.draw_cylinder_ex(point(u, y, v), point(u, y, v + depth), r, r, 16, color(c));
    };
    stud(lock, 1.041, 0.129, 0.028, 0.057, INK);
    stud(lock, 1.041, 0.156, 0.064, 0.036, STEEL);
    stud(0.046, 1.558, 0.074, 0.018, 0.047, INK);
    stud(0.046, 1.558, 0.091, 0.014, 0.038, 0xe0c192);
    stud(0.046, 1.558, 0.104, 0.007, 0.023, 0x151d22);
    stud(0.038, 1.566, 0.110, 0.004, 0.007, IVORY);
    if hall {
        for u in [-0.174, 0.174] {
            stud(plate_x + u, plate_y, 0.112, 0.009, 0.012, STEEL);
        }
    }
    d.draw_cylinder_ex(point(lock + 0.008, 1.041, 0.21), point(0.431, 1.041, 0.21), 0.032, 0.024, 12, color(0xa2a7a4));
    d.draw_cube(point(0.558, 1.055, 0.235), 0.238, 0.01, 0.007, color(0xeff0dd));
    if hall {
        // 글꼴 대신 주물 숫자 경로를 따라 단면이 둥근 획을 올린다.
        let (sin, cos) = loose_digit(house, s.progress.paid, s.cin.reduce_motion, s.clock_s).sin_cos();
        let at = |(dx, dy): (i8, i8)| {
            let (u, v) = (dx as f32 * 0.012, (dy as f32 - 8.) * 0.012);
            point(plate_x + u * cos - v * sin, plate_y + 0.096 + u * sin + v * cos, 0.124)
        };
        for stroke in numeral(house) {
            for line in stroke.windows(2) {
                d.draw_cylinder_ex(at(line[0]), at(line[1]), 0.021, 0.021, 10, color(IVORY));
            }
        }
    }
}

type Path = &'static [(i8, i8)];
fn numeral(house: usize) -> &'static [Path] {
    match house {
        1 => &[&[(-4, 5), (0, 8), (0, -8)], &[(-4, -8), (4, -8)]],
        2 => &[&[(-5, 4), (-4, 7), (-2, 8), (2, 8), (5, 6), (5, 3), (4, 1), (-5, -7), (-5, -8), (6, -8)]],
        3 => &[&[(-5, 8), (5, 8), (-1, 1), (2, 1), (5, -2), (5, -5), (2, -8), (-2, -8), (-5, -6)]],
        4 => &[&[(3, -9), (3, 8), (1, 8), (-6, -3), (6, -3)]],
        5 => &[&[(5, 8), (-4, 8), (-5, 0), (-2, 1), (2, 1), (5, -2), (5, -5), (2, -8), (-2, -8), (-5, -6)]],
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_fifth_digit_moves_after_payment_and_respects_reduce_motion() {
        assert_ne!(loose_digit(5, true, false, 0.2), 0.);
        assert_eq!(loose_digit(5, false, false, 0.2), 0.);
        assert_eq!(loose_digit(5, true, true, 0.2), 0.);
        assert_eq!(loose_digit(4, true, false, 0.2), 0.);
        assert_eq!(loose_digit(5, true, false, 3.), 0.);
    }

    #[test]
    fn moving_edge_matches_lit_aperture() {
        for open in [0., 0.25, 0.5, 0.75, 1.] {
            let edge = CELL + slide(open);
            assert!((edge - doors::panel_width(open)).abs() < 0.0001);
        }
        assert!(CELL + slide(1.) < JAMB);
    }
}
