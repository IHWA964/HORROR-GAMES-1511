// 절차적 텍스처. 파일 없이 64x64 그림을 CPU 노이즈로 만들어 GPU 텍스처로 올리고, 단위 큐브 모델 면에 입힌다.
// 상태: 컴파일 확인 안 됨(이 환경에는 cargo가 없다). API 근거는 보고서의 확인 표.
//
// 소유 규칙 (이전 패치의 mem::forget을 없앤 방식):
// - Model은 메시와 머티리얼 배열을 쥔다. Drop은 UnloadModel이고, 텍스처 핸들은 건드리지 않는다.
// - 모델용 Texture2D는 Assets.keep, 1호 지면은 Assets.local_news가 소유한다. Drop은 UnloadTexture다.
// - 그래서 Assets가 살아 있는 동안만 그리고, Assets를 버리면 텍스처와 모델이 각각 한 번씩 해제된다.
// - forget이 없으므로 누수도, 이중 해제도 없다. 텍스처를 먼저 버리는 일이 없도록 keep은 Assets 안에만 둔다.
//
// 칸 크기: 한 칸 2m. 단위 큐브의 각 면은 UV 0~1 전체를 쓰므로 바닥과 천장(2m x 2m)은 텍스처 한 장이 한 칸에 맞는다.
// 벽(2m 가로, 2.6m 세로)은 세로로 1.3배 늘어난다(기본값, 보고서 참조).
use std::f32::consts::TAU;
use crate::tex_extra;
use crate::photo_tex;
use crate::map;

use raylib::consts::{MaterialMapIndex, TextureFilter};
use raylib::prelude::*;

pub const SIZE: i32 = 128; // 텍스처 한 변(픽셀). 한 면에 한 번 펼쳐진다.

// 색조 배수(R, G, B). [1,1,1]이면 원래 색. 방마다 색을 다르게 하려면 Hue를 바꿔 Assets를 만든다.
pub type Hue = [f32; 3];
pub const HUE_NONE: Hue = [1.0, 1.0, 1.0];

// 텍스처가 입혀진 큐브 모델 모음. 단위 큐브(1x1x1)를 쓰고, 그릴 때 크기만 늘린다.
pub struct Assets {
    pub wall_v: Vec<Model>, // v11_tex: 벽 변주(칸 해시로 고른다)
    pub floor_v: Vec<Model>, // v11_tex: 방 바닥 변주
    pub hall_v: Vec<Model>, // v11_tex: 복도 바닥 변주
    pub door: Model,    // 나무 문
    pub ceiling: Model, // 천장
    pub paper: Model,   // 신문지(물 컵 밑)
    pub local_news: Option<Texture2D>, // 1호 인쇄면. 준비에 실패하면 공용 신문 모델을 쓴다.
    pub upholstery: Option<Model>,
    pub mold: Model,    // 곰팡이 알파(decor.rs가 쓸 때 알파 혼합을 켜야 한다)
    pub photo: Option<photo_tex::Photo>, // v13_assets: 사진 텍스처(없으면 절차적)
    keep: Vec<Texture2D>, // 모델이 가리키는 텍스처의 주인. 이 벡터가 살아 있어야 그릴 수 있다.
}

impl Assets {
    // 실패하면 Err. 호출하는 쪽(main.rs)은 None으로 두고 단색 큐브로 그린다.
    pub fn new(rl: &mut RaylibHandle, thread: &RaylibThread, retro: bool) -> Result<Assets, String> {
        let f = filter_for(retro);
        let mut keep: Vec<Texture2D> = Vec::with_capacity(7);
        let mut wall_v = Vec::new();
        for b in tex_extra::walls() {
            wall_v.push(put_on_cube(rl, thread, tex_extra::to_image(&b), f, &mut keep)?);
        }
        let mut floor_v = Vec::new();
        for b in tex_extra::floors() {
            floor_v.push(put_on_cube(rl, thread, tex_extra::to_image(&b), f, &mut keep)?);
        }
        let mut hall_v = Vec::new();
        for b in tex_extra::halls() {
            hall_v.push(put_on_cube(rl, thread, tex_extra::to_image(&b), f, &mut keep)?);
        }
        let door = put_on_cube(rl, thread, tex_extra::to_image(&tex_extra::door_grain()), f, &mut keep)?;
        let ceiling = put_on_cube(rl, thread, tex_extra::to_image(&tex_extra::ceiling_leak()), f, &mut keep)?;
        let paper = put_on_cube(rl, thread, img_newspaper(HUE_NONE), f, &mut keep)?;
        let local_news = crate::render_cup::load_local_news(rl, thread);
        let upholstery = Image::load_image("assets/textures/Fabric045_color.png").ok()
            .and_then(|img| put_on_cube(rl, thread, img, f, &mut keep).ok());
        let mold = put_on_cube(rl, thread, img_mold(), f, &mut keep)?;
        let photo = photo_tex::load(rl, thread);
        Ok(Assets { wall_v, floor_v, hall_v, door, ceiling, paper, local_news, upholstery, mold, keep, photo })
    }

    // v11_tex: 칸 좌표 해시로 변주를 고른다(같은 칸은 늘 같다).
    pub fn wall_at(&self, cx: usize, cy: usize) -> &Model {
        if let Some(m) = self.photo.as_ref().and_then(|p| p.wall_at(cx, cy, tex_extra::age_of(map::house_at(cx, cy)))) {
            return m;
        }
        &self.wall_v[tex_extra::wall_index(cx, cy, tex_extra::age_of(map::house_at(cx, cy)), self.wall_v.len())]
    }
    pub fn floor_at(&self, cx: usize, cy: usize) -> &Model {
        if let Some(m) = self.photo.as_ref().and_then(|p| p.floor_at(cx, cy, tex_extra::age_of(map::house_at(cx, cy)))) {
            return m;
        }
        &self.floor_v[tex_extra::pick(cx, cy, 11, self.floor_v.len())]
    }
    pub fn hall_at(&self, cx: usize, cy: usize) -> &Model {
        if let Some(m) = self.photo.as_ref().and_then(|p| p.hall_at(cx, cy, tex_extra::age_of(map::house_at(cx, cy)))) {
            return m;
        }
        &self.hall_v[tex_extra::pick(cx, cy, 13, self.hall_v.len())]
    }

    // v13: 모든 모델의 머티리얼에 라이팅 셰이더를 붙인다(매 프레임 draw 직전에 render.rs 가 부른다).
    pub fn bind_lit(&self, sh: &Shader) {
        for m in self.wall_v.iter().chain(self.floor_v.iter()).chain(self.hall_v.iter()) {
            crate::lit::bind_model(m, sh);
        }
        for m in [&self.door, &self.ceiling, &self.paper, &self.mold] {
            crate::lit::bind_model(m, sh);
        }
        if let Some(upholstery) = &self.upholstery {
            crate::lit::bind_model(upholstery, sh);
        }
        if let Some(photo) = &self.photo {
            photo.bind_lit(sh);
        }
    }
    // Assets가 직접 소유하는 텍스처 개수(진단용).
    #[allow(dead_code)]
    pub fn texture_count(&self) -> usize {
        self.keep.len() + usize::from(self.local_news.is_some())
    }
}

// 레트로(저해상도)면 최근접(POINT), 아니면 바이리니어.
pub fn filter_for(retro: bool) -> TextureFilter {
    if retro {
        TextureFilter::TEXTURE_FILTER_POINT
    } else {
        TextureFilter::TEXTURE_FILTER_BILINEAR
    }
}

// 텍스처를 올리고 단위 큐브 모델의 첫 머티리얼 알베도 칸에 붙인다.
// 텍스처 주인은 keep이다. 모델은 메시 소유권만 가진다.
fn put_on_cube(
    rl: &mut RaylibHandle,
    thread: &RaylibThread,
    img: Image,
    filter: TextureFilter,
    keep: &mut Vec<Texture2D>,
) -> Result<Model, String> {
    let tex = rl
        .load_texture_from_image(thread, &img)
        .map_err(|e| format!("텍스처 올리기 실패: {e:?}"))?;
    tex.set_texture_filter(thread, filter);
    let mesh = Mesh::gen_mesh_cube(thread, 1.0, 1.0, 1.0);
    // 안전: make_weak은 unsafe다. 메시 소유권을 모델로 넘기고, 모델이 UnloadModel로 메시를 해제한다.
    // 넘긴 뒤 mesh 변수는 더 쓰지 않는다(make_weak이 값을 소비한다).
    let weak_mesh = unsafe { mesh.make_weak() };
    let mut model = rl
        .load_model_from_mesh(thread, weak_mesh)
        .map_err(|e| format!("모델 만들기 실패: {e:?}"))?;
    // materials_mut()은 WeakMaterial 슬라이스를 준다. 0번 머티리얼의 알베도 칸에 텍스처 핸들을 넣는다.
    model.materials_mut()[0].set_material_texture(MaterialMapIndex::MATERIAL_MAP_ALBEDO, &tex);
    crate::lit::apply_material(&mut model, rl, thread); // v13_lightshader: 모델 머티리얼에 라이팅 셰이더
    keep.push(tex); // 텍스처는 keep이 쥔다. 여기서 해제하지 않는다.
    Ok(model)
}

// ---------- 픽셀 도우미 ----------

fn new_img() -> Image {
    Image::gen_image_color(SIZE, SIZE, Color::BLACK)
}

// 색조를 곱한 뒤 한 픽셀을 찍는다. rgb는 0~255 범위의 실수.
fn put(img: &mut Image, x: i32, y: i32, rgb: [f32; 3], a: f32, hue: Hue) {
    let r = rgb[0] * hue[0];
    let g = rgb[1] * hue[1];
    let b = rgb[2] * hue[2];
    img.draw_pixel(x, y, Color::new(c8(r), c8(g), c8(b), c8(a)));
}

fn c8(v: f32) -> u8 {
    v.clamp(0.0, 255.0) as u8
}

// ---------- 잡음 (CPU, 결정적, 가장자리가 이어짐) ----------

// 정수 격자 해시 (0~1)
fn hash(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x27d4_eb2d)
        ^ (y as u32).wrapping_mul(0x1656_67b1)
        ^ seed.wrapping_mul(0x9e37_79b9);
    h ^= h >> 15;
    h = h.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    (h & 0xffff) as f32 / 65535.0
}

fn wrap(i: i32, n: i32) -> i32 {
    ((i % n) + n) % n
}

fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

// e0에서 0, e1에서 1. e0 > e1이면 뒤집힌 방향이다(가장자리 그림자에 쓴다).
fn smooth_step(e0: f32, e1: f32, x: f32) -> f32 {
    smooth(((x - e0) / (e1 - e0)).clamp(0.0, 1.0))
}

// cells 칸짜리 값 잡음(0~1). 격자를 감싸서 텍스처 가장자리가 이어진다.
fn noise(px: i32, py: i32, cells: i32, seed: u32) -> f32 {
    let x = px as f32 / SIZE as f32 * cells as f32;
    let y = py as f32 / SIZE as f32 * cells as f32;
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (smooth(x - x0), smooth(y - y0));
    let (xi, yi) = (x0 as i32, y0 as i32);
    let a = hash(wrap(xi, cells), wrap(yi, cells), seed);
    let b = hash(wrap(xi + 1, cells), wrap(yi, cells), seed);
    let c = hash(wrap(xi, cells), wrap(yi + 1, cells), seed);
    let d = hash(wrap(xi + 1, cells), wrap(yi + 1, cells), seed);
    let top = a + (b - a) * fx;
    let bot = c + (d - c) * fx;
    top + (bot - top) * fy
}

// 세 주파수를 섞은 잡음(0~1 근처, 가운데 0.5)
fn fbm(px: i32, py: i32, seed: u32) -> f32 {
    0.5 * noise(px, py, 4, seed) + 0.3 * noise(px, py, 8, seed + 101) + 0.2 * noise(px, py, 16, seed + 202)
}

// 가장자리까지의 거리(픽셀). 가장자리 그림자에 쓴다.
fn edge_dist(x: i32, y: i32) -> f32 {
    let dx = x.min(SIZE - 1 - x);
    let dy = y.min(SIZE - 1 - y);
    dx.min(dy) as f32
}

// ---------- 텍스처 그림 (hue는 방별 색조, HUE_NONE이면 원래 색) ----------

// 벽지: 은은한 세로 무늬(가로 주기 8픽셀), 누런 얼룩, 가장자리 그림자(모서리 쪽이 어둡다)
#[allow(dead_code)] // v11_tex: 벽은 tex_extra 변주를 쓴다
fn img_wallpaper(hue: Hue) -> Image {
    let mut img = new_img();
    for y in 0..SIZE {
        for x in 0..SIZE {
            let stripe = 1.0 + 0.035 * (TAU * x as f32 / 8.0).cos();
            let grain = (fbm(x, y, 1) - 0.5) * 14.0;
            let stain = smooth_step(0.58, 0.78, fbm(x, y, 9));
            // 가장자리 3픽셀 안쪽까지 살짝 어둡다(모서리 그림자)
            let corner = 1.0 - 0.14 * smooth_step(4.0, 0.0, edge_dist(x, y));
            let k = stripe * (1.0 - 0.16 * stain) * corner;
            put(
                &mut img,
                x,
                y,
                [(226.0 + grain) * k, (214.0 + grain) * k - 4.0 * stain, (192.0 + grain) * k - 14.0 * stain],
                255.0,
                hue,
            );
        }
    }
    img
}

// 장판 바닥: 32픽셀 타일 격자, 타일마다 색이 조금 다르고 틈은 어둡다, 마모 흔적(밝은 긁힘 띠)
#[allow(dead_code)] // v11_tex: 바닥은 tex_extra 변주를 쓴다
fn img_floor_tiles(hue: Hue) -> Image {
    let mut img = new_img();
    for y in 0..SIZE {
        for x in 0..SIZE {
            let tile = 1.0 + (hash(x / 32, y / 32, 21) - 0.5) * 0.12;
            let edge = if x % 32 == 0 || y % 32 == 0 { 0.62 } else { 1.0 };
            let n = (fbm(x, y, 31) - 0.5) * 16.0;
            // 마모: 한 줄기의 밝고 얇은 띠(발이 많이 닿은 자리)
            let wear = smooth_step(0.56, 0.66, fbm(x, y, 34)) * 0.08;
            let k = tile * edge * (1.0 + wear);
            put(&mut img, x, y, [(76.0 + n) * k, (148.0 + n) * k, (106.0 + n) * k], 255.0, hue);
        }
    }
    img
}

// 복도 콘크리트: 회색 판, 판 사이 줄, 작은 얼룩 점, 가는 균열
#[allow(dead_code)] // v11_tex: 복도 바닥은 tex_extra 변주를 쓴다
fn img_hall_floor(hue: Hue) -> Image {
    let mut img = new_img();
    for y in 0..SIZE {
        for x in 0..SIZE {
            let slab = if x % 32 == 0 || y % 32 == 0 { 0.7 } else { 1.0 };
            let n = (fbm(x, y, 41) - 0.5) * 26.0;
            let speck = if hash(x, y, 42) > 0.985 { 0.72 } else { 1.0 };
            // 균열: 잡음 등고선이 0.5 근처를 지나는 얇은 선만 어둡게 한다
            let ridge = (fbm(x, y, 43) - 0.5).abs();
            let crack = if ridge < 0.010 { 0.6 } else { 1.0 };
            let g = (146.0 + n) * slab * speck * crack;
            put(&mut img, x, y, [g, g * 0.99, g * 0.96], 255.0, hue);
        }
    }
    img
}

// 나무 문: 세로 결(열마다 다름), 테두리, 패널 선, 손잡이 자리(밝은 금속 원과 어두운 받침)
#[allow(dead_code)] // v11_tex: 문은 tex_extra::door_grain을 쓴다
fn img_wood_door(hue: Hue) -> Image {
    let mut img = new_img();
    for y in 0..SIZE {
        for x in 0..SIZE {
            let col = (hash(x, 0, 51) - 0.5) * 18.0;
            let knot = (fbm(x, y, 53) - 0.5) * 22.0;
            let frame = if x < 4 || x >= SIZE - 4 || y < 4 || y >= SIZE - 4 { 0.72 } else { 1.0 };
            let inner = (10..=53).contains(&x) && (10..=53).contains(&y);
            let line = inner && (x == 10 || x == 53 || y == 10 || y == 53);
            let k = frame * if line { 0.8 } else { 1.0 };
            // 손잡이: 오른쪽 가운데 쪽(x 44~50, y 29~35)
            let dx = (x - 46) as f32;
            let dy = (y - 32) as f32;
            let d = (dx * dx + dy * dy).sqrt();
            let (rgb, extra) = if d < 2.5 {
                ([170.0, 142.0, 70.0], 1.0) // 금속 손잡이 알맹이
            } else if d < 4.5 {
                ([60.0, 44.0, 36.0], 1.0) // 어두운 받침 자리
            } else {
                ([0.0, 0.0, 0.0], 0.0)
            };
            let base = [
                (150.0 + col + knot) * k,
                (96.0 + col * 0.6 + knot * 0.6) * k,
                (58.0 + col * 0.4 + knot * 0.4) * k,
            ];
            let out = if extra > 0.0 {
                [(base[0] + rgb[0]) * 0.5, (base[1] + rgb[1]) * 0.5, (base[2] + rgb[2]) * 0.5]
            } else {
                base
            };
            put(&mut img, x, y, out, 255.0, hue);
        }
    }
    img
}

// 천장: 흐린 흰색, 물 얼룩 자국, 작은 점, 등 자국(가운데 어두운 원형 띠)
#[allow(dead_code)] // v11_tex: 천장은 tex_extra::ceiling_leak을 쓴다
fn img_ceiling(hue: Hue) -> Image {
    let mut img = new_img();
    for y in 0..SIZE {
        for x in 0..SIZE {
            let n = (fbm(x, y, 61) - 0.5) * 10.0;
            let stain = smooth_step(0.7, 0.85, fbm(x, y, 63));
            let speck = if hash(x, y, 62) > 0.996 { 0.7 } else { 1.0 };
            // 등 자국: 가운데(32,32) 둘레 반지름 12~14픽셀의 얇은 어두운 띠
            let dx = (x - 32) as f32;
            let dy = (y - 32) as f32;
            let d = (dx * dx + dy * dy).sqrt();
            let lamp = if (11.5..14.0).contains(&d) { 0.93 } else { 1.0 };
            let v = (206.0 + n) * (1.0 - 0.08 * stain) * speck * lamp;
            put(&mut img, x, y, [v, v * 0.98, v * 0.94], 255.0, hue);
        }
    }
    img
}

// 신문지: 누런 종이, 4픽셀 간격의 줄마다 글자 비슷한 잉크 칸, 가운데 접힌 선
fn img_newspaper(hue: Hue) -> Image {
    let mut img = new_img();
    for y in 0..SIZE {
        for x in 0..SIZE {
            let fiber = (fbm(x, y, 71) - 0.5) * 10.0 + (hash(x, y, 73) - 0.5) * 7.0;
            let fold = smooth_step(3.0, 0.0, (x - 73).abs() as f32) * 13.0;
            let edge = 9.0 * smooth_step(3.0, 0.0, edge_dist(x, y));
            let column = (x - 7).div_euclid(39);
            let pos = (x - 7).rem_euclid(39);
            let inside = (7..121).contains(&x);
            let masthead = (9..18).contains(&y) && (9..83).contains(&x)
                && x % 7 < 5 && (y % 5 < 2 || x % 7 == 0);
            let rule = inside && y == 23;
            let headline = inside && (29..34).contains(&y) && pos < 34
                && (y % 4 < 2 || pos % 6 < 2);
            let photo = (9..44).contains(&x) && (42..69).contains(&y);
            let line_end = 35 - (hash(column, y / 4, 76) * 13.0) as i32;
            let body = inside && (40..120).contains(&y) && pos < line_end && y % 4 < 2
                && hash((pos + y % 4) / 2, y / 4, 72) > 0.25;
            let ink = if masthead || rule || headline {
                104.0
            } else if photo {
                50.0 + 45.0 * noise(x, y, 9, 77) + 15.0 * ((x + y) % 2) as f32
            } else if body {
                69.0
            } else {
                0.0
            };
            let v = fiber - fold - edge - ink;
            put(&mut img, x, y, [196.0 + v, 190.0 + v, 176.0 + v], 255.0, hue);
        }
    }
    img
}

// 곰팡이 얼룩: 알파가 있는 텍스처. 얼룩 바깥은 완전히 투명하다. 색조는 쓰지 않는다.
fn img_mold() -> Image {
    let mut img = Image::gen_image_color(SIZE, SIZE, Color::new(0, 0, 0, 0));
    for y in 0..SIZE {
        for x in 0..SIZE {
            let a = smooth_step(0.52, 0.68, fbm(x, y, 81));
            let n = (fbm(x, y, 82) - 0.5) * 20.0;
            put(&mut img, x, y, [70.0 + n, 80.0 + n, 58.0 + n], a * 210.0, HUE_NONE);
        }
    }
    img
}
