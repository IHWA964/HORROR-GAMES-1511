// 장면 연출 규칙 묶음. 어느 장면에서 어떤 장치를 얼마나 켤지 한 곳에서 정한다.
// 순수 계산만 한다. 설계서 docs/visual_mood_v1.md 표와 같은 값을 쓴다.

// 장면 종류
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Scene {
    Hall,       // 복도
    Living,     // 거실(따뜻함)
    Bath,       // 욕실(차가움)
    Exit,       // 비상구 쪽(녹색)
    Mirror,     // 거울 앞
    DoorGap,    // 문 틈
    WaterSpill, // 물을 쏟은 자리
    Ending,     // 다섯 번째 집
}

// 장면의 공포 정도(0~1). 0이면 평온, 1이면 가장 무섭다. 채도 감소와 그림자 세기에 쓴다.
pub fn dread_of(scene: Scene, beat: f32) -> f32 {
    let base = match scene {
        Scene::Hall => 0.15,
        Scene::Living => 0.05,
        Scene::Bath => 0.35,
        Scene::Exit => 0.45,
        Scene::Mirror => 0.5,
        Scene::DoorGap => 0.6,
        Scene::WaterSpill => 0.3,
        Scene::Ending => 0.55,
    };
    (base + beat * 0.4).clamp(0.0, 1.0)
}

// 장면별 최대 연출 큐브 수(성능 예산). 설계서 표와 같다.
pub fn cube_budget(scene: Scene) -> usize {
    match scene {
        Scene::Hall => 420,
        Scene::Living => 380,
        Scene::Bath => 300,
        Scene::Exit => 240,
        Scene::Mirror => 200,
        Scene::DoorGap => 160,
        Scene::WaterSpill => 120,
        Scene::Ending => 360,
    }
}

// 장면 안 셰이더 연산 예산(셰이더 한 번당 대략 텍스처 샘플 수). 전체는 9번 샘플이다.
pub fn shader_samples() -> usize {
    9
}
