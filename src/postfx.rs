// 후처리(저해상도 렌더 + 셰이더). 장면은 여기서 만든 렌더 텍스처에 그려지고,
// present()가 정수 배율로 창에 키우면서 셰이더를 입힌다.
// retro=0이면 텍스처를 창 크기로 만들고 셰이더 없이 그대로 보여준다.
// v9 visual_mood: 색수차, 어두운 곳의 색 번짐, 공포 순간 채도 감소 uniform을 더했다.
use raylib::prelude::*;

pub const LOW_W: i32 = 640; // 내부 렌더 해상도
pub const LOW_H: i32 = 360;
pub const SHADER_PATH: &str = "assets/shaders/postfx.fs";

// 효과 세기. 여기서 한 곳만 바꾸면 된다.
const VIGNETTE: f32 = 0.45;
const GRAIN: f32 = 0.024;
const DESAT: f32 = 0.17;
const FOG: f32 = 0.35;
const WOBBLE: f32 = 0.6;
pub const CHROMA: f32 = 0.9; // 색수차 세기(텍셀 단위, 가장자리에서만)
pub const DARK_BLEED: f32 = 0.53; // 어두운 곳 색 번짐
pub const DREAD_MAX: f32 = 1.0; // 공포 순간 채도 감소 최대
// v11 셰이더 실험 기본값. 과하지 않게 두었다. 0이면 그 효과가 꺼진다.
pub const BLOOM: f32 = 0.15;
pub const GRADE_GREEN: f32 = 0.12;
pub const GRADE_WARM: f32 = 0.0; // 전구 장면에서만 올린다
pub const SHADOW_COOL: f32 = 0.15;
pub const CORNER_AO: f32 = 0.25;
pub const DUST: f32 = 0.08;
pub const BREATH: f32 = 0.04;
pub const PIXELATE: f32 = 0.0; // 기본 끔
pub const SCAN: f32 = 0.0; // 기본 끔
pub const DITHER: f32 = 0.0; // 기본 끔
pub const CALM: f32 = 1.0; // 접근성 옵션이 켜지면 0.3 안팎으로 낮춘다

pub struct PostFx {
    pub retro: bool,
    pub win_w: i32,
    pub win_h: i32,
    pub tw: i32, // 렌더 텍스처 너비
    pub th: i32, // 렌더 텍스처 높이
    pub target: RenderTexture2D,
    pub shader: Shader,
    pub glass: Option<Shader>,
    pub title: Option<Shader>,
    pub finder: Option<crate::film::Finder>,
    pub loc_time: i32,
    pub loc_res: i32,
    pub loc_vignette: i32,
    pub loc_grain: i32,
    pub loc_desat: i32,
    pub loc_fog: i32,
    pub loc_wobble: i32,
    pub loc_chroma: i32,
    pub loc_dark_bleed: i32,
    pub loc_dread: i32,
}

// 창을 만든 뒤 한 번 부른다. 셰이더 파일이 없으면 raylib 기본 셰이더로 그려지고 효과만 빠진다.
pub fn new(
    rl: &mut RaylibHandle,
    thread: &RaylibThread,
    retro: bool,
    win_w: i32,
    win_h: i32,
) -> Result<PostFx, String> {
    let (tw, th) = if retro { (LOW_W, LOW_H) } else { (win_w, win_h) };
    let target = rl
        .load_render_texture(thread, tw as u32, th as u32)
        .map_err(|_| "렌더 텍스처 생성 실패".to_string())?;
    let mut shader = rl.load_shader(thread, None, Some(SHADER_PATH));
    let loc_time = shader.get_shader_location("uTime");
    let loc_res = shader.get_shader_location("uResolution");
    let loc_vignette = shader.get_shader_location("uVignette");
    let loc_grain = shader.get_shader_location("uGrain");
    let loc_desat = shader.get_shader_location("uDesat");
    let loc_fog = shader.get_shader_location("uFog");
    let loc_wobble = shader.get_shader_location("uWobble");
    let loc_chroma = shader.get_shader_location("uChroma");
    let loc_dark_bleed = shader.get_shader_location("uDarkBleed");
    let loc_dread = shader.get_shader_location("uDread");

    // 고정 값은 한 번만 넣는다(셰이더 프로그램에 남는다)
    shader.set_shader_value(loc_vignette, VIGNETTE);
    shader.set_shader_value(loc_grain, GRAIN);
    shader.set_shader_value(loc_desat, DESAT);
    shader.set_shader_value(loc_fog, FOG);
    shader.set_shader_value(loc_wobble, WOBBLE);
    shader.set_shader_value(loc_chroma, CHROMA);
    shader.set_shader_value(loc_dark_bleed, DARK_BLEED);
    shader.set_shader_value(loc_dread, 0.0f32);
    shader.set_shader_value(loc_res, Vector2::new(tw as f32, th as f32));
    let l_uBloom = shader.get_shader_location("uBloom");
    shader.set_shader_value(l_uBloom, BLOOM);
    let l_uGradeGreen = shader.get_shader_location("uGradeGreen");
    shader.set_shader_value(l_uGradeGreen, GRADE_GREEN);
    let l_uGradeWarm = shader.get_shader_location("uGradeWarm");
    shader.set_shader_value(l_uGradeWarm, GRADE_WARM);
    let l_uShadowCool = shader.get_shader_location("uShadowCool");
    shader.set_shader_value(l_uShadowCool, SHADOW_COOL);
    let l_uCornerAO = shader.get_shader_location("uCornerAO");
    shader.set_shader_value(l_uCornerAO, CORNER_AO);
    let l_uDust = shader.get_shader_location("uDust");
    shader.set_shader_value(l_uDust, DUST);
    let l_uBreath = shader.get_shader_location("uBreath");
    shader.set_shader_value(l_uBreath, BREATH);
    let l_uPixelate = shader.get_shader_location("uPixelate");
    shader.set_shader_value(l_uPixelate, PIXELATE);
    let l_uScan = shader.get_shader_location("uScan");
    shader.set_shader_value(l_uScan, SCAN);
    let l_uDither = shader.get_shader_location("uDither");
    shader.set_shader_value(l_uDither, DITHER);
    let l_uCalm = shader.get_shader_location("uCalm");
    shader.set_shader_value(l_uCalm, CALM);

    Ok(PostFx {
        retro,
        win_w,
        win_h,
        tw,
        th,
        target,
        shader,
        glass: crate::glass::load(rl, thread),
        finder: None,
        title: crate::ux_title::load(rl, thread),
        loc_time,
        loc_res,
        loc_vignette,
        loc_grain,
        loc_desat,
        loc_fog,
        loc_wobble,
        loc_chroma,
        loc_dark_bleed,
        loc_dread,
    })
}

// 렌더 텍스처를 창에 그린다. 정수 배율, 가운데 정렬, 최근접(셰이더 안에서 처리).
// dread는 0~1 공포 정도(연출 쪽에서 준다). 값은 DREAD_MAX를 넘지 않게 자른다.
pub fn present(d: &mut RaylibDrawHandle<'_>, fx: &mut PostFx, time: f32, dread: f32) {
    let scale = ((fx.win_w / fx.tw).min(fx.win_h / fx.th)).max(1);
    let dw = (fx.tw * scale) as f32;
    let dh = (fx.th * scale) as f32;
    let dx = ((fx.win_w - fx.tw * scale) / 2) as f32;
    let dy = ((fx.win_h - fx.th * scale) / 2) as f32;
    let dest = Rectangle::new(dx, dy, dw, dh);
    // 렌더 텍스처는 위아래가 뒤집혀 있으므로 원본 높이를 음수로 준다
    let src = Rectangle::new(0.0, 0.0, fx.tw as f32, -(fx.th as f32));
    let origin = Vector2::new(0.0, 0.0);

    if !fx.retro {
        d.draw_texture_pro(&fx.target, src, dest, origin, 0.0, Color::WHITE);
        return;
    }

    fx.shader.set_shader_value(fx.loc_time, time);
    fx.shader.set_shader_value(fx.loc_dread, dread.clamp(0.0, DREAD_MAX));
    fx.shader.set_shader_value(fx.loc_res, Vector2::new(fx.tw as f32, fx.th as f32));
    let mut sh = d.begin_shader_mode(&mut fx.shader);
    sh.draw_texture_pro(&fx.target, src, dest, origin, 0.0, Color::WHITE);
}
