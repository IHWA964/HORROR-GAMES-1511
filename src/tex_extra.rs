// v11_tex2: 질감 변주와 얼룩. 순수 Rust 버퍼(RGBA)로 만들고 to_image로 Image가 된다.
// 결정적: 같은 입력이면 같은 버퍼. 집 번호(age 1~5)가 낡음 정도를 정한다.
use crate::textures::SIZE;
use raylib::prelude::*;
use std::f32::consts::TAU;

pub type Buf = Vec<[u8; 4]>;

// 벽 가장자리 어둠(AO)을 굽는 세기. 0이면 끈다. 약하게(0.07) 두었다.
pub const AO_EDGE: f32 = 0.07;

fn hh(x: i32, y: i32, seed: u32) -> f32 {
    let mut v = (x as u32).wrapping_mul(0x27d4_eb2d) ^ (y as u32).wrapping_mul(0x1656_67b1) ^ seed.wrapping_mul(0x9e37_79b9);
    v ^= v >> 15;
    v = v.wrapping_mul(0x85eb_ca6b);
    v ^= v >> 13;
    (v & 0xffff) as f32 / 65535.0
}

fn wrap(i: i32, n: i32) -> i32 {
    ((i % n) + n) % n
}

fn sm(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

// e0에서 0, e1에서 1(e0 > e1이면 뒤집힌 방향)
fn ss(e0: f32, e1: f32, x: f32) -> f32 {
    sm(((x - e0) / (e1 - e0)).clamp(0.0, 1.0))
}

// 가장자리가 이어지는 값 잡음(0~1)
fn vnoise(px: i32, py: i32, cells: i32, seed: u32) -> f32 {
    let n = SIZE as f32;
    let x = px as f32 / n * cells as f32;
    let y = py as f32 / n * cells as f32;
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (sm(x - x0), sm(y - y0));
    let (xi, yi) = (x0 as i32, y0 as i32);
    let a = hh(wrap(xi, cells), wrap(yi, cells), seed);
    let b = hh(wrap(xi + 1, cells), wrap(yi, cells), seed);
    let c = hh(wrap(xi, cells), wrap(yi + 1, cells), seed);
    let d = hh(wrap(xi + 1, cells), wrap(yi + 1, cells), seed);
    let top = a + (b - a) * fx;
    let bot = c + (d - c) * fx;
    top + (bot - top) * fy
}

fn fbm(px: i32, py: i32, seed: u32) -> f32 {
    0.5 * vnoise(px, py, 4, seed) + 0.3 * vnoise(px, py, 8, seed + 101) + 0.2 * vnoise(px, py, 16, seed + 202)
}

fn c8(v: f32) -> u8 {
    v.clamp(0.0, 255.0) as u8
}

fn mix3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

fn new_buf() -> Buf {
    vec![[0u8, 0, 0, 255]; (SIZE * SIZE) as usize]
}

fn px(b: &mut Buf, x: i32, y: i32, c: [f32; 3]) {
    b[(y * SIZE + x) as usize] = [c8(c[0]), c8(c[1]), c8(c[2]), 255];
}

fn mul_px(b: &mut Buf, x: i32, y: i32, f: f32) {
    let i = (y * SIZE + x) as usize;
    let p = b[i];
    b[i] = [c8(p[0] as f32 * f), c8(p[1] as f32 * f), c8(p[2] as f32 * f), 255];
}

// 가장자리 AO: 텍스처 테두리에서 약 6픽셀 안쪽까지 살짝 어둡다.
fn ao(x: i32, y: i32) -> f32 {
    let d = x.min(SIZE - 1 - x).min(y).min(SIZE - 1 - y) as f32;
    1.0 - AO_EDGE * ss(6.0, 0.0, d)
}

// 집 번호 1~5를 0~4의 낡음 정도로 바꾼다.
fn age_f(age: usize) -> f32 {
    (age.clamp(1, 5) - 1) as f32
}

// 둥근 얼룩: 가운데가 k배로 어둡고 가장자리로 갈수록 원래 색
fn smudge(b: &mut Buf, cx: i32, cy: i32, r: i32, k: f32) {
    for y in (cy - r).max(0)..(cy + r).min(SIZE) {
        for x in (cx - r).max(0)..(cx + r).min(SIZE) {
            let d = (((x - cx) * (x - cx) + (y - cy) * (y - cy)) as f32).sqrt();
            if d < r as f32 {
                let t = k + (1.0 - k) * ss(0.0, r as f32, d);
                mul_px(b, x, y, t);
            }
        }
    }
}

// 스위치와 콘센트 주변 손때: 판 둘레가 어둡고, 판 가장자리가 진하다.
fn switch_grime(b: &mut Buf, v: u32) {
    let s = 1700 + v * 7;
    let (sx, sy) = ((SIZE as f32 * 0.66) as i32, (SIZE as f32 * 0.46) as i32);
    let (w, h) = (SIZE / 14, SIZE / 9);
    let (ox, oy) = (sx + w / 2, sy + h / 2);
    let (cx2, cy2) = (sx + w / 2, sy + (SIZE as f32 * 0.3) as i32);
    let (ow, oh) = (SIZE / 22, SIZE / 16);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let d1 = (((x - ox) * (x - ox) + (y - oy) * (y - oy)) as f32).sqrt();
            let d2 = (((x - cx2) * (x - cx2) + (y - cy2) * (y - cy2)) as f32).sqrt();
            let halo = ss(SIZE as f32 * 0.16, 0.0, d1).max(ss(SIZE as f32 * 0.12, 0.0, d2)) * (0.5 + 0.5 * fbm(x, y, s));
            let mut f = 1.0 - 0.18 * halo;
            if x >= sx && x < sx + w && y >= sy && y < sy + h {
                f *= 0.9;
                if x == sx || x == sx + w - 1 || y == sy || y == sy + h - 1 {
                    f *= 0.8;
                }
            }
            if x >= cx2 - ow / 2 && x < cx2 + ow / 2 && y >= cy2 - oh / 2 && y < cy2 + oh / 2 {
                f *= 0.88;
            }
            mul_px(b, x, y, f);
        }
    }
}

// 벽지: 옅은 세로 무늬, 아래에서 위로 번진 습기, 얼룩, 걸레받이 선, 스위치 손때.
// age가 클수록 습기, 곰팡이, 큰 얼룩이 늘어난다(1호는 거의 없다).
pub fn wall_damp(v: u32, age: usize) -> Buf {
    let s = 300 + v * 17;
    let g = age_f(age);
    let mut b = new_buf();
    let base = [206.0, 196.0, 168.0];
    let blot_x = hh(v as i32, 3, s) * SIZE as f32;
    let blot_y = hh(5, v as i32, s) * SIZE as f32;
    let damp_k = 0.05 + 0.045 * g;
    let mold_thr = 0.80 - 0.03 * g;
    let mold_k = 0.05 * g;
    let big_k = 0.03 + 0.03 * g;
    for y in 0..SIZE {
        for x in 0..SIZE {
            let stripe = 1.0 + 0.008 * (TAU * x as f32 / 16.0).cos();
            let grain = (fbm(x, y, s) - 0.5) * 10.0;
            let rise = ss(SIZE as f32 * 0.55, SIZE as f32, y as f32) * (0.6 + 0.4 * fbm(x, y, s + 5));
            let damp = rise * damp_k;
            let mold = ss(mold_thr, mold_thr + 0.1, fbm(x, y, s + 6)) * rise * mold_k;
            let dx = x as f32 - blot_x;
            let dy = y as f32 - blot_y;
            let big = ss(0.7, 0.85, fbm(x, y, s + 9)) * big_k * (1.0 - ((dx * dx + dy * dy).sqrt() / (SIZE as f32 * 0.5)).min(1.0));
            let seam = if x % (SIZE / 2) == 0 { 0.94 } else { 1.0 };
            let yb = SIZE - 1 - y;
            let baseline = if (6..9).contains(&yb) { 0.72 } else { 1.0 };
            let k = stripe * (1.0 - damp - big) * seam * baseline * ao(x, y);
            px(
                &mut b,
                x,
                y,
                [(base[0] + grain) * k, (base[1] + grain) * k - 10.0 * mold, (base[2] + grain) * k - 18.0 * damp - 30.0 * mold],
            );
        }
    }
    smudge(&mut b, SIZE / 3 + (v as i32 * 7) % 9, SIZE / 2, SIZE / 14, 0.9 - 0.03 * g);
    switch_grime(&mut b, v);
    b
}

// 물 자국 링: 반지름에 노이즈, 불완전한 호(일부 각도만), 바깥 가장자리가 진하고 안쪽은 번진다.
pub fn wall_ring(v: u32, age: usize) -> Buf {
    let s = 1100 + v * 31;
    let g = age_f(age);
    let mut b = new_buf();
    let cx = SIZE as f32 * (0.3 + 0.4 * hh(2, v as i32, s));
    let cy = SIZE as f32 * (0.35 + 0.3 * hh(4, v as i32, s));
    let r = SIZE as f32 * (0.18 + 0.06 * hh(6, v as i32, s));
    let start = hh(7, v as i32, s) * TAU;
    let sweep = TAU * (0.5 + 0.3 * hh(8, v as i32, s));
    for y in 0..SIZE {
        for x in 0..SIZE {
            let stripe = 1.0 + 0.008 * (TAU * x as f32 / 16.0).cos();
            let grain = (fbm(x, y, s + 1) - 0.5) * 10.0;
            let fx = x as f32 - cx;
            let fy = y as f32 - cy;
            let d = (fx * fx + fy * fy).sqrt();
            let rel = (fy.atan2(fx) - start).rem_euclid(TAU);
            let arc = ss(0.0, 0.4, rel) * ss(sweep, sweep - 0.4, rel);
            let rn = r + (fbm(x, y, s + 9) - 0.5) * r * 0.5;
            let t = d - rn;
            let outer = ss(0.3, 1.6, t) * (1.0 - ss(1.6, 3.5, t));
            let inner = ss(0.0, -r * 0.7, t) * (0.5 + 0.5 * fbm(x, y, s + 4));
            let dark = arc * (outer * (0.18 + 0.08 * g) + inner * 0.05);
            let seam = if x % (SIZE / 2) == 0 { 0.95 } else { 1.0 };
            let k = stripe * (1.0 - dark) * seam * ao(x, y);
            px(&mut b, x, y, [(218.0 + grain) * k, (206.0 + grain) * k - 3.0, (176.0 + grain) * k - 8.0]);
        }
    }
    switch_grime(&mut b, v);
    b
}

// 벗겨진 페인트: 회녹색 페인트 아래로 회색 회반죽이 드러난 조각. age가 클수록 면적이 넓다(1호는 거의 없다).
pub fn wall_peel(v: u32, age: usize) -> Buf {
    let s = 1200 + v * 13;
    let g = age_f(age);
    let thr = 0.92 - 0.09 * g;
    let mut b = new_buf();
    for y in 0..SIZE {
        for x in 0..SIZE {
            let grain = (fbm(x, y, s + 1) - 0.5) * 12.0;
            let f = fbm(x, y, s + 3);
            let under = f > thr;
            let edge = (f - thr).abs() < 0.012;
            let c = if under {
                [150.0 + grain * 0.8, 138.0 + grain * 0.8, 122.0 + grain * 0.8]
            } else {
                [172.0 + grain, 178.0 + grain, 164.0 + grain]
            };
            let k = (if edge { 0.7 } else { 1.0 }) * (if hh(x, y, s + 8) > 0.993 { 0.8 } else { 1.0 }) * ao(x, y);
            px(&mut b, x, y, [c[0] * k, c[1] * k, c[2] * k]);
        }
    }
    switch_grime(&mut b, v);
    b
}

// 합판 마루: 가로 널 줄마다 색이 다르고 결이 있다. 가운데 닳은 길, 얼룩
pub fn floor_plank(v: u32) -> Buf {
    let s = 500 + v * 19;
    let mut b = new_buf();
    let ph = SIZE / 8;
    for y in 0..SIZE {
        let row = y / ph;
        let tint = (hh(0, row, s) - 0.5) * 14.0;
        for x in 0..SIZE {
            let gr = (hh(x / 6, y, s + 1) - 0.5) * 14.0 + tint;
            let seam = if y % ph == 0 { 0.6 } else { 1.0 };
            let dirty = ss(0.6, 0.8, fbm(x, y, s + 5)) * 0.2;
            let wear = (1.0 - ss(0.0, 0.1, (x as f32 / SIZE as f32 - 0.5).abs())) * 0.12;
            let k = seam * (1.0 - dirty) * (1.0 + wear);
            px(&mut b, x, y, [(176.0 + gr) * k, (136.0 + gr) * k, (86.0 + gr * 0.6) * k]);
        }
    }
    b
}

// 장판: 타일 이음매(이중 줄), 타일마다 색 차이, 닳은 길, 긁힘, 손때 얼룩
pub fn floor_vinyl(v: u32) -> Buf {
    let s = 700 + v * 23;
    let mut b = new_buf();
    let t = SIZE / 4;
    for y in 0..SIZE {
        for x in 0..SIZE {
            let tile = 1.0 + (hh(x / t, y / t, s) - 0.5) * 0.12;
            let seam = if x % t == 0 || y % t == 0 {
                0.6
            } else if x % t == 1 || y % t == 1 {
                0.85
            } else {
                1.0
            };
            let n = (fbm(x, y, s + 3) - 0.5) * 12.0;
            let dirty = ss(0.6, 0.8, fbm(x, y, s + 6)) * 0.22;
            let path = (1.0 - ss(0.0, 0.12, (x as f32 / SIZE as f32 - 0.5).abs())) * 0.18;
            let scuff = if hh(x, y, s + 8) > 0.994 { 1.35 } else { 1.0 };
            let k = tile * seam * (1.0 - dirty) * (1.0 + path) * scuff;
            px(&mut b, x, y, [(78.0 + n) * k, (146.0 + n) * k, (104.0 + n) * k]);
        }
    }
    b
}

// 콘크리트: 거푸집 이음매, 나사 구멍, 기공, 균열(v가 클수록 많다), 얼룩
pub fn hall_formwork(v: u32) -> Buf {
    let s = 900 + v * 29;
    let mut b = new_buf();
    let q = SIZE / 4;
    let crack_t = if v == 2 { 0.012 } else { 0.007 };
    for y in 0..SIZE {
        for x in 0..SIZE {
            let n = (fbm(x, y, s) - 0.5) * 24.0;
            let seam = if x % (SIZE / 2) == 0 || y % q == 0 { 0.78 } else { 1.0 };
            let tie = if x % q == q / 2 && y % q == q / 2 { 0.5 } else { 1.0 };
            let pore = if hh(x, y, s + 2) > 0.99 { 0.72 } else { 1.0 };
            let ridge = (fbm(x, y, s + 43) - 0.5).abs();
            let crack = if ridge < crack_t { 0.55 } else { 1.0 };
            let stain = 1.0 - 0.12 * ss(0.6, 0.8, fbm(x, y, s + 8));
            let g = (146.0 + n) * seam * tie * pore * crack * stain;
            px(&mut b, x, y, [g, g * 0.99, g * 0.96]);
        }
    }
    b
}

// 천장 마감재와 누수 얼룩: 갈색 테두리 띠와 안쪽 번짐, 등 자국
pub fn ceiling_leak() -> Buf {
    let s = 1300;
    let mut b = new_buf();
    let cx = SIZE as f32 * 0.62;
    let cy = SIZE as f32 * 0.4;
    let r = SIZE as f32 * 0.22;
    for y in 0..SIZE {
        for x in 0..SIZE {
            let n = (fbm(x, y, s) - 0.5) * 10.0;
            let speck = if hh(x, y, s + 2) > 0.996 { 0.7 } else { 1.0 };
            let fx = x as f32 - cx;
            let fy = y as f32 - cy;
            let d = (fx * fx + fy * fy).sqrt();
            let lamp = if (d - SIZE as f32 * 0.12).abs() < 1.5 { 0.93 } else { 1.0 };
            let ring = if (d - r).abs() < 2.2 { 0.45 } else { 0.0 };
            let fill = 0.14 * ss(r, r * 0.4, d);
            let c = mix3([200.0 + n, 198.0 + n, 188.0 + n], [150.0, 118.0, 72.0], (ring + fill).min(0.8));
            let k = speck * lamp;
            px(&mut b, x, y, [c[0] * k, c[1] * k, c[2] * k]);
        }
    }
    b
}

// 문: 가로 결, 패널 선, 손잡이, 손잡이 둘레와 아래쪽의 손때
pub fn door_grain() -> Buf {
    let s = 1500;
    let mut b = new_buf();
    let k2 = SIZE as f32 / 64.0;
    let (hx, hy) = (SIZE * 3 / 4, SIZE / 2);
    let fr = SIZE / 16;
    for y in 0..SIZE {
        for x in 0..SIZE {
            let row = (hh(0, y, s) - 0.5) * 18.0 + (hh(x / 16, y, s + 1) - 0.5) * 6.0;
            let knot = (fbm(x, y, s + 3) - 0.5) * 20.0;
            let frame = if x < fr || x >= SIZE - fr || y < fr || y >= SIZE - fr { 0.72 } else { 1.0 };
            let (lo, hi) = (SIZE / 6, SIZE - SIZE / 6);
            let inner = (lo..=hi).contains(&x) && (lo..=hi).contains(&y);
            let line = inner && (x == lo || x == hi || y == lo || y == hi);
            let mut k = frame * if line { 0.8 } else { 1.0 };
            let dx = (x - hx) as f32;
            let dy = (y - hy) as f32;
            let dh = (dx * dx + dy * dy).sqrt();
            let near = ss(SIZE as f32 * 0.4, 0.0, dh);
            let grime = ss(0.55, 0.8, fbm(x, y, s + 5)) * (0.3 + 0.7 * near) * 0.3;
            k *= 1.0 - grime;
            let base = [150.0 + row + knot, 96.0 + row * 0.6 + knot * 0.6, 58.0 + row * 0.4 + knot * 0.4];
            let out = if dh < 2.5 * k2 {
                mix3(base, [170.0, 142.0, 70.0], 0.5)
            } else if dh < 4.5 * k2 {
                mix3(base, [60.0, 44.0, 36.0], 0.5)
            } else {
                base
            };
            px(&mut b, x, y, [out[0] * k, out[1] * k, out[2] * k]);
        }
    }
    b
}

// 벽 변주: 집 번호 1~5 각각에 벽지 4가지(습기, 습기2, 물 자국 링, 벗겨짐). 모두 20장.
pub fn walls() -> Vec<Buf> {
    let mut out = Vec::new();
    for a in 1..=5 {
        out.push(wall_damp(0, a));
        out.push(wall_damp(1, a));
        out.push(wall_ring(0, a));
        out.push(wall_peel(0, a));
    }
    out
}

pub fn floors() -> Vec<Buf> {
    vec![floor_plank(0), floor_plank(1), floor_vinyl(0)]
}

pub fn halls() -> Vec<Buf> {
    vec![hall_formwork(0), hall_formwork(1), hall_formwork(2)]
}

// 칸 좌표로 변주 번호를 고른다(0..n). 같은 칸은 늘 같은 번호다.
pub fn pick(cx: usize, cy: usize, salt: u32, n: usize) -> usize {
    if n == 0 {
        return 0;
    }
    let f = hh(cx as i32, cy as i32, salt);
    ((f * n as f32) as usize).min(n - 1)
}

// 집 번호로 낡음 단계(1~5)를 고른다. 집이 아닌 칸(복도 쪽)은 3단계.
pub fn age_of(house: Option<usize>) -> usize {
    match house {
        Some(h) => h.clamp(1, 5),
        None => 3,
    }
}

// 벽 모델 번호: 낡음 단계 묶음(4장) 안에서 칸 해시로 한 장을 고른다.
pub fn wall_index(cx: usize, cy: usize, age: usize, n: usize) -> usize {
    if n == 0 {
        return 0;
    }
    let base = (age.clamp(1, 5) - 1) * 4;
    (base + pick(cx, cy, 7, 4)).min(n - 1)
}

// 버퍼를 raylib 이미지로 옮긴다.
pub fn to_image(b: &Buf) -> Image {
    let mut img = Image::gen_image_color(SIZE, SIZE, Color::BLACK);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let p = b[(y * SIZE + x) as usize];
            img.draw_pixel(x, y, Color::new(p[0], p[1], p[2], p[3]));
        }
    }
    img
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_are_full() {
        let n = (crate::textures::SIZE * crate::textures::SIZE) as usize;
        assert_eq!(walls().len(), 20);
        for b in walls().iter().chain(floors().iter()).chain(halls().iter()) {
            assert_eq!(b.len(), n);
        }
        assert_eq!(door_grain().len(), n);
        assert_eq!(ceiling_leak().len(), n);
    }

    #[test]
    fn output_is_deterministic() {
        assert!(wall_damp(1, 3) == wall_damp(1, 3));
        assert!(wall_ring(0, 2) == wall_ring(0, 2));
        assert!(floor_plank(0) == floor_plank(0));
        assert!(hall_formwork(2) == hall_formwork(2));
        assert!(ceiling_leak() == ceiling_leak());
    }

    #[test]
    fn variants_and_ages_differ() {
        assert!(wall_damp(0, 2) != wall_damp(1, 2));
        assert!(wall_damp(0, 1) != wall_damp(0, 5));
        assert!(hall_formwork(0) != hall_formwork(2));
    }

    #[test]
    fn older_is_darker() {
        let sum = |b: &Buf| b.iter().map(|p| p[0] as u32 + p[1] as u32 + p[2] as u32).sum::<u32>();
        assert!(sum(&wall_damp(0, 5)) < sum(&wall_damp(0, 1)));
    }

    #[test]
    fn all_opaque() {
        assert!(walls().iter().all(|b| b.iter().all(|p| p[3] == 255)));
        assert!(floors().iter().all(|b| b.iter().all(|p| p[3] == 255)));
    }

    #[test]
    fn pick_and_index_stay_in_range() {
        for cx in 0..20 {
            for cy in 0..5 {
                assert!(pick(cx, cy, 7, 4) < 4);
                assert_eq!(pick(cx, cy, 7, 4), pick(cx, cy, 7, 4));
                assert!(wall_index(cx, cy, 5, 20) < 20);
                assert!(wall_index(cx, cy, 1, 20) < 4);
            }
        }
        assert_eq!(pick(1, 1, 3, 0), 0);
        assert_eq!(age_of(Some(9)), 5);
        assert_eq!(age_of(None), 3);
    }
}
