// 장식 층(decor): 집 안과 복도를 큐브, 얇은 판, 선, 구, 와이어 상자로 꾸민다.
// 데이터: data/decor/rooms.txt (맵 v3.5 = data/maps/house.txt 기준). 맵이 바뀌면 데이터 파일만 고친다.
// 충돌: 장식은 충돌에 영향이 없다. solid=1 항목은 맵의 'F' 칸 위에만 그린다(F가 아니면 건너뜀).
//       v5 맵에는 F 칸이 없으므로 데이터의 solid는 모두 0이다.
// 좌표: x, y는 칸 좌표(칸 c의 가운데는 c+0.5). w, d는 칸 단위 크기(1칸 = CELL m). ht는 높이(m), yb는 바닥에서 아랫면(m).
// 시계: time=HH:MM 이면 바늘을 그린다(tmin = 자정부터 분).

use std::collections::HashMap;
use std::f32::consts::TAU;
use std::sync::OnceLock;

use raylib::prelude::*;

use crate::game::GameState;
use crate::light;
use crate::map::{CELL, HOUSE_COLS};

pub const DATA_PATH: &str = "data/decor/rooms.txt";
// 프레임당 그리기 예산. 큐브, 선, 구 하나가 1을 쓴다. 다 쓰면 나머지는 이번 프레임에 그리지 않는다.
pub const MAX_CUBES: usize = 2200;
// 플레이어에서 이 칸 거리 밖의 장식은 그리지 않는다(플레이어와 가까운 집만 그린다).
pub const NEAR_CELLS: f32 = 12.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Skirting,
    Molding,
    Doorframe,
    Lamp,
    Clock,
    Stain,
    Mold,
    Sofa,
    Table,
    Sink,
    Faucet,
    Stove,
    Curtain,
    Tv,
    Landscape,
    Mirror,
    Bath,
    Bed,
    Blanket,
    Pillow,
    Shoebox,
    Shoes,
    Plate,
    Notice,
    Mailbox,
    Extinguisher,
    ExitLight,
    Toilet,
    Basin,
    Washer,
    Rack,
    Towel,
    Bottle,
    Basket,
    Trash,
    Fridge,
    Cabinet,
    Powerstrip,
    Cable,
    Noodle,
    Mug,
    Newspaper,
    Calendar,
    Bookshelf,
    Remote,
    Parcel,
    Umbrella,
    Plant,
    Blind,
    Frame,
    Wardrobe,
}

pub struct Room {
    pub house: usize,
    pub x0: usize,
    pub y0: usize,
    pub x1: usize,
    pub y1: usize,
    pub col: Color,
}

pub struct Item {
    pub house: usize, // 0 = 복도
    pub kind: Kind,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub d: f32,
    pub ht: f32,
    pub yb: f32,
    pub col: Color,
    pub solid: bool,
    pub tmin: f32, // 시계 바늘: 자정부터 분(time=HH:MM). 없으면 -1
}

pub struct Decor {
    pub rooms: Vec<Room>,
    pub items: Vec<Item>,
}

static DECOR: OnceLock<Decor> = OnceLock::new();

// 데이터는 처음 쓸 때 한 번만 읽는다. 파일이 없으면 장식 없이 진행한다.
pub fn data() -> &'static Decor {
    DECOR.get_or_init(|| match std::fs::read_to_string(DATA_PATH) {
        Ok(t) => parse(&t),
        Err(e) => {
            eprintln!("경고: 장식 데이터를 못 읽었습니다({DATA_PATH}): {e}");
            Decor { rooms: Vec::new(), items: Vec::new() }
        }
    })
}

// 집 번호 h(1~5)의 좌표는 집 안 기준이므로 x에 8*(h-1)을 더한다. h=0(복도)은 맵 절대 좌표다.
fn offset(house: usize) -> f32 {
    if house == 0 {
        0.0
    } else {
        (HOUSE_COLS * (house - 1)) as f32
    }
}

// 줄 단위 형식. ';' 뒤는 주석. 첫 낱말이 room 또는 item, 나머지는 key=value.
pub fn parse(text: &str) -> Decor {
    let mut out = Decor { rooms: Vec::new(), items: Vec::new() };
    for (no, raw) in text.lines().enumerate() {
        let line = raw.split(';').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let mut words = line.split_whitespace();
        let tag = words.next().unwrap_or("");
        let kv: HashMap<&str, &str> = words.filter_map(|w| w.split_once('=')).collect();
        let num = |k: &str, def: f32| kv.get(k).and_then(|v| v.parse::<f32>().ok()).unwrap_or(def);
        let house = num("h", 0.0) as usize;
        let off = offset(house);
        let col = kv.get("c").map_or(Color::WHITE, |v| hex(v));
        match tag {
            "room" => out.rooms.push(Room {
                house,
                x0: (num("x0", 1.0) + off) as usize,
                y0: num("y0", 1.0) as usize,
                x1: (num("x1", 1.0) + off) as usize,
                y1: num("y1", 1.0) as usize,
                col,
            }),
            "item" => {
                let Some(kind) = kind_of(kv.get("k").copied().unwrap_or("")) else {
                    eprintln!("경고: 장식 {}줄: 알 수 없는 종류", no + 1);
                    continue;
                };
                let tmin = kv
                    .get("time")
                    .and_then(|t| t.split_once(':'))
                    .and_then(|(hh, mm)| Some(hh.parse::<f32>().ok()? * 60.0 + mm.parse::<f32>().ok()?))
                    .unwrap_or(-1.0);
                out.items.push(Item {
                    house,
                    kind,
                    x: num("x", 0.0) + off,
                    y: num("y", 0.0),
                    w: num("w", 1.0),
                    d: num("d", 1.0),
                    ht: num("ht", 0.1),
                    yb: num("yb", 0.0),
                    col,
                    solid: num("solid", 0.0) > 0.5,
                    tmin,
                });
            }
            _ => {}
        }
    }
    out
}

fn kind_of(s: &str) -> Option<Kind> {
    Some(match s {
        "skirting" => Kind::Skirting,
        "molding" => Kind::Molding,
        "doorframe" => Kind::Doorframe,
        "lamp" => Kind::Lamp,
        "clock" => Kind::Clock,
        "stain" => Kind::Stain,
        "mold" => Kind::Mold,
        "sofa" => Kind::Sofa,
        "table" => Kind::Table,
        "sink" => Kind::Sink,
        "faucet" => Kind::Faucet,
        "stove" => Kind::Stove,
        "curtain" => Kind::Curtain,
        "tv" => Kind::Tv,
        "landscape" => Kind::Landscape,
        "mirror" => Kind::Mirror,
        "bath" => Kind::Bath,
        "bed" => Kind::Bed,
        "blanket" => Kind::Blanket,
        "pillow" => Kind::Pillow,
        "shoebox" => Kind::Shoebox,
        "shoes" => Kind::Shoes,
        "plate" => Kind::Plate,
        "notice" => Kind::Notice,
        "mailbox" => Kind::Mailbox,
        "extinguisher" => Kind::Extinguisher,
        "exitlight" => Kind::ExitLight,
        "toilet" => Kind::Toilet,
        "basin" => Kind::Basin,
        "washer" => Kind::Washer,
        "rack" => Kind::Rack,
        "towel" => Kind::Towel,
        "bottle" => Kind::Bottle,
        "basket" => Kind::Basket,
        "trash" => Kind::Trash,
        "fridge" => Kind::Fridge,
        "cabinet" => Kind::Cabinet,
        "powerstrip" => Kind::Powerstrip,
        "cable" => Kind::Cable,
        "noodle" => Kind::Noodle,
        "mug" => Kind::Mug,
        "newspaper" => Kind::Newspaper,
        "calendar" => Kind::Calendar,
        "bookshelf" => Kind::Bookshelf,
        "remote" => Kind::Remote,
        "parcel" => Kind::Parcel,
        "umbrella" => Kind::Umbrella,
        "plant" => Kind::Plant,
        "blind" => Kind::Blind,
        "frame" => Kind::Frame,
        "wardrobe" => Kind::Wardrobe,
        _ => return None,
    })
}

// RRGGBB 16진수. 잘못된 값이면 흰색.
fn hex(s: &str) -> Color {
    match u32::from_str_radix(s, 16) {
        Ok(v) => Color::new((v >> 16) as u8, (v >> 8) as u8, v as u8, 255),
        Err(_) => Color::WHITE,
    }
}

// 밝기 배수를 색에 곱한다(render.rs의 shade와 같은 규칙)
fn shade(c: Color, f: f32) -> Color {
    let s = |v: u8| (v as f32 * f).clamp(0.0, 255.0) as u8;
    crate::look::grade(Color::new(s(c.r), s(c.g), s(c.b), 255))
}

// 중심이 맵의 F 칸 위에 있는가(충돌 있는 가구는 이 칸에서만 그린다)
fn is_furniture_cell(s: &GameState, x: f32, y: f32) -> bool {
    if x < 0.0 || y < 0.0 {
        return false;
    }
    s.map.cells.get(y as usize).and_then(|row| row.get(x as usize)) == Some(&'F')
}

// 큐브 하나. 중심과 크기는 월드 단위(m). 예산을 하나 쓴다.
#[allow(clippy::too_many_arguments)]
fn cube<D: RaylibDraw3D>(d3: &mut D, b: &mut usize, x: f32, y: f32, z: f32, w: f32, h: f32, dz: f32, c: Color) {
    if *b == 0 {
        return;
    }
    *b -= 1;
    d3.draw_cube(Vector3::new(x, y, z), w, h, dz, c);
}

// 선 하나. 이름은 raylib-rs의 draw_line3D를 가정한다(컴파일 확인 안 됨).
fn line<D: RaylibDraw3D>(d3: &mut D, b: &mut usize, a: Vector3, e: Vector3, c: Color) {
    if *b == 0 {
        return;
    }
    *b -= 1;
    d3.draw_line3D(a, e, c);
}

// 장식 한 개를 그린다. c는 이미 밝기가 곱해진 색, f는 밝기 배수.
fn draw_item<D: RaylibDraw3D>(d3: &mut D, b: &mut usize, it: &Item, c: Color, f: f32, upholstery: Option<&Model>, fine: bool) {
    let (x, z) = (it.x * CELL, it.y * CELL);
    let (w, dz) = (it.w * CELL, it.d * CELL);
    let (y0, h) = (it.yb, it.ht);
    let mid = y0 + h * 0.5;
    let dark = shade(Color::new(30, 26, 22, 255), f);
    // 세로로 긴 장식(w가 d보다 얇음)은 x 방향으로 얇은 것이다: 벽이 z 방향으로 뻗은 자리
    let thin_x = w < dz;
    match it.kind {
        Kind::Skirting
        | Kind::Molding
        | Kind::Plate
        | Kind::Lamp
        | Kind::Mirror
        | Kind::Blanket
        | Kind::Shoebox
        | Kind::Faucet => cube(d3, b, x, mid, z, w, h, dz, c),
        Kind::Landscape => crate::decor_props::landscape(d3, b, it, |col| shade(col, f)),
        Kind::Calendar => crate::decor_props::calendar(d3, b, it, fine, |col| shade(col, f)),
        Kind::Pillow => {
            *b = b.saturating_sub(if fine { 54 } else { 12 });
            crate::bedding::cushion(d3, Vector3::new(x, y0, z), Vector3::new(w, h, dz), c, fine);
        }
        Kind::Doorframe => {
            // 문틀: 양쪽 기둥과 위쪽 가로대. 벽이 x 방향이면 기둥은 x 양옆, 벽이 z 방향이면 z 양옆에 선다.
            if thin_x {
                cube(d3, b, x, mid, z - dz * 0.5, w, h, 0.08, c);
                cube(d3, b, x, mid, z + dz * 0.5, w, h, 0.08, c);
                cube(d3, b, x, y0 + h + 0.04, z, w, 0.08, dz + 0.08, c);
            } else {
                cube(d3, b, x - w * 0.5, mid, z, 0.08, h, dz, c);
                cube(d3, b, x + w * 0.5, mid, z, 0.08, h, dz, c);
                cube(d3, b, x, y0 + h + 0.04, z, w + 0.08, 0.08, dz, c);
            }
        }
        Kind::Clock => {
            // 벽 시계: 판 하나와 바늘 두 개(방 쪽 면에 그린다). time이 없으면 바늘 없음.
            cube(d3, b, x, mid, z, w, h, dz, c);
            if it.tmin >= 0.0 {
                let face = z + dz * 0.5 + 0.01;
                let hour = ((it.tmin / 60.0) % 12.0) / 12.0 * TAU;
                let min = (it.tmin % 60.0) / 60.0 * TAU;
                let hand = |a: f32, len: f32| Vector3::new(x + a.sin() * len, mid + a.cos() * len, face);
                line(d3, b, Vector3::new(x, mid, face), hand(hour, h * 0.25), dark);
                line(d3, b, Vector3::new(x, mid, face), hand(min, h * 0.4), dark);
            }
        }
        Kind::Stain => {
            // 얼룩: 큰 판 하나와 옆의 작은 판
            cube(d3, b, x, mid, z, w, h, dz, c);
            cube(d3, b, x + w * 0.25, y0 + h * 0.3, z, w * 0.5, h * 0.5, dz, shade(c, 0.7));
        }
        Kind::Mold => {
            // 곰팡이 패치: 세 덩어리
            cube(d3, b, x, mid, z, w, h, dz, c);
            cube(d3, b, x - w * 0.3, y0 + h * 0.2, z, w * 0.4, h * 0.3, dz, shade(c, 0.8));
            cube(d3, b, x + w * 0.2, y0 + h * 0.8, z, w * 0.3, h * 0.2, dz, shade(c, 1.3));
        }
        Kind::Sofa => {
            // 쿠션 사이의 이음과 바닥 아래 짧은 다리로 실루엣을 나눈다.
            let (width, depth) = if thin_x { (dz, w) } else { (w, dz) };
            let mut piece = |u: f32, v: f32, y: f32, wide: f32, deep: f32, high: f32, col: Color| {
                if *b == 0 {
                    return;
                }
                *b -= 1;
                let (dx, dz, sx, sz) = if thin_x { (v, u, deep, wide) } else { (u, v, wide, deep) };
                let pos = Vector3::new(x + dx, y0 + y, z + dz);
                if let Some(fabric) = upholstery {
                    d3.draw_model_ex(fabric, pos, Vector3::new(0.0, 1.0, 0.0), 0.0,
                        Vector3::new(sx, high, sz), col);
                } else {
                    d3.draw_cube(pos, sx, high, sz, col);
                }
            };
            piece(0.0, -0.018, 0.20 * h, width * 0.93, depth * 0.79, h * 0.27, c);
            for side in [-1.0, 1.0] {
                for front_back in [-1.0, 1.0] {
                    piece(side * width * 0.39, front_back * depth * 0.32, h * 0.04,
                        0.065, 0.065, h * 0.08, dark);
                }
            }
            // 큐브 1개와 같은 삼각형 12개마다 예산 1을 쓴다.
            *b = b.saturating_sub(if fine { 288 } else { 72 });
            crate::bedding::sofa(d3, Vector3::new(x, y0, z), Vector3::new(w, h, dz), c, fine);
        }
        Kind::Table => {
            // 낮은 탁자: 상판과 다리 네 개
            cube(d3, b, x, mid, z, w, h, dz, c);
            for (sx, sz) in [(-0.42, -0.42), (0.42, -0.42), (-0.42, 0.42), (0.42, 0.42)] {
                cube(d3, b, x + sx * w, y0 * 0.5, z + sz * dz, 0.05, y0, 0.05, c);
            }
        }
        Kind::Sink => {
            // 싱크대 작업대 위의 물받이(어두운 판). 수도꼭지는 Faucet이 따로 그린다.
            cube(d3, b, x, mid, z, w, h, dz, c);
            cube(d3, b, x, y0 + h + 0.005, z, w * 0.55, 0.01, dz * 0.55, shade(c, 0.25));
        }
        Kind::Stove => {
            // 가스레이지: 윤곽 판과 네 개의 화구
            cube(d3, b, x, mid, z, w, h, dz, c);
            for (sx, sz) in [(-0.25, -0.25), (0.25, -0.25), (-0.25, 0.25), (0.25, 0.25)] {
                cube(d3, b, x + sx * w, y0 + h + 0.004, z + sz * dz, w * 0.18, 0.006, dz * 0.18, dark);
            }
        }
        Kind::Curtain => {
            // 커튼: 천 판과 봉(봉은 천 위쪽 선)
            cube(d3, b, x, mid, z, w, h, dz, c);
            if thin_x {
                line(d3, b, Vector3::new(x, y0 + h, z - dz * 0.5), Vector3::new(x, y0 + h, z + dz * 0.5), dark);
            } else {
                line(d3, b, Vector3::new(x - w * 0.5, y0 + h, z), Vector3::new(x + w * 0.5, y0 + h, z), dark);
            }
        }
        Kind::Tv => {
            // TV: 몸체와 화면. 얇은 TV(벽이 z 방향)는 방 쪽(서쪽)에 화면을 둔다. 데이터의 TV는 동쪽 벽 쪽이다.
            cube(d3, b, x, mid, z, w, h, dz, c);
            let screen = shade(Color::new(40, 60, 95, 255), f);
            if thin_x {
                cube(d3, b, x - w * 0.5 - 0.01, mid, z, 0.02, h * 0.7, dz * 0.85, screen);
            } else {
                cube(d3, b, x, mid, z + dz * 0.5 + 0.01, w * 0.85, h * 0.7, 0.02, screen);
            }
        }
        Kind::Bath => {
            // 욕조: 윤곽 상자와 안쪽 물 판
            if *b > 0 {
                *b -= 1;
                d3.draw_cube_wires(Vector3::new(x, mid, z), w, h, dz, c);
            }
            cube(d3, b, x, y0 + h * 0.8, z, w * 0.85, 0.02, dz * 0.85, shade(c, 0.6));
        }
        Kind::Bed => {
            // 침대 틀과 매트리스
            cube(d3, b, x, mid, z, w, h, dz, c);
            cube(d3, b, x, y0 + h + 0.06, z, w * 0.92, 0.12, dz * 0.94, shade(c, 1.25));
        }
        Kind::Shoes => {
            // 신발 한 켤레: 두 짝
            cube(d3, b, x - w * 0.25, mid, z, w * 0.4, h, dz, c);
            cube(d3, b, x + w * 0.25, mid, z, w * 0.4, h, dz, c);
        }
        Kind::Mailbox => {
            // 우편함: 몸체와 투입구
            cube(d3, b, x, mid, z, w, h, dz, c);
            cube(d3, b, x, mid + h * 0.2, z + dz * 0.5 + 0.01, w * 0.6, 0.02, 0.02, dark);
        }
        Kind::Notice => {
            // 공지판: 게시판과 종이 두 장
            cube(d3, b, x, mid, z, w, h, dz, c);
            let paper = shade(Color::new(235, 230, 215, 255), f);
            cube(d3, b, x - w * 0.2, mid, z + dz * 0.5 + 0.01, w * 0.3, h * 0.4, 0.01, paper);
            cube(d3, b, x + w * 0.2, mid, z + dz * 0.5 + 0.01, w * 0.3, h * 0.4, 0.01, paper);
        }
        Kind::Extinguisher => {
            // 소화기: 몸통과 노즐
            cube(d3, b, x, mid, z, w, h, dz, c);
            cube(d3, b, x, y0 + h + 0.03, z, w * 0.5, 0.06, dz * 0.5, dark);
        }
        Kind::Toilet | Kind::Basin | Kind::Washer | Kind::Rack | Kind::Towel | Kind::Bottle | Kind::Basket | Kind::Trash | Kind::Fridge | Kind::Cabinet | Kind::Powerstrip | Kind::Cable | Kind::Noodle | Kind::Mug | Kind::Newspaper | Kind::Bookshelf | Kind::Remote | Kind::Parcel | Kind::Umbrella | Kind::Plant | Kind::Blind | Kind::Frame | Kind::Wardrobe => crate::decor_props::draw_extra(d3, b, it, c, f),
        Kind::ExitLight => {
            // 비상구 표시등: 약한 녹색 구 하나
            if *b > 0 {
                *b -= 1;
                d3.draw_sphere(Vector3::new(x, mid, z), 0.05, c);
            }
        }
    }
}

// 장식 그리기. render.rs의 3D 블록 안에서 한 번 부른다(벽 칸을 그린 뒤).
// flicker는 render.rs의 깜빡임 값(light::cell_factor에 그대로 넘긴다).
pub fn draw<D: RaylibDraw3D>(d3: &mut D, s: &GameState, time: f32, flicker: f32, textures: Option<&crate::textures::Assets>) {
    let dec = data();
    let p = &s.player;
    let (pcx, pcy) = (p.x / CELL, p.z / CELL);
    let h2 = s.scare.house2_t;
    let mut budget = MAX_CUBES;
    let near = |x: f32, y: f32| ((x - pcx).powi(2) + (y - pcy).powi(2)).sqrt() <= NEAR_CELLS;
    // light::cell_factor(p, cx, cy, wx, wz, flashlight_on, flicker, time, h2_t): 칸 번호는 usize, 월드 좌표는 m
    let factor = |x: f32, y: f32| {
        let pixel_light = crate::lit::active();
        let value = light::cell_factor(
            p,
            x.max(0.0).floor() as usize,
            y.max(0.0).floor() as usize,
            x * CELL,
            y * CELL,
            s.flashlight_on && !pixel_light,
            flicker,
            time,
            h2,
        );
        if pixel_light { 0.76 + 0.24 * value } else { value }
    };

    // 사진 또는 절차적 텍스처가 없을 때만 단색 장판을 그린다.
    for r in dec.rooms.iter().filter(|_| textures.is_none()) {
        for cy in r.y0..=r.y1 {
            for cx in r.x0..=r.x1 {
                let (fx, fy) = (cx as f32 + 0.5, cy as f32 + 0.5);
                if budget == 0 {
                    return;
                }
                if !near(fx, fy) {
                    continue;
                }
                let tint = (((cx * 7 + cy * 13) % 5) as f32 - 2.0) * 0.035;
                let f = factor(fx, fy) * (1.0 + tint);
                cube(d3, &mut budget, fx * CELL, 0.003, fy * CELL, CELL * 0.98, 0.006, CELL * 0.98, shade(r.col, f));
                line(
                    d3,
                    &mut budget,
                    Vector3::new(cx as f32 * CELL, 0.008, cy as f32 * CELL),
                    Vector3::new((cx as f32 + 1.0) * CELL, 0.008, cy as f32 * CELL),
                    shade(Color::new(30, 27, 24, 255), f),
                );
            }
        }
    }

    // 장식 항목: 근처에 있고, solid=1이면 F 칸 위에 있을 때만 그린다
    for it in &dec.items {
        if budget == 0 {
            return;
        }
        let dist2 = (it.x - pcx).powi(2) + (it.y - pcy).powi(2);
        if dist2 > NEAR_CELLS.powi(2) || (matches!(it.kind, Kind::Sofa | Kind::Pillow | Kind::Landscape) && dist2 > (14.0 / CELL).powi(2)) {
            continue;
        }
        if it.solid && !is_furniture_cell(s, it.x, it.y) {
            continue;
        }
        let f = factor(it.x, it.y);
        let c = if it.kind == Kind::ExitLight { shade(it.col, 0.85) } else { shade(it.col, f) };
        draw_item(d3, &mut budget, it, c, f, textures.and_then(|a| a.upholstery.as_ref()), dist2 < (5.4 / CELL).powi(2));
    }
}
