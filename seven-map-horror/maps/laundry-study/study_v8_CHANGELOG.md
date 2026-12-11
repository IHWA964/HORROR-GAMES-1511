# 스터디카페 v8 변경·검증 기록

원본: `01_laundry_study/study_v7.glb`
원본 SHA-256: `3dbdba50029f320b14513505a9ecab49a5e87594aac434885f76bff58a39b43d`
수정본: `study_v8.glb`
수정본 크기: 561460 bytes
수정본 SHA-256: `1c7f4ac11e492babca7d06fbe3807da4537723fd95e2bb7190d533e5eb51f6d8`

## 확인된 내용

- 인수인계 문서는 중앙 group room이 위와 입구가 열린 반개방 구역이라고 명시한다. GLB의 geometry와 오프라인 1인칭 투영에서도 밀폐된 방, 문, 천장은 확인되지 않았다. 열린 배치를 유지하면서 표시 보드에 `OPEN / NOOK` 픽셀 표식을 새 geometry로 추가했다.
- 원본 GLB에는 `KHR_lights_punctual` 실제 조명이 없다. LED 패널의 emissive 재질은 광원 투사를 보장하지 않는다. 수정본에는 세 개의 낮은 세기 따뜻한 천장 point light와 하나의 약한 nook accent를 넣었다.
- 기존 오프라인 1인칭 투영은 통로와 nook 입구의 배치를 보여주지만 게임 화면은 아니다. study 전용 데모는 저장소 자료에서 찾지 못했다. 공개 `play.html`에는 일반 이동·충돌 테스트와 B2/야간 사무실 데모만 기재돼 있다.

## 검증

- 입력의 `study_v7.glb` SHA-256이 기대값과 일치했다. 수정본 GLB v2를 재파싱해 JSON/BIN 길이, 추가 mesh/accessor/index 범위, 네 조명 참조를 확인했다. 원본 113개 노드는 보존했다.
- 표식은 기존 `group_room_display` 보드의 X/Y 경계 안에 있고, 보드 앞면에서 15 mm 떨어져 있다. `sign_ivory` 재질을 사용한다.
- `access_gate_bars`와 식물 crown/stem의 AABB 후보 쌍은 triangle surface intersection 0건이었다. 후보만으로 실제 충돌이라 단정하지 않았고 수정하지 않았다. divider top/posts 및 frame/header의 면 교차는 의도된 구조 접합으로 보아 유지했다.

## 미검증

study 전용 실행 데모가 없어 실제 WebGL 렌더, 조명 지원·노출, 플레이어 이동·충돌, 좁은 회전, 카메라 클리핑, FPS, 콘솔은 미검증이다. `KHR_lights_punctual` 지원이 대상 런타임에서 확인되지 않았고 빌드 로그도 없다.

실행 파일은 `study_v8.glb`다. Khronos glTF Viewer 또는 프로젝트 엔진에서 열 수 있다. 이 작업에서는 대상 엔진을 실행하지 않았다.
