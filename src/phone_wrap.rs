// 줄바꿈. 글자 폭을 재서 한 줄의 가로 길이를 넘지 않게 나눈다.
// 폭은 text.rs의 폰트(UiFont)로 잰다. 폰트 파일이 없을 때만 글자 종류로 어림한다.
use crate::text::UiFont;
use raylib::prelude::RaylibFont; // measure_text 메서드를 쓰려면 이 트레이트가 필요하다

// 폰트로 글을 줄로 나눈다. size는 글자 크기, max_w는 줄의 최대 가로(화면 픽셀).
pub fn wrap(font: &UiFont, text: &str, size: i32, max_w: i32) -> Vec<String> {
    let width = |s: &str| measure(font, s, size);
    wrap_with(text, max_w as f32, &width)
}

// 한 글의 가로 길이(픽셀).
// 폰트가 있으면 Font의 measure_text(raylib-rs core/text.rs의 시그니처)를 쓴다.
// 폰트가 없으면 ASCII는 0.55칸, 그 밖은 1칸으로 어림한다(폰트 없을 때의 기본값).
pub fn measure(font: &UiFont, s: &str, size: i32) -> f32 {
    match font.mono.as_ref().or(font.font.as_ref()) {
        Some(f) => f.measure_text(s, size as f32, 1.0).x,
        None => s
            .chars()
            .map(|c| if c.is_ascii() { 0.55 } else { 1.0 })
            .sum::<f32>()
            * size as f32,
    }
}

// 폭 계산 함수를 바깥에서 받는 줄나눔(테스트하기 쉽게 나눴다).
// 넘치면 마지막 공백에서 끊고, 공백이 없으면 글자에서 끊는다. 빈 글은 빈 줄 하나가 된다.
pub fn wrap_with(text: &str, max_w: f32, width: &dyn Fn(&str) -> f32) -> Vec<String> {
    if text.is_empty() {
        return vec![String::new()];
    }
    let mut out: Vec<String> = Vec::new();
    let mut line = String::new();
    for c in text.chars() {
        if line.is_empty() && c == ' ' {
            continue; // 줄 머리의 공백은 버린다
        }
        let mut cand = line.clone();
        cand.push(c);
        if line.is_empty() || width(&cand) <= max_w {
            line = cand;
            continue;
        }
        if c == ' ' {
            out.push(line.trim_end().to_string());
            line = String::new();
            continue;
        }
        match line.rfind(' ') {
            Some(p) => {
                out.push(line[..p].trim_end().to_string());
                line = format!("{}{}", &line[p + 1..], c);
            }
            None => {
                out.push(line.clone());
                line = c.to_string();
            }
        }
    }
    out.push(line.trim_end().to_string());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // 글자 하나를 폭 1로 치는 가짜 측정
    fn by_chars(s: &str) -> f32 {
        s.chars().count() as f32
    }

    #[test]
    fn empty_text_is_one_blank_line() {
        assert_eq!(wrap_with("", 5.0, &by_chars), vec![String::new()]);
    }

    #[test]
    fn breaks_at_space_when_too_long() {
        assert_eq!(wrap_with("ab cd ef", 5.0, &by_chars), vec!["ab cd", "ef"]);
    }

    #[test]
    fn short_text_stays_one_line() {
        assert_eq!(wrap_with("abc", 5.0, &by_chars), vec!["abc"]);
    }

    #[test]
    fn long_word_breaks_inside() {
        assert_eq!(wrap_with("abcdef", 4.0, &by_chars), vec!["abcd", "ef"]);
    }
}
