# 아파트 복도 v11 브라우저 검증

## 대상 및 실행 방법

- 대상: `apartment_corridor_v11.html`, Git blob SHA-1 `f13f6a02d12645a69d76f57819b1ce57aa924e6c`, 2,165 bytes.
- 기준: 보존된 `apartment_corridor_v6.html`, Git blob SHA-1 `d31585203f63899a213a2e44d93b630994652376`.
- 공개 실행 URL: https://raw.githack.com/IHWA964/HORROR-GAMES-1511/ai/pally-apartment-v11-12/seven-map-horror/maps/apartment-corridor/apartment_corridor_v11.html
- 로컬 재현: 저장소 루트에서 `python3 -m http.server 4173` 실행 후 `http://127.0.0.1:4173/seven-map-horror/maps/apartment-corridor/apartment_corridor_v11.html` 열기. 래퍼가 `ai/pally-apartment-v6`의 v6 HTML을 외부에서 가져오므로 네트워크 연결이 필요하다.

## 직접 관찰한 결과

- 2026-12-11 브라우저 재실행에서 V11 문서와 v6 소스 요청은 모두 HTTP 200이었다. 오류 fallback은 숨겨져 있었고 복도 캔버스 장면이 렌더됐다. WebGL 1.0 / GLSL ES 1.0에서 vertex·fragment shader 컴파일과 program link가 성공했고 `gl.getError()`는 `0`이었다.
- 실행된 상위 iframe과 내부 srcdoc에서 `allow="pointer-lock"` 속성/문자열을 찾지 못했다. 클릭으로 캔버스 포인터 잠금 획득, Escape 해제, 다시 클릭해 재획득을 확인했다. 캡처한 콘솔에서 pointer-lock 권한 경고나 JavaScript 예외는 관찰되지 않았다.
- 시작 좌표 `[0, 1.62, -8]`에서 W 입력으로 복도 끝 방향으로 이동했다. z=`8.71579`에서 문 경계에 멈췄고, 1초 간격의 두 관찰 위치가 같았다. 이전 같은 브라우저 스모크에서는 반대 방향 이동, 좌우 경계, 원통형 소품 앞 정지와 F 손전등 전환도 확인했다.
- 장면은 어둡지만 확인한 화면에서 문·창·바닥·소품 윤곽이 구별됐다. 지오메트리와 조명을 수정하는 작업은 하지 않았다.

## 환경 경고 및 한계

- Chromium에서 software WebGL fallback deprecation 경고와 `GPU stall due to ReadPixels` 경고가 관찰됐다. favicon 요청은 `net::ERR_BLOCKED_BY_ORB`로 차단됐지만 프리뷰 로드를 막지는 않았다. FPS·프레임타임은 이번 검사에서 측정하지 않았고, 해당 경고만으로 실제 기기 GPU 성능을 추정하지 않는다.
- 테스트는 짧은 브라우저 스모크다. 전체 복도 동선, 모든 문틀·가구 주위 연속 충돌과 끼임, 카메라 클리핑, 상호작용 전수 확인, 장시간 실행 및 실제 사용자 GPU 성능은 미검증이다. 완성 맵이 아닌 외부 v6 소스 의존 기술 프리뷰다.
- 별도 게임 빌드 단계가 없어 빌드 로그는 없다. 위 기록은 브라우저 런타임 확인 결과다.
