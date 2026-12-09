// 접근성 옵션 두 가지: 점프스케어 약화, 깜빡임 줄이기.
// 값은 settings.txt(reduce_scare, reduce_flicker)에서 읽는다. 기본값은 둘 다 꺼짐이다.
// 이 파일은 순수 계산만 한다(그리기와 소리를 다루지 않는다).

// 점프스케어 약화일 때 번쩍임과 실루엣의 투명도 배수
pub const SCARE_REDUCED: f32 = 0.5;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Access {
    pub reduce_scare: bool,   // 점프스케어 약화
    pub reduce_flicker: bool, // 깜빡임 줄이기
}

impl Access {
    // 설정 값 두 개에서 만든다
    pub fn from_config(reduce_scare: bool, reduce_flicker: bool) -> Access {
        Access {
            reduce_scare,
            reduce_flicker,
        }
    }

    // 스케어와 화면 효과의 투명도에 곱하는 값
    pub fn scare_scale(self) -> f32 {
        if self.reduce_scare {
            SCARE_REDUCED
        } else {
            1.0
        }
    }
}

// 연출 조명 배수를 접근성에 맞춘다. 깜빡임 줄이기면 빠지는 폭을 절반으로 줄인다.
// 완전한 어둠(0)도 0.5까지만 내려간다(손전등 플레이를 막지 않게 한다).
pub fn light_mul(mul: f32, reduce_flicker: bool) -> f32 {
    if reduce_flicker {
        1.0 - (1.0 - mul.clamp(0.0, 1.0)) * 0.5
    } else {
        mul
    }
}

// 깜빡임 소리를 낼지 정한다. 배수가 0.8보다 많이 낮고 옵션이 꺼져 있을 때만 낸다.
pub fn flicker_sound(mul: f32, reduce_flicker: bool) -> bool {
    !reduce_flicker && mul < 0.8
}
