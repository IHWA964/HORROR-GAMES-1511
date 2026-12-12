//! 1호의 지역신문. 공용 신문 모델을 바꾸지 않고 한 번 인쇄한 앞면을 접어서 놓는다.
use super::{PAPER_TOP, surface};
use raylib::prelude::*;

pub(super) fn first(center: Vector3) -> bool {
    center.x == 9. && center.z == 5.
}

const INK: Color = Color::new(42, 40, 37, 255);
const BLUE: Color = Color::new(48, 76, 85, 255);
const RED: Color = Color::new(154, 51, 37, 255);
const SHEET: Color = Color::new(219, 211, 187, 255);
const TYPE: &[(&str, i32, i32, i32)] = &[
    ("서원일보", 20, 7, 63),
    ("지역사회", 495, 11, 25),
    ("1998. 6. 17", 492, 40, 19),
    ("새벽 단수", 433, 98, 39),
    ("주공아파트 일대", 438, 146, 24),
    ("서원동 재개발", 18, 103, 31),
    ("이주 앞둔 주민들", 20, 309, 22),
    ("생활 정보", 449, 347, 30),
    ("제 302 호", 295, 33, 19),
    ("수도관 교체로 오늘 새벽 두 시", 20, 425, 14),
    ("부터 일대 급수 일시 중단", 20, 443, 14),
];

// 윤곽이 분명한 아파트 동과 그늘, 앞쪽 가로수. 먹과 청색 두 판으로 인쇄한다.
fn halftone(img: &mut Image) {
    img.draw_rectangle(20, 148, 204, 151, Color::new(147, 165, 158, 255));
    for (x, y, w) in [(157, 191, 67), (21, 180, 59), (75, 163, 82)] {
        img.draw_rectangle(x, y, w, 293 - y, Color::new(179, 174, 152, 255));
        img.draw_rectangle(x, y, 14, 293 - y, BLUE);
        img.draw_rectangle(x, y, w, 5, INK);
        img.draw_rectangle(x + 9, y - 6, 24, 7, BLUE);
        for j in (y + 12..280).step_by(13) {
            img.draw_rectangle(x + 13, j + 6, w - 13, 3, Color::new(117, 122, 112, 255));
            for i in (x + 17..x + w - 5).step_by(12) {
                img.draw_rectangle(i, j, 7, 6, if (j + i) % 5 == 1 { SHEET } else { INK });
            }
        }
    }
    img.draw_rectangle(20, 271, 204, 28, INK);
    for j in 0..17 {
        img.draw_circle(
            34 + j * 11,
            259 + (j * 47) % 19,
            10 + j % 5,
            if j % 3 == 0 { BLUE } else { INK },
        );
    }
    for y in (148..299).step_by(3) {
        for x in (20..223).step_by(3) {
            img.draw_pixel(x + y % 2, y, SHEET);
        }
    }
}

// 창마다 Assets::new에서 한 번 인쇄한다. 전용 글꼴과 CPU 이미지는 여기서만 사용한다.
pub(crate) fn load(rl: &mut RaylibHandle, thread: &RaylibThread) -> Option<Texture2D> {
    let code: std::collections::BTreeSet<char> = TYPE.iter().flat_map(|item| item.0.chars()).collect();
    let glyphs: String = code.into_iter().collect();
    let font = rl
        .load_font_ex(thread, crate::text::SERIF_PATH, 64, Some(&glyphs))
        .ok()?;
    if font.texture().id == rl.get_font_default().texture().id {
        return None;
    }
    let mut img = Image::gen_image_color(640, 512, SHEET);
    let mut state = 302u32;
    let mut pick = |n: i32| {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        ((state >> 9) as i32) % n
    };
    for _ in 0..13500 {
        let v = 199 + pick(39) as u8;
        img.draw_rectangle(pick(638), pick(512), 2, 1, Color::new(v, v - 8, v - 31, 255));
    }
    halftone(&mut img);
    img.draw_rectangle(18, 78, 604, 6, BLUE);
    img.draw_rectangle(18, 88, 604, 2, INK);
    img.draw_rectangle(18, 477, 604, 3, BLUE);
    img.draw_rectangle(482, 7, 5, 59, RED);
    img.draw_rectangle(433, 334, 188, 5, INK);
    img.draw_rectangle(422, 104, 2, 357, BLUE);
    img.draw_rectangle(234, 105, 2, 360, BLUE);
    img.draw_rectangle(254, 108, 145, 19, RED);
    img.draw_rectangle(254, 135, 134, 9, INK);
    for &(line, x, y, size) in TYPE {
        let color = match y {
            11 | 347 => RED,
            103 => BLUE,
            _ => INK,
        };
        for dx in 0..=size / 23 {
            img.draw_text_ex(
                &font,
                line,
                Vector2::new((x + dx) as f32, y as f32),
                size as f32,
                1.,
                color,
            );
        }
    }
    // 작은 활자는 한 글자씩 끊고 문단 끝의 여백을 남긴다.
    for (x, y, w, rows) in [
        (20, 345, 197, 5),
        (251, 157, 155, 22),
        (439, 190, 184, 10),
        (438, 392, 181, 5),
    ] {
        for row in 0..rows {
            let py = y + row * 14;
            let end = x + w - if row % 5 == 4 { 40 + pick(43) } else { pick(7) };
            for px in (x..end - 6).step_by(9) {
                if pick(13) == 0 {
                    continue;
                }
                let v = 74 + pick(43) as u8;
                let ink = Color::new(v, v - 4, v - 8, 255);
                img.draw_rectangle(px, py, 5 + pick(3), 3, ink);
                img.draw_rectangle(px + pick(4), py + 3, 3, 3, ink);
                img.draw_rectangle(px, py + 5, 4 + pick(4), 2, ink);
            }
        }
    }
    for (x, w, v) in [(318, 8, 190), (326, 3, 231), (329, 4, 203)] {
        for y in 2..510 {
            for j in x..x + w {
                let mut c = img.get_color(j, y);
                c.r = (c.r as u16 * v / 219) as u8;
                c.g = (c.g as u16 * v / 219) as u8;
                c.b = (c.b as u16 * v / 219) as u8;
                img.draw_pixel(j, y, c);
            }
        }
    }
    let mut tex = rl.load_texture_from_image(thread, &img).ok()?;
    tex.gen_texture_mipmaps();
    tex.set_texture_filter(thread, TextureFilter::TEXTURE_FILTER_TRILINEAR);
    Some(tex)
}

pub(super) fn page<D: RaylibDraw3D + RaylibDraw>(
    d: &mut D,
    front: &Texture2D,
    pos: Vector3,
    angle: f32,
    shade: &impl Fn(Color) -> Color,
) {
    let (s, c) = angle.to_radians().sin_cos();
    let at = |u: f32, v: f32, h: f32| {
        let (x, z) = ((u - 0.5) * 0.398, (v - 0.5) * 0.322);
        Vector3::new(pos.x + x * c + z * s, h, pos.z + z * c - x * s)
    };
    for (delta, h, alpha) in [(0.031, 0.0011, 36), (0.015, 0.0014, 74)] {
        let a = at(-delta, 0., h);
        let b = at(-delta, 1. + delta, h);
        let c = at(1. + delta, 1. + delta, h);
        let e = at(1. + delta, 0., h);
        let col = shade(Color::new(32, 21, 13, alpha));
        d.draw_triangle3D(a, b, c, col);
        d.draw_triangle3D(a, c, e, col);
    }
    let tint = shade(Color::WHITE);
    let h = PAPER_TOP;
    d.rl_set_texture(front);
    d.rl_draw(DrawMode::Quads, |batch| {
        batch.color4ub(tint);
        batch.normal3f(0., 1., 0.);
        for (u, v) in [
            (0., 0.),
            (0., 0.865),
            (1., 0.865),
            (1., 0.),
            (0., 0.865),
            (0., 1.),
            (0.89, 1.),
            (1., 0.865),
        ] {
            let p = at(u, v, h);
            batch.texcoord2f(u, v);
            batch.vertex3f(p.x, p.y, p.z);
        }
    });
    // SAFETY: rl_draw 종료 뒤 렌더 배치의 기본 텍스처를 복원한다. rl_disable_texture는 GL 바인딩만 해제한다.
    unsafe { raylib::ffi::rlSetTexture(0) };
    let a = at(0.89, 1., h + 0.0003);
    let b = at(1., 0.865, h + 0.0003);
    d.draw_triangle3D(a, b, at(0.858, 0.848, h + 0.0003), shade(Color::new(29, 23, 17, 100)));
    d.draw_triangle3D(a, b, at(0.894, 0.873, h + 0.007), shade(Color::new(232, 225, 201, 255)));
    for (a, b) in [((0., 1.), (0.89, 1.)), ((1., 0.865), (1., 0.)), ((0., 0.), (0., 1.))] {
        let top = at(a.0, a.1, h);
        let end = at(b.0, b.1, h);
        let bottom = at(a.0, a.1, 0.004);
        let far = at(b.0, b.1, 0.004);
        let edge = shade(Color::new(172, 160, 134, 255));
        d.draw_triangle3D(top, bottom, end, edge);
        d.draw_triangle3D(end, bottom, far, edge);
    }
}

// 도자기 외벽과 그늘진 안쪽에 서로 반대 방향으로 창빛이 돈다.
pub(super) fn ceramic(mut col: Color, (x, z): (f32, f32), inside: bool) -> Color {
    let rim = (-0.63 * x + 0.776 * z).max(0.);
    let k = if inside {
        0.86 + 0.14 * x - 0.055 * z
    } else {
        0.89 - 0.12 * x + 0.28 * rim.powi(75) + 0.10 * rim.powi(9)
    };
    col.r = (col.r as f32 * k) as u8;
    col.g = (col.g as f32 * k) as u8;
    col.b = (col.b as f32 * k) as u8;
    col
}

pub(super) fn water<D: RaylibDraw3D>(d: &mut D, center: Vector3, r: f32, y: f32, shade: &impl Fn(Color) -> Color) {
    for (a, b, col) in [
        (1., 0.965, Color::new(210, 210, 186, 255)),
        (0.965, 0.908, Color::new(86, 103, 100, 255)),
        (0.908, 0.81, Color::new(106, 124, 117, 255)),
        (0.81, 0., Color::new(128, 142, 131, 255)),
    ] {
        let rise = if a == 1. { 0.0013 } else { 0. };
        surface(d, center, (a * r, y + rise), (b * r, y), shade(col));
    }
    // 2열 창틀이 물에 비친다. 가장자리에서는 굴절되어 반사광의 끝이 조금 틀어진다.
    let p = |x: f32, z: f32| Vector3::new(center.x + r * x, y + 0.00055, center.z + r * (z + 0.16 * x));
    for (x, z, w, l, alpha) in [
        (-0.61, -0.48, 0.72, 0.116, 174),
        (-0.58, -0.297, 0.66, 0.08, 115),
        (0.18, -0.45, 0.27, 0.112, 126),
        (0.52, -0.42, 0.12, 0.06, 104),
    ] {
        let col = shade(Color::new(248, 245, 216, alpha));
        let (a, b, c, e) = (p(x, z), p(x + 0.036, z + l), p(x + w - 0.02, z + l), p(x + w, z));
        d.draw_triangle3D(a, b, c, col);
        d.draw_triangle3D(a, c, e, col);
    }
}
