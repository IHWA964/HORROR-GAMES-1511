# 스터디카페 V8 1인칭 WebGL 기술 데모 검증

## 대상과 실행 방법

- 실행 파일: `seven-map-horror/maps/laundry-study/study_v8_first_person_demo.html`
- 기준 모델: 같은 폴더의 기존 `study_v8.glb` (561,460 bytes; SHA-256 `1c7f4ac11e492babca7d06fbe3807da4537723fd95e2bb7190d533e5eb51f6d8`). GLB와 기존 정적 뷰어는 수정하지 않았다.
- 브랜치: `ai/pally-study-v8`.
- 공개 실행 주소: `https://raw.githack.com/IHWA964/HORROR-GAMES-1511/ai/pally-study-v8/seven-map-horror/maps/laundry-study/study_v8_first_person_demo.html`.
- 저장소 루트에서 `python3 -m http.server 4173`을 실행한 뒤 `http://127.0.0.1:4173/seven-map-horror/maps/laundry-study/study_v8_first_person_demo.html`을 열어도 된다. Three.js 0.170.0과 GLTFLoader는 jsDelivr에서 불러오므로 네트워크 접근이 필요하다.
- 시작 버튼을 누르면 포인터가 고정된다. WASD 이동, 마우스 시점, Shift 빠른 이동, F 손전등 토글, Esc 포인터 해제를 지원한다. 별도 빌드 단계는 없다.

## 이번 브라우저 실행에서 직접 확인한 내용

- GLB와 WebGL 장면이 로드되고 렌더링됐다. 표시된 모델 경계 크기는 12.02 × 3.60 × 9.10 m, 114 meshes, 48개의 경계상자 기반 충돌 후보, 4개의 punctual/기타 lights였다.
- 시작 버튼과 포인터 고정이 동작했다. W/S 이동 후 시작 부근으로 되돌아왔고, A 이동에서 장애물에 막혀 충돌 표식과 횟수가 증가했으며 D로 이동을 되돌릴 수 있었다. 좌표와 FPS 표시가 갱신됐다.
- F 토글로 손전등 상태가 켜짐에서 꺼짐으로 바뀌었다. 이 검증에서 광량을 계측하거나 조명별 기여를 분리하지는 않았다.
- WebGL `getError()`는 0이었다. 감시한 상호작용 구간에서 JavaScript 예외나 실패한 네트워크 요청은 관찰되지 않았다. 소프트웨어 WebGL fallback deprecation과 GPU ReadPixels stall 경고가 기록됐다.

## 한계와 미검증 범위

- 충돌은 각 렌더 메쉬의 월드 AABB를 이용한 근사치다. 실제 엔진의 캡슐 충돌이나 모든 메쉬 표면의 정밀 충돌로 간주하면 안 된다.
- 일부 시작 위치와 짧은 W/S/A/D 이동만 시험했다. 전체 좌석·모임 공간 경로, 모든 회전과 출입구, 카메라 클리핑, 벽 통과와 끼임 전수 확인은 하지 않았다.
- FPS 값 표시는 확인했지만 이번 브라우저 결과에 구체적인 수치 표본은 남지 않았다. 장시간 프레임타임, 다른 GPU·기기 성능은 검증하지 않았다.
- 조명이 포함된 모델의 런타임 렌더는 확인했지만 각 GLB 점광원의 실제 영향, 노출 적정성, 최종 게임 엔진 통합은 별도 검증이 필요하다.
- 이 페이지는 study_v8.glb를 표시하는 1인칭 WebGL 기술 데모이며 완성 게임 맵이 아니다.

## 빌드 로그

대상 엔진 빌드는 실행하지 않았다. 저장소 루트에서 로컬 HTTP 서버를 열어 브라우저에서 직접 실행하는 페이지라 별도 빌드 명령은 없다. 브라우저 WebGL 실행 결과는 위에 기록했다.
