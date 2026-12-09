// 302호 윤서와의 채팅.
// 주인공의 답(예, 아니오)은 한 번만 고르고 기록만 한다. 답에 따라 달라지는 것은
// 윤서의 답 한 줄(app.chat.yoon.reply.yes 또는 .no)뿐이다. 이야기는 나뉘지 않는다.
#![allow(dead_code)]

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Answer {
    Yes,
    No,
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Chat {
    pub answer: Option<Answer>, // 고른 답(없으면 아직 안 고름)
}

// 선택지 두 개의 키(예, 아니오). 0번이 예, 1번이 아니오다.
pub const CHOICE_KEYS: [&str; 2] = ["app.chat.yoon.choice.yes", "app.chat.yoon.choice.no"];

// 선택지는 3일차부터, 아직 답하지 않았을 때 보인다.
pub fn choice_visible(chat: &Chat, day: usize) -> bool {
    day >= 3 && chat.answer.is_none()
}

// 답을 기록한다. 이미 답했으면 아무것도 바꾸지 않고 false를 돌려준다.
pub fn answer(chat: &mut Chat, a: Answer) -> bool {
    if chat.answer.is_some() {
        return false;
    }
    chat.answer = Some(a);
    true
}

// 답에 따른 윤서의 한 줄 키. 답이 없으면 None.
pub fn reply_key(chat: &Chat) -> Option<&'static str> {
    match chat.answer {
        Some(Answer::Yes) => Some("app.chat.yoon.reply.yes"),
        Some(Answer::No) => Some("app.chat.yoon.reply.no"),
        None => None,
    }
}

// 보이는 대화 줄 키를 위에서 아래 순서로 돌려준다.
// 3일차 첫 말, 답 한 줄, 4일차, 5일차 두 줄, 루프 3회 이후 끊김 예고, 루프 4회 이후 끝.
pub fn lines(chat: &Chat, day: usize, loops: u32) -> Vec<&'static str> {
    let mut out = Vec::new();
    if day >= 3 {
        out.push("app.chat.yoon.1");
    }
    if let Some(k) = reply_key(chat) {
        out.push(k);
    }
    if day >= 4 {
        out.push("app.chat.yoon.2");
    }
    if day >= 5 {
        out.push("app.chat.yoon.3");
        out.push("app.chat.yoon.4");
    }
    if loops >= 3 {
        out.push("app.chat.yoon.left");
    }
    if loops >= 4 {
        out.push("app.chat.yoon.loop4");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answer_is_kept_once() {
        let mut c = Chat::default();
        assert!(answer(&mut c, Answer::Yes));
        assert!(!answer(&mut c, Answer::No));
        assert_eq!(c.answer, Some(Answer::Yes));
    }

    #[test]
    fn choice_hidden_before_day_three_and_after_answer() {
        let mut c = Chat::default();
        assert!(!choice_visible(&c, 2));
        assert!(choice_visible(&c, 3));
        answer(&mut c, Answer::No);
        assert!(!choice_visible(&c, 3));
    }

    #[test]
    fn yes_and_no_differ_in_one_line_only() {
        let mut y = Chat::default();
        answer(&mut y, Answer::Yes);
        let mut n = Chat::default();
        answer(&mut n, Answer::No);
        let ly = lines(&y, 5, 0);
        let ln = lines(&n, 5, 0);
        assert_eq!(ly.len(), ln.len());
        let diff = ly.iter().zip(ln.iter()).filter(|(a, b)| a != b).count();
        assert_eq!(diff, 1);
    }

    #[test]
    fn chat_ends_at_loop_four() {
        let c = Chat::default();
        assert!(!lines(&c, 5, 3).contains(&"app.chat.yoon.loop4"));
        assert!(lines(&c, 5, 4).contains(&"app.chat.yoon.loop4"));
    }
}
