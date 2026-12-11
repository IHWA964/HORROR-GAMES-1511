# 아파트 복도 v10 브라우저 검증

## 대상과 재현 방법

- 대상: `apartment_corridor_v10.html`, Git blob SHA-1 `88918317c7b8ac196b7ce6f93613f0043ed36c20`, 2,186 bytes. 새 PR 브랜치에도 같은 SHA로 복사했다.
- 실행 URL: https://raw.githack.com/IHWA964/HORROR-GAMES-1511/ai/pally-apartment-v8/seven-map-horror/maps/apartment-corridor/apartment_corridor_v10.html
- 페이지는 `ai/pally-apartment-v6`의 v6 HTML을 fetch해 iframe `srcdoc`으로 실행한다. 네트워크 연결이 필요하다.
- 브라우저 테스트 순서: 페이지 로드 후 장면 확인, iframe 캔버스 클릭으로 pointer lock 획득, 짧은 W 이동과 A 방향 경계 접근, Escape로 잠금 해제, 다시 클릭해 잠금 재획득 확인.

## 실제 관찰 결과

- 2026-12-11 08:12 UTC 재실행에서 복도 장면이 렌더됐다. 오류 안내 화면은 나오지 않았고 캡처된 JavaScript 예외가 없었다.
- iframe 문서의 `pointerLockElement`: 클릭 전 `null`; 클릭 후 캔버스(`#v`); Escape 후 `null`; 재클릭 후 캔버스(`#v`)로 재획득; 마지막 Escape 후 다시 `null`.
- W 이동으로 카메라 위치가 `[0, 1.62, -8]`에서 `[0, 1.62, -6.82421]`로 바뀌었다. 이후 A 이동은 x=`-0.61593`까지 진행했고, 같은 방향 입력을 계속하자 위치가 더 변하지 않아 해당 경계에서 정지를 관찰했다.
- WebGL context는 lost 상태가 아니었고 `getError()`는 `0`이었다.
- 테스트 화면은 이전 동일 V10 검증에서 CSS 412×915 픽셀로 기록됐다. 소프트웨어 WebGL fallback, GPU stall/ReadPixels, `pointer-lock` 기능 미인식 경고가 관찰됐다.

## 미검증과 빌드

- 이번 V10 재시험은 짧은 직선 이동, 한쪽 경계 정지, Escape 해제 및 재획득에 한정된다. 복도 전체 경로, 모든 벽·문틀·가구 충돌, 카메라 클리핑, F 손전등·조명 변화, FPS와 실제 기기 성능은 검증하지 않았다.
- 이 파일은 v6 시연을 불러오는 기술 프리뷰이며 완성 맵이나 오프라인 단독 페이지가 아니다. `ai/pally-apartment-v6` 브랜치의 v6 HTML을 외부에서 읽는다.
- 저장소에 이 단일 HTML용 빌드 명령이 없어 별도 빌드는 실행하지 않았다. 빌드 로그: 해당 없음. 위 항목은 브라우저 런타임 스모크 결과다.
