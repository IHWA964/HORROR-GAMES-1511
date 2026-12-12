//! 컵 옆, 손전등에 함께 들어오는 생활의 흔적. 좌표는 컵 중심에서 오른쪽·앞쪽·높이(cm).
use raylib::prelude::*;
use std::f32::consts::TAU;

type Pt = (f32, f32);
const PAPER: u32 = 0xede4cb;
const INK: u32 = 0x283541;
const RED: u32 = 0xdd4638;
const BLUE: u32 = 0x3589ae;
const YELLOW: u32 = 0xf5b534;

struct Set<'a, D> {
    d: &'a mut D,
    origin: Vector3,
    shade: &'a dyn Fn(Color) -> Color,
}

impl<D: RaylibDraw3D> Set<'_, D> {
    fn p(&self, (x, z): Pt, y: f32) -> Vector3 {
        self.origin + Vector3::new(x, y, z) * 0.01
    }

    fn color(&self, rgb: u32, alpha: u8) -> Color {
        (self.shade)(Color::new((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8, alpha))
    }

    fn block(&mut self, pos: Pt, size: Pt, base: f32, high: f32, rgb: u32) {
        self.d.draw_cube(
            self.p(pos, base + high * 0.5),
            size.0 * 0.01,
            high * 0.01,
            size.1 * 0.01,
            self.color(rgb, 255),
        );
    }

    fn disc(&mut self, pos: Pt, r: f32, y: f32, rgb: u32) {
        self.d.draw_cylinder(self.p(pos, y), r * 0.01, r * 0.01, 0.0008, 16, self.color(rgb, 255));
    }

    fn shade_below(&mut self, (x, z): Pt, r: f32) {
        for (offset, scale, alpha) in [(-1.2, 1.3, 55), (-0.4, 1.05, 110)] {
            let size = r * scale * 0.01;
            self.d.draw_cylinder(
                self.p((x + offset, z - 0.4), 0.10),
                size,
                size,
                0.0005,
                16,
                self.color(0x170f09, alpha),
            );
        }
    }

    // 얇은 색연필 자국, 세로줄과 끈도 후처리 축소에 남도록 면으로 만든다.
    fn stroke(&mut self, a: Pt, b: Pt, y: f32, width: f32, rgb: u32) {
        let (x, z) = (b.0 - a.0, b.1 - a.1);
        let scale = width * 0.5 / x.hypot(z).max(0.001);
        let corner = |p: Pt, side: f32| self.p((p.0 + z * scale * side, p.1 - x * scale * side), y);
        let (a0, b0, a1, b1) = (corner(a, 1.), corner(b, 1.), corner(a, -1.), corner(b, -1.));
        let col = self.color(rgb, 255);
        self.d.draw_triangle3D(a0, a1, b0, col);
        self.d.draw_triangle3D(a1, b1, b0, col);
    }

    fn line(&mut self, points: &[Pt], y: f32, w: f32, rgb: u32) {
        for pair in points.windows(2) {
            self.stroke(pair[0], pair[1], y, w, rgb);
        }
    }

    fn drawing(&mut self, visitor: bool) {
        // 약간 삐뚤어진 스케치북 한 장. 엄마와 아이의 손을 이어 준다.
        self.stroke((-57.5, 4.), (-24.5, 0.), 0.13, 24., 0x282018);
        self.stroke((-57., 4.), (-24., 0.), 0.26, 23.5, PAPER);
        self.disc((-30., -7.), 2.5, 0.31, YELLOW);
        self.line(&[(-57., 12.), (-48., 11.), (-41., 10.), (-31., 9.), (-24., 9.)], 0.34, 1.1, 0x398354);
        self.stroke((-49., 2.), (-48., 11.), 0.37, 10., 0xe6ac49);
        self.line(&[(-56., 4.), (-50., -4.), (-42., 2.)], 0.42, 1.7, RED);
        self.stroke((-49., 6.), (-48., 11.), 0.44, 3., INK);
        for (x, scale, col) in [(-39., 1., BLUE), (-30., 0.65, RED)] {
            let p = |u: f32, v: f32| (x + u * scale, 9. + v * scale);
            self.disc(p(0., -12.), 2.5 * scale, 0.38, INK);
            self.disc(p(0., -11.4), 1.9 * scale, 0.49, 0xf5b879);
            self.line(&[p(-2., 0.), p(0., -5.), p(2., 0.)], 0.39, 1., INK);
            self.stroke(p(0., -10.), p(0., -4.), 0.57, 3., col);
        }
        self.line(&[(-43., 4.), (-39., 1.), (-34., 4.), (-30., 3.), (-26., 4.)], 0.62, 1., INK);
        if visitor {
            // 어른과 아이 사이에 거칠게 칠해진 세 번째 사람이 선다.
            self.disc((-34.5,-7.1),2.2,0.77,INK);
            for k in -2..=2 {
                let x=-34.5+k as f32*0.75;
                self.line(&[(x,-5.6),(x-0.4,1.4),(x+0.45,9.6)],0.83,1.16,INK);
            }
            self.line(&[(-40.,3.),(-34.,-4.),(-29.,3.)],0.9,1.,INK);
        }
        for (x, z, slope, col) in [(33., -7., 0.3, RED), (26., 0., -0.1, BLUE), (31., 11., -0.32, YELLOW)] {
            let p = |u: f32| (x + u, z + slope * u);
            self.stroke(p(-1.), p(10.), 0.11, 2.2, 0x1c1411);
            self.d.draw_cylinder_ex(self.p(p(-1.), 0.9), self.p(p(9.), 0.9), 0.009, 0.009, 8, self.color(col, 255));
            self.d.draw_cylinder_ex(self.p(p(9.), 0.9), self.p(p(11.), 0.9), 0.009, 0.001, 8, self.color(col, 255));
            for u in [0., 7.] {
                self.d.draw_cylinder_ex(
                    self.p(p(u), 0.9),
                    self.p(p(u + 0.7), 0.9),
                    0.0095,
                    0.0095,
                    8,
                    self.color(INK, 255),
                );
            }
        }
    }

    fn medicine(&mut self) {
        let pos = (-34., 0.);
        self.shade_below(pos, 5.);
        // 갈색 약병, 종이 라벨, 골이 파인 안전 뚜껑.
        for (base, top, bottom, height, col) in [
            (0., 4.6, 4.1, 1., 0x69351b),
            (1., 4.6, 4.6, 10., 0xa55421),
            (2., 4.7, 4.7, 7., PAPER),
            (2., 4.8, 4.8, 1.5, BLUE),
            (11., 3., 4.6, 1.6, 0xb05d25),
            (12.6, 3.8, 3.8, 2.5, 0xe1dacb),
        ] {
            self.d.draw_cylinder(self.p(pos, base), top * 0.01, bottom * 0.01, height * 0.01, 20, self.color(col, 255));
        }
        for i in 0..16 {
            let (s, c) = (TAU * i as f32 / 16.).sin_cos();
            self.block((pos.0 + 3.8 * c, pos.1 + 3.8 * s), (0.4, 0.4), 12.9, 2., PAPER);
        }
        self.stroke((-36.4, 0.), (-31.6, 0.), 15.16, 1.5, 0x12795e);
        self.stroke((-34., -2.4), (-34., 2.4), 15.2, 1.5, 0x12795e);
        // 은박 포장 세 칸은 눌려 빈 상태.
        self.stroke((28., -6.), (32., 13.), 0.18, 11., 0x221c18);
        self.stroke((28., -6.), (32., 13.), 0.38, 10.3, 0xb0b8b8);
        for i in 0..8 {
            let x = (i % 2) as f32 * 4.7 - 2.35;
            let z = (i / 2) as f32 * 4.6;
            let p = (28.5 + x + z * 0.21, -3.4 + z - x * 0.21);
            self.disc(p, 1.9, 0.47, 0x60625b);
            if !matches!(i, 0 | 1 | 3) {
                self.d.draw_sphere_ex(self.p(p, 0.38), 0.015, 4, 8, self.color(0xfffae7, 255));
            }
        }
    }

    fn overtime(&mut self) {
        let pos = (-36., 0.);
        self.shade_below(pos, 8.);
        self.d.draw_cylinder(self.p(pos, 0.), 0.095, 0.061, 0.117, 24, self.color(RED, 255));
        self.d.draw_cylinder(self.p(pos, 3.), 0.077, 0.071, 0.023, 24, self.color(YELLOW, 255));
        self.d.draw_cylinder(self.p(pos, 11.4), 0.098, 0.098, 0.008, 24, self.color(PAPER, 255));
        self.disc(pos, 8.7, 12.24, 0x943720);
        for k in -2..=2 {
            let z = k as f32 * 2.2;
            self.line(&[(-42., z), (-39., z - 1.), (-36., z + 0.5), (-33., z - 0.8), (-30., z)], 12.4, 1.1, 0xf4ba47);
        }
        for offset in [-1., 1.] {
            self.d.draw_cylinder_ex(
                self.p((-46., 6. + offset), 12.9),
                self.p((-19., -4. + offset), 12.9),
                0.0035,
                0.006,
                7,
                self.color(PAPER, 255),
            );
        }
        // 목에 거는 줄과 사원증. 초상은 신원을 특정할 수 없는 작은 실루엣만 남긴다.
        self.line(&[(31., 0.), (37., -8.), (51., -7.), (58., 4.), (51., 16.), (42., 12.), (31., 0.)], 0.16, 1.6, BLUE);
        self.block((31., 8.), (11., 16.), 0., 0.4, PAPER);
        self.block((31., 1.7), (11., 3.4), 0.4, 0.2, BLUE);
        self.block((31., -0.4), (3., 2.4), 0.35, 0.6, 0xada797);
        self.disc((31., 7.), 2.2, 0.46, INK);
        self.stroke((28., 10.), (34., 10.), 0.46, 2., INK);
        self.stroke((27., 13.5), (35., 13.5), 0.46, 1., INK);
    }

    fn separation(&mut self) {
        // 빛바랜 즉석 사진 두 조각. 한쪽만 뒤집혀 있다.
        self.stroke((-48., -5.), (-45., 11.), 0.28, 8., PAPER);
        self.stroke((-48., -4.), (-45.8, 8.), 0.36, 6.4, 0x75969b);
        self.disc((-47., 1.), 1.8, 0.4, 0x503128);
        self.stroke((-46.8, 3.), (-46., 8.), 0.5, 4.7, 0xb8463c);
        self.stroke((-33., -7.), (-36., 9.), 0.24, 8., 0xbfb19a);
        self.stroke((-34., -5.), (-35., 5.), 0.36, 5.5, 0x554f49);
        // 한 자리만 남은 벨벳 반지함.
        self.shade_below((33., 3.), 7.);
        self.block((33., 3.), (14., 11.), 0., 4., 0x8e2832);
        self.block((33., -2.), (14., 2.), 3., 11., 0x8e2832);
        self.block((33., -1.), (12., 0.5), 5., 8., 0xedcea4);
        self.block((33., 3.5), (12.8, 8.5), 4., 0.4, 0x451931);
        self.block((33., 8.6), (2.4, 0.4), 2., 1., YELLOW);
        for x in [30., 36.] {
            self.block((x, 4.), (4.6, 0.6), 4.4, 0.1, 0x140c11);
        }
        let point = |i: usize| {
            let (s, c) = (i as f32 * TAU / 18.).sin_cos();
            Vector3::new(0.30 + 0.021 * c, 0.056 + 0.016 * s, 0.04 - 0.014 * s)
        };
        for i in 0..18 {
            let col = if i % 5 == 0 { 0xfff7c2 } else { 0xefbb43 };
            self.d.draw_cylinder_ex(
                self.origin + point(i),
                self.origin + point(i + 1),
                0.0047,
                0.0047,
                6,
                self.color(col, 255),
            );
        }
        self.d.draw_sphere_ex(self.p((30., 2.6), 7.4), 0.008, 3, 6, self.color(PAPER, 255));
    }

    fn absence(&mut self) {
        // 넘친 물은 오른쪽이다. 반대쪽에는 이미 치운 컵의 마른 물때 두 겹만 남긴다.
        for (x, z, r, n) in [(-36., 6., 5.3, 25), (-38., 8., 5.6, 16)] {
            let edge = |i: usize| {
                let (s, c) = (TAU * i as f32 / 28.).sin_cos();
                (x + c * r, z + s * r)
            };
            for i in 0..n {
                let col = if i % 4 == 0 { 0x706551 } else { 0xb6ab92 };
                self.stroke(edge(i), edge(i + 1), 0.12, 0.4 + 0.15 * (i % 3) as f32, col);
            }
        }
    }
}

pub fn draw<D: RaylibDraw3D>(d: &mut D, origin: Vector3, house: usize, visitor: bool, shade: impl Fn(Color) -> Color) {
    let mut set = Set { d, origin, shade: &shade };
    match house {
        1 => set.drawing(visitor),
        2 => set.medicine(),
        3 => set.overtime(),
        4 => set.separation(),
        5 => set.absence(),
        _ => {}
    }
}
