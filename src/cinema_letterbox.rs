// 레터박스(검은 띠): 컷신이나 엔딩 순간에만 켠다. 옵션이 꺼져 있으면 항상 0이다.
use raylib::prelude::*;

use crate::cinema_params::Params;

// 목표 값: 컷신이고 옵션이 켜져 있을 때만 1
pub fn target(cutscene: bool, option_on: bool) -> f32 {
    if cutscene && option_on {
        1.0
    } else {
        0.0
    }
}

// 띠 한쪽 높이(px). amount 0~1, 화면 높이 sh.
pub fn bar_px(sh: i32, amount: f32, p: &Params) -> i32 {
    let frac = p.get("letterbox.bar_frac", 0.11).clamp(0.0, 0.3);
    (sh as f32 * frac * amount.clamp(0.0, 1.0)).round() as i32
}

// 위와 아래에 검은 띠를 그린다. bar가 0 이하면 아무것도 그리지 않는다.
pub fn draw_bars(d: &mut RaylibDrawHandle<'_>, sw: i32, sh: i32, bar: i32) {
    if bar <= 0 {
        return;
    }
    d.draw_rectangle(0, 0, sw, bar, Color::BLACK);
    d.draw_rectangle(0, sh - bar, sw, bar, Color::BLACK);
}
