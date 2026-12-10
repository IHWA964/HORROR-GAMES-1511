// [menus_ux v14] 공포 게임 메뉴 문법 모듈. 메뉴(타이틀, 일시정지, 슬롯, 설정, 키, 크레딧)와 HUD, 폰이 같은 색, 글꼴, 그리기 함수를 쓴다.
//
// 규칙
// - 박스는 최소화한다. 큰 반투명 패널 대신 어두운 비네트 위에 글자만 두고, 필요한 곳에만 1px 얇은 선을 쓴다.
// - 색은 세 가지뿐이다: 뼈색(bone), 비활성 회갈색(dim), 핏빛 강조(blood). 핏빛은 선택 표식처럼 아주 드문 곳에만 쓴다.
//   순백, 순흑, 채도 높은 파랑은 쓰지 않는다.
// - 글꼴: 제목과 대사는 세리프(NanumMyeongjo), 목표 줄과 키 안내와 값은 모노스페이스(NanumGothicCoding). text.rs가 읽는다.
//   글꼴이 없으면 기본 글꼴로 대신한다.
// - 값(색, 타자기 속도, 세기)은 data/ui_theme.txt에서 읽는다. 없거나 틀리면 기본값을 쓴다.
// - 깜빡임과 그레인의 시계는 main이 매 프레임 set_clock으로 넘긴다. reduce_flicker가 켜지면 깜빡임은 멈춘다.
//
// 공개 함수(다른 화면이 그대로 쓴다)
//   set_clock, theme, bone, dim, blood, typewriter_len, est_width, est_mono_width, fit_text,
//   vignette, grain, blackout, draw_title, draw_centered, draw_hint, draw_item, draw_item2, paper_card
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::OnceLock;

use raylib::prelude::*;

use crate::text::{self, UiFont};

/// 값 파일 경로. 없으면 기본값을 쓴다.
pub const PATH: &str = "data/ui_theme.txt";

/// 화면 색과 연출 값.
#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    pub bone: [u8; 3],  // 뼈색 글자(기본 205,198,180)
    pub dim: [u8; 3],   // 비활성 회갈색(기본 110,104,92)
    pub blood: [u8; 3], // 핏빛 강조(기본 140,30,28). 선택 표식과 위험에만
    pub flicker: f32,   // 선택 항목 깜빡임 진폭 0~0.3
    pub cps: f32,       // 타자기 속도, 초당 글자 수 1~60
    pub vignette: f32,  // 비네트 세기 0~1
    pub grain: f32,     // 필름 그레인 세기 0~1
}

/// 기본값(개발용 팔레트).
pub fn defaults() -> Theme {
    Theme {
        bone: [205, 198, 180],
        dim: [110, 104, 92],
        blood: [140, 30, 28],
        flicker: 0.06,
        cps: 14.0,
        vignette: 0.85,
        grain: 0.07,
    }
}

// r,g,b 세 수. 틀리면 None.
fn rgb(v: &str) -> Option<[u8; 3]> {
    let p: Vec<u8> = v.split(',').map(|x| x.trim().parse::<u8>()).collect::<Result<Vec<u8>, _>>().ok()?;
    if p.len() != 3 {
        return None;
    }
    Some([p[0], p[1], p[2]])
}

// 유한한 실수 하나. 틀리면 None.
fn fnum(v: &str) -> Option<f32> {
    v.parse::<f32>().ok().filter(|x| x.is_finite())
}

/// 값 글을 읽는다. 모르는 줄과 틀린 값은 건너뛰고 기본값을 쓴다.
pub fn parse(text: &str) -> Theme {
    let mut t = defaults();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with(';') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let (k, v) = (k.trim(), v.trim());
        match k {
            "bone" => {
                if let Some(c) = rgb(v) {
                    t.bone = c;
                }
            }
            "dim" => {
                if let Some(c) = rgb(v) {
                    t.dim = c;
                }
            }
            "blood" => {
                if let Some(c) = rgb(v) {
                    t.blood = c;
                }
            }
            "flicker" => {
                if let Some(x) = fnum(v) {
                    t.flicker = x.clamp(0.0, 0.3);
                }
            }
            "cps" => {
                if let Some(x) = fnum(v) {
                    t.cps = x.clamp(1.0, 60.0);
                }
            }
            "vignette" => {
                if let Some(x) = fnum(v) {
                    t.vignette = x.clamp(0.0, 1.0);
                }
            }
            "grain" => {
                if let Some(x) = fnum(v) {
                    t.grain = x.clamp(0.0, 1.0);
                }
            }
            _ => {}
        }
    }
    t
}

/// 현재 값. 처음 부를 때 PATH를 한 번 읽는다.
pub fn theme() -> &'static Theme {
    static T: OnceLock<Theme> = OnceLock::new();
    T.get_or_init(|| parse(&std::fs::read_to_string(PATH).unwrap_or_default()))
}

fn col(c: [u8; 3], a: u8) -> Color {
    Color::new(c[0], c[1], c[2], a)
}

// 각 채널을 add만큼 밝힌다(선택 줄을 살짝 밝게).
fn lift(c: [u8; 3], add: u8) -> [u8; 3] {
    [c[0].saturating_add(add), c[1].saturating_add(add), c[2].saturating_add(add)]
}

/// 뼈색(글자 기본색). a는 불투명도.
pub fn bone(a: u8) -> Color {
    col(theme().bone, a)
}

/// 비활성 회갈색.
pub fn dim(a: u8) -> Color {
    col(theme().dim, a)
}

/// 핏빛 강조. 선택 표식 같은 아주 드문 곳에만 쓴다.
pub fn blood(a: u8) -> Color {
    col(theme().blood, a)
}

static CLOCK_BITS: AtomicU32 = AtomicU32::new(0);
static CALM: AtomicBool = AtomicBool::new(false);

/// main이 매 프레임 부른다. t는 메뉴 시계(초), calm은 깜빡임 줄이기 설정이다.
pub fn set_clock(t: f32, calm: bool) {
    CLOCK_BITS.store(t.to_bits(), Ordering::Relaxed);
    CALM.store(calm, Ordering::Relaxed);
}

fn clock() -> (f32, bool) {
    (f32::from_bits(CLOCK_BITS.load(Ordering::Relaxed)), CALM.load(Ordering::Relaxed))
}

/// 타자기 글자 수. elapsed초 동안 cps 속도로 찍히면 몇 글자가 보이는지(0~total).
pub fn typewriter_len(elapsed: f32, cps: f32, total: usize) -> usize {
    if !elapsed.is_finite() || elapsed <= 0.0 || !cps.is_finite() || cps <= 0.0 {
        return 0;
    }
    ((elapsed * cps) as usize).min(total)
}

/// 세리프 글자 폭 어림. ASCII는 글자 크기의 0.55배, 그 밖(한글 등)은 1배로 본다.
pub fn est_width(s: &str, size: i32) -> i32 {
    s.chars()
        .map(|c| if c.is_ascii() { size as f32 * 0.55 } else { size as f32 })
        .sum::<f32>() as i32
}

/// 모노스페이스 글자 폭 어림: 글자마다 글자 크기의 0.6배.
pub fn est_mono_width(s: &str, size: i32) -> i32 {
    (s.chars().count() as f32 * size as f32 * 0.6) as i32
}

/// 칸 avail 픽셀 안에 들도록 뒤를 줄이고 ..을 붙인다.
pub fn fit_text(s: &str, avail: i32, size: i32) -> String {
    if est_width(s, size) <= avail {
        return s.to_string();
    }
    let dots = est_width("..", size);
    let mut out = String::new();
    let mut w = 0;
    for c in s.chars() {
        let cw = est_width(&c.to_string(), size);
        if w + cw + dots > avail {
            break;
        }
        w += cw;
        out.push(c);
    }
    out.push_str("..");
    out
}

/// 가장자리를 어둡게 누르는 비네트. strength는 0~1이고 설정의 vignette 값과 곱한다.
pub fn vignette(d: &mut RaylibDrawHandle<'_>, sw: i32, sh: i32, strength: f32) {
    let s = (strength * theme().vignette).clamp(0.0, 1.0);
    if s <= 0.0 {
        return;
    }
    d.draw_rectangle_gradient_v(0, 0, sw, sh / 3, Color::new(0, 0, 0, (230.0 * s) as u8), Color::new(0, 0, 0, 0));
    d.draw_rectangle_gradient_v(0, sh - sh / 3, sw, sh / 3, Color::new(0, 0, 0, 0), Color::new(0, 0, 0, (230.0 * s) as u8));
    let steps = 16;
    let w = ((sw as f32 * 0.14) / steps as f32).max(1.0) as i32;
    for i in 0..steps {
        let f = 1.0 - i as f32 / steps as f32;
        let a = (200.0 * s * f) as u8;
        let x = i * w;
        d.draw_rectangle(x, 0, w, sh, Color::new(0, 0, 0, a));
        d.draw_rectangle(sw - x - w, 0, w, sh, Color::new(0, 0, 0, a));
    }
}

/// 필름 그레인: 뼈색 점을 시계 프레임마다 다르게 흩는다. strength는 0~1이고 설정의 grain 값과 곱한다.
pub fn grain(d: &mut RaylibDrawHandle<'_>, sw: i32, sh: i32, t: f32, strength: f32) {
    let s = (strength * theme().grain).clamp(0.0, 1.0);
    if s <= 0.0 || sw <= 0 || sh <= 0 {
        return;
    }
    let frame = (t * 24.0) as u32;
    let n = ((sw * sh) / 9000).clamp(80, 600) as u32;
    let mut h = frame.wrapping_mul(2_654_435_761).wrapping_add(12_345);
    let (w, hh) = (sw as u32, sh as u32);
    for _ in 0..n {
        h ^= h << 13;
        h ^= h >> 17;
        h ^= h << 5;
        let x = (h % w) as i32;
        h ^= h << 13;
        h ^= h >> 17;
        h ^= h << 5;
        let y = (h % hh) as i32;
        let a = ((h >> 24) as f32 / 255.0 * 40.0 * s) as u8;
        d.draw_rectangle(x, y, 1, 1, col(theme().bone, a));
    }
}

/// 화면 전체를 검게 덮는다. a는 0~1이고 화면 전환 페이드에 쓴다.
pub fn blackout(d: &mut RaylibDrawHandle<'_>, sw: i32, sh: i32, a: f32) {
    let a = (a.clamp(0.0, 1.0) * 255.0) as u8;
    if a > 0 {
        d.draw_rectangle(0, 0, sw, sh, Color::new(0, 0, 0, a));
    }
}

/// 가운데 정렬 세리프 글자(제목 등). alpha는 페이드 불투명도다.
pub fn draw_title(d: &mut RaylibDrawHandle<'_>, font: &UiFont, s: &str, sw: i32, y: i32, size: i32, alpha: u8) {
    draw_title_dx(d, font, s, sw, 0, y, size, alpha);
}

/// [v14] 제목을 가로 가운데에 두고 dx만큼 옆으로 민다(등장 떨림에 쓴다). 폭은 실제 글꼴로 잰다.
pub fn draw_title_dx(d: &mut RaylibDrawHandle<'_>, font: &UiFont, s: &str, sw: i32, dx: i32, y: i32, size: i32, alpha: u8) {
    let x = (sw - text::width_serif(font, s, size)) / 2 + dx;
    text::draw_serif(d, font, s, x, y, size, bone(alpha));
}

/// [v14] 세리프 글자 폭(실제 글꼴 기준). 메뉴 줄의 가운데 정렬에 쓴다.
pub fn serif_width(font: &UiFont, s: &str, size: i32) -> i32 {
    text::width_serif(font, s, size)
}

/// 가운데 정렬 세리프 글자, 색을 정한다.
pub fn draw_centered(d: &mut RaylibDrawHandle<'_>, font: &UiFont, s: &str, sw: i32, y: i32, size: i32, color: Color) {
    let x = (sw - text::width_serif(font, s, size)) / 2;
    text::draw_serif(d, font, s, x, y, size, color);
}

/// 아래쪽 모노스페이스 안내 줄. 가운데에 놓고 아래에서 size+10만큼 띄운다.
pub fn draw_hint(d: &mut RaylibDrawHandle<'_>, font: &UiFont, s: &str, sw: i32, sh: i32, size: i32) {
    let x = (sw - est_mono_width(s, size)) / 2;
    text::draw_mono(d, font, s, x, sh - size - 10, size, dim(255));
}

/// 메뉴 한 줄. 박스 없이 글자만 쓴다. 고른 줄은 앞에 핏빛 '›' 표식, 밝은 글자, 아래 얇은 선을 쓰고
/// 밝기가 아주 조금 깜빡인다(reduce_flicker가 켜지면 멈춘다). 못 고르는 줄은 비활성 색이다.
pub fn draw_item(d: &mut RaylibDrawHandle<'_>, font: &UiFont, r: Rectangle, label: &str, selected: bool, enabled: bool, fs: i32) {
    let x = r.x as i32;
    let y = r.y as i32;
    let w = r.width as i32;
    let h = r.height as i32;
    let ty = y + (h - fs) / 2;
    let text_x = x + 12 + fs;
    if selected {
        let (t, calm) = clock();
        let pulse = if calm { 0.0 } else { theme().flicker * (0.5 + 0.5 * (t * 9.0).sin()) };
        let a = (255.0 * (1.0 - pulse.clamp(0.0, 1.0))) as u8;
        text::draw_serif(d, font, "›", x + 4, ty, fs, blood(255));
        let c = if enabled { col(lift(theme().bone, 25), a) } else { dim(255) };
        text::draw_serif(d, font, label, text_x, ty, fs, c);
        d.draw_rectangle(text_x, y + h - 2, (w - (text_x - x) - 8).max(0), 1, bone(70));
    } else {
        let c = if enabled { bone(190) } else { dim(255) };
        text::draw_serif(d, font, label, text_x, ty, fs, c);
    }
}

/// 두 열 줄: 왼쪽은 이름(세리프), 오른쪽은 값(모노스페이스, 오른쪽 맞춤). 이름은 값 자리를 피해 줄인다.
pub fn draw_item2(d: &mut RaylibDrawHandle<'_>, font: &UiFont, r: Rectangle, label: &str, value: &str, selected: bool, enabled: bool, fs: i32) {
    let vs = (fs * 9 / 10).max(10);
    let vw = est_mono_width(value, vs);
    let avail = r.width as i32 - vw - fs - 40;
    let shown = fit_text(label, avail.max(40), fs);
    draw_item(d, font, r, &shown, selected, enabled, fs);
    let x = r.x as i32 + r.width as i32 - vw - 16;
    let ty = r.y as i32 + (r.height as i32 - vs) / 2;
    let c = if !enabled {
        dim(255)
    } else if selected {
        col(lift(theme().bone, 25), 255)
    } else {
        bone(220)
    };
    text::draw_mono(d, font, value, x, ty, vs, c);
}

/// 종이 메모 카드: 아주 어두운 바탕과 1px 뼈색 선 프레임. 슬롯 화면 뒤에 쓴다.
pub fn paper_card(d: &mut RaylibDrawHandle<'_>, sw: i32, sh: i32) {
    let w = ((sw as f32) * 0.5).clamp(300.0, 640.0) as i32;
    let h = ((sh as f32) * 0.62) as i32;
    let x = (sw - w) / 2;
    let y = (sh - h) / 2;
    d.draw_rectangle(x, y, w, h, Color::new(26, 23, 20, 150));
    d.draw_rectangle_lines(x, y, w, h, bone(90));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sat(c: [u8; 3]) -> f32 {
        let mx = c.iter().copied().max().unwrap() as f32;
        let mn = c.iter().copied().min().unwrap() as f32;
        if mx == 0.0 { 0.0 } else { (mx - mn) / mx }
    }

    // 기본 팔레트는 설계 값과 같다.
    #[test]
    fn defaults_match_palette() {
        let t = defaults();
        assert_eq!(t.bone, [205, 198, 180]);
        assert_eq!(t.dim, [110, 104, 92]);
        assert_eq!(t.blood, [140, 30, 28]);
    }

    // 순백과 순흑을 쓰지 않고, 핏빛만 채도가 높다.
    #[test]
    fn palette_has_no_pure_white_and_blood_is_only_saturated_color() {
        let t = defaults();
        for c in [t.bone, t.dim] {
            assert!(c.iter().all(|v| *v != 255), "순백: {c:?}");
            assert!(c.iter().any(|v| *v > 0), "순흑: {c:?}");
            assert!(sat(c) < 0.2, "채도 높음: {c:?}");
        }
        assert!(sat(t.blood) > 0.6);
    }

    // 값 파일: 맞는 줄은 적용되고, 틀린 줄은 기본값을 쓰며, 범위 밖 값은 자른다.
    #[test]
    fn parse_overrides_and_rejects_bad_values() {
        let t = parse("bone=1,2,3\ncps=abc\nflicker=9\nblood=300,0,0\n; 주석\n");
        assert_eq!(t.bone, [1, 2, 3]);
        assert_eq!(t.cps, defaults().cps);
        assert!((t.flicker - 0.3).abs() < 1e-6);
        assert_eq!(t.blood, defaults().blood);
    }

    // 타자기: 처음은 0, 시간이 지나면 늘고, 총 글자 수를 넘지 않는다.
    #[test]
    fn typewriter_grows_and_caps() {
        assert_eq!(typewriter_len(0.0, 14.0, 50), 0);
        assert_eq!(typewriter_len(-1.0, 14.0, 50), 0);
        assert_eq!(typewriter_len(1.0, 14.0, 50), 14);
        assert_eq!(typewriter_len(100.0, 14.0, 50), 50);
        assert_eq!(typewriter_len(f32::NAN, 14.0, 50), 0);
    }

    // 한글은 같은 크기의 ASCII보다 넓게 어림한다.
    #[test]
    fn hangul_is_wider_than_ascii() {
        assert!(est_width("가", 30) > est_width("a", 30));
        assert!(est_mono_width("abc", 20) == 36);
    }

    // 줄이면 칸 안에 들고 끝에 ..이 붙는다. 들어가면 그대로 둔다.
    #[test]
    fn fit_text_shortens_to_width() {
        let s = fit_text("a very long label that does not fit in the row", 100, 20);
        assert!(est_width(&s, 20) <= 100, "{s}");
        assert!(s.ends_with(".."));
        assert_eq!(fit_text("ok", 100, 20), "ok");
    }

    // 글꼴 파일이 저장소에 있다(세리프, 모노스페이스).
    #[test]
    fn theme_fonts_are_in_repo() {
        assert!(std::path::Path::new(crate::text::SERIF_PATH).exists());
        assert!(std::path::Path::new(crate::text::MONO_PATH).exists());
    }

    // 제목과 메뉴 값의 자리: 세 창 크기에서 두 열 줄의 값 자리가 줄 안에 있다.
    #[test]
    fn value_column_fits_each_window() {
        for (sw, sh) in [(640, 360), (1280, 720), (1920, 1080)] {
            let fs = crate::ux_title::row_font(sh);
            let r = crate::ux_title::row_rect(sw, sh, 0);
            let vs = (fs * 9 / 10).max(10);
            let vw = est_mono_width("100%", vs);
            assert!(vw + fs + 40 < r.width as i32, "{sw}x{sh}");
        }
    }
}
