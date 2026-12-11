# 스터디카페 V8 1인칭 WebGL 기술 데모 검증

## 대상과 실행 방법

- 실행 파일: `seven-map-horror/maps/laundry-study/study_v8_first_person_demo.html`
- 기준 모델: 같은 폴더의 `study_v8.glb` (561,460 bytes; SHA-256 `1c7f4ac11e492babca7d06fbe3807da4537723fd95e2bb7190d533e5eb51f6d8`). GLB와 정적 뷰어는 수정하지 않았다.
- 브랜치: `ai/pally-study-v8`.
- 재검증 대상 commit-pinned URL: `https://raw.githack.com/IHWA964/HORROR-GAMES-1511/1429ad453374847aa88d363002ecef7a1ad9c93b/seven-map-horror/maps/laundry-study/study_v8_first_person_demo.html`.
- 로컬 실행: 저장소 루트에서 `python3 -m http.server 4173`을 실행하고 `/seven-map-horror/maps/laundry-study/study_v8_first_person_demo.html`을 연다. Three.js 0.170.0과 GLTFLoader는 jsDelivr에서 받아야 하므로 네트워크 접근이 필요하다.
- 시작 버튼 후 WASD 이동, 마우스 시점, Shift 빠른 이동, F 손전등, Esc 포인터 해제를 지원한다. 별도 엔진 빌드 단계는 없다.

## 직접 실행 확인

- 2026-12-11에 고정 commit `1429ad453374847aa88d363002ecef7a1ad9c93b`의 데모를 브라우저에서 열었다. GLB 요청이 HTTP 200이었고 HUD는 `GLB 렌더 완료 · 시작 위치 확보`로 표시됐다. 범위는 12.02 × 3.60 × 9.10m, meshes 114, AABB 충돌 후보 48, punctual/기타 light 4로 표시됐다.
- 시작 버튼과 포인터 잠금이 동작했다. 짧은 W 이동에서 z가 -0.02에서 약 -0.63으로 변했고, A 이동에서 x가 약 0.34에서 0.21로 변했다. 이동 충돌 표본 카운터는 0에서 5, 이후 11로 증가했다. 이 수치는 데모의 AABB 근사치 표본이며 정확한 충돌 품질을 증명하지 않는다.
- F 키에서 데모의 `flashlightOn` 상태가 true에서 false로 바뀌었다.
- 첫 실행에서는 Escape가 잠금을 풀지 못했다. 데모에 `Escape` 키 처리로 `document.exitPointerLock()`을 호출하도록 추가한 뒤 동일 방식으로 다시 시험했고, Escape만으로 포인터 잠금이 풀리고 상태가 `포인터 해제 · 클릭하면 다시 시작`으로 바뀌었다.
- 수정 후 관찰된 잠금 중 FPS는 약 12.6–15.2, 전체 실행 표본 119회 범위는 약 12.6–18.4였다. 이는 해당 브라우저 세션의 관찰값이며 목표 하드웨어 성능이나 장시간 성능을 보장하지 않는다.
- WebGL2 `getError()`는 0이었다. Three.js module, GLTFLoader, BufferGeometryUtils와 GLB 리소스는 모두 status 200으로 관찰됐다. 수정 후 실행 로그에서는 런타임 예외나 console error event가 관찰되지 않았다. favicon의 responseStatus 0은 결론을 내릴 수 없는 항목이었다.
- 별도 초기 진단 중 이미 WebGL2를 만든 canvas에 WebGL1 context를 추가로 요청해 발생시킨 Three.js context mismatch 오류가 있었다. 그 요청은 페이지 코드가 만든 것이 아니며 렌더링은 계속됐다.

## 한계와 미검증

- 충돌은 각 렌더 메쉬의 월드 AABB를 이용한 근사치다. 실제 게임 엔진의 캡슐 충돌이나 모든 표면의 정밀 충돌 검증이 아니다.
- 시작 근처의 짧은 W/A 입력만 시험했다. 전체 좌석·모임 공간, 통로 회전, 출입구, 모든 장애물과 소품, 벽 통과·끼임, 카메라 클리핑은 전수 확인하지 않았다.
- FPS 표본은 이 브라우저 세션에 한정되며, 실제 플레이어 기기, 장시간 프레임타임, GPU별 성능은 미검증이다. 첫 세션에서는 소프트웨어 WebGL fallback 및 GPU ReadPixels stall 경고가 관찰됐다.
- GLB 조명이 포함된 장면의 렌더는 됐지만 점광원별 픽셀 기여와 조도·노출 적정성, 대상 게임 엔진 통합은 검증하지 않았다.
- 이 페이지는 `study_v8.glb`를 표시하는 1인칭 WebGL 기술 데모이며 완성 게임 맵이 아니다.

## 빌드 로그

대상 게임 엔진 빌드는 실행하지 않았다. 정적 브라우저 페이지는 별도 빌드 없이 HTTP 서버에서 열 수 있다. 위 기록은 브라우저 WebGL 스모크 테스트 결과이며 완성 게임 또는 엔진 빌드 결과가 아니다.
