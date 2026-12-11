# 코인세탁소 V10 정적 배치 검증

## 대상과 실행

- 입력 정적 GLB: `laundry_v9_pbr_surface_detail.glb`, 865,736 bytes, SHA-256 `0530e0a1819917391b9c83e334cd3ccd90b68541f9716269be1d5508b2640ae1`.
- 결과: `laundry_v10_waiting_bench_clearance.glb`, 865,796 bytes, SHA-256 `b4beb65b10cade274f2f7bf00add2596720d9efc14e3cfe180edd137392a4b5f`.
- 이번 turn에 GitHub raw 파일을 내려받아 크기와 SHA-256을 독립 계산했다. GLB magic `glTF`, version 2, 선언 길이 865,796 bytes가 일치했다.
- 정적 렌더 검토: https://imeshh.com/tools/gltf-viewer?src=https%3A%2F%2Fraw.githack.com%2FIHWA964%2FHORROR-GAMES-1511%2Fai%2Fpally-laundry-v10-12%2Fseven-map-horror%2Fmaps%2Flaundry-study%2Flaundry_v10_waiting_bench_clearance.glb
- 일반 저장소 플레이 페이지에는 코인세탁소 전용 데모가 없어 정적 GLB 뷰어만 사용했다. 엔진 빌드 단계는 없다.

## 직접 검사한 결과

- V10을 iMeshh GLB 뷰어에서 직접 열어 정상 렌더와 inspector를 확인했다. 표시된 값은 87 meshes, 11,402 triangles, 32 materials, 12.0 × 3.60 × 9.10 m였고 눈에 띄는 렌더 오류는 없었다.
- 궤도 시점에서 대기 벤치는 유리 입구 안쪽의 긴 목재 좌석과 어두운 지지대로 보였다. 세탁기 줄은 뒤쪽에 있고 둥근 전면 기계 위쪽에 작은 조작부가 보였다. 오른쪽 입구 문설주는 세탁기 구역 옆의 높은 청회색 프레임으로 보였다. 이는 정적 화면에서 확인한 외관과 상대 배치다.
- 입력 V9를 내려받아 계산한 SHA-256은 V9 manifest/검증 문서에 기록된 값과 일치했다. 결과 GLB는 v2이며 선언 길이와 JSON/BIN 청크 길이가 일치하고 JSON 파싱을 통과했다. BIN 청크 SHA-256 `aa4b4ea624080eb5dd94f485070397567971d2fab474f926f2db5219058cdbd3`는 입력 BIN과 바이트 단위로 동일하다. 87 nodes, 87 meshes와 accessor 수가 보존됐다.
- `waiting_bench_seat`와 `waiting_bench_legs`에 x=-0.50m 번역만 적용했다. 재계산한 좌석 경계는 x=1.675..3.925m다.
- 정적 경계 기준 벤치 좌석-건조기 조작부 간격은 V9 0.115m에서 V10 0.615m로 늘었다. V10 좌석-오른쪽 입구 문설주 경계 간격은 0.685m다. 이는 경계 간 수치이며 통로의 실제 통행 폭이나 플레이어 충돌을 입증하지 않는다.

## 빌드와 한계

- 입력은 정적 GLB라 게임 빌드는 실행하지 않았다. 정적 뷰어에서 화면을 직접 확인했지만 실제 게임 런타임 검증은 아니다.
- 실제 플레이 이동·상호작용·캡슐 충돌·끼임·카메라 시야·동적 조명·FPS·실기 GPU 성능은 미검증이다. 이 파일은 정적 배치 수정본이며 완성 맵이 아니다.
