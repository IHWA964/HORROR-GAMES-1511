// v13_lightshader: 픽셀 단위 조명 셰이더(lighting.vs / lighting.fs)의 광원 수집, 유니폼 갱신, 머티리얼 적용, 폴백.
// 셰이더 로드 실패(셰이더 id 0 또는 유니폼 위치 -1)면 raylib 기본 셰이더로 그린다.
// 모델(draw_model_ex)은 머티리얼의 셰이더를 쓰므로, 로드된 라이팅 셰이더를 모델 머티리얼에 복사해 붙인다(apply_material).
use std::cell::{Cell, RefCell};
use std::sync::OnceLock;

use raylib::prelude::*;

use crate::game::GameState;
use crate::light;
use crate::map::{self, is_solid_char, DoorKind, CELL, HOUSE_COUNT, WALL_H};

pub const VS_PATH: &str = "assets/shaders/lighting.vs";
pub const FS_PATH: &str = "assets/shaders/lighting.fs";
pub const DEBUG_PATH: &str = "data/lit_debug.txt";
// 셰이더 유니폼 배열 크기. fs 의 uLightPos[8] 과 맞춘다.
pub const MAX_LIGHTS: usize = 8;
const LAMP_STEP: usize = 3; // 3칸마다 광원 하나(샘플 칸에서 가장 먼 칸도 2.9m 이내)
const LAMP_H: f32 = 2.4;
const LAMP_RAD: f32 = 5.5;
const FLASH_COS: f32 = 0.93; // 손전등 원뿔 반각 cos(약 21도)
const AMBIENT: f32 = 0.10;
const FOG_DENSITY: f32 = 0.10;
const FOG_COLOR: [f32; 3] = [0.02, 0.02, 0.03];
const QUANT: f32 = 0.10;
const WORLD_MODE_DEFAULT: i32 = 2; // 기본: 깊이로 월드 위치 복원(모델 행렬에 의존하지 않음)

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lamp {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub col: [f32; 3],
    pub rad: f32,
    pub int: f32,
}

// 플레이어(x, z) 기준 수평 거리 제곱이 가까운 순서로, 최대 max개(MAX_LIGHTS 이하)를 돌려준다. 순수 함수.
pub fn nearest(lamps: &[Lamp], px: f32, pz: f32, max: usize) -> Vec<Lamp> {
    let mut v: Vec<(f32, Lamp)> = lamps
        .iter()
        .map(|l| {
            let dx = l.x - px;
            let dz = l.z - pz;
            (dx * dx + dz * dz, *l)
        })
        .collect();
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    v.into_iter().take(max.min(MAX_LIGHTS)).map(|(_, l)| l).collect()
}

// 집별 전구 색 팔레트(모두 따뜻한 색 계열, 집마다 조금씩 다르다).
pub fn palette(house: usize) -> [f32; 3] {
    match house {
        0 => [0.91, 0.96, 0.94],
        1 => [1.0, 0.87, 0.69],
        2 => [0.88, 0.94, 1.0],
        3 => [0.95, 0.7, 0.42],
        4 => [1.0, 0.8, 0.55],
        _ => [0.9, 0.65, 0.5],
    }
}

// 광원을 놓을 칸 목록(순수 함수). 칸 (1,1)부터 LAMP_STEP 간격으로, 통행 가능한 칸만 고른다.
pub fn sample_cells(w: usize, h: usize, passable: impl Fn(usize, usize) -> bool) -> Vec<(usize, usize)> {
    let mut v = Vec::new();
    for cy in (1..h).step_by(LAMP_STEP) {
        for cx in (1..w).step_by(LAMP_STEP) {
            if passable(cx, cy) {
                v.push((cx, cy));
            }
        }
    }
    v
}

// 맵의 광원 후보. 칸 중심 좌표는 플레이어 칸 계산(floor(x/CELL))과 같은 CELL 격자를 쓴다.
pub fn collect(s: &GameState, time: f32) -> Vec<Lamp> {
    let m = &s.map;
    let light_scale = crate::game::light_scale(s);
    if s.map_id == crate::world::MapId::House {
        let room_lamps = crate::decor::data().items.iter()
            .filter(|item| item.kind == crate::decor::Kind::Lamp)
            .map(|item| Lamp {
                x: item.x * CELL,
                y: item.yb,
                z: item.y * CELL,
                col: palette(item.house),
                rad: 5.8,
                int: light_scale,
            });
        let door_lamps = m.doors.iter().filter(|d| d.kind == DoorKind::Hall).map(|d| {
            let flicker = if s.access.reduce_flicker { 1.0 } else { light::corridor_flicker(d.cx, time) };
            Lamp {
                x: (d.cx as f32 + 0.5) * CELL,
                y: WALL_H - 0.24,
                z: (d.cy as f32 + 0.5) * CELL + 0.16,
                col: palette(0),
                rad: 6.6,
                int: 1.14 * flicker * light_scale,
            }
        });
        // 4일차에는 침대가 한 칸 옮겨진다. 창백한 벽등은 머리맡에, 빛은 발치에 닿는다.
        let mut lamps:Vec<_> = room_lamps.chain(door_lamps).collect();
        // 1호 왼편의 전구색 독서등, 2호의 차가운 약장등.
        lamps.push(Lamp { x:8.49,y:0.73,z:4.82,col:[1.,0.61,0.28],rad:2.65,int:2.75*light_scale });
        // 현관 센서등의 잔광. 노란 거실과 달리 회색 타일 위 그림의 가장자리에 찬빛이 닿는다.
        lamps.push(Lamp { x:10.69,y:2.05,z:11.72,col:[0.65,0.82,1.],rad:3.46,int:1.25*light_scale });
        lamps.push(Lamp { x:25.69,y:1.04,z:5.19,col:[0.39,0.74,1.0],rad:2.55,int:1.95*light_scale });
        if let Some(z) = crate::witness::bed_z(s) {
            let phase = s.witness.bed;
            let dim = if s.access.reduce_flicker { 0.0 } else {
                ((phase-6.4)/1.2).clamp(0.,1.) * ((9.-phase)/1.4).clamp(0.,1.)
            };
            lamps.push(Lamp { x:63.61,y:1.84,z:z-0.40,col:[1.,0.73,0.49],rad:3.1,int:1.32 - 0.72 * dim });
        }
        lamps.push(Lamp { x:35., y:1.47, z:8.73, col:[0.62,0.87,1.0],rad:1.75,int:0.88 });
        if s.witness.glass>=0. {
            lamps.push(Lamp {x:79.47,y:1.82,z:4.64,col:[0.87,0.86,0.71],rad:1.34,int:0.84});
        }
        return lamps;
    }
    let cells = sample_cells(m.w, m.h, |cx, cy| !is_solid_char(m.cells[cy][cx]));
    cells
        .into_iter()
        .map(|(cx, cy)| {
            let k = if s.access.reduce_flicker { 1.0 } else { light::corridor_flicker(cx, time) };
            let int = (k * light_scale).clamp(0.0, 1.5);
            Lamp {
                x: cx as f32 * CELL + CELL * 0.5,
                y: LAMP_H,
                z: cy as f32 * CELL + CELL * 0.5,
                col: palette(light::house_of_cell(cx, cy)),
                rad: LAMP_RAD,
                int,
            }
        })
        .collect()
}

// "키 값" 한 줄을 찾는다(';' 뒤는 주석). 없거나 숫자가 아니면 None.
fn parse_key(text: &str, key: &str) -> Option<i32> {
    text.lines()
        .filter_map(|l| {
            let body = l.split(';').next().unwrap_or("").trim();
            body.strip_prefix(key).and_then(|v| v.trim().parse::<i32>().ok())
        })
        .next()
}

// lit_debug=N 한 줄. 0~14 가 아니면 0(정상)이다.
pub fn parse_debug(text: &str) -> i32 {
    parse_key(text, "lit_debug=").map_or(0, |v| if (0..=17).contains(&v) { v } else { 0 })
}

// world_mode=N 한 줄. 0 matModel*pos, 1 pos 그대로, 2 깊이 복원. 줄이 없거나 틀리면 기본 2.
pub fn parse_world_mode(text: &str) -> i32 {
    parse_key(text, "world_mode=").map_or(WORLD_MODE_DEFAULT, |v| if (0..=2).contains(&v) { v } else { WORLD_MODE_DEFAULT })
}

static CFG: OnceLock<String> = OnceLock::new();

fn cfg_text() -> &'static str {
    CFG.get_or_init(|| {
        let t = std::fs::read_to_string(DEBUG_PATH).unwrap_or_default();
        eprintln!("lit_debug={} world_mode={}", parse_debug(&t), parse_world_mode(&t));
        t
    })
    .as_str()
}

pub fn debug_mode() -> i32 {
    parse_debug(cfg_text())
}

pub fn world_mode() -> i32 {
    parse_world_mode(cfg_text())
}

thread_local! {
    // 셰이더 한 개를 쥔다(라이팅 셰이더, 또는 실패 시 기본 셰이더). 프레임마다 꺼내 쓰고 돌려놓는다.
    static SLOT: RefCell<Option<Shader>> = RefCell::new(None);
    static TRIED: Cell<bool> = Cell::new(false);
    static ACTIVE: Cell<bool> = Cell::new(false);
}

// 이번에 라이팅 셰이더가 켜졌는지(render.rs 의 면 곱하기 완화에 쓴다).
pub fn active() -> bool {
    ACTIVE.with(|a| a.get())
}

// 처음 한 번만 셰이더를 읽는다. 실패하면 기본 셰이더를 쥐고 ACTIVE 를 끈다.
fn ensure(rl: &mut RaylibHandle, thread: &RaylibThread) {
    if TRIED.with(|t| t.get()) {
        return;
    }
    TRIED.with(|t| t.set(true));
    let sh = rl.load_shader(thread, Some(VS_PATH), Some(FS_PATH));
    if sh.is_shader_valid() && sh.get_shader_location("uLightCount") >= 0 && sh.get_shader_location("uLightPos[0]") >= 0 {
        SLOT.with(|c| *c.borrow_mut() = Some(sh));
        ACTIVE.with(|a| a.set(true));
    } else {
        drop(sh);
        let fallback = rl.load_shader(thread, None, None);
        SLOT.with(|c| *c.borrow_mut() = Some(fallback));
        ACTIVE.with(|a| a.set(false));
    }
}

// 모델의 모든 머티리얼에 라이팅 셰이더를 매번 붙인다(draw 직전 호출, 덮어쓰기 대비).
// 셰이더 구조체를 복사해 머티리얼 shader 칸에 넣는다. 셰이더 객체의 소유는 SLOT 이 계속 쥔다.
pub fn bind_model(model: &Model, sh: &Shader) {
    let raw: &raylib::ffi::Model = AsRef::<raylib::ffi::Model>::as_ref(model);
    let copy: raylib::ffi::Shader = *AsRef::<raylib::ffi::Shader>::as_ref(sh);
    for i in 0..raw.materialCount.max(0) as usize {
        // SAFETY: materials 는 raylib 이 할당한 배열이고, 모델이 살아 있는 동안 유효하다. 셰이더 칸 값만 쓴다.
        unsafe {
            (*raw.materials.add(i)).shader = copy;
        }
    }
}

// 모델의 첫 머티리얼에 라이팅 셰이더를 붙인다. 셰이더가 없으면 그대로 둔다(기존 경로).
// 복사본은 같은 프로그램 id 를 가리키며, 소유는 SLOT 이 계속 쥔다(머티리얼 쪽은 해제하지 않는다).
pub fn apply_material(model: &mut Model, rl: &mut RaylibHandle, thread: &RaylibThread) {
    ensure(rl, thread);
    if !active() {
        return;
    }
    SLOT.with(|c| {
        if let Some(sh) = c.borrow().as_ref() {
            model.materials_mut()[0].set_shader(sh);
        }
    });
}

// 셰이더를 꺼내 유니폼을 갱신하고 돌려준다(라이팅이 꺼져 있으면 유니폼 없이 돌려준다).
pub fn acquire(rl: &mut RaylibHandle, thread: &RaylibThread, s: &GameState, cam: &Camera3D, time: f32, target: (f32, f32)) -> Shader {
    ensure(rl, thread);
    let win = (rl.get_render_width() as f32, rl.get_render_height() as f32);
    let taken = SLOT.with(|c| c.borrow_mut().take());
    let mut sh = match taken {
        Some(s) => s,
        None => rl.load_shader(thread, None, None),
    };
    if active() {
        frame(&mut sh, s, cam, time, target, win);
    }
    sh
}

// 쓰고 난 셰이더를 돌려놓는다(다음 프레임에 다시 쓴다).
pub fn release(sh: Shader) {
    SLOT.with(|c| *c.borrow_mut() = Some(sh));
}

fn put_f(sh: &mut Shader, name: &str, v: f32) {
    let l = sh.get_shader_location(name);
    if l >= 0 {
        sh.set_shader_value(l, v);
    }
}

fn put_i(sh: &mut Shader, name: &str, v: i32) {
    let l = sh.get_shader_location(name);
    if l >= 0 {
        sh.set_shader_value(l, v);
    }
}

fn put_v3(sh: &mut Shader, name: &str, v: [f32; 3]) {
    let l = sh.get_shader_location(name);
    if l >= 0 {
        sh.set_shader_value(l, Vector3::new(v[0], v[1], v[2]));
    }
}

fn put_v2(sh: &mut Shader, name: &str, v: (f32, f32)) {
    let l = sh.get_shader_location(name);
    if l >= 0 {
        sh.set_shader_value(l, Vector2::new(v.0, v.1));
    }
}

fn norm3(v: [f32; 3]) -> [f32; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-6);
    [v[0] / l, v[1] / l, v[2] / l]
}

fn cross3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

// 프레임 유니폼: 가까운 광원 배열, 손전등 원뿔, 안개, 주변광, 톤 계단, 디버그, 월드 복원 기저.
fn frame(sh: &mut Shader, s: &GameState, cam: &Camera3D, time: f32, target: (f32, f32), win: (f32, f32)) {
    let lamps = nearest(&collect(s, time), cam.position.x, cam.position.z, MAX_LIGHTS);
    put_i(sh, "uLightCount", lamps.len() as i32);
    for (i, l) in lamps.iter().enumerate() {
        put_v3(sh, &format!("uLightPos[{}]", i), [l.x, l.y, l.z]);
        put_v3(sh, &format!("uLightCol[{}]", i), l.col);
        put_f(sh, &format!("uLightRad[{}]", i), l.rad);
        put_f(sh, &format!("uLightInt[{}]", i), l.int);
    }
    let mut apertures = 0;
    let house_map = s.map_id == crate::world::MapId::House;
    if house_map {
        let light_scale = crate::game::light_scale(s);
        for door in s.map.doors.iter().filter(|door| door.kind == DoorKind::Hall) {
            let left = door.cx as f32 * CELL + crate::doors::panel_width(door.open).max(0.12);
            let right = (door.cx as f32 + 1.0) * CELL - 0.12;
            if right <= left || apertures == HOUSE_COUNT {
                continue;
            }
            let location = sh.get_shader_location(&format!("uDoorAperture[{apertures}]"));
            if location >= 0 {
                let z = (door.cy as f32 + 0.5) * CELL;
                let flicker = if s.access.reduce_flicker { 1.0 } else { light::corridor_flicker(door.cx, time) };
                let intensity = light_scale * flicker;
                sh.set_shader_value(location, Vector4::new(left, right, z, intensity));
            }
            apertures += 1;
        }
    }
    put_i(sh, "uDoorCount", apertures as i32);
    let threshold = if house_map { (map::ROOM_ROWS as f32 + 1.5) * CELL } else { -1.0 };
    put_f(sh, "uHouseThreshold", threshold);
    let dx = cam.target.x - cam.position.x;
    let dy = cam.target.y - cam.position.y;
    let dz = cam.target.z - cam.position.z;
    let len = (dx * dx + dy * dy + dz * dz).sqrt().max(0.0001);
    put_v3(sh, "uFlashPos", [cam.position.x, cam.position.y, cam.position.z]);
    put_v3(sh, "uFlashDir", [dx / len, dy / len, dz / len]);
    put_f(sh, "uFlashCos", FLASH_COS);
    put_f(sh, "uFlashOn", if s.flashlight_on { 1.0 } else { 0.0 });
    // 컵의 실제 맵 좌표를 쓴다. 다른 맵이나 컵 없는 장면에서는 반경을 0으로 초기화한다.
    let mut overflow = Vector4::new(0., 0., 0., 0.);
    if house_map && let Some(cup) = s.map.props.iter()
        .find(|p| p.kind == map::PropKind::Water && p.house() == map::HOUSE_COUNT)
    {
        let (x,z) = crate::setpiece::cell_center(cup.cx, cup.cy);
        let spill = if s.cur_house == cup.house() { crate::visual_fx::water_bleed(s.spill_t) } else { 0.0 };
        overflow = Vector4::new(x, z, 1.0 + spill * 0.45, time);
    }
    let loc = sh.get_shader_location("uOverflow");
    if loc >= 0 { sh.set_shader_value(loc, overflow); }
    put_v3(sh, "uCamPos", [cam.position.x, cam.position.y, cam.position.z]);
    use crate::world::MapId;
    let (zone, ambient, density, fog) = match s.map_id {
        MapId::House => (0, AMBIENT, FOG_DENSITY, FOG_COLOR),
        MapId::Lobby => (1, 0.26, 0.028, [0.048, 0.084, 0.101]),
        MapId::Basement => (if crate::annex::alarm(s) { 4 } else { 2 }, 0.19, 0.034, [0.036, 0.055, 0.071]),
        MapId::Rooftop => (3, 0.32, 0.022, [0.067, 0.108, 0.161]),
    };
    put_i(sh, "uAnnex", zone);
    put_f(sh, "uAmbient", ambient);
    put_f(sh, "uFogDensity", density);
    put_v3(sh, "uFogColor", fog);
    put_f(sh, "uQuant", QUANT);
    put_i(sh, "uDebug", debug_mode());
    put_i(sh, "uWorldMode", world_mode());
    // 카메라 기저(raylib lookAt 과 같은 방식): fwd, right = cross(fwd, up), up = cross(right, fwd)
    let fwd = norm3([dx, dy, dz]);
    let upv = [cam.up.x, cam.up.y, cam.up.z];
    let right = norm3(cross3(fwd, upv));
    let up2 = cross3(right, fwd);
    put_v3(sh, "uCamFwd", fwd);
    put_v3(sh, "uCamRight", right);
    put_v3(sh, "uCamUp", up2);
    put_f(sh, "uTanHalf", (cam.fovy.to_radians() * 0.5).tan());
    put_f(sh, "uAspect", if target.1 > 0.0 { target.0 / target.1 } else { 1.0 });
    put_v2(sh, "uScreen", target);
    // SAFETY: 초기화된 렌더 스레드에서 BeginMode3D가 투영에 쓸 두 값을 읽기만 한다.
    let clip = unsafe {
        (raylib::ffi::rlGetCullDistanceNear() as f32, raylib::ffi::rlGetCullDistanceFar() as f32)
    };
    put_v2(sh, "uClip", clip);
    let _ = win;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lamp(x: f32, z: f32) -> Lamp {
        Lamp { x, y: LAMP_H, z, col: [1.0; 3], rad: LAMP_RAD, int: 1.0 }
    }

    #[test]
    fn nearest_sorts_by_distance() {
        let v = vec![lamp(10.0, 0.0), lamp(1.0, 0.0), lamp(5.0, 0.0)];
        let n = nearest(&v, 0.0, 0.0, 8);
        assert_eq!(n.iter().map(|l| l.x).collect::<Vec<f32>>(), vec![1.0, 5.0, 10.0]);
    }

    #[test]
    fn nearest_caps_count() {
        let v: Vec<Lamp> = (0..20).map(|i| lamp(i as f32, 0.0)).collect();
        assert_eq!(nearest(&v, 0.0, 0.0, 99).len(), MAX_LIGHTS);
        assert_eq!(nearest(&v, 0.0, 0.0, 3).len(), 3);
    }

    #[test]
    fn debug_parse_defaults_and_clamps() {
        assert_eq!(parse_debug(""), 0);
        assert_eq!(parse_debug("lit_debug=3"), 3);
        assert_eq!(parse_debug("lit_debug=14"), 14);
        assert_eq!(parse_debug("lit_debug=17"), 17);
        assert_eq!(parse_debug("lit_debug=18"), 0);
    }

    #[test]
    fn world_mode_parse() {
        assert_eq!(parse_world_mode(""), 2);
        assert_eq!(parse_world_mode("lit_debug=0\nworld_mode=0"), 0);
        assert_eq!(parse_world_mode("world_mode=7"), 2);
    }

    #[test]
    fn player_cell_has_lamp_within_4m() {
        // 칸 (2,8) 의 플레이어 위치는 floor(x/CELL) 역변환과 같은 중심 좌표를 쓴다.
        let cells = sample_cells(12, 20, |_, _| true);
        let lamps: Vec<Lamp> = cells
            .iter()
            .map(|&(cx, cy)| Lamp { x: cx as f32 * CELL + CELL * 0.5, y: LAMP_H, z: cy as f32 * CELL + CELL * 0.5, col: [1.0; 3], rad: LAMP_RAD, int: 1.0 })
            .collect();
        let px = 2.0 * CELL + CELL * 0.5;
        let pz = 8.0 * CELL + CELL * 0.5;
        let n = nearest(&lamps, px, pz, MAX_LIGHTS);
        let d = ((n[0].x - px).powi(2) + (n[0].z - pz).powi(2)).sqrt();
        assert!(d <= 4.0, "nearest lamp {d} m");
    }

    #[test]
    fn nearest_is_ascending_from_player() {
        let cells = sample_cells(12, 20, |_, _| true);
        let lamps: Vec<Lamp> = cells
            .iter()
            .map(|&(cx, cy)| Lamp { x: cx as f32 * CELL + CELL * 0.5, y: LAMP_H, z: cy as f32 * CELL + CELL * 0.5, col: [1.0; 3], rad: LAMP_RAD, int: 1.0 })
            .collect();
        let (px, pz) = (5.0, 17.0);
        let n = nearest(&lamps, px, pz, MAX_LIGHTS);
        let ds: Vec<f32> = n.iter().map(|l| (l.x - px).powi(2) + (l.z - pz).powi(2)).collect();
        assert!(ds.windows(2).all(|w| w[0] <= w[1]));
    }

    #[test]
    fn sample_cells_skips_blocked() {
        let v = sample_cells(7, 7, |cx, _| cx != 1);
        assert!(v.iter().all(|&(cx, _)| cx != 1));
        assert!(!v.is_empty());
    }

    #[test]
    fn nearest_empty_input() {
        assert!(nearest(&[], 0.0, 0.0, 8).is_empty());
    }
}
