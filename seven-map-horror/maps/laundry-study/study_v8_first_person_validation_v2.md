# 스터디카페 V8 1인칭 기술 데모 V2 검증

## 실행 방법

저장소 루트에서 `python3 -m http.server 4173`을 실행하고 `http://127.0.0.1:4173/seven-map-horror/maps/laundry-study/study_v8_first_person_demo_v2.html`을 연다. 또는 공개 브랜치 URL에서 실행한다. Three.js 0.170.0과 GLTFLoader를 jsDelivr에서 받으므로 네트워크 접근이 필요하다. 별도 게임 엔진이나 빌드 단계는 없다.

공개 URL: `https://raw.githack.com/IHWA964/HORROR-GAMES-1511/ai/pally-study-demo-12/seven-map-horror/maps/laundry-study/study_v8_first_person_demo_v2.html`

## 이번 브라우저 실행에서 직접 확인

- 브라우저에서 study_v8.glb 로드 및 WebGL2 렌더링을 확인했다. HUD에 모델 범위 12.02 × 3.60 × 9.10 m, 114 meshes, AABB 충돌 후보 48개, punctual/기타 조명 4개가 표시됐다.
- 시작 버튼과 포인터 고정이 동작했다. W와 A 이동에서 위치가 바뀌었다. A를 장애물 방향으로 계속 눌렀을 때 위치가 경계에서 유지되고 `blocked=true`가 표시됐으며 충돌 표본 카운터가 증가했다.
- F 키로 손전등 상태를 켜고 끄는 반응을 확인했다.
- WebGL `getError()`는 0이었다. 확인한 동안 JavaScript, 페이지, 네트워크 오류는 관찰하지 않았다. 브라우저 로그에는 소프트웨어 WebGL fallback과 GPU ReadPixels stall 경고가 있었다.
- HUD의 모델 요약과 현재 상태가 한정된 줄 수로 유지됐다. 8초 관찰 중 초당 문구가 계속 누적돼 장면을 덮는 문제가 재현되지 않았다.
- HUD FPS 표시는 관찰 종료 무렵 약 13.5였다. 짧은 한 세션의 값이며 GPU 성능 기준이나 다른 기기 결과가 아니다. 페이지에서 viewport와 GPU 모델 값은 보고되지 않았다.

## 한계와 미검증

- 충돌은 렌더 메쉬의 월드 AABB 기반 근사치다. 정밀 메시 충돌이나 실제 캡슐 물리 검증이 아니다.
- W/A와 한 장애물 경계만 시험했다. 전체 좌석 줄, 반개방 모임 공간, 출입구, 모든 방향의 좁은 통로, 벽 관통·끼임 전수, 카메라 클리핑은 미검증이다.
- 손전등 토글은 상태를 확인했지만 광량, 그림자, GLB의 각 점광원 기여와 노출을 따로 계측하지 않았다.
- FPS의 장시간 프레임타임, 실제 하드웨어 GPU 성능, 다른 브라우저·기기는 미검증이다. 소프트웨어 WebGL fallback 및 ReadPixels stall 경고가 실제 화면 시험에 있었다.
- 이 결과물은 study_v8.glb 기반의 1인칭 WebGL 기술 데모다. 완성 게임 맵이나 전체 게임플레이 구현이 아니다.

## 빌드 로그

별도 게임 엔진 빌드 단계는 없다. 브라우저에서 WebGL2 GLB 로드, 시작/포인터 고정, WASD 이동, AABB 충돌 경계, 손전등 토글, HUD 및 GL 오류를 확인했다. 원본 GLB, 정적 뷰어, 이전 V1 데모는 수정하지 않았다.
