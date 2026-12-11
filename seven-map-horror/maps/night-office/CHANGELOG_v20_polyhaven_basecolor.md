# 야간 사무실 V20: Poly Haven base-color 재질 실험판

## 파일 및 기준

- 새 파일 `seoul_night_office_v20_polyhaven_basecolor.html`: 11,072,740 bytes, SHA-256 `6a065e707d498fea6398afa7f9be534d13f540e80e627a4685f97f3a3730ddb0`.
- 보존 기준은 `seoul_night_office_v19_render_recovery.html`. 저장소의 `SOURCE_REVIEW_2026-12-10.md`는 V19 HTML을 9,246,723 bytes / SHA-256 `631ce6946ce6a6ddc9b5024ff45809bb22af46b9d0d9c6caba91446bf294f83c`로 기록한다. V19 파일은 수정하지 않았다.
- 기준 내장 GLB SHA-256 `bb930e41ea7b129c8dd75f5c87fda9ccb35ccccf6d8af9bd0b2f770cdc8b5b25`는 저장소 source review에 기록되어 있고 V20 GLB의 `pally_v20_material_variant.source_glb_sha256` metadata에도 기재되어 있다.
- V20 내장 GLB: 8,290,932 bytes, SHA-256 `2bb370a6cbffb483fd7e43921c704e6de4e6eff99bf9aa00391a7f9c74242cbf`; GLB v2, JSON 44,508 bytes, BIN 8,246,396 bytes.

## 재질 변경

- `wall`, `wall_shadow` → Poly Haven CC0 worn plaster diffuse.
- `tileA`, `tileB` → Poly Haven CC0 worn concrete diffuse.
- `wood`, `wood_dark`, `desk` → Poly Haven CC0 wood plank diffuse.
- 후보 GLB는 37 meshes, 40 nodes, 30 materials, 10 images/textures와 3 punctual lights다. 후보 fragment shader에 약한 grain·vignette 처리가 있다. Renderer는 base-color만 사용하며 normal·roughness는 소비하지 않아 full PBR이 아니다.
- 이전 후보의 `<title>`이 V19로 남아 있던 점을 수정해 `V20 재질 실험판`으로 표시했다. 시작 설명도 별도 검증 전 후보임을 명시한다.

## 정적 검증

- Python 정적 검사에서 GLB magic/version/declared length, JSON·BIN chunk 순서·범위·정렬, bufferView 범위, accessor 참조를 검사했다.
- GLB 내장 JPEG 바이트가 저장소 Poly Haven manifest의 SHA-256과 일치하는지 확인했다:
  - worn plaster: `f769bee35504ff713e89e89d2b64c1eb3c373dd184973ac8706310f19fd63efe`
  - worn concrete floor: `6e40c0fc908f4d66431836f5abe203f3a4eb064e88824378a91a46a26e2f464c`
  - wood plank: `680a9959d3f805254e00b3ce9adaffb7b01dccbe84f3e89379bb5f91a116ada5`
- 7개 재질의 텍스처 연결과 해당 primitive의 `TEXCOORD_0`를 검사했다. 외부 `src`/`href` 및 `fetch()` 참조는 없다.

## 브라우저 및 셰이더 스모크 (2026-12-11)

V20 HTML을 브라우저에서 실행해 시작 화면에서 장면으로 전환되는 것을 확인했다. WebGL2 장면 렌더링, vertex/fragment shader 컴파일과 program link 성공, WebGL 오류 0, 콘솔·페이지 오류 없음이 확인됐다. HUD에는 배치 37개 중 31개가 보였다.

W 이동 중 장애물 앞에서 위치가 x 3.75, z 4.44 부근에 멈췄고 HUD의 충돌 시도 카운터는 16에서 99까지 증가했다. A와 D 이동도 입력했다. C 키로 천장이 화면에서 사라지는 동작을 확인했다. 첫 HUD 측정은 19 FPS, render scale 58%였고 이후 FPS는 변동했다. 이 수치는 짧은 관찰값이지 지속 성능 벤치마크나 실제 GPU 성능 결과가 아니다.

브라우저 테스트는 raw.githack.com 제공 경로에서 실행했다. 저장소 체크아웃을 로컬로 실행하려면 저장소 루트에서 `python3 -m http.server 8000`을 실행하고 `http://localhost:8000/seven-map-horror/maps/night-office/seoul_night_office_v20_polyhaven_basecolor.html`을 연다. 별도 빌드 단계는 없다.

## 남은 검증 및 범위

이 테스트는 재질 프리뷰의 렌더링과 일부 키 입력만 확인했다. 전체 맵 시각 검토, 모든 좁은 통로와 소품 주위의 충돌·끼임, 상호작용 흐름 전체, 실제 GPU/지속 FPS 성능은 검증하지 않았다. normal·roughness 맵도 renderer에서 소비하지 않으므로 full PBR이나 완성 맵으로 취급하지 않는다.

출처: https://polyhaven.com/license ; https://polyhaven.com/a/worn_plaster_wall ; https://polyhaven.com/a/concrete_floor_worn_001 ; https://polyhaven.com/a/wood_plank_wall
