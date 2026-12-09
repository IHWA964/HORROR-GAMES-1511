use raylib::prelude::*;

use crate::camera_shake::Shake;
use crate::cinema; // v9: 플래시, 레터박스, FOV 연출
use crate::sequence; // v9: 검은 덮개
use crate::checklist;
use crate::decor;
use crate::doors;
use crate::game::GameState;
use crate::i18n::{self, Texts};
use crate::interact;
use crate::light;
use crate::visual_fx as vf; // v9 시각 장치: 가장자리 그림자, 반사 차이, 문 틈
use crate::map::{self, cell_char, is_solid_char, DoorKind, Prop, PropKind, CELL, WALL_H};
use crate::player::{self, EYE_H};
use crate::postfx::{self, PostFx};
use crate::progress;
use crate::props;
use crate::text::{self, UiFont};
use crate::textures::Assets; // [TEXTURE] 절차적 텍스처 모음. None이면 단색 큐브로 그린다.

// 한 프레임 그리기 순서: (1) 3D 장면 → 저해상도 텍스처, (2) 텍스처 → 창(셰이더), (3) HUD(창 해상도)
pub fn draw(
    d: &mut RaylibDrawHandle<'_>,
    thread: &RaylibThread,
    fx: &mut PostFx,
    s: &GameState,
    texts: &Texts,
    font: &UiFont,
    time: f32,
    shake: &Shake,
    tex: Option<&Assets>, // [TEXTURE]
) {
    draw_scene(d, thread, fx, s, time, shake, tex);
    postfx::present(d, fx, time, s.dread); // v9: 공포 정도를 셰이더에 넘긴다
    draw_edge_shadow(d, s, time);
    draw_cover(d, s, time);
    draw_hud(d, s, texts, font);
    // 조사 창(열려 있을 때)이나 조사 안내(가까이 있을 때)
    if let Some(k) = s.inspect_win.open_key.as_deref() {
        crate::inspect::draw_window(d, font, &i18n::t(texts, k), s.screen_w, s.screen_h);
    } else if crate::inspect::aimed(&s.inspect_targets, s.progress.day as u32, s.progress.loops, s.player.x / CELL, s.player.z / CELL, s.player.yaw).is_some() {
        text::draw(d, font, &i18n::t(texts, "hud.inspect.read"), 20, s.screen_h - 64, 24, Color::WHITE);
    }
    // 맵 전환 덮개: 검게 했다가 밝힌다
    if s.world.fade > 0.0 {
        d.draw_rectangle(0, 0, s.screen_w, s.screen_h, Color::new(0, 0, 0, (s.world.fade * 255.0) as u8));
    }
    crate::phone_apps::draw(d, s, texts, font);
}

// 3D 장면 그리기: 렌더 텍스처에 그린다.
pub fn draw_scene(
    d: &mut RaylibDrawHandle<'_>,
    thread: &RaylibThread,
    fx: &mut PostFx,
    s: &GameState,
    time: f32,
    shake: &Shake,
    tex: Option<&Assets>, // [TEXTURE]
) {
    let p = &s.player;
    let (fx0, fz0) = player::forward(p.yaw + shake.yaw);
    let pitch = p.pitch + shake.pitch;
    let eye_y = EYE_H + shake.lift;
    let cam = Camera3D::perspective(
        Vector3::new(p.x, eye_y, p.z),
        Vector3::new(p.x + fx0 * pitch.cos(), eye_y + pitch.sin(), p.z + fz0 * pitch.cos()),
        // 위쪽 벡터를 기울여 기울기(roll)를 만든다
        Vector3::new(-shake.roll.sin() * fz0, shake.roll.cos(), shake.roll.sin() * fx0),
        (s.fov + s.cin.out_fov).clamp(40.0, 100.0), // v9: 기본 FOV에 연출 FOV를 더한다(40~100)
    );
    let flicker = 0.93 + 0.07 * (time * 23.0).sin() * (time * 7.3).cos();
    let h2 = s.scare.house2_t;
    // 물 칸 목록(물 하이라이트용). 프레임마다 한 번만 만든다. 물 칸은 40개 이하다.
    let water: Vec<(usize, usize)> = s.map.props.iter().filter(|q| q.kind == PropKind::Water).map(|q| (q.cx, q.cy)).collect();
    // [TEXTURE] 모델 회전축(회전 없음). 각도 0이므로 축 값은 아무거나 된다.
    let up = Vector3::new(0.0, 1.0, 0.0);

    let mut lit_sh = crate::lit::acquire(d, thread, s, &cam, time, (fx.target.texture.width as f32, fx.target.texture.height as f32)); // v13_lightshader
    let mut t = d.begin_texture_mode(thread, &mut fx.target);
    t.clear_background(Color::BLACK);
    {
        // begin_mode3D 가드는 이 블록 끝에서 해제된다. 2D 글자는 블록 밖(draw_hud)에서 그린다.
        if crate::lit::active() {
            if let Some(a) = tex {
                a.bind_lit(&lit_sh); // v13: 모델 머티리얼에 라이팅 셰이더를 매 프레임 붙인다(sm 생성 전)
            }
        }
        let mut sm = t.begin_shader_mode(&mut lit_sh); // v13_lightshader: 3D 블록을 셰이더로 감싼다
        let mut d3 = sm.begin_mode3D(cam);
        for (bp, bs, bc) in crate::render_arch::arch_boxes(s, p.x, p.z).into_iter().chain(crate::render_arch::door_frames(s)) {
            d3.draw_cube(bp, bs.x, bs.y, bs.z, bc);
        }
        for (bp, bs, cx, cy) in crate::render_arch::shell_panels(s, p.x, p.z) {
            match tex {
                Some(a) => d3.draw_model_ex(a.wall_at(cx, cy), bp, up, 0.0, bs, tinted(Color::new(150, 160, 140, 255), flicker, [1.0, 1.0, 1.0])),
                None => d3.draw_cube(bp, bs.x, bs.y, bs.z, tinted(Color::new(110, 118, 100, 255), flicker, [1.0, 1.0, 1.0])),
            }
        }
        let m = &s.map;

        for cy in 0..m.h {
            for cx in 0..m.w {
                let wx = cx as f32 * CELL + CELL * 0.5;
                let wz = cy as f32 * CELL + CELL * 0.5;
                let (f, tm) = cell_light(s, p, cx, cy, wx, wz, flicker, time, h2, &water);
                let c = m.cells[cy][cx];
                match c {
                    '#' => match tex {
                        // [TEXTURE] 벽: 벽지 모델. 밝기 배수는 틴트 색으로 준다.
                        Some(a) => d3.draw_model_ex(
                            a.wall_at(cx, cy),
                            Vector3::new(wx, WALL_H * 0.5, wz),
                            up,
                            0.0,
                            Vector3::new(CELL, WALL_H, CELL),
                            tinted(Color::WHITE, f, tm),
                        ),
                        None => d3.draw_cube(
                            Vector3::new(wx, WALL_H * 0.5, wz),
                            CELL,
                            WALL_H,
                            CELL,
                            tinted(Color::new(120, 110, 100, 255), f, tm),
                        ),
                    },
                    'W' => {
                        // 창문 칸: 어두운 벽 블록 위에 밝은 유리 판을 얹는다
                        match tex {
                            Some(a) => d3.draw_model_ex(
                                a.wall_at(cx, cy),
                                Vector3::new(wx, WALL_H * 0.5, wz),
                                up,
                                0.0,
                                Vector3::new(CELL, WALL_H, CELL),
                                tinted(Color::WHITE, f, tm),
                            ),
                            None => d3.draw_cube(
                                Vector3::new(wx, WALL_H * 0.5, wz),
                                CELL,
                                WALL_H,
                                CELL,
                                tinted(Color::new(70, 80, 95, 255), f, tm),
                            ),
                        }
                        d3.draw_cube(
                            Vector3::new(wx, WALL_H * 0.6, wz),
                            CELL * 0.8,
                            WALL_H * 0.4,
                            CELL * 0.8,
                            tinted(Color::new(150, 180, 210, 255), f * 1.2, tm),
                        );
                    }
                    _ => {
                        // 바닥 위에 소품을 얹는다. [TEXTURE] 바닥은 방이면 장판, 복도면 콘크리트 모델.
                        match tex {
                            Some(a) => {
                                let fl = if map::house_at(cx, cy).is_none() { a.hall_at(cx, cy) } else { a.floor_at(cx, cy) };
                                d3.draw_model_ex(
                                    fl,
                                    Vector3::new(wx, -0.025, wz),
                                    up,
                                    0.0,
                                    Vector3::new(CELL, 0.05, CELL),
                                    tinted(Color::WHITE, f, tm),
                                );
                                // 천장: 칸 위쪽 면(벽 높이)에 얹는다
                                d3.draw_model_ex(
                                    &a.ceiling,
                                    Vector3::new(wx, WALL_H + 0.025, wz),
                                    up,
                                    0.0,
                                    Vector3::new(CELL, 0.05, CELL),
                                    tinted(Color::WHITE, f, tm),
                                );
                            }
                            None => d3.draw_cube(
                                Vector3::new(wx, -0.025, wz),
                                CELL,
                                0.05,
                                CELL,
                                tinted(Color::new(90, 85, 80, 255), f, tm),
                            ),
                        }
                        match c {
                            'F' => d3.draw_cube(
                                Vector3::new(wx, 0.5, wz),
                                CELL * 0.9,
                                1.0,
                                CELL * 0.9,
                                tinted(Color::new(95, 70, 50, 255), f, tm),
                            ),
                            'k' => d3.draw_cube(
                                Vector3::new(wx, 0.45, wz),
                                CELL * 0.7,
                                0.9,
                                CELL * 0.45,
                                tinted(Color::new(200, 205, 210, 255), f, tm),
                            ),
                            'b' => d3.draw_cube(
                                Vector3::new(wx, 0.25, wz),
                                CELL * 0.8,
                                0.5,
                                CELL * 0.9,
                                tinted(Color::new(110, 90, 120, 255), f, tm),
                            ),
                            'm' => {
                                d3.draw_cube(
                                    Vector3::new(wx, WALL_H * 0.5, wz),
                                    CELL,
                                    WALL_H,
                                    CELL,
                                    tinted(Color::new(150, 165, 175, 255), f, tm),
                                );
                                // 반사 시점이 살짝 늦다: 반사 판을 미세하게 밀어 그린다(최대 0.03m)
                                let lag = vf::reflect_lag_m(1.0, time) * (1.0 + s.dread * 0.5);
                                d3.draw_cube(
                                    Vector3::new(wx + lag, WALL_H * 0.5, wz),
                                    CELL * 0.9,
                                    WALL_H * 0.9,
                                    0.01,
                                    tinted(Color::new(190, 200, 210, 255), f * 0.6, tm),
                                );
                            }
                            't' => {
                                for (ox, oz) in [(-0.4, 0.3), (0.2, -0.3), (0.4, 0.4)] {
                                    d3.draw_cube(
                                        Vector3::new(wx + ox, 0.05, wz + oz),
                                        0.35,
                                        0.1,
                                        0.3,
                                        tinted(Color::new(200, 190, 160, 255), f, tm),
                                    );
                                }
                            }
                            's' => d3.draw_cube(
                                Vector3::new(wx, 0.012, wz),
                                CELL * 0.6,
                                0.01,
                                CELL * 0.5,
                                tinted(Color::new(70, 55, 40, 255), f, tm),
                            ),
                            'h' => {
                                for ox in [-0.3, 0.3] {
                                    d3.draw_cube(
                                        Vector3::new(wx + ox, 0.04, wz),
                                        0.45,
                                        0.08,
                                        0.2,
                                        tinted(Color::new(35, 28, 28, 255), f, tm),
                                    );
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
        }

        // 문(복도 문과 방 사이 문): 열리면 벽 방향으로 줄어든다.
        // 양옆이 벽이면 벽이 x 방향으로 뻗은 것이므로 문 판은 x 방향으로 움직이고, 아니면 z 방향이다.
        for door in &m.doors {
            let cx = door.cx as i32;
            let cy = door.cy as i32;
            let cxf = door.cx as f32 * CELL + CELL * 0.5;
            let czf = door.cy as f32 * CELL + CELL * 0.5;
            let w = (CELL * (1.0 - door.open)).max(0.05);
            let (f, tm) = cell_light(s, p, door.cx, door.cy, cxf, czf, flicker, time, h2, &water);
            // 문 틈 어둠: 조금만 열린 문 칸을 어둡게 한다(visual_fx::door_gap_dark)
            let f = f * (1.0 - vf::door_gap_dark(door.open));
            let col = match door.kind {
                DoorKind::Hall => Color::new(110, 70, 40, 255),
                DoorKind::Room => Color::new(150, 105, 65, 255),
            };
            let wall_along_x = is_solid_char(cell_char(m, cx - 1, cy)) && is_solid_char(cell_char(m, cx + 1, cy));
            if wall_along_x {
                let pos = Vector3::new(door.cx as f32 * CELL + w * 0.5, WALL_H * 0.475, czf);
                let size = Vector3::new(w, WALL_H * 0.95, 0.12);
                match tex {
                    // [TEXTURE] 나무 문 모델. 색은 문 종류(복도/방)에 따라 틴트로 구분한다.
                    Some(a) => d3.draw_model_ex(&a.door, pos, up, 0.0, size, tinted(tint_for(col), f, tm)),
                    None => d3.draw_cube(pos, size.x, size.y, size.z, tinted(col, f, tm)),
                }
            } else {
                let pos = Vector3::new(cxf, WALL_H * 0.475, door.cy as f32 * CELL + w * 0.5);
                let size = Vector3::new(0.12, WALL_H * 0.95, w);
                match tex {
                    Some(a) => d3.draw_model_ex(&a.door, pos, up, 0.0, size, tinted(tint_for(col), f, tm)),
                    None => d3.draw_cube(pos, size.x, size.y, size.z, tinted(col, f, tm)),
                }
            }
        }

        // 장식 층: 바닥 장판, 벽 아랫부분, 문틀, 소품 디테일(맵 칸 위에 얹는다)
        if s.map_id == crate::world::MapId::House {
            decor::draw(&mut d3, s, time, flicker); // 집 장식은 집 맵에서만
        }

        // 물건: 신문지 + 컵 + 물, 머리카락(남은 올 수는 진행 상태에서 읽는다)
        for pr in &m.props {
            let wx = pr.cx as f32 * CELL + CELL * 0.5;
            let wz = pr.cy as f32 * CELL + CELL * 0.5;
            let (f, tm) = cell_light(s, p, pr.cx, pr.cy, wx, wz, flicker, time, h2, &water);
            match pr.kind {
                PropKind::Water => {
                    match tex {
                        // [TEXTURE] 신문지 위의 컵: 신문지 모델
                        Some(a) => d3.draw_model_ex(
                            &a.paper,
                            Vector3::new(wx, 0.01, wz),
                            up,
                            0.0,
                            Vector3::new(0.5, 0.01, 0.5),
                            tinted(Color::WHITE, f, tm),
                        ),
                        None => d3.draw_cube(
                            Vector3::new(wx, 0.01, wz),
                            0.5,
                            0.01,
                            0.5,
                            tinted(Color::new(200, 200, 190, 255), f, tm),
                        ),
                    }
                    d3.draw_cube(
                        Vector3::new(wx, 0.06, wz),
                        0.12,
                        0.1,
                        0.12,
                        tinted(Color::new(230, 230, 240, 255), f, tm),
                    );
                    let h = 0.08 * pr.amount.clamp(0.0, 1.0);
                    d3.draw_cube(
                        Vector3::new(wx, 0.02 + h * 0.5, wz),
                        0.1,
                        h.max(0.01),
                        0.1,
                        tinted(Color::new(120, 170, 220, 255), f, tm),
                    );
    if s.spill_t > 0.0 && s.cur_house == pr.house() {
                        // 쏟은 자리 번짐: 반경이 시간에 따라 넓어진다(water_bleed, 칸 비율 x 칸 크기의 절반)
                        let rad = vf::water_bleed(s.spill_t) * CELL * 0.5;
                        if rad > 0.01 {
                            d3.draw_cube(
                                Vector3::new(wx, 0.007, wz),
                                rad * 2.0,
                                0.004,
                                rad * 2.0,
                                tinted(Color::new(120, 170, 220, 255), f, tm),
                            );
                        }
                    }
                    if pr.house() == 5 {
                        // 다섯 번째 집: 물이 넘쳐 신문지 밖으로 흐른다
                        d3.draw_cube(
                            Vector3::new(wx + 0.25, 0.012, wz + 0.1),
                            0.7,
                            0.008,
                            0.45,
                            tinted(Color::new(120, 170, 220, 255), f, tm),
                        );
                    }
                }
                PropKind::Hair => {
                    let n = progress::hair_count(&s.progress, pr.house(), s.hair_base[pr.house() - 1]);
                    for i in 0..n {
                        d3.draw_cube(
                            Vector3::new(wx + 0.1, 0.005, wz - 0.2 + i as f32 * 0.06),
                            0.2,
                            0.004,
                            0.01,
                            tinted(Color::new(30, 20, 15, 255), f, tm),
                        );
                    }
                }
            }
        }
        crate::light_fx::draw(&mut d3, s, time);
    }
    crate::lit::release(lit_sh);
}

// v9: 연출 덮개. 검은 덮개(시퀀스 어둠), 폰 셔터 플래시, 레터박스 띠 순서로 그린다. 글자 HUD보다 아래다.
fn draw_cover(d: &mut RaylibDrawHandle<'_>, s: &GameState, time: f32) {
    let (sw, sh) = (s.screen_w, s.screen_h);
    if let Some(r) = s.seq.as_ref() {
        let a = sequence::dark_level(r);
        if a > 0.0 {
            d.draw_rectangle(0, 0, sw, sh, Color::new(0, 0, 0, (a * 255.0) as u8));
        }
    }
    let flash = cinema::flash_alpha(&s.cin, time);
    if flash > 0.0 {
        crate::cinema_phone::draw_flash(d, sw, sh, flash);
    }
    let bar = cinema::bar_px(&s.cin, sh);
    if bar > 0 {
        crate::cinema_letterbox::draw_bars(d, sw, sh, bar);
    }
}

// HUD(글자): 창 해상도에 직접 그린다. 후처리를 거치지 않으므로 글자가 흐려지지 않는다.
pub fn draw_hud(d: &mut RaylibDrawHandle<'_>, s: &GameState, texts: &Texts, font: &UiFont) {
    let p = &s.player;
    let sw = s.screen_w;
    let sh = s.screen_h;

    // 왼쪽 위: 손전등, 폰, 날짜, 체크리스트
    let light_key = if s.flashlight_on { "hud.flashlight.on" } else { "hud.flashlight.off" };
    text::draw(d, font, &i18n::t(texts, light_key), 20, 20, 20, Color::WHITE);
    text::draw(d, font, &i18n::t(texts, "hud.phone.open"), 20, 46, 20, Color::WHITE);
    let day = i18n::t(texts, "hud.day").replace("{day}", &s.progress.day.to_string());
    text::draw(d, font, &day, 20, 72, 20, Color::WHITE);
    if s.map_id == crate::world::MapId::House {
        let h = crate::objective::current_house(&s.progress.verified);
        let open = h < 4 && crate::objective::hall_door_open(&s.map, h);
        text::draw(d, font, &crate::objective::keyed(&s.keys, &i18n::t(texts, crate::objective::hint(&s.progress, open))), 20, 98, 20, Color::new(230, 225, 210, 255));
    }
    if s.map_id == crate::world::MapId::House {
        draw_checklist(d, s, texts, font); // 체크리스트는 집에서만
    }

    // 오른쪽 위: 의뢰 메시지 창
    if let Some(k) = s.client_msgs.current() {
        let lines = wrap(&i18n::t(texts, k), 22);
        let box_h = 24 + lines.len() as i32 * 30;
        let x = sw - 580;
        d.draw_rectangle(x - 12, 10, 560, box_h, Color::new(0, 0, 0, 170));
        for (i, l) in lines.iter().enumerate() {
            text::draw(d, font, l, x, 22 + i as i32 * 30, 22, Color::new(235, 230, 215, 255));
        }
    }

    // 아래 가운데: 행동 문구
    if let Some(k) = s.toast.current() {
        let t = i18n::t(texts, k);
        let x = (sw / 2 - t.chars().count() as i32 * 8).max(20);
        text::draw(d, font, &t, x, sh - 150, 26, Color::WHITE);
    }

    // 아래 왼쪽: 상호작용 안내. 문 > 조사 > 소품 > 머리카락 순서는 interact::on_interact와 같다.
    let hud_y = sh - 40;
    let note_y = sh - 90;
    if let Some(i) = doors::door_in_front(&s.map, p) {
        let key = if !doors::unlocked(&s.map, &s.progress, i) || (s.map_id == crate::world::MapId::House && doors::day_locked(&s.map, &s.day_data, i)) {
            crate::objective::lock_key(&s.progress)
        } else if s.map.doors[i].target {
            "hud.interact.close"
        } else {
            "hud.interact.open"
        };
        text::draw(d, font, &crate::objective::keyed(&s.keys, &i18n::t(texts, key)), 20, hud_y, 24, Color::WHITE);
    } else if let Some(k) = prop_hint(s) {
        text::draw(d, font, &crate::objective::keyed(&s.keys, &i18n::t(texts, k)), 20, hud_y, 24, Color::WHITE);
    } else if let Some(pi) = interact::nearest_prop(s) {
        if s.map.props[pi].kind == PropKind::Hair {
            text::draw(d, font, &crate::objective::keyed(&s.keys, &i18n::t(texts, "hud.interact.pick")), 20, hud_y, 24, Color::WHITE);
        }
    }

    if let Some(pi) = interact::nearest_prop(s) {
        let key = note_key(&s.map.props[pi]);
        text::draw(d, font, &i18n::t(texts, &key), 20, note_y, 24, Color::new(230, 225, 210, 255));
    } else if s.progress.loops > 0 && map::house_at_pos(p.x, p.z).is_none() && p.x > 30.0 * CELL {
        // 루프 후 복도 끝 근처
        text::draw(d, font, &i18n::t(texts, "ending.note.hall"), 20, note_y, 24, Color::new(230, 225, 210, 255));
    }
}

// 현재 집의 체크리스트 8항목 이름. 끝난 항목은 줄을 긋는다. 글자 폭은 근사값(글자당 10px)이다.
fn draw_checklist(d: &mut RaylibDrawHandle<'_>, s: &GameState, texts: &Texts, font: &UiFont) {
    if s.cur_house == 0 {
        return;
    }
    let list = s.progress.checks[s.cur_house - 1];
    text::draw(d, font, &i18n::t(texts, "chk.title"), 20, 104, 20, Color::new(200, 195, 180, 255));
    for (i, key) in checklist::KEYS.iter().enumerate() {
        let y = 130 + i as i32 * 26;
        let name = i18n::t(texts, key);
        let done = list[i];
        let col = if done { Color::new(120, 120, 120, 255) } else { Color::WHITE };
        text::draw(d, font, &name, 20, y, 20, col);
        if done {
            let w = name.chars().count() as i32 * 10;
            d.draw_rectangle(20, y + 11, w, 2, Color::new(150, 150, 150, 255));
        }
    }
}

// 앞에 있는 소품에 맞는 E 안내(쓰레기는 줍기, 얼룩은 누르기, 나머지는 확인)
fn prop_hint(s: &GameState) -> Option<&'static str> {
    let (cx, cy, c) = props::target(&s.map, &s.player)?;
    map::house_at(cx, cy)?;
    match c {
        't' => Some("hud.interact.pick"),
        'W' | 'k' | 'b' | 'h' | 'm' => Some("hud.interact.check"),
        's' => Some("hud.interact.wipe"),
        _ => None,
    }
}

// 물건 메모 키: 1~4호는 house{번호}.note.{물건}, 5호는 ending.note.{물건}
fn note_key(pr: &Prop) -> String {
    let kind = match pr.kind {
        PropKind::Water => "water",
        PropKind::Hair => "hair",
    };
    let h = pr.house();
    if h == 5 {
        format!("ending.note.{kind}")
    } else {
        format!("house{h}.note.{kind}")
    }
}

// 글자 수 기준으로 줄을 나눈다(폰트 폭을 재지 않으므로 근사값)
fn wrap(s: &str, per_line: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut n = 0;
    for ch in s.chars() {
        if n >= per_line {
            out.push(std::mem::take(&mut cur));
            n = 0;
        }
        cur.push(ch);
        n += 1;
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

// [TEXTURE] 문 종류별 틴트: 텍스처가 이미 나무색이므로 곱하는 색은 흰색 기준 배수로만 쓴다.
// 복도 문(Hall)은 조금 어둡게, 방 문(Room)은 원래 텍스처 색 그대로(흰색).
// 원래 단색 색(col)을 곱하면 과포화되므로 쓰지 않는다. col은 단색 대체 경로에서만 쓴다.
fn tint_for(col: Color) -> Color {
    if col.r < 120 {
        Color::new(215, 215, 215, 255) // 복도 문
    } else {
        Color::WHITE // 방 문
    }
}

// 칸 하나의 조명: 기존 밝기(손전등, 깜빡임, 접근성 반영)에 연출 배수(구간 어둠, 물 하이라이트)를 곱하고, 색온도를 함께 돌려준다.
fn cell_light(
    s: &GameState,
    p: &crate::player::Player,
    cx: usize,
    cy: usize,
    wx: f32,
    wz: f32,
    flicker: f32,
    time: f32,
    h2: f32,
    water: &[(usize, usize)],
) -> (f32, [f32; 3]) {
    let base = light::cell_factor_acc(p, cx, cy, wx, wz, s.flashlight_on, flicker, time, h2, s.access.reduce_flicker);
    let f = base * crate::game::light_scale(s) * light::extra_mul(cx, cy, time, s.progress.loops > 0, water);
    // v13: 셰이더 조명이 켜지면 면 곱하기를 절반으로 약하게 한다(밝기는 셰이더가 더한다)
    let f = if crate::lit::active() { 0.5 + 0.5 * f } else { f };
    (f, light::tint_mul_for(cx, cy))
}

// 밝기 배수 f와 색온도 배수 tm을 함께 곱한다(RGB 채널마다 따로).
fn tinted(c: Color, f: f32, tm: [f32; 3]) -> Color {
    let s = |v: u8, k: f32| (v as f32 * f * k).clamp(0.0, 255.0) as u8;
    crate::look::grade(Color::new(s(c.r, tm[0]), s(c.g, tm[1]), s(c.b, tm[2]), 255))
}

// 시야 가장자리 그림자: 화면 좌우 가장자리를 어둡게 덮는다. 맥박처럼 천천히 세졌다 약해진다.
// 접근성(점프스케어 약화)이면 투명도가 절반이다(visual_fx 안에서 처리).
// 시선 방향과 가장 가까운 물 컵 사이의 각도(rad, -PI~PI). 음수면 왼쪽, 0이면 정면이다.
fn water_edge_angle(s: &GameState) -> f32 {
    let (px, pz) = (s.player.x, s.player.z);
    let mut best: Option<(f32, f32)> = None; // (거리 제곱, 각도)
    for q in s.map.props.iter().filter(|q| q.kind == PropKind::Water) {
        let dx = q.cx as f32 * CELL + CELL * 0.5 - px;
        let dz = q.cy as f32 * CELL + CELL * 0.5 - pz;
        let d2 = dx * dx + dz * dz;
        let target = dx.atan2(-dz); // 시선 공식(sin yaw, -cos yaw)과 같은 기준
        let pi = std::f32::consts::PI;
        let diff = (target - s.player.yaw + pi).rem_euclid(std::f32::consts::TAU) - pi;
        match best {
            Some((b, _)) if b <= d2 => {}
            _ => best = Some((d2, diff)),
        }
    }
    best.map_or(0.0, |(_, a)| a)
}

fn draw_edge_shadow(d: &mut RaylibDrawHandle<'_>, s: &GameState, time: f32) {
    let angle = water_edge_angle(s); // 물 컵이 있는 쪽 각도(rad). 음수면 왼쪽
    let half = (s.fov * 0.5).to_radians();
    let near = vf::edge_shadow_alpha(vf::edge_of_view(angle, half), time, s.access);
    let far = vf::edge_shadow_alpha(0.3, time, s.access); // 반대쪽은 약한 기본값
    let a = near.max(far);
    // 물 컵 쪽 가장자리를 더 어둡게 한다
    let (a_left, a_right) = if angle < 0.0 { (near, far) } else { (far, near) };
    if a <= 0.0 {
        return;
    }
    let (sw, sh) = (s.screen_w, s.screen_h);
    let band = sw / 6;
    let al_l = (a_left * 255.0) as u8;
    let al_r = (a_right * 255.0) as u8;
    d.draw_rectangle_gradient_h(0, 0, band, sh, Color::new(0, 0, 0, al_l), Color::new(0, 0, 0, 0));
    d.draw_rectangle_gradient_h(sw - band, 0, band, sh, Color::new(0, 0, 0, 0), Color::new(0, 0, 0, al_r));
}

