# 아파트 복도 v6/v7 검증 기록

## 입력과 원본 보존
- 원본 GLB `apartment_corridor.glb`: 847,764 bytes, SHA-256 `22687df635d109ebaa7c7bfcc5b1c8e2ccefac0660d66aa5b18d47af97e91945`, GLB v2, 433 nodes/meshes. 원본은 수정하지 않았다.
- 원본 시연 `walkthrough.html` v5: 1,420,421 bytes, SHA-256 `32951c2d3bbacad01928fd706fcb01e6af3fc2b5bbf5ac0cdb387220cb81d762`.
- 별도 입력 `apartment_corridor_v6.html`: 1,420,421 bytes, SHA-256 `0251e3bbc387b30bab2d4ae489d051062712e3d727c62f22142ff02381758327`. ambient fill과 fog density만 조정했고 원본 HTML/GLB는 그대로다.
- `metrics.json`의 기록: 복도 폭 2.4m, 길이 18.4m, 눈높이 1.62m, 충돌 반경 0.3m. 표시된 geometric_checks 8개는 모두 true.

## 별도 v7 미리보기 수정
- `apartment_corridor_v7.html`은 v6 시연을 불러와 vertex shader에 `precision mediump float;`를 추가하고 UI를 v7로 표시하는 별도 HTML loader다. v6 원본 파일은 변경하지 않았다.
- 브라우저에서 처음 받은 캐시 응답에는 fallback의 `[hidden]` CSS 규칙이 없어 숨김 속성이 있어도 전체 화면의 오류 안내가 보였다. 브랜치 v7에 `#fallback[hidden]{display:none}` 규칙을 추가했다.
- 캐시 무시 URL에서 fallback은 computed `display:none`이었고 iframe canvas가 보였다. 다만 raw.githack 응답에 `X-Githack-Cache-Status: STALE`이 있어 외부 CDN이 최신 브랜치 커밋과 같은 바이트를 제공했는지는 완전히 확정하지 않는다.

## 실제 브라우저 확인
- 실행 URL: `https://raw.githack.com/IHWA964/HORROR-GAMES-1511/ai/pally-apartment-v6/seven-map-horror/maps/apartment-corridor/apartment_corridor_v7.html?pally_nocache=1796958474`
- 412×915 세로 화면에 WebGL 복도가 표시됐다. 양쪽 문·창문, 복도 끝의 고정 문, 천장 조명, 소화기, 택배 상자, 벤치/수납함이 보였다. 문과 복도 끝은 읽을 수 있었고 창문 개구부는 어둡게 보였으며 창틀은 구분됐다.
- WebGL 1.0 context가 생성됐고 두 shader compile 및 program link가 성공했다. `gl.getError()`는 0, JavaScript exception은 관찰되지 않았다.
- WASD로 복도 중앙을 따라 시작점부터 끝까지 이동했다. 끝 문 앞 `z≈8.72`에서 멈췄다. UI가 이 문을 고정 문으로 표시하므로 통과 가능한 문으로 간주하지 않는다.
- 벤치/수납함 앞과 좌우 벽 방향으로 이동해 충돌로 전진이 멈추는 것을 확인했다. 이 검사는 관찰한 위치에서의 동작이며 모든 모서리·문틀의 충돌을 보증하지 않는다.
- 캔버스 클릭 후 pointer lock이 설정되고 마우스 이동에 따라 시점이 바뀌었다. F를 켜고 끌 때 조명 변화가 보였다.
- 5.03초 동안 requestAnimationFrame callback 111회를 관찰했다(약 22.1 callbacks/s, 평균 간격 약 45.8ms). 자체 FPS 계기가 없어 이 수치는 RAF callback률의 관찰치일 뿐 실제 GPU FPS 또는 물리적 화면 주사율 보장이 아니다.
- 콘솔에서 `Unrecognized feature: 'pointer-lock'.`, 소프트웨어 WebGL fallback 사용 중단 안내, `GPU stall due to ReadPixels` 경고가 관찰됐다. 이 테스트 환경에서 소프트웨어 렌더링 경고가 있었으므로 다른 GPU/기기의 성능을 대표하지 않는다.

## 미검증 및 빌드
- 브라우저에서 직접 실행한 대상은 v7 loader 안에 넣은 HTML 시연이며 GLB를 별도 3D 뷰어로 열어 검사하지 않았다. 엔진 통합, 모든 문/방·사이드 경로, 다른 기기의 전체 동선·충돌·카메라 클리핑, 실제 조명 측광은 미검증이다.
- 5초 RAF 표본 외에 장시간 FPS나 저사양/고사양 기기 비교를 하지 않았다.
- 저장소에 이 standalone HTML용 빌드 명령이나 CI build가 없어 빌드를 실행하지 않았고 빌드 로그도 없다. 브라우저 실행 결과는 위의 WebGL/콘솔 기록이다.