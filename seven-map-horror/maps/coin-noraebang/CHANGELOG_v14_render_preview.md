# 코인노래방 V14 UV/PBR r1 정적 렌더 검증 프리뷰

## 범위와 보존

- 새 정적 브라우저 뷰어: `coin_noraebang_v14_render_preview.html`. 기존 GLB의 화면 렌더와 GLB material assignment를 확인하기 위한 보조 프리뷰다. 플레이 가능한 맵이나 완성된 게임이 아니다.
- 검증 입력 `coin_noraebang_v14_uv_pbr_r1.glb`: 3,336,568 bytes, SHA-256 `7458c2d64297c45e8345bde545804c114956ca22583f8e520217c9d14967e3d5` (기존 PR #53 변경 기록). 이 입력 GLB와 원본 final-kit GLB는 수정하지 않았다.
- 프리뷰는 브라우저 WebGL을 쓰는 model-viewer 3.5.0 모듈을 Google CDN에서 불러온다. HTML/CSS/JS와 기존 GLB를 사용하며 별도 빌드 단계는 없다. 오프라인 실행 시 외부 viewer 모듈을 불러올 수 없어 프리뷰가 동작하지 않는다.
- 어두운 청록 계열 배경, 명확한 정적 프리뷰 안내, 전체/낮은/측면 카메라 프리셋, 드래그 회전·휠 확대, 읽기 가능한 GLB 구조/외부 이미지 점검 패널을 추가했다.

## 실행 방법

저장소 루트에서 `python3 -m http.server 8000`을 실행하고 아래 주소를 연다.

`http://localhost:8000/seven-map-horror/maps/coin-noraebang/coin_noraebang_v14_render_preview.html`

정확히 브라우저 검증한 프리뷰 HTML 커밋: `40efacceb63e3e581a6ae8df5c17c853f51d2243`.

## 브라우저 검증

2026-12-11 raw.githack.com 커밋 고정 URL에서 실제 브라우저 렌더를 확인했다. WebGL2와 모델 표시가 준비 상태였고, GLB와 model-viewer 스크립트가 HTTP 200으로 로드됐다. GLB v2 / 3,336,568 bytes, 모델 경계 크기 8.80 × 3.50 × 9.43 m를 확인했다. 구조 패널은 22 meshes / 22 primitives / 23 materials / 11 punctual lights를 읽었다. 전체 보기(35°/68°), 낮은 각도(0°/82°), 측면 보기(90°/68°) 버튼과 드래그 회전을 확인했다.

뷰에서 낮고 긴 직사각형 외곽, 평평한 밝은 회색 지붕, 어두운 회갈색의 반복 무늬 외벽, 전면 개구부와 어두운 실내가 보였다. 전체 형상의 중앙 프레이밍은 가능했지만, 지붕과 외벽의 명도 차가 크고, 바깥 공간의 공포 연출·재질 스케일·세부 마감은 정적 기본 조명에서 충분히 평가할 수 없었다. 이는 모델의 직접 시각 관찰이며 완성도 판정이 아니다.

## 발견 사항: r1의 wood PBR 연결은 장면에 적용되지 않음

- 22개 primitive는 각각 `terrazzo`, `wall`, `dark`, `ceiling`, `foam`, `carpet`, `vinyl`, `steel`, `black`, `glass`, `cyan`, `magenta`, `red`, `warm`, `screen`, `glitch`, `paper`, `yellow`, `wet`, `can1`, `can2`, `can3` 재질을 사용한다.
- `wood`는 primitive에 할당되지 않은 미사용 재질이다. r1의 `wood_plank_wall_diff_1k.jpg`, `wood_plank_wall_nor_gl_1k.jpg`, `wood_plank_wall_arm_1k.jpg` 참조는 따라서 현재 보이는 GLB 표면에 적용되지 않는다.
- 이 세 이미지 경로는 프리뷰의 개별 fetch 점검에서 HTTP 200으로 접근됐지만, 이를 model-viewer의 실제 재질 렌더 요청으로 해석하지 않았다. 렌더러의 리소스 기록에는 이 wood 이미지들이 없었다.
- 어떤 mesh가 나무 재질이어야 하는지는 현재 GLB의 이름/배정만으로 정해지지 않아, 임의로 다른 표면에 적용하지 않았다. Muse가 의도한 대상 mesh를 지정하거나 wood 참조를 제거하라고 확인할 때까지 r1 GLB는 보존한다.

## 오류와 미검증 범위

- 페이지/GLB 로드 오류와 관찰된 JavaScript 예외는 없었다. Chromium은 software WebGL 자동 fallback 사용 중단 경고를 표시했고, 렌더 시작 때 GPU stall 경고도 표시했다. favicon 요청 오류는 프리뷰의 GLB 로드 실패와 무관했다.
- 이 테스트는 정적 3D 렌더·카메라·리소스 경로 확인이다. 게임 플레이, 이동, 상호작용, 충돌·끼임, 장시간 성능 또는 production GPU 벤치마크는 검증하지 않았다.
- 별도 빌드 단계나 CI 빌드 로그는 없다. 실행 및 관찰 결과는 `VERIFICATION_v14_render_preview.json`에 기록했다.
- `WORK_QUEUE.md`는 PR base인 `ai/pally-maps-2`에 없다. main의 큐 파일을 오래된 복사본으로 추가하지 않았다.
