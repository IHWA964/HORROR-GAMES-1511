# 스터디카페 V8 1인칭 기술 데모 V4 검증 기록

## 대상과 실행 경로

- 브랜치: `ai/pally-study-demo-v4-12`
- 대상 파일: `study_v8_first_person_demo_v4_lighting.html`
- 입력 모델: 기존 `study_v8.glb` (561,460 bytes). GLB 원본, V2/V3 데모는 수정하지 않았습니다.
- 검증한 불변 커밋: `139ff8313fc96242944aeaa57f198dba9f4f27bd`
- 고정 URL: https://raw.githack.com/IHWA964/HORROR-GAMES-1511/139ff8313fc96242944aeaa57f198dba9f4f27bd/seven-map-horror/maps/laundry-study/study_v8_first_person_demo_v4_lighting.html
- 로컬 재현: 저장소 루트에서 `python3 -m http.server 4173` 실행 후 `/seven-map-horror/maps/laundry-study/study_v8_first_person_demo_v4_lighting.html`을 엽니다. Three.js 모듈은 jsDelivr에서 불러오므로 인터넷 연결이 필요합니다.

## 실제 브라우저 관찰

Chrome 158 / Linux x86_64, CSS 뷰포트 412×915, DPR 2.625, 캔버스 618×1372에서 실행했습니다. 브라우저가 보고한 WebGL은 WebGL 2.0 / GLSL ES 3.00, ANGLE의 NVIDIA L40S-2Q 경로였습니다.

- GLB가 로드되고 장면이 렌더됐습니다. HUD는 114 meshes, 근사 AABB collider 48개, 범위 12.02×3.60×9.10 m를 표시했습니다. GLB 조명 4개, 조명 배수 0.06, `warm_led` emissive 0.35, 노출 0.68이 보고됐습니다.
- 시작 버튼 클릭 뒤 포인터 잠금이 걸렸고 WASD 상태가 표시됐습니다.
- 같은 시점에서 `F`를 눌러 손전등을 끄자 장면이 눈에 띄게 어두워졌고, 다시 켜자 밝아졌습니다.
- `W` 이동으로 z가 약 -0.02에서 -0.98까지 변했습니다. 책상 쪽으로 계속 전진했을 때 z 약 -1.11에서 멈추고 충돌 표본 수가 증가했습니다. `A` 이동으로 x가 약 0.34에서 0.21까지 변한 뒤 반복 입력에서는 위치가 유지되고 충돌 표본 수가 늘었습니다. 이는 데모의 근사 AABB 경계에서 이동이 막힌 관찰입니다.
- `window.__studyDemo.getState()`가 정상 반환해 위치, 잠금, 손전등, 모델 조명 수, `mapLightScale=0.06`, 노출 `0.68`, 관찰 FPS 값을 제공했습니다. WebGL 컨텍스트는 유지됐고 `getError()`는 0 (`NO_ERROR`)이었습니다.

## 실행 환경의 경고와 제한

- 테스트 중 HUD FPS는 약 12.4–16.5였고 마지막 표시값은 약 13.1이었습니다. 브라우저 로그에는 software-WebGL fallback 폐기 예정 경고와 `GPU stall due to ReadPixels` 경고가 있었습니다. 이 수치는 해당 브라우저 세션에서만 관찰한 값이며 사용자 기기의 GPU 성능이나 장시간 성능을 보장하지 않습니다.
- 움직임 검사는 시작 위치 주변과 책상 경계의 짧은 구간만 확인했습니다. 전체 맵 경로, 모든 좌석 간격, 정밀 메시/캡슐 충돌, 끼임·카메라 클리핑, 모바일·실제 사용자 기기, 장시간 FPS는 미검증입니다.
- 이 파일은 정적 GLB를 불러오는 기술 프리뷰입니다. 완성 게임이나 실제 게임 엔진 통합 결과로 볼 수 없습니다. 별도 엔진 빌드 설정이 없어 빌드 명령은 없습니다.
- 움직이는 브랜치 별칭으로 연 첫 브라우저 세션에서는 진단 getter가 `modelLightScale is not defined`라고 보고됐지만, 같은 브랜치의 최신 커밋을 고정해 다시 연 페이지에서는 getter가 정상 반환했습니다. 재현 가능한 검증 기준은 위의 커밋 고정 URL입니다. 별칭 URL과 고정 URL의 응답 차이 원인은 확인하지 못했습니다.

## 빌드 및 테스트 로그 요약

- 빌드: 별도 빌드 단계 없음 (단일 브라우저 HTML 기술 프리뷰).
- 브라우저: GLB 로드 및 렌더 성공, 시작/포인터 잠금 성공, 손전등 OFF/ON 시각 차이 관찰, 제한된 이동 및 책상 AABB 경계 정지 관찰, 진단 getter 반환, WebGL `getError() = 0`.
- 성능/로그: HUD 약 12.4–16.5 FPS; software-WebGL fallback 및 ReadPixels stall 경고. 사용자의 실제 기기 성능은 미검증.
