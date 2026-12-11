#![allow(dead_code)]
// v13_assets: CC0 사진(ambientCG, 256px PNG 변환본)을 바탕으로 쓰고, 절차적 얼룩/균열 레이어를 그 위에 합성한다.
// 순서: {이름}_color.png 로드 -> 128px 최근접 축소 -> 절차적 텍스처(tex_extra)의 같은 종류 버퍼로 밝기 얼룩을 곱함
//       -> 대비/어둡기(낡음 단계별) -> 6단계 양자화 + 아주 약한 베이어 디더(진폭 0.04) -> 낡음별 팔레트 -> 최근접, 반복, 밉맵 없음.
// 파일이 없으면 None(절차적 폴백). normal 은 읽지 않는다.
// 상태: 컴파일 확인 안 됨(이 환경에는 cargo가 없다). API: raylib-rs v6.0.0 core/texture.rs, image.rs.
use crate::tex_extra;
use crate::textures::SIZE;

use raylib::consts::{MaterialMapIndex, TextureFilter, TextureWrap};
use raylib::prelude::*;

const MAP: &str = include_str!("../data/textures.txt");
const DIR: &str = "assets/textures/";
const RES: i32 = SIZE; // 128px
const LEVELS: usize = 6; // 양자화 단계
const AGES: usize = 5; // 낡음 단계 수(tex_extra::age_of 는 1~5)
const DITHER: f32 = 0.04; // 디더 진폭(이전 0.14 의 1/3 이하)

// 4x4 베이어 디더 행렬(0~1).
const BAYER: [f32; 16] = [
    0.0 / 16.0, 8.0 / 16.0, 2.0 / 16.0, 10.0 / 16.0,
    12.0 / 16.0, 4.0 / 16.0, 14.0 / 16.0, 6.0 / 16.0,
    3.0 / 16.0, 11.0 / 16.0, 1.0 / 16.0, 9.0 / 16.0,
    15.0 / 16.0, 7.0 / 16.0, 13.0 / 16.0, 5.0 / 16.0,
];

// 변주마다 낡음 단계 5개짜리 모델 묶음.
pub struct Photo {
    wall: Vec<Vec<Model>>,
    floor: Vec<Vec<Model>>,
    hall: Vec<Vec<Model>>,
    keep: Vec<Texture2D>,
}

// 파일을 읽어 낡음 단계별 텍스처와 모델을 만든다.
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
        let procs = match kind {
            "wall" => tex_extra::walls(),
            "floor" => tex_extra::floors(),
            _ => tex_extra::halls(),
        };
        if procs.is_empty() {
            continue;
        }
        let k = match kind {
            "wall" => p.wall.len(),
            "floor" => p.floor.len(),
            _ => p.hall.len(),
        };
        let path = format!("{DIR}{name}_color.png");
        let mut models: Vec<Model> = Vec::with_capacity(AGES);
        let mut texes: Vec<Texture2D> = Vec::with_capacity(AGES);
        for age in 1..=AGES {
            let proc_buf = &procs[(k + age - 1) % procs.len()];
            let Some(tex) = make_tex(rl, thread, &path, age, proc_buf) else {
                break;
            };
            let Ok(model) = cube_with(rl, thread, &tex) else {
                break;
            };
            models.push(model);
            texes.push(tex);
        }
        if models.len() != AGES {
            continue; // 한 단계라도 실패한 변주는 버린다.
        }
        p.keep.extend(texes);
        match kind {
            "wall" => p.wall.push(models),
            "floor" => p.floor.push(models),
            _ => p.hall.push(models),
        }
    }
    eprintln!("사진 텍스처: 벽 {} 바닥 {} 복도 {}", p.wall.len(), p.floor.len(), p.hall.len());
    if p.wall.is_empty() && p.floor.is_empty() && p.hall.is_empty() {
        None
    } else {
        Some(p)
    }
}

fn lum3(r: f32, g: f32, b: f32) -> f32 {
    0.299 * r + 0.587 * g + 0.114 * b
}

// 사진을 바탕으로, 절차적 버퍼의 상대 밝기(얼룩/균열)를 곱해 합성하고 로파이로 만든다.
fn make_tex(rl: &mut RaylibHandle, thread: &RaylibThread, path: &str, age: usize, proc_buf: &tex_extra::Buf) -> Option<Texture2D> {
    let mut img = Image::load_image(path).ok()?;
    img.resize_nn(RES, RES);
    // 절차적 버퍼의 평균 밝기(0~1). 이 값을 기준으로 상대 밝기를 낸다.
    let mut psum = 0.0f32;
    for px in proc_buf.iter() {
        psum += lum3(px[0] as f32, px[1] as f32, px[2] as f32) / 255.0;
    }
    let pmean = (psum / proc_buf.len().max(1) as f32).max(0.05);
    let a = age.clamp(1, AGES) as f32 - 1.0; // 0(깨끗) ~ 4(가장 낡음)
    let contrast = 0.7 - 0.04 * a; // 대비를 누른다
    let dark = 0.9 - 0.06 * a; // 어둡게
    let tint = [1.0 - 0.03 * a, 1.0, 1.0 + 0.04 * a]; // 낡을수록 녹/청 틴트
    let lo = [30.0f32, 33.0, 29.0];
    let hi = [180.0f32, 174.0, 152.0];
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
            let lp = lum3(c.r as f32, c.g as f32, c.b as f32) / 255.0;
            let pi = (y * RES + x) as usize;
            let pb = proc_buf.get(pi).copied().unwrap_or([128, 128, 128, 255]);
            let pl = lum3(pb[0] as f32, pb[1] as f32, pb[2] as f32) / 255.0;
            // 얼룩 계수: 평균 대비 상대 밝기. 바탕 사진의 디테일 위에 얹는다.
            let m = (pl / pmean).clamp(0.55, 1.35);
            let l = ((lp - 0.5) * contrast + 0.5) * dark * m;
            let v = l + (BAYER[((y & 3) * 4 + (x & 3)) as usize] - 0.5) * DITHER;
            let lv = ((v * LEVELS as f32).floor() as i32).clamp(0, LEVELS as i32 - 1) as usize;
            let q = pal[lv];
            img.draw_pixel(x, y, Color::new(q[0], q[1], q[2], 255));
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
fn pick_model(list: &[Vec<Model>], cx: usize, cy: usize, salt: u32, age: usize) -> Option<&Model> {
    if list.is_empty() {
        return None;
    }
    let v = tex_extra::pick(cx, cy, salt, list.len());
    Some(&list[v][age.clamp(1, AGES) - 1])
}

impl Photo {
    pub fn bind_lit(&self, shader: &Shader) {
        for model in self.wall.iter().chain(&self.floor).chain(&self.hall).flatten() {
            crate::lit::bind_model(model, shader);
        }
    }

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
