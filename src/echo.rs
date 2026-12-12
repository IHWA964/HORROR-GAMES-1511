//! 청소부의 사진은 의뢰용 앨범과 분리한다. 3장 모두 보낸 경우에만 자수할 수 있다.
use crate::{
    game::GameState,
    i18n::{Texts, t},
    last_call::{self, Step},
    player,
    text::{self, UiFont},
    world::{self, MapId::*},
};
use raylib::prelude::*;

const POINTS: [(usize, usize); 3] = [(21, 8), (20, 6), (16, 5)];

pub fn index(s: &GameState) -> Option<usize> {
    if !last_call::enabled(s) {
        return None;
    }
    match s.map_id {
        House => None,
        Lobby => Some(0),
        Basement => Some(1),
        Rooftop => Some(2),
    }
}

fn subject(s: &GameState) -> Option<(usize, f32, f32, f32)> {
    let i = index(s)?;
    if s.call.evidence & (1 << i) != 0 || s.call.step.complete() || s.call.step == Step::Escape {
        return None;
    }
    // 같은 복도에서만 반응한다. 관리실이나 창고에서는 벽 너머를 찍을 수 없다.
    if match s.map_id {
        Lobby => s.player.z < 12.,
        Basement => s.player.z < 10.,
        Rooftop => s.player.x >= 62.,
        House => true,
    } {
        return None;
    }
    let (x, z) = world::spawn_at(POINTS[i].0, POINTS[i].1);
    let dist = (s.player.x - x).hypot(s.player.z - z);
    (dist <= 19.).then_some((i, x, z, dist))
}
pub fn framed(s: &GameState) -> Option<usize> {
    let (i, x, z, dist) = subject(s)?;
    if !(3.0..=13.).contains(&dist) {
        return None;
    }
    let (fx, fz) = player::forward(s.player.yaw);
    let yaw = (fx * (x - s.player.x) + fz * (z - s.player.z)) / dist;
    let pitch = (1.33 - player::EYE_H).atan2(dist);
    let fov = s.fov.clamp(40., 100.).to_radians();
    (yaw > (0.145 * fov).cos() && (pitch - s.player.pitch).abs() < 0.09 * fov).then_some(i)
}

pub fn hint(s: &GameState) -> &'static str {
    if framed(s).is_some() {
        return "call.shutter";
    }
    if let Some((_, _, _, d)) = subject(s) {
        if d < 3.0 {
            "call.farther"
        } else if d > 13. {
            "call.closer"
        } else {
            "call.aim"
        }
    } else if let Some(i) = index(s) {
        if s.call.evidence & (1 << i) != 0 {
            "call.kept"
        } else {
            "call.find"
        }
    } else {
        "phone.status.need_water"
    }
}
pub fn shutter(s: &mut GameState) {
    if let Some(i) = framed(s) {
        s.call.photo = Some(i);
        crate::cinema::on_shutter(&mut s.cin, s.clock_s);
        if let Some(a) = s.audio.as_mut() {
            a.play_shutter();
        }
    } else {
        let k = hint(s);
        s.phone.status.push(k, 1.);
    }
}
pub fn notice(s: &mut GameState) {
    if let Some((i, _, _, d)) = subject(s)
        && d < 15.
        && s.call.noticed & (1 << i) == 0
    {
        s.call.noticed |= 1 << i;
        if let Some(a) = s.audio.as_mut() {
            a.play_vibrate();
            a.play_carpet_step();
        }
    }
}

pub fn print(
    d: &mut RaylibDrawHandle<'_>,
    thread: &RaylibThread,
    s: &GameState,
    i: usize,
    dst: Rectangle,
) -> bool {
    let Some(tex) = s.call.negatives.photo(d, thread, i, 1, true, true) else {
        return false;
    };
    d.draw_texture_pro(
        tex,
        Rectangle::new(0., 0., tex.width() as f32, tex.height() as f32),
        dst,
        Vector2::zero(),
        0.,
        Color::WHITE,
    );
    true
}

pub fn prompt(d: &mut RaylibDrawHandle<'_>, s: &GameState, tx: &Texts, f: &UiFont) {
    let Some((_, _, _, dist)) = subject(s) else {
        return;
    };
    if dist > 15.5 {
        return;
    }
    let size = (s.screen_h / 44).clamp(13, 22);
    let key = if dist < 3. {
        "call.farther"
    } else {
        "call.clue"
    };
    let line = crate::objective::keyed(
        &s.keys,
        &t(tx, key).replace("{n}", &s.call.evidence.count_ones().to_string()),
    );
    let w = text::width_mono(f, &line, size);
    let y = (s.screen_h / 41).clamp(13, 24) * 5;
    let x = size;
    d.draw_rectangle(x, y, w + 2 * size, size * 2, Color::new(25, 17, 15, 218));
    text::draw_mono(
        d,
        f,
        &line,
        x + size,
        y + size / 2,
        size,
        Color::new(255, 185, 134, 255),
    );
}

// 기둥이나 문 뒤에 숨어 있는 경우에도 깊이 판정을 받도록 실루엣 전체를 월드에 그린다.
pub fn draw<D: RaylibDraw3D>(d: &mut D, s: &GameState) {
    let hunt = s.call.step == Step::Escape && s.map_id == Basement;
    let (i, x, z) = if hunt {
        if s.player.z < 9.9 || s.player.x < 7. || s.call.chase % last_call::CYCLE < last_call::WARN
        {
            return;
        }
        let progress = ((s.call.chase % last_call::CYCLE - last_call::WARN) / 1.6).min(1.);
        let reach = if s.cin.reduce_motion || s.access.reduce_scare {
            6.
        } else {
            9. - 5. * progress
        };
        (1, (s.player.x - reach).max(3.), 13.)
    } else if let Some((i, x, z, dist)) = subject(s) {
        if dist < 1.4 {
            return;
        }
        (i, x, z)
    } else {
        return;
    };
    visitor(d, s, i, x, z);
}

pub fn visitor<D: RaylibDraw3D>(d:&mut D, s:&GameState, i:usize, x:f32, z:f32) {
    let (dx, dz) = (s.player.x - x, s.player.z - z);
    let theta = dx.atan2(dz);
    let (a, b) = theta.sin_cos();
    let point = |u: f32, y: f32, v: f32| Vector3::new(x + b * u + a * v, y, z - a * u + b * v);
    let wave = if s.cin.reduce_motion {
        0.
    } else {
        (s.clock_s * 1.75).sin()
    };
    let hall = s.map_id==crate::world::MapId::House;
    let cloth = if hall {Color::new(24,31,33,255)} else {Color::new(45, 62, 63, 255)};
    let dark = Color::new(15, 22, 24, 255);
    let tape = if hall {Color::new(105,115,107,255)} else {Color::new(199, 203, 153, 255)};
    let skin = Color::new(203, 196, 169, 255);
    let rubber = Color::new(168, 59, 42, 255);
    let line = |d: &mut D, p, q, r0, r1, col| d.draw_cylinder_ex(p, q, r0, r1, 12, col);
    let dot = |d: &mut D, p, r, col| d.draw_sphere_ex(p, r, 9, 13, col);
    let lean = [-0.058, 0.052, -0.02][i] + 0.015 * wave;
    // 장화, 바짓단, 앞치마와 반사띠.
    for side in [-1., 1.] {
        let hip = point(0.127 * side, 0.87, 0.);
        let ankle = point(0.17 * side, 0.11, 0.096 * side);
        line(d, ankle, hip, 0.094, 0.132, dark);
        line(
            d,
            ankle,
            point(0.17 * side, 0.11, 0.096 * side + 0.16),
            0.105,
            0.082,
            dark,
        );
        line(
            d,
            ankle,
            point(0.159 * side, 0.36, 0.062 * side),
            0.10,
            0.111,
            cloth,
        );
        line(
            d,
            point(0.159 * side, 0.33, 0.066 * side),
            point(0.159 * side, 0.344, 0.065 * side),
            0.113,
            0.113,
            tape,
        );
    }
    line(
        d,
        point(0., 0.63, 0.),
        point(0., 1.2, 0.),
        0.298,
        0.2,
        cloth,
    );
    line(
        d,
        point(0., 1.04, 0.),
        point(lean, 1.43, 0.),
        0.2,
        0.253,
        cloth,
    );
    for y in [0.71, 0.78] {
        line(
            d,
            point(0., y, 0.),
            point(0., y + 0.028, 0.),
            0.42 - y * 0.17,
            0.42 - y * 0.17,
            tape,
        );
    }
    line(
        d,
        point(lean - 0.18, 1.38, 0.),
        point(lean + 0.18, 1.38, 0.),
        0.165,
        0.165,
        cloth,
    );
    for side in [-1., 1.] {
        let sh = point(lean + side * 0.255, 1.37, 0.);
        let elbow = point(side * 0.374, 1.073, 0.025);
        let hand = point(
            side * 0.39,
            if side > 0. { 1.08 } else { 0.77 },
            if side > 0. { 0.315 } else { 0.075 },
        );
        dot(d, sh, 0.118, cloth);
        line(d, sh, elbow, 0.115, 0.08, cloth);
        dot(d, elbow, 0.085, cloth);
        line(d, elbow, hand, 0.077, 0.05, rubber);
        dot(d, hand, 0.073, rubber);
        line(
            d,
            point(side * 0.18 + lean, 1.45, 0.199),
            point(side * 0.133, 1.12, 0.181),
            0.032,
            0.026,
            tape,
        );
        if side < 0. {
            for j in 0..4 {
                let u = side * 0.39 + (j as f32 - 1.5) * 0.028;
                let knuckle = point(u, 0.695, 0.1);
                line(d, hand, knuckle, 0.025, 0.014, rubber);
                line(
                    d,
                    knuckle,
                    point(u, 0.64 + (j as f32 - 1.4).abs() * 0.012, 0.124),
                    0.014,
                    0.009,
                    rubber,
                );
            }
        }
    }
    // 젖은 대걸레. 실마다 다른 방향으로 꺾여 바닥에 닿는다.
    line(
        d,
        point(0.58, 0.12, 0.45),
        point(0.235, 1.83, 0.21),
        0.022,
        0.022,
        tape,
    );
    for j in 0..17 {
        let (u, v) = (j as f32 * 2.4).sin_cos();
        line(
            d,
            point(0.58, 0.145, 0.45),
            point(0.58 + 0.18 * u, 0.033, 0.45 + 0.15 * v),
            0.033,
            0.017,
            if j % 3 == 0 { cloth } else { skin },
        );
    }
    let head = [-0.11, 0.10, 0.][i] + lean;
    line(
        d,
        point(lean, 1.44, 0.),
        point(head, 1.66, 0.055),
        0.123,
        0.088,
        dark,
    );
    dot(d, point(head, 1.685, 0.066), 0.162, dark);
    if hall {
        // 5호 역광에서 목을 숙이고 있다. 신분증과 얼굴은 2막에서 처음 보인다.
        line(d,point(head,1.68,0.10),point(head-0.022,1.49,0.17),0.137,0.085,dark);
        for j in 0..21 {
            let t=(j as f32-10.)/10.;
            let c = Color::new(13,16,19,255);
            line(d,point(head+t*0.119,1.72,0.155),point(head+t*0.127-0.03,1.42+0.073*(t*12.).sin(),0.239-t*t*0.065),0.018,0.003,c);
        }
        return;
    }
    dot(d, point(head, 1.65, 0.126), 0.134, skin);
    // 3장에 각각 같은 출입증. 명찰과 눈의 반사점이 초점의 기준점.
    let glint = Color::new(53, 255, 222, 255);
    line(
        d,
        point(lean - 0.08, 1.37, 0.243),
        point(lean - 0.06, 1.28, 0.239),
        0.044,
        0.044,
        glint,
    );
    for side in [-1., 1.] {
        let y = 1.68 - side * (head - lean) * 0.37;
        dot(d, point(head + side * 0.049, y, 0.245), 0.027, dark);
        if !s.access.reduce_scare {
            dot(d, point(head + side * 0.049, y, 0.269), 0.009, glint);
        }
    }
}
