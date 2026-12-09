#![allow(dead_code)]
// v13_assets: CC0 사진(ambientCG)을 런타임에 로파이 텍스처로 바꾼다.
// 순서: 원본 JPG 로드 -> 96px 최근접 축소 -> 대비/어둡기(낡음 단계가 높을수록 더 어둡고 탁하게)
//       -> 휘도 5단계 양자화 + 4x4 베이어 디더 -> 낡음별 5색 팔레트(높을수록 녹/청 틴트)
//       -> 최근접 필터, 반복 래핑, 밉맵 없음.
// 낡음 단계 1~5마다 따로 만들어 두고, 접근할 때 집 번호로 고른다. 파일이 없으면 None(절차적 폴백).
// 상태: 컴파일 확인 안 됨(이 환경에는 cargo가 없다). API 근거: raylib-rs v6.0.0 core/texture.rs
//   (Image::load_image, resize_nn, get_color, draw_pixel, load_texture_from_image, set_texture_filter, set_texture_wrap).
use crate::tex_extra;

use raylib::consts::{MaterialMapIndex, TextureFilter, TextureWrap};
use raylib::prelude::*;

const MAP: &str = include_str!("../data/textures.txt");
const DIR: &str = "assets/textures/";
const RES: i32 = 96; // 축소 해상도(64~128 범위)
const LEVELS: usize = 5; // 팔레트 색 수
const AGES: usize = 5; // 낡음 단계 수(tex_extra::age_of 는 1~5)

// 4x4 베이어 디더 행렬(0~1).
const BAYER: [f32; 16] = [
    0.0 / 16.0, 8.0 / 16.0, 2.0 / 16.0, 10.0 / 16.0,
    12.0 / 16.0, 4.0 / 16.0, 14.0 / 16.0, 6.0 / 16.0,
    3.0 / 16.0, 11.0 / 16.0, 1.0 / 16.0, 9.0 / 16.0,
    15.0 / 16.0, 7.0 / 16.0, 13.0 / 16.0, 5.0 / 16.0,
];

// 변주마다 낡음 단계 5개짜리 모델 묶음. 바깥 Vec는 변주, 안쪽은 age-1 로 찾는다.
pub struct Photo {
    wall: Vec<Vec<Model>>,
    floor: Vec<Vec<Model>>,
    hall: Vec<Vec<Model>>,
    keep: Vec<Texture2D>,
}

// 파일을 읽어 낡음 단계별 로파이 텍스처와 모델을 만든다.
pub fn load(rl: &mut RaylibHandle, thread: &RaylibThread) -> Option<Photo> {
    let mut p = Photo { wall: Vec::new(), floor: Vec::new(), hall: Vec::new(), keep: Vec::new() };
    for line in MAP.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut it = line.split_whitespace();
        let (Some(name), Some(kind)) = (it.next(), it.next()) else {
            continue;
        };
        if kind != "wall" && kind != "floor" && kind != "hall" {
            continue;
        }
        let path = format!("{DIR}{name}_color.png");
        let mut models: Vec<Model> = Vec::with_capacity(AGES);
        let mut texes: Vec<Texture2D> = Vec::with_capacity(AGES);
        for age in 1..=AGES {
            let Some(tex) = make_tex(rl, thread, &path, age) else {
                break;
            };
            let Ok(model) = cube_with(rl, thread, &tex) else {
                break;
            };
            models.push(model);
            texes.push(tex);
        }
        if models.len() != AGES {
            continue; // 한 단계라도 실패한 변주는 버린다(모델과 텍스처는 여기서 함께 버려진다).
        }
        p.keep.extend(texes);
        match kind {
            "wall" => p.wall.push(models),
            "floor" => p.floor.push(models),
            _ => p.hall.push(models),
        }
    }
    if p.wall.is_empty() && p.floor.is_empty() && p.hall.is_empty() {
        None
    } else {
        Some(p)
    }
}

// 원본을 읽어 age 단계의 로파이 이미지로 바꾸고 GPU 텍스처로 올린다.
fn make_tex(rl: &mut RaylibHandle, thread: &RaylibThread, path: &str, age: usize) -> Option<Texture2D> {
    let mut img = Image::load_image(path).ok()?;
    img.resize_nn(RES, RES);
    let a = age.clamp(1, AGES) as f32 - 1.0; // 0(깨끗) ~ 4(가장 낡음)
    let contrast = 0.78 - 0.04 * a; // 대비를 누른다
    let dark = 0.88 - 0.06 * a; // 어둡게
    let tint = [1.0 - 0.03 * a, 1.0, 1.0 + 0.04 * a]; // 높은 단계일수록 녹/청 틴트
    let lo = [34.0f32, 36.0, 32.0];
    let hi = [176.0f32, 170.0, 150.0];
    let mut pal = [[0u8; 3]; LEVELS];
    for (i, p) in pal.iter_mut().enumerate() {
        let t = i as f32 / (LEVELS - 1) as f32;
        for c in 0..3 {
            p[c] = ((lo[c] + (hi[c] - lo[c]) * t) * tint[c]).clamp(0.0, 255.0) as u8;
        }
    }
    for y in 0..RES {
        for x in 0..RES {
            let c = img.get_color(x, y);
            let l = (0.299 * c.r as f32 + 0.587 * c.g as f32 + 0.114 * c.b as f32) / 255.0;
            let l = ((l - 0.5) * contrast + 0.5) * dark;
            let v = l + (BAYER[((y & 3) * 4 + (x & 3)) as usize] - 0.5) * 0.14;
            let lv = ((v * LEVELS as f32).floor() as i32).clamp(0, LEVELS as i32 - 1) as usize;
            let p = pal[lv];
            img.draw_pixel(x, y, Color::new(p[0], p[1], p[2], 255));
        }
    }
    let tex = rl.load_texture_from_image(thread, &img).ok()?;
    tex.set_texture_filter(thread, TextureFilter::TEXTURE_FILTER_POINT);
    tex.set_texture_wrap(thread, TextureWrap::TEXTURE_WRAP_REPEAT);
    Some(tex)
}

// 단위 큐브에 텍스처를 입힌다(textures.rs의 put_on_cube와 같은 방식).
fn cube_with(rl: &mut RaylibHandle, thread: &RaylibThread, tex: &Texture2D) -> Result<Model, String> {
    let mesh = Mesh::gen_mesh_cube(thread, 1.0, 1.0, 1.0);
    // 안전: make_weak은 unsafe다. 메시 소유권을 모델로 넘기고 모델이 UnloadModel로 해제한다.
    let weak_mesh = unsafe { mesh.make_weak() };
    let mut model = rl
        .load_model_from_mesh(thread, weak_mesh)
        .map_err(|e| format!("모델 만들기 실패: {e:?}"))?;
    model.materials_mut()[0].set_material_texture(MaterialMapIndex::MATERIAL_MAP_ALBEDO, tex);
    Ok(model)
}

// 변주를 칸 해시로 고르고, 낡음 단계(1~5)로 모델을 고른다.
fn pick_model(list: &[Vec<Model>], cx: usize, cy: usize, salt: usize, age: usize) -> Option<&Model> {
    if list.is_empty() {
        return None;
    }
    let v = tex_extra::pick(cx, cy, salt as u32, list.len());
    Some(&list[v][age.clamp(1, AGES) - 1])
}

impl Photo {
    pub fn wall_at(&self, cx: usize, cy: usize, age: usize) -> Option<&Model> {
        pick_model(&self.wall, cx, cy, 7, age)
    }
    pub fn floor_at(&self, cx: usize, cy: usize, age: usize) -> Option<&Model> {
        pick_model(&self.floor, cx, cy, 11, age)
    }
    pub fn hall_at(&self, cx: usize, cy: usize, age: usize) -> Option<&Model> {
        pick_model(&self.hall, cx, cy, 13, age)
    }
}
