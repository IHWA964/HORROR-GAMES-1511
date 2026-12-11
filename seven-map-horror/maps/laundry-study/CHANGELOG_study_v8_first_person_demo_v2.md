# 스터디카페 V8 1인칭 기술 데모 V2 변경 기록

- 기준 모델: 기존 `study_v8.glb` (561,460 bytes, SHA-256 `1c7f4ac11e492babca7d06fbe3807da4537723fd95e2bb7190d533e5eb51f6d8`). GLB 원본과 정적 뷰어는 수정하지 않았다.
- 기준 데모: `ai/pally-study-v8`의 별도 V1 `study_v8_first_person_demo.html`. V1 파일도 수정하지 않았다.
- 새 파일: `study_v8_first_person_demo_v2.html`.
- 확인된 차이: V1은 매초 HUD 메트릭 문자열을 누적해 뷰포트를 가렸다. V2는 GLB 요약과 한 줄짜리 현재 상태를 교체 표시하므로 HUD 길이가 제한된다.
- V2에서도 WebGL 장면, WASD/마우스 시점, Shift 이동, F 손전등을 유지한다. 충돌은 렌더 메쉬의 월드 AABB를 사용한 근사 처리다.
- V2는 독립적인 엔진 기반 게임이 아니라 study_v8.glb를 불러오는 브라우저 WebGL 기술 데모다. Three.js 0.170.0과 GLTFLoader를 jsDelivr에서 가져오므로 실행 시 네트워크가 필요하다.
- 직접 실행 결과와 범위는 `study_v8_first_person_validation_v2.md`에 기록한다.
