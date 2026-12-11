# 편의점 원본 검토 기록 (2026-12-11)

범위: `assets/external/horror_maps_handoff_bundle_v2.zip`에 포함된 `02_night_mart/` 자료를 읽기 전용으로 검토했다. 이 문서는 임시 테스트 공간이나 완성 맵을 뜻하지 않는다. 원본 GLB와 HTML은 수정하지 않았다.

## 무결성 및 버전

- 보관 ZIP: 3,541,699 bytes, SHA-256 `71570b1fc4542acf199795152417e0a9d63fb2fba5099de72b1c589ec1b660c0`; ZIP CRC 오류 없음.
- 정적 GLB: `02_night_mart/night_store.glb`, 127,140 bytes, SHA-256 `0c055eb1e9fd989b0e169c72097e6333ce30e8c28135719381cd8e0873725bd0`.
- 브라우저 데모 후보: `02_night_mart/v3_standalone/index.html`, 18,407 bytes, SHA-256 `3b11514e3d6206cbabb2611a2d041bcd287e3a54c99f2c3d5fff8ad4e93800db`.
- ZIP의 `v3_standalone/README_ko.txt`는 실행 파일을 `night_mart_standalone.html`이라고 부르지만 실제 항목은 `v3_standalone/index.html`이다. 검토와 실행 경로에는 ZIP의 실제 파일명을 사용한다.

## 확인된 구조와 동선 근거

- GLB v2의 파싱 결과: 837 nodes, 20 meshes, 20 primitives, 20 materials, 이미지·텍스처·punctual light 없음. 20개 mesh가 여러 node에서 재사용된다.
- `metrics.json`은 공간을 11.2 × 8.8m, 높이 3.18m, 출입구 1.8m로 적고, 0.30m 반경·0.10m 격자 계산에서 aisle, cooler, checkout, meal 지점 접근을 표시한다.
- 별도 v3 HTML은 0.29m 반경의 원형 플레이어 프록시, AABB 충돌, 작은 이동 스텝, WASD/마우스/Shift/F/E 입력, 계산대·냉장고·조리대·차단기 상호작용을 포함한다. 매장 출입구 통과도 문구와 코드에 구현돼 있다.
- `collision_report.json`은 0.10m 격자 기준 5,827 도달 지점과 cooler 0.05m, checkout 0.02m, meal 0.05m, breaker 0.071m의 경로 여유를 기록한다. 이는 연속 이동·브라우저 충돌 검증이 아니다. 여유가 작은 지점은 런타임 시험에서 확인할 후보로만 남긴다.
- 폭 기록이 일치하지 않는다. `metrics.json`은 구조 출입구 1.8m로 기록하지만 v3 HTML의 벽 분할 좌표는 중앙에 1.92m 폭의 개구를 만든다. 실제 플레이어 통과 폭은 아직 실행 검증되지 않았다.

## 다음 버전에서 확인할 점

- Issue #8의 시안 규칙은 청록·적색 2색 조명이다. v3 HTML의 세 점광원 색은 황색 계열, 회녹색, 청록이며, 원본 GLSL/맵을 바꾸지 않고 새 버전에서 팔레트 조정을 검증해야 한다.
- 정적 GLB에는 텍스처와 조명이 없다. v3 데모의 절차 텍스처·무그림자 조명은 GLB 재질에 연결된 PBR 적용이 아니다.
- `v3_standalone/index.html`은 WebGL 브라우저 데모 후보지만 이 검토에서 브라우저로 실행하지 않았다. GLSL 컴파일, 화면·조명, 카메라 시점, 연속 충돌·끼임, 상호작용, 콘솔 오류, FPS는 모두 미검증이다. 2D 격자 결과와 코드상 제어 구현을 플레이 완료로 간주하지 않는다.

## 검토 환경 및 변경 범위

이번 패스에서 확인한 것은 ZIP/GLB 구조와 소스·JSON의 정적 내용이다. 렌더링이나 맵 배치 변경은 없고, 이 파일만 새 검토 기록으로 추가했다. 다음 단계는 승인된 브라우저에서 정확한 v3 HTML을 실행하고, 확인된 문제만 새 버전 파일로 수정하는 것이다.
