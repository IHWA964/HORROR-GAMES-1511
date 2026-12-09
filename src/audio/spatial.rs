// 소리. 파일 효과음은 assets/sfx 에서 읽고, 파일이 없으면 sfxgen.rs가 코드로 합성한다(파일 우선).
// 합성 효과음은 처음 쓸 때 한 번만 만든다(지연 생성). 시작 때는 룸톤 층(웅웅, 에어컨, 냉장고)과 복도 웅웅 소리를 만든다.
// 룸톤, 맥박, 복도 소리는 StaticSoundData에 샘플을 직접 넣는다(docs.rs 0.12.6 확인).
// 3D 패닝은 확인된 API가 없어서 넣지 않는다. 먼 소리의 좌우는 sfxgen2::to_stereo가 직접 정한다.
// v8: 룸톤 주기를 1초로 줄였다. 음량 변화(무음 페이드)가 최대 1초 안에 반영되게 하려는 것이다.
// v9: 긴장도(dread)를 set_dread로 받는다. 룸톤 층 음량, 맥박 간격과 크기, 드론, 귀 울림,
//     먼 소리(배관, 윗집 발소리, 벽 긁힘, 숨소리, 먼 문)의 무작위 발생, 무음 보호 규칙을 여기서 한다.
use std::f32::consts::TAU;
use std::sync::Arc;

use kira::{
    AudioManager, AudioManagerSettings, Decibels, DefaultBackend, Frame,
    sound::static_sound::{StaticSoundData, StaticSoundSettings},
};

use super::sfxgen::{self, Surface};
use super::sfxgen2;
use super::sfxgen3;
use crate::dread;

pub const SFX_DIR: &str = "assets/sfx";
pub const STEP_DISTANCE: f32 = 0.9; // 이만큼 걸을 때마다 발소리 한 번
const RATE: u32 = 44100;
const TONE_SECS: f32 = 1.0; // 룸톤 샘플 길이(주기 재생). 1초 단위로 음량을 바꾼다
const HALL_SECS: f32 = 2.0; // 복도 웅웅 소리 샘플 길이
const PULSE_SECS: f32 = 1.0; // 맥박 샘플 길이
const PULSE_RANGE: f32 = 3.0; // 복도 중심선에서 이 거리(m) 밖이면 맥박 무음
const FADE_SECS: f32 = 0.8; // 무음 연출의 내려가는 시간과 돌아오는 시간(각각)
const EDGE_SECS: f32 = 0.05; // 샘플 양 끝 페이드 길이(반복 때 끊김 방지)

const DRONE_GAP: f32 = 8.0; // 드론 샘플 길이(8초 루프)
const TINNITUS_GAP: f32 = 4.0; // 귀 울림 샘플 길이(4초)
const SILENT_ABOVE: f32 = 0.5; // 무음 페이드 값이 이보다 크면 무음으로 본다
const AFTER_SIL_WAIT: f32 = 0.5; // 무음이 끝나고 이만큼 뒤에 작은 소리를 낸다(1.5초 안)
const FAR_KINDS: usize = 5; // 먼 소리 종류 수: 배관, 윗집 발소리, 벽 긁힘, 숨소리, 먼 문
const FAR_VARIANTS: usize = 2; // 먼 소리 변형 수(같은 종류라도 두 가지를 번갈아 쓴다)
const FAR_DB: f32 = -18.0; // 먼 소리 기본 크기(dB). 긴장도가 오르면 조금 커진다
const FAR_SEED: u32 = 0x5EED_0001; // 먼 소리 무작위의 씨앗(결정적)

// 발소리 변형 수, 물방울 변형 수(돌아가며 쓴다)
const STEP_VARIANTS: usize = 6;
const WATER_VARIANTS: usize = 3;

// 지연 생성 칸 번호. 칸 하나에 소리 하나(또는 변형 하나)가 들어간다.
const K_STEP: usize = 0; // K_STEP..K_STEP+6 : 발소리 변형
const K_DROP: usize = K_STEP + STEP_VARIANTS; // 3칸 : 물방울 변형
const K_NEAR: usize = K_DROP + WATER_VARIANTS; // 물컵 근처 물소리
const K_DOOR: usize = K_NEAR + 1; // 4칸 : 문(복도/방 × 열림/닫힘)
const K_SHUTTER: usize = K_DOOR + 4;
const K_BUZZ: usize = K_SHUTTER + 1;
const K_NOTIFY: usize = K_BUZZ + 1;
const K_CRUMPLE: usize = K_NOTIFY + 1;
const K_WIPE: usize = K_CRUMPLE + 1;
const K_KNOCK: usize = K_WIPE + 1;
const K_TV: usize = K_KNOCK + 1;
const K_FLICKER: usize = K_TV + 1;
const K_STING_LOW: usize = K_FLICKER + 1;
const K_STING_HIGH: usize = K_STING_LOW + 1;
const K_FAR_DOOR: usize = K_STING_HIGH + 1;
const K_BATH_STEP: usize = K_FAR_DOOR + 1; // v10: 욕실 타일 발소리
const K_CARPET_STEP: usize = K_BATH_STEP + 1; // v10: 침실 카펫 발소리
const K_MAT_STEP: usize = K_CARPET_STEP + 1; // v10: 주방 장판 발소리
const K_CUP_DROP: usize = K_MAT_STEP + 1; // v10: 물컵에 물 떨어짐
const K_TAP_DRIP: usize = K_CUP_DROP + 1; // v10: 수도꼭지 똑똑
const K_ELEV_BELL: usize = K_TAP_DRIP + 1; // v10: 승강기 도착 종
const K_COUNT: usize = K_ELEV_BELL + 1;

// 매 프레임 소리에 필요한 상황 값
pub struct Env {
    pub in_corridor: bool,   // 복도(집 밖)에 있는가
    pub corridor_dist: f32,  // 복도 가운데 선에서 떨어진 거리(m)
    pub water_level: f32,    // 0~1, 물이 늘어난 정도
}

pub struct Audio {
    manager: AudioManager<DefaultBackend>,
    cache: Vec<Option<StaticSoundData>>, // 지연 생성 칸(K_* 번호로 찾는다)
    floor: Surface,                      // 지금 밟고 있는 바닥
    walked: f32,
    step_n: u32,  // 발소리 순번(변형을 돌려 쓴다)
    drop_n: u32,  // 물방울 순번
    fade_p: f32,  // 0=룸톤 그대로, 1=무음(무음 직전 페이드)
    duck: f32,    // 룸톤 음량 곱(1=그대로, 0.95 등 낮춤)
    sil_on: bool, // 무음 연출이 도는 중인가
    sil_t: f32,   // 무음 연출이 시작한 뒤 흐른 시간(초)
    sil_hold: f32, // 완전 무음으로 머무는 시간(초)
    tone: StaticSoundData,   // 룸톤 웅웅
    hall: StaticSoundData,   // 복도 웅웅(연출)
    pulse: StaticSoundData,  // 맥박
    aircon: StaticSoundData, // v9: 에어컨 소음 층
    fridge: StaticSoundData, // v9: 냉장고 소음 층
    drone: Option<StaticSoundData>, // v9: 드론 층(지연 생성)
    tin: Option<StaticSoundData>,   // v9: 귀 울림(지연 생성)
    far: Vec<Option<StaticSoundData>>, // v9: 먼 소리 칸(종류 × 변형, 지연 생성)
    tone_t: f32,
    pulse_t: f32,
    drone_t: f32,
    tin_t: f32,
    dread_now: f32,  // v9: 긴장도 0~1(game.rs가 set_dread로 넣는다)
    loud_on: bool,   // v9: 큰 소리 제한 옵션
    far_wait: f32,   // v9: 다음 먼 소리까지 남은 시간(초)
    far_n: u32,      // v9: 먼 소리 순번(씨앗)
    sil_run: f32,    // v9: 지금 무음이 이어진 시간(초)
    after_sil: f32,  // v9: 무음이 끝난 뒤 흐른 시간. -1이면 무음 뒤 구간이 아니다
    small_done: bool, // v9: 이번 무음 뒤 작은 소리를 이미 냈는가
    ground: u8,       // v10: 발밑 바닥(0 기본, 1 욕실, 2 카펫, 3 주방 장판)
    room: Option<StaticSoundData>, // v10: 집 룸톤(8초 루프). 집이 바뀌면 set_house가 새로 만든다
    room_h: usize,    // v10: 지금 룸톤의 집 번호(0이면 아직 없음)
    room_t: f32,      // v10: 룸톤 주기 시계(초)
    named: Vec<(String, StaticSoundData)>, // v12: 이름으로 재생하는 소리 칸
}

impl Audio {
    // 소리 장치를 못 열면 None. 호출하는 쪽은 None이면 소리를 건너뛴다.
    pub fn new() -> Option<Audio> {
        let manager = AudioManager::<DefaultBackend>::new(AudioManagerSettings::default()).ok()?;
        Some(Audio {
            manager,
            cache: (0..K_COUNT).map(|_| None).collect(),
            floor: Surface::Wood,
            walked: 0.0,
            step_n: 0,
            drop_n: 0,
            fade_p: 0.0,
            duck: 1.0,
            sil_on: false,
            sil_t: 0.0,
            sil_hold: 0.0,
            tone: synth(TONE_SECS, room_tone),
            hall: synth(HALL_SECS, hall_hum),
            pulse: synth(PULSE_SECS, heartbeat),
            aircon: synth(TONE_SECS, aircon_tone),
            fridge: synth(TONE_SECS, fridge_tone),
            drone: None,
            tin: None,
            far: (0..FAR_KINDS * FAR_VARIANTS).map(|_| None).collect(),
            tone_t: TONE_SECS, // 처음 프레임에 바로 한 번 재생
            pulse_t: 0.0,
            drone_t: DRONE_GAP,
            tin_t: 0.0,
            dread_now: 0.0,
            loud_on: false,
            far_wait: 6.0, // 시작하고 6초 뒤 첫 먼 소리
            far_n: 0,
            sil_run: 0.0,
            after_sil: -1.0,
            small_done: false,
            ground: 0,
            room: None,
            room_h: 0,
            room_t: 8.0,
            named: Vec::new(),
        })
    }

    // v9: 긴장도와 큰 소리 제한 옵션을 넣는다. game.rs가 매 프레임 update 전에 부른다.
    pub fn set_dread(&mut self, d: f32, loud_limit_on: bool) {
        self.dread_now = d.clamp(0.0, 1.0);
        self.loud_on = loud_limit_on;
    }

    // 지금 밟는 바닥을 정한다. 바뀌면 발소리 변형을 새로 만든다.
    // v10: 발밑 바닥 칸 종류(0 기본, 1 욕실, 2 카펫, 3 장판). on_walk가 발소리를 고른다.
    pub fn set_ground(&mut self, g: u8) {
        self.ground = g;
    }

    // v10: 집이 바뀌면 그 집의 룸톤을 만든다. 복도(0)면 그대로 둔다.
    pub fn set_house(&mut self, h: usize) {
        if h == 0 || h == self.room_h {
            return;
        }
        self.room_h = h;
        self.room = Some(sfxgen::to_sound(sfxgen3::room_tone(h as u8)));
        self.room_t = 8.0; // 바로 한 번 나오게 한다
    }

    pub fn set_floor(&mut self, f: Surface) {
        if f != self.floor {
            self.floor = f;
            for k in 0..STEP_VARIANTS {
                self.cache[K_STEP + k] = None;
            }
        }
    }

    // 걸은 거리를 넣으면 일정 간격마다 발소리를 낸다.
    pub fn on_walk(&mut self, moved: f32) {
        self.walked += moved;
        if self.walked >= STEP_DISTANCE {
            self.walked = 0.0;
            let v = (self.step_n as usize) % STEP_VARIANTS;
            self.step_n = self.step_n.wrapping_add(1);
            let floor = self.floor;
            match self.ground {
                1 => self.play_bath_step(),
                2 => self.play_carpet_step(),
                3 => self.play_mat_step(),
                _ => self.play_slot(K_STEP + v, "step.ogg", -12.0, || sfxgen::footstep(floor, v as u32)),
            }
        }
    }

    // 문 소리(기존 호출용): 가벼운 방 문이 열리는 소리
    pub fn play_door(&mut self) {
        self.play_door_kind(false, true);
    }

    // 문 소리. heavy=true는 복도 문, opening=true는 열림
    pub fn play_door_kind(&mut self, heavy: bool, opening: bool) {
        let key = K_DOOR + (heavy as usize) * 2 + (opening as usize);
        let seed = key as u32;
        self.play_slot(key, "door.ogg", -6.0, || sfxgen::door(heavy, opening, seed));
    }

    // 물방울 한 번. 변형 3개를 돌아가며 쓴다(같은 소리 반복 방지).
    pub fn play_water(&mut self) {
        let v = (self.drop_n as usize) % WATER_VARIANTS;
        self.drop_n = self.drop_n.wrapping_add(1);
        self.play_slot(K_DROP + v, "water.ogg", -14.0, || sfxgen::water_drop(v as u8, v as u32));
    }

    // 물컵 근처 미세한 물소리(한 번). 연출 drip_far가 쓴다.
    pub fn play_water_near(&mut self) {
        if self.room_h == 2 || self.room_h == 5 {
            // v12: 2호는 물소리가 왼쪽 멀리, 5호는 오른쪽 가까이서 들린다
            let (pan, dist, db) = if self.room_h == 2 { (-0.7, 2.0, -10.0) } else { (0.5, 1.0, -13.0) };
            let s = sfxgen::water_near(7);
            self.play_panned(&s, pan, dist, db);
        } else {
            self.play_slot(K_NEAR, "water_near.ogg", -10.0, || sfxgen::water_near(7));
        }
    }

    pub fn play_shutter(&mut self) {
        self.play_slot(K_SHUTTER, "shutter.ogg", -8.0, || sfxgen::shutter(1));
    }

    // 진동(폰 맥박 연출 pulse_low가 쓴다)
    pub fn play_vibrate(&mut self) {
        self.play_slot(K_BUZZ, "vibrate.ogg", -12.0, sfxgen::vibrate);
    }

    // v10: 욕실 타일 발소리(발밑이 욕실일 때)
    pub fn play_bath_step(&mut self) {
        self.play_slot(K_BATH_STEP, "step_bath.ogg", -14.0, || sfxgen3::footstep_bath(3));
    }

    // v10: 침실 카펫 발소리
    pub fn play_carpet_step(&mut self) {
        self.play_slot(K_CARPET_STEP, "step_carpet.ogg", -16.0, || sfxgen3::footstep_carpet(5));
    }

    // v10: 주방 장판 발소리
    pub fn play_mat_step(&mut self) {
        self.play_slot(K_MAT_STEP, "step_kitchen.ogg", -15.0, || sfxgen3::footstep_kitchen(7));
    }

    // v10: 물컵에 물 떨어지는 소리(행동 한 번)
    pub fn play_cup_drop(&mut self) {
        self.play_slot(K_CUP_DROP, "cup_drop.ogg", -17.0, || sfxgen3::cup_drop(5));
    }

    // v10: 수도꼭지 똑똑 소리
    pub fn play_tap_drip(&mut self) {
        self.play_slot(K_TAP_DRIP, "tap_drip.ogg", -18.0, || sfxgen3::tap_drip(6));
    }

    // v10: 승강기 도착 종
    pub fn play_elevator_bell(&mut self) {
        self.play_slot(K_ELEV_BELL, "elevator_bell.ogg", -14.0, sfxgen3::elevator_chime);
    }

    // v10: 세트피스 합성 소리(setpiece::synth). 짧아서 부를 때마다 만든다.
    pub fn play_setpiece(&mut self, name: &str) {
        if let Some(samples) = crate::setpiece::synth(name) {
            fire_one(&mut self.manager, &sfxgen::to_sound(samples), -10.0);
        }
    }

    pub fn play_notify(&mut self) {
        self.play_slot(K_NOTIFY, "notify.ogg", -10.0, sfxgen::notify);
    }

    // 쓰레기 줍기: 종이 구김
    pub fn play_crumple(&mut self) {
        self.play_slot(K_CRUMPLE, "crumple.ogg", -12.0, || sfxgen::paper_crumple(3));
    }

    // 얼룩 닦기: 천 문지름(한 번 재생. 계속 들리게 하려면 호출하는 쪽이 주기적으로 부른다)
    pub fn play_wipe(&mut self) {
        self.play_slot(K_WIPE, "wipe.ogg", -12.0, || sfxgen::wipe_loop(5));
    }

    // 욕실 똑똑(연출 knock_far가 쓴다)
    pub fn play_knock(&mut self) {
        self.play_slot(K_KNOCK, "knock.ogg", -12.0, || sfxgen::bathroom_knock(9));
    }

    // 옆집 TV 잡음(한 번 재생. 계속 들리게 하려면 주기적으로 부른다)
    pub fn play_tv(&mut self) {
        self.play_slot(K_TV, "tv.ogg", -22.0, || sfxgen::tv_static_loop(11));
    }

    // 형광등 깜빡임과 지지직(조명 연출 light가 줄 때 쓴다)
    pub fn play_flicker(&mut self) {
        self.play_slot(K_FLICKER, "flicker.ogg", -22.0, || sfxgen::fluorescent_flicker(13));
    }

    // 점프스케어 스팅어. high=false는 저음 충격, true는 고음 긁힘. 둘 이상 겹치지 않게 호출한다.
    pub fn play_stinger(&mut self, high: bool) {
        if high {
            self.play_slot(K_STING_HIGH, "sting_high.ogg", -4.0, || sfxgen::stinger_high(21));
        } else {
            self.play_slot(K_STING_LOW, "sting_low.ogg", -4.0, || sfxgen::stinger_low(20));
        }
    }

    // 멀리서 문 닫히는 소리(연출 door_far가 쓴다)
    pub fn play_far_door(&mut self) {
        self.play_slot(K_FAR_DOOR, "door_far.ogg", -14.0, || sfxgen::distant_door(17));
    }

    // 복도 웅웅 소리(연출 hall_hum). 한 번 재생하고 길이는 샘플이 정한다.
    pub fn play_hall_hum(&mut self) {
        fire_one(&mut self.manager, &self.hall, -16.0);
    }

    // 룸톤 음량 곱을 정한다(연출 room_hum_lower). 1=그대로, 0.95=조금 낮춤. 0.5~1 사이로 자른다.
    pub fn set_room_duck(&mut self, gain: f32) {
        self.duck = gain.clamp(0.5, 1.0);
    }

    // 무음 연출을 시작한다(연출 silence_cut). 0.8초 내려가고, hold_secs 동안 무음, 0.8초 돌아온다.
    // 정산 뒤에는 hold_secs를 길게(6~10초) 준다. 무음 중 발소리는 그대로 난다.
    pub fn start_silence(&mut self, hold_secs: f32) {
        self.sil_on = true;
        self.sil_t = 0.0;
        self.sil_hold = hold_secs.clamp(0.0, 10.0);
    }

    // 무음 직전 '소리가 빠지는' 값을 직접 넣는다: 0=룸톤 그대로, 1=무음. 매 프레임 호출해도 된다.
    pub fn set_fade(&mut self, progress: f32) {
        self.fade_p = progress.clamp(0.0, 1.0);
    }

    // 매 프레임: 무음 연출, 룸톤 층(긴장도로 음량), 맥박, 드론, 귀 울림, 먼 소리.
    pub fn update(&mut self, dt: f32, env: &Env) {
        self.update_silence(dt);
        let silent = self.update_silence_guard(dt);

        let l = dread::layers(self.dread_now);
        let loud = dread::loud_limit_db(self.loud_on);
        let p = self.fade_p;
        let g_all = sfxgen::fade_gain(p);
        let duck_db = 20.0 * self.duck.log10();

        // 룸톤 층 1초 주기: 웅웅, 에어컨, 냉장고. 무음 때는 fade_of_layer 순서로 먼저 줄어든다.
        self.tone_t += dt;
        if self.tone_t >= TONE_SECS {
            // 0으로 되돌리면 프레임 시간만큼 간격이 매번 벌어진다. 샘플 길이만 빼서 주기를 맞춘다.
            self.tone_t -= TONE_SECS;
            let hum_base = l.hum_db - 24.0 * env.water_level + duck_db + loud;
            if let Some(db) = gain_db(hum_base, (1.0 - dread::fade_of_layer(3, p)) * g_all) {
                fire_one(&mut self.manager, &self.tone, db);
            }
            if let Some(db) = gain_db(l.aircon_db + duck_db + loud, (1.0 - dread::fade_of_layer(2, p)) * g_all) {
                fire_one(&mut self.manager, &self.aircon, db);
            }
            if let Some(db) = gain_db(l.fridge_db + duck_db + loud, (1.0 - dread::fade_of_layer(1, p)) * g_all) {
                fire_one(&mut self.manager, &self.fridge, db);
            }
        }

        // 드론 층: 8초 루프. 샘플 양 끝이 0이라 이어 틀어도 끊김이 작다.
        // v10: 집 룸톤은 8초마다 한 번씩 낸다(샘플 길이가 8초)
        self.room_t += dt;
        if self.room_t >= 8.0 {
            self.room_t -= 8.0;
            if let (Some(data), Some(db)) = (self.room.as_ref(), gain_db(-26.0 + duck_db + loud, g_all)) {
                fire_one(&mut self.manager, data, db);
            }
        }
        self.drone_t += dt;
        if self.drone_t >= DRONE_GAP {
            self.drone_t -= DRONE_GAP;
            if let Some(db) = gain_db(l.drone_db + loud, (1.0 - dread::fade_of_layer(0, p)) * g_all) {
                let data = self.drone.get_or_insert_with(|| sfxgen::to_sound(sfxgen2::drone_loop(31)));
                fire_one(&mut self.manager, data, db);
            }
        }

        // 귀 울림: 긴장도 0.6 아래에서는 꺼져 있다(layers가 -90 dB로 준다). 4초마다 한 번.
        if l.tinnitus_db > -80.0 {
            self.tin_t += dt;
            if self.tin_t >= TINNITUS_GAP {
                self.tin_t -= TINNITUS_GAP;
                if let Some(db) = gain_db(l.tinnitus_db + loud, g_all) {
                    let data = self.tin.get_or_insert_with(|| sfxgen::to_sound(sfxgen2::tinnitus(43)));
                    fire_one(&mut self.manager, data, db);
                }
            }
        } else {
            self.tin_t = 0.0;
        }

        // 맥박: 복도에서만. 간격과 크기는 긴장도로 정한다. 가장자리에서 조금 작아진다.
        if env.in_corridor && env.corridor_dist < PULSE_RANGE {
            self.pulse_t += dt;
            if self.pulse_t >= l.pulse_period {
                self.pulse_t = 0.0;
                let near = 1.0 - env.corridor_dist / PULSE_RANGE;
                if g_all > 0.001 {
                    let db = l.pulse_db + 6.0 * (near - 1.0) + loud;
                    fire_one(&mut self.manager, &self.pulse, db);
                }
            }
        } else {
            self.pulse_t = 0.0;
        }

        // 먼 소리: 무음 중에는 쉰다(무음 보호 규칙의 강제 소리는 위에서 따로 낸다).
        self.far_wait -= dt;
        if self.far_wait <= 0.0 && !silent {
            self.play_far();
        }
    }

    // 무음의 연속 길이와 무음 뒤 작은 소리를 지킨다. 무음 중이면 true.
    // 규칙(dread.rs): 연속 무음은 긴장도에 따라 8초 → 3초를 넘지 않는다. 무음이 끝나고 1.5초 안에 작은 소리가 있어야 한다.
    fn update_silence_guard(&mut self, dt: f32) -> bool {
        let silent = self.fade_p > SILENT_ABOVE;
        if silent {
            if self.sil_run <= 0.0 {
                self.small_done = false; // 새 무음이 시작했다
                self.after_sil = -1.0;
            }
            self.sil_run += dt;
            if dread::silence_must_break(self.sil_run, self.dread_now) {
                self.sil_run = 0.0; // 무음을 강제로 끊고 작은 소리를 낸다
                self.play_far();
            }
        } else {
            if self.sil_run > 0.0 {
                self.after_sil = 0.0; // 방금 무음이 끝났다
            } else if self.after_sil >= 0.0 {
                self.after_sil += dt;
            }
            self.sil_run = 0.0;
            if self.after_sil >= AFTER_SIL_WAIT
                && !self.small_done
                && dread::small_sound_due(self.after_sil)
            {
                self.small_done = true;
                self.play_far();
            }
        }
        silent
    }

    // 먼 소리 하나를 내고 다음 간격을 정한다. 종류와 변형은 씨앗 번호로 정한다(같은 번호면 같은 결과).
    // 간격: 긴장도의 최소 간격(40초 → 12초)에서 1.5배까지 무작위로 늘어난다.
    fn play_far(&mut self) {
        let n = self.far_n;
        self.far_n = self.far_n.wrapping_add(1);
        let kind = ((unit(FAR_SEED, n) * FAR_KINDS as f32) as usize).min(FAR_KINDS - 1);
        let var = (n as usize) % FAR_VARIANTS;
        let gap = dread::layers(self.dread_now).far_gap;
        self.far_wait = gap * (1.0 + 0.5 * unit(FAR_SEED ^ 0x77, n));
        let seed = FAR_SEED.wrapping_add((kind * FAR_VARIANTS + var) as u32);
        let db = FAR_DB + 6.0 * self.dread_now + dread::loud_limit_db(self.loud_on);
        let data = self.far[kind * FAR_VARIANTS + var].get_or_insert_with(|| far_make(kind, seed));
        fire_one(&mut self.manager, data, db);
    }

    // 무음 연출의 시간을 넘기고 페이드 값을 맞춘다. 끝나면 페이드를 0으로 되돌린다.
    fn update_silence(&mut self, dt: f32) {
        if !self.sil_on {
            return;
        }
        self.sil_t += dt;
        match silence_progress(self.sil_t, self.sil_hold) {
            Some(p) => self.set_fade(p),
            None => {
                self.sil_on = false;
                self.set_fade(0.0);
            }
        }
    }

    // v12: 좌우 패닝(pan -1~1)과 거리 감쇠(dist, m)를 넣어 한 번 재생한다. 샘플은 모노다.
    pub fn play_panned(&mut self, samples: &[f32], pan: f32, dist: f32, db: f32) {
        let data = sfxgen2::to_stereo(samples, pan);
        fire_one(&mut self.manager, &data, db + dist_db(dist));
    }

    // v12: 이름으로 소리 하나를 재생한다. 처음 한 번만 만든다. 이름 목록은 named_samples가 정한다.
    pub fn play_named(&mut self, name: &str, db: f32) {
        let idx = match self.named.iter().position(|(n, _)| n.as_str() == name) {
            Some(i) => i,
            None => {
                let Some(samples) = named_samples(name, self.room_h.max(1) as u8) else {
                    return;
                };
                self.named.push((name.to_string(), sfxgen::to_sound(samples)));
                self.named.len() - 1
            }
        };
        fire_one(&mut self.manager, &self.named[idx].1, db);
    }

    // 칸을 채우고(처음 한 번만 파일 또는 합성) 바로 재생한다.
    fn play_slot(&mut self, key: usize, file: &str, db: f32, make: impl FnOnce() -> Vec<f32>) {
        let data = slot(&mut self.cache, key, file, make);
        fire_one(&mut self.manager, data, db);
    }
}

// 무음 연출의 진행. t는 연출을 시작한 뒤 흐른 시간(초), hold는 완전 무음 시간(초).
// 반환: Some(0~1) 는 지금 페이드 값(0=소리 그대로, 1=무음). None이면 연출이 끝났다.
pub fn silence_progress(t: f32, hold: f32) -> Option<f32> {
    let hold_end = FADE_SECS + hold;
    let end = hold_end + FADE_SECS;
    if t < 0.0 || t >= end {
        None
    } else if t < FADE_SECS {
        Some(t / FADE_SECS)
    } else if t < hold_end {
        Some(1.0)
    } else {
        Some(1.0 - (t - hold_end) / FADE_SECS)
    }
}

// 칸이 비어 있으면 채운다. 파일이 있으면 파일을, 없으면 합성 결과를 넣는다.
fn slot<'a>(
    cache: &'a mut [Option<StaticSoundData>],
    key: usize,
    file: &str,
    make: impl FnOnce() -> Vec<f32>,
) -> &'a StaticSoundData {
    cache[key].get_or_insert_with(|| load(file).unwrap_or_else(|| sfxgen::to_sound(make())))
}

fn load(name: &str) -> Option<StaticSoundData> {
    StaticSoundData::from_file(format!("{SFX_DIR}/{name}")).ok()
}

// 볼륨은 Decibels로 감싸서 넘긴다(StaticSoundSettings::volume은 Into<Value<Decibels>>를 받는다)
fn fire_one(manager: &mut AudioManager<DefaultBackend>, data: &StaticSoundData, db: f32) {
    let settings = StaticSoundSettings::new().volume(Decibels(db));
    let _ = manager.play(data.clone().with_settings(settings));
}

// v12: 거리 감쇠 dB. 0m는 0dB, 거리가 두 배가 되면 약 6dB 작아진다(1/(1+d)).
pub fn dist_db(dist: f32) -> f32 {
    20.0 * (1.0 / (1.0 + dist.max(0.0))).log10()
}

// v12: 이름으로 된 소리의 샘플을 만든다. 이름은 data/audio/sounds.txt 와 scenes.txt 의 이름이다.
pub fn named_samples(name: &str, house: u8) -> Option<Vec<f32>> {
    Some(match name {
        "paper_soak" => sfxgen3::paper_soak(3),
        "hair_rustle" => sfxgen3::hair_rustle(4),
        "cloth_rustle" => sfxgen3::cloth_rustle(6),
        "key_click" => sfxgen3::key_click(house % 4),
        "phone_vibrate" => sfxgen3::phone_vibrate_variant(house % 3),
        "stair_echo" => sfxgen3::stair_echo(10),
        "pipe_ring" => sfxgen3::pipe_ring(12),
        "radio_static" => sfxgen3::radio_static(15),
        "radio_crackle" => sfxgen3::radio_crackle(16),
        "drain_gurgle" => sfxgen3::drain_gurgle(17),
        "walk_on_water" => sfxgen3::walk_on_water(18),
        "elevator_chime" => sfxgen3::elevator_chime(),
        "fade_tone" => sfxgen3::fade_tone(),
        "drone_dissonant" => sfxgen3::drone_dissonant(),
        _ => return None,
    })
}

// 기준 dB에 층 세기 g(0~1)를 곱한 dB를 준다. g가 아주 작으면 None(재생하지 않는다).
fn gain_db(base: f32, g: f32) -> Option<f32> {
    if g > 0.001 {
        Some(base + 20.0 * g.log10())
    } else {
        None
    }
}

// 먼 소리 한 종류를 스테레오 샘플로 만든다. 좌우 위치는 종류마다 정해 둔다.
// 배관 -0.4, 윗집 발소리 0, 벽 긁힘 -0.6(벽 쪽), 숨소리 0, 먼 문 0.
fn far_make(kind: usize, seed: u32) -> StaticSoundData {
    match kind {
        0 => sfxgen2::to_stereo(&sfxgen2::pipe_clank(seed), -0.4),
        1 => sfxgen2::to_stereo(&sfxgen2::upstairs_step(seed), 0.0),
        2 => sfxgen2::to_stereo(&sfxgen2::wall_scrape(seed), -0.6),
        3 => sfxgen2::to_stereo(&sfxgen2::breath(seed), 0.0),
        _ => sfxgen2::to_stereo(&sfxgen::distant_door(seed), 0.0),
    }
}

// 샘플을 메모리에서 직접 만든다(파일을 쓰지 않는다)
fn synth(secs: f32, f: fn(f32, usize) -> f32) -> StaticSoundData {
    let n = (secs * RATE as f32) as usize;
    let frames: Vec<Frame> = (0..n)
        .map(|i| Frame::from_mono(f(i as f32 / RATE as f32, i)))
        .collect();
    StaticSoundData {
        sample_rate: RATE,
        frames: Arc::from(frames),
        settings: StaticSoundSettings::new(),
        slice: None,
    }
}

// 룸톤: 낮은 험과 약한 잡음. 1초 주기이므로 50Hz, 120Hz는 정확히 맞아떨어진다.
fn room_tone(t: f32, i: usize) -> f32 {
    let hum = 0.035 * (TAU * 50.0 * t).sin() + 0.02 * (TAU * 120.0 * t).sin();
    let hiss = 0.012 * noise(i);
    let edge = (t.min(TONE_SECS - t) / EDGE_SECS).clamp(0.0, 1.0);
    (hum + hiss) * edge
}

// v9: 에어컨 소음 층. 잡음을 몇 개씩 평균해 고역을 조금 줄인다. 1초 루프.
fn aircon_tone(t: f32, i: usize) -> f32 {
    let n = (noise(i) + noise(i + 1) + noise(i + 2) + noise(i + 3)) * 0.25;
    let edge = (t.min(TONE_SECS - t) / EDGE_SECS).clamp(0.0, 1.0);
    n * 0.05 * edge
}

// v9: 냉장고 소음 층. 60Hz와 120Hz 사인파. 1초 루프(둘 다 정수 주기).
fn fridge_tone(t: f32, _i: usize) -> f32 {
    let v = 0.03 * (TAU * 60.0 * t).sin() + 0.012 * (TAU * 120.0 * t).sin();
    let edge = (t.min(TONE_SECS - t) / EDGE_SECS).clamp(0.0, 1.0);
    v * edge
}

// 복도 웅웅 소리: 45Hz 험이 천천히 커졌다 작아진다. 2초 주기(45, 90Hz, 0.5Hz 모두 정수 주기).
fn hall_hum(t: f32, _i: usize) -> f32 {
    let swell = 0.5 + 0.5 * (TAU * 0.5 * t).sin();
    let v = 0.03 * (TAU * 45.0 * t).sin() + 0.015 * (TAU * 90.0 * t).sin() * swell;
    let edge = (t.min(HALL_SECS - t) / EDGE_SECS).clamp(0.0, 1.0);
    v * edge
}

// 맥박: 40~80Hz 근처의 두 번 쿵 소리 한 주기
fn heartbeat(t: f32, _i: usize) -> f32 {
    (thump(t, 0.0, 0.55) + thump(t, 0.28, 0.35)) * 0.8
}

fn thump(t: f32, at: f32, amp: f32) -> f32 {
    let d = t - at;
    if d < 0.0 {
        return 0.0;
    }
    amp * (-d * 14.0).exp() * (TAU * 52.0 * d).sin()
}

// 샘플 번호로 만드는 -1~1 잡음(결정적)
fn noise(i: usize) -> f32 {
    let mut x = (i as u32).wrapping_mul(2_654_435_761);
    x ^= x >> 13;
    x = x.wrapping_mul(0x85EB_CA6B);
    (x as f32 / u32::MAX as f32) * 2.0 - 1.0
}

// v9: 씨앗과 번호로 0~1 값을 만든다(결정적). 먼 소리의 종류와 간격에 쓴다.
fn unit(seed: u32, n: u32) -> f32 {
    let mut x = n.wrapping_mul(0x9E37_79B9) ^ seed;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297A_2D39);
    x ^= x >> 15;
    x as f32 / u32::MAX as f32
}
