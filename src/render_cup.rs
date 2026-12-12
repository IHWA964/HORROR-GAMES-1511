use std::{f32::consts::TAU, sync::OnceLock};

use raylib::prelude::*;
mod local_news;
pub(crate) use local_news::load as load_local_news;

const SIDES: usize = 48;
const PAPER_TOP: f32 = 0.008;
const INNER_BOTTOM: f32 = 0.018;
const RIM: f32 = 0.124;
const INNER_BASE_RADIUS: f32 = 0.036;
const INNER_RIM_RADIUS: f32 = 0.056;
type Ring = (f32, f32); // 반지름, 바닥에서의 높이

fn circle() -> &'static [(f32, f32); SIDES] {
    static POINTS: OnceLock<[(f32, f32); SIDES]> = OnceLock::new();
    POINTS.get_or_init(|| std::array::from_fn(|i| {
        let (sin, cos) = (TAU * i as f32 / SIDES as f32).sin_cos();
        (cos, sin)
    }))
}

fn point(center: Vector3, ring: Ring, i: usize) -> Vector3 {
    let (x, z) = circle()[i % SIDES];
    Vector3::new(center.x + x * ring.0, ring.1, center.z + z * ring.0)
}

// 같은 순서의 링을 연결한다. 외벽은 아래에서 위로, 안쪽 벽은 위에서 아래로 연결한다.
fn surface<D: RaylibDraw3D>(d: &mut D, center: Vector3, a: Ring, b: Ring, color: Color) {
    let close = local_news::first(center);
    for i in 0..SIDES {
        let color = if close && a.1 != b.1 {
            local_news::ceramic(color, circle()[i], b.1 < a.1)
        } else { color };
        let (a0, a1) = (point(center, a, i), point(center, a, i + 1));
        let (b0, b1) = (point(center, b, i), point(center, b, i + 1));
        d.draw_triangle3D(a0, b0, a1, color);
        d.draw_triangle3D(a1, b0, b1, color);
    }
}

fn puddle<D: RaylibDraw3D>(d: &mut D, center: Vector3, radius: f32, color: Color) {
    let edge = |i: usize| {
        let (x, z) = circle()[i % SIDES];
        let r = radius * (1.0 + 0.12 * (3.0 * x).cos() + 0.10 * (4.0 * z).sin());
        Vector3::new(center.x + x * r, center.y, center.z + z * r * 0.67)
    };
    for i in 0..SIDES {
        d.draw_triangle3D(center, edge(i + 1), edge(i), color);
    }
}

pub fn draw<D: RaylibDraw3D + RaylibDraw>(
    d: &mut D,
    paper: Option<&Model>,
    news: Option<&Texture2D>,
    center: Vector3,
    amount: f32,
    spill: f32,
    overflow: bool,
    shade: impl Fn(Color) -> Color,
) {
    // 5호 물은 조명 셰이더에서 실제 장판에 합성한다. 셰이더가 없을 때도 번짐을 남긴다.
    if overflow && !crate::lit::active() {
        let y = if paper.is_some() { 0.002 } else { 0.0065 };
        puddle(d, Vector3::new(center.x + 0.23, y, center.z + 0.08),
            0.33 + spill * 0.15, shade(Color::new(64, 89, 97, 162)));
    } else if !overflow && spill > 0.01 {
        puddle(d, Vector3::new(center.x, 0.002, center.z), spill, shade(Color::new(79, 87, 82, 180)));
    }

    // 여러 번 접은 신문지. 가장자리에서 아래쪽 종이와 어두운 이음이 비친다.
    d.draw_cube(Vector3::new(center.x + 0.022, 0.004, center.z + 0.014), 0.377, 0.003, 0.302,
        shade(Color::new(122, 113, 94, 255)));
    let paper_center = Vector3::new(center.x + 0.012, PAPER_TOP - 0.0015, center.z);
    let paper_angle = if paper.is_some() { -5.0 } else { 0.0 };
    let first = local_news::first(center);
    if let Some(front) = news.filter(|_| first && paper.is_some()) {
        local_news::page(d, front, paper_center, paper_angle, &shade);
    } else if let Some(paper) = paper {
        d.draw_model_ex(paper, paper_center, Vector3::new(0.0, 1.0, 0.0), paper_angle,
            Vector3::new(0.398, 0.003, 0.322), shade(Color::WHITE));
    } else {
        d.draw_cube(paper_center, 0.398, 0.003, 0.322, shade(Color::new(184, 176, 155, 255)));
    }
    if overflow {
        wet_paper(d, paper_center, paper_angle, &shade);
    }

    // 바닥 고리 주변의 짧은 접촉 그림자. 종이 밖까지 커지는 판은 쓰지 않는다.
    surface(d, center, (0.081, 0.0086), (0.057, 0.0086), shade(Color::new(32, 29, 23, 52)));
    surface(d, center, (0.057, 0.0087), (0.035, 0.0087), shade(Color::new(29, 26, 22, 115)));

    let foot = shade(Color::new(156, 143, 124, 255));
    let glaze = shade(Color::new(217, 207, 186, 255));
    let inner = shade(Color::new(225, 214, 190, 255));
    let lip = shade(Color::new(229, 221, 201, 255));
    surface(d, center, (0.038, PAPER_TOP), (0.041, 0.015), foot);
    surface(d, center, (0.041, 0.015), (0.046, 0.024), glaze);
    surface(d, center, (0.046, 0.024), (0.062, RIM - 0.003), glaze);
    surface(d, center, (0.062, RIM - 0.003), (0.060, RIM), lip);
    surface(d, center, (0.060, RIM), (INNER_RIM_RADIUS, RIM), lip);
    surface(d, center, (INNER_RIM_RADIUS, RIM), (INNER_BASE_RADIUS, INNER_BOTTOM), inner);
    surface(d, center, (INNER_BASE_RADIUS, INNER_BOTTOM), (0.0, INNER_BOTTOM), inner);

    let fill = amount.clamp(0.0, 1.0);
    if fill > 0.0 {
        // 가득 차도 림 아래에 여유를 남기고, 수위에 맞춰 안쪽 벽까지 반지름을 넓힌다.
        let y = INNER_BOTTOM + (RIM - INNER_BOTTOM - 0.007) * fill;
        let taper = (y - INNER_BOTTOM) / (RIM - INNER_BOTTOM);
        let radius = INNER_BASE_RADIUS + (INNER_RIM_RADIUS - INNER_BASE_RADIUS) * taper;
        if first {
            local_news::water(d, center, radius, y, &shade);
            return;
        }
        surface(d, center, (radius, y + 0.001), (radius - 0.0025, y), shade(Color::new(185, 194, 183, 255)));
        surface(d, center, (radius - 0.0025, y), (0.0, y), shade(Color::new(110, 133, 130, 255)));

        // 천장등이 비치는 짧은 띠를 수면 위에 둔다. 컵이 차면 하이라이트도 같이 올라온다.
        let reflection = |x: f32, z: f32| Vector3::new(center.x + radius * x, y + 0.0008, center.z + radius * z);
        let glint = shade(Color::new(218, 224, 212, 165));
        d.draw_triangle3D(reflection(-0.53, -0.37), reflection(0.45, -0.34), reflection(-0.29, -0.63), glint);
        d.draw_triangle3D(reflection(-0.29, -0.63), reflection(0.45, -0.34), reflection(0.22, -0.60), glint);
    }
}

// 종이 안쪽은 무광으로 어두워진다. 젖은 부분의 두 변을 신문지 모서리와 일치시킨다.
fn wet_paper<D: RaylibDraw3D>(
    d: &mut D,
    paper: Vector3,
    angle: f32,
    shade: &impl Fn(Color) -> Color,
) {
    let (s, c) = angle.to_radians().sin_cos();
    let point = |(x, z): (f32, f32)| {
        Vector3::new(
            paper.x + 0.01 * (x * c + z * s),
            PAPER_TOP + 0.0003,
            paper.z + 0.01 * (z * c - x * s),
        )
    };
    let edge = [
        (-6., -1.),
        (-3., 4.),
        (-1., 6.),
        (4., 7.),
        (5., 10.),
        (11., 12.),
        (13., 16.1),
        (19.9, 16.1),
        (19.9, -4.),
        (16., -3.),
        (13., -5.),
        (8., -4.),
        (6., -2.),
        (4., -6.),
        (-2., -5.),
    ];
    let soaked = shade(Color::new(35, 47, 49, 125));
    for i in 0..edge.len() {
        d.draw_triangle3D(
            point((8., 3.)),
            point(edge[i]),
            point(edge[(i + 1) % edge.len()]),
            soaked,
        );
    }
}
