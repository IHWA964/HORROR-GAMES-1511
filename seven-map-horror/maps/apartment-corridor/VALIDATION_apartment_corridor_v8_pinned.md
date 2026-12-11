# 아파트 복도 V8 고정 소스 프리뷰 검증

## 실행

- 공개 URL: `https://raw.githack.com/IHWA964/HORROR-GAMES-1511/ai/pally-apartment-v8-12-clean/seven-map-horror/maps/apartment-corridor/apartment_corridor_v8_pinned.html`
- 로컬: 저장소 루트에서 `python3 -m http.server 4173` 실행 후 `http://127.0.0.1:4173/seven-map-horror/maps/apartment-corridor/apartment_corridor_v8_pinned.html` 열기. 고정 v6 소스 fetch에 인터넷이 필요하다.
- 별도 빌드 명령·엔진 단계는 없다. V8은 기존 v6 WebGL 시연을 불러오는 기술 프리뷰 loader이며 완성 게임 맵이나 GLB 통합본이 아니다.

## V7에서 확인한 재현성 기준과 충돌 동작

- Chrome 158 / Linux x86_64, CSS viewport 412×915에서 main의 V7을 열었다. 정상 캔버스가 보였고 WebGL 1.0 context, shader compile/link, `gl.getError() = 0`을 확인했다. JavaScript 예외나 WebGL 오류는 관찰하지 않았다.
- V7 경고에는 `Unrecognized feature: 'pointer-lock'.`, 소프트웨어 WebGL fallback 및 `GPU stall due to ReadPixels`가 있었다. V7 파일은 `ai/pally-apartment-v6` 브랜치 별칭에서 v6 소스를 가져오며 과거 raw.githack 응답에 `STALE` 캐시 헤더가 기록돼 있다.
- V7의 이동 코드는 프레임마다 X와 Z를 각각 시험해 통과하는 축을 적용한다. 콜라이더는 플레이어 반경 0.30m와 사각형의 최근접점 간 거리를 검사한다. 오른쪽 창틀/턱 메시 bounds는 x=1.015–1.205, y=0.993–2.29, z=-0.525–1.325m이고 해당 X/Z 직사각형이 콜라이더 목록에 있다.
- 창틀/턱 끝에서 x=0.854, z=1.590 부근에 있을 때 S가 더 진행하지 않았다. 안쪽으로 x=0.028까지 이동하면 S 이동이 다시 가능했다. 이는 테스트한 창틀의 끝·반경 경계에서의 정지이며, 이 경로에서 끼어 갇히거나 벽을 통과하는 일은 확인하지 못했다. 모든 코너를 검사한 것은 아니다.

## V8 직접 브라우저 결과

- Chrome 158 / Linux x86_64, CSS viewport 412×915. V8 페이지에서 커밋 고정 v6 요청이 HTTP 200이었고 fallback은 숨겨진 상태로 정상 캔버스가 표시됐다.
- WebGL 1.0, 두 shader compile 성공, program link 성공, `gl.getError() = 0`. 관찰 중 페이지 오류 패널이나 JavaScript 예외는 없었다.
- iframe `allow="pointer-lock"` 속성은 제거했다. 캔버스를 클릭했을 때 pointer lock이 설정됐다. 이번 실행의 관찰된 경고에는 V7의 `Unrecognized feature: 'pointer-lock'.`가 없었고, 소프트웨어 WebGL fallback 및 `GPU stall due to ReadPixels` 경고는 남았다.
- 이동/충돌 표본 (좌표는 x,z m):
  - 좌측 벽에서 (-0.889,-5.326), 추가 A 입력에도 정지.
  - 우측 벽에서 (0.875,5.586), 추가 D 입력에도 정지.
  - 창틀/턱 끝에서 (0.896,1.618), 추가 S 입력에도 정지. 안쪽으로 (-0.049,1.618) 이동한 뒤 S로 z=0.078까지 되돌아갈 수 있었다.
  - 낮은 소포 상자 근처 (0.476,2.843), 추가 D 입력에 정지.
  - 벤치/수납함 근처 (-0.714,2.843), 추가 A 입력에 정지.
  - 고정된 복도 끝 문에서 (-0.052,8.670), 추가 W 입력에 정지했고 S로 z≈7.060까지 후퇴했다. 문 통과나 상호작용은 시험하지 않았다.
  - W+D 대각 이동은 (-0.034,5.586)에서 (0.563,6.325)로 변했다. F 손전등은 켜짐 1에서 꺼짐 0으로 바뀌었다.
- 마우스 시점 변화는 검증하지 못했다. 이번 세션에서 FPS/프레임타임도 측정하지 않았다.

## 범위와 미검증

- V8은 v6의 브라우저 시연을 고정 커밋에서 가져오는 wrapper다. 지오메트리, 콜라이더, 조명, 재질, GLB는 바꾸지 않았다.
- 이 결과는 테스트한 위치의 이동·충돌 표본이다. 전체 방·문틀·모든 소품의 연속 이동, 카메라 클리핑, 모든 상호작용, 장시간 성능, 실제 GPU 성능, 다른 기기/브라우저, 정적 GLB의 게임 통합은 미검증이다.
- 장면은 기술 프리뷰이며 완성 맵이라고 주장하지 않는다.
