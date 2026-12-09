// 의뢰인 메시지 창(msg.client.*)과 짧은 행동 문구(toast)를 띄우는 작은 대기열.
use crate::game::GameState;
use crate::progress::Event;

pub const CLIENT_SECS: f32 = 10.0; // 의뢰 메시지 한 개가 보이는 시간
pub const TOAST_SECS: f32 = 3.0; // 행동 문구가 보이는 시간

// 키 목록 하나를 순서대로 보여주는 대기열. 맨 앞 항목만 보인다.
pub struct Feed {
    items: Vec<(String, f32)>, // (문자열 키, 남은 시간)
}

impl Feed {
    pub fn new() -> Feed {
        Feed { items: Vec::new() }
    }

    pub fn push(&mut self, key: &str, secs: f32) {
        self.items.push((key.to_string(), secs));
    }

    pub fn tick(&mut self, dt: f32) {
        let done = match self.items.first_mut() {
            Some(f) => {
                f.1 -= dt;
                f.1 <= 0.0
            }
            None => false,
        };
        if done {
            self.items.remove(0);
        }
    }

    pub fn current(&self) -> Option<&str> {
        self.items.first().map(|f| f.0.as_str())
    }
}

// 의뢰 메시지를 띄우고 알림 소리를 낸다(파일이 없으면 조용히 넘어간다)
pub fn notify(s: &mut GameState, key: &str, secs: f32) {
    s.client_msgs.push(key, secs);
    if let Some(a) = s.audio.as_mut() {
        a.play_notify();
    }
}

// 사건에 맞는 의뢰 메시지와 문구를 대기열에 넣는다
pub fn on_event(s: &mut GameState, e: Event) {
    match e {
        Event::EnterHouse(h) => {
            let key = match h {
                2 => "msg.client.house2.1",
                3 => "msg.client.house3.1",
                4 => "msg.client.house4.1",
                5 => "msg.client.house5.1",
                _ => "",
            };
            if !key.is_empty() {
                notify(s, key, CLIENT_SECS);
            }
        }
        Event::Paid => {
            notify(s, "msg.client.payment", CLIENT_SECS);
            s.toast.push("ending.door.open", 4.0);
        }
        Event::LoopEnd => {
            notify(s, "msg.client.ending", CLIENT_SECS);
            let loops = s.progress.loops;
            if let Some(k) = crate::ending::text_keys(crate::ending::all(), loops).last() {
                s.toast.push(k, 5.0); // 이번 루프의 마지막 문구를 토스트로
            }
            s.toast.push("ending.same_house", 4.0);
            s.toast.push("ending.restart_hint", 5.0);
        }
    }
}
