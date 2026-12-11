# 편의점 V5 청록·적색 1.80m 기술 프리뷰 검증

검증일: 2026-12-11 UTC
브랜치: `ai/pally-convenience-v5-12`
대상 파일: `seven-map-horror/maps/convenience-store/night_mart_v5_cyan_red_1_80.html`
대상 Git blob SHA-1: `82f1207bb9152f02502709bced29ce08123a03b0` (3,810 bytes)

## 브라우저 실행

테스트 URL: https://raw.githack.com/IHWA964/HORROR-GAMES-1511/ai/pally-convenience-v5-12/seven-map-horror/maps/convenience-store/night_mart_v5_cyan_red_1_80.html

프리뷰가 고정 커밋 `7715d0769e9713c8c4a78bcdbafa44e436cb311b`의 V3 standalone HTML을 불러와 V5 변환을 적용한다. 브라우저 Network 관찰에서 이 V3 요청은 HTTP 200, 전송 9,250 bytes, 약 84.6 ms였다. 이어 V5 제목/HUD와 캔버스 장면이 표시되고 실제 조작됐다.

관찰 환경: Chrome 158 / Linux x86_64, CSS viewport 412×915, DPR 2.625, 캔버스 618×1372. WebGL 1.0. 실행 중 contextLost=false, 현재 프로그램 linked=true, vertex/fragment shader compiled=true, shader/program info log 비어 있음, `gl.getError()=0`, 앱 오류 영역 비어 있음. 모니터링 중 런타임 예외·콘솔 오류는 수집되지 않았다. 시작 클릭 뒤 pointer lock이 걸렸다.

## 직접 확인한 동작

- S로 출입구를 지나 간판이 보이는 위치까지 전진했다. 현재 WebGL 프로그램의 `uCam`에서 z≈4.559를 읽었고, 같은 방향의 추가 입력에서는 값이 더 증가하지 않았다. W로 되돌아와 z≈2.304까지 이동했다. 2초 관찰 구간 평균 이동은 약 1.13m/s였다.
- 중앙에서 오른쪽 진열대 쪽으로 D를 눌렀을 때 x≈1.025에서 멈췄다. 같은 방향으로 0.6초 더 입력해도 좌표가 바뀌지 않았고 화면상 진열대 모서리에서 정지했다. 앞쪽을 돌아 측면 통로를 지나 후면까지 이동했다.
- 입구 근접 E 프롬프트에서 E를 누르자 잠긴 유리문 안내가 보였다. 후면 차단기 프롬프트에서도 E가 작동했다. 차단기를 내리면 HUD의 매장등 상태가 OFF, `uPower=0`으로 바뀌고 올리면 ON, `uPower=1`로 돌아왔다.
- F 손전등 토글에 따라 HUD와 `uFlash` 값이 함께 바뀌었다. V5 청록 `[0.16, 0.78, 0.88]` 및 적색 `[0.88, 0.12, 0.20]` 조명 uniform과 조명 요소가 읽히고 장면에 표시됐다. 손전등과 매장등은 각각 켜고 끌 수 있었다.

## 한계 및 빌드 기록

- Chromium에서 software-WebGL fallback deprecated 경고와 `GPU stall due to ReadPixels` 경고가 관찰됐다. 테스트 세션의 프레임률/FPS 수치를 계측하지 않았고 실제 GPU·실제 기기·지속 성능은 미검증이다.
- Escape 입력 뒤에도 pointer lock이 유지됐다. 페이지 안내와 달리 이 브라우저 시험에서는 해제가 확인되지 않았다.
- 확인한 이동은 입구, 우측 진열대 경계, 앞쪽을 돌아 후면 차단기까지다. 모든 통로·소품, 전체 연속 충돌/끼임, 모든 상호작용과 카메라 클리핑은 검사하지 않았다.
- 이 HTML은 고정된 V3 절차형 WebGL 데모를 불러와 바꾸는 기술 프리뷰다. 정적 편의점 GLB를 통합하지 않았고 완성 맵이 아니다. GLB 내부 충돌·조명 및 게임 통합 상태는 미검증이다.
- 별도 게임 엔진 빌드 단계는 없다. 실행은 지정 URL에서의 브라우저 런타임 시험으로 수행했다. 저장소 루트에서 `python3 -m http.server 4173`을 실행한 뒤 `http://127.0.0.1:4173/seven-map-horror/maps/convenience-store/night_mart_v5_cyan_red_1_80.html`을 열 수도 있다. 프리뷰가 고정 V3를 가져오므로 네트워크 연결이 필요하다.
