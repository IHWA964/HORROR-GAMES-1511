# 아파트 복도 V8 고정 소스 프리뷰 변경 기록

작성일: 2026-12-11 UTC

## 입력과 원본 보존

- 입력 데모는 기존 `apartment_corridor_v6.html`이다. V8이 참조하는 소스는 main 커밋 `23bf2f83e881a9797dc16669775708ac7045d89a`에 보존된 이 파일이며, 이 작업에서 v6·v7 파일과 GLB를 수정하지 않았다.
- V7은 `ai/pally-apartment-v6` 브랜치 별칭으로 v6를 가져온다. 이전 검증에서 raw.githack 응답의 `STALE` 캐시 헤더가 기록됐다. V8은 같은 v6 버전을 불변 커밋 주소로 고정해 입력 소스가 이동하지 않게 했다.

## V8 변경

- 새 파일 `apartment_corridor_v8_pinned.html`은 고정 v6 소스를 가져와 기존과 같은 vertex-shader precision 수정 및 제목 교체를 적용한다. 패치 기준점이 1회가 아니면 화면에 오류를 표시한다.
- V7에서 브라우저가 `Unrecognized feature: 'pointer-lock'.` 경고를 기록했다. V8은 지원되지 않는 iframe `allow="pointer-lock"` 속성을 제거했다. V8 브라우저 실행에서 클릭 후 pointer lock이 여전히 설정됐다.
- 지오메트리, 콜라이더, 조명, 재질은 바꾸지 않았다. 오른쪽 창틀/턱 경계에서 멈추는 것은 확인된 콜라이더와 반경 범위에 따른 접촉으로 기록했고, 고정 문 통과나 미확인 충돌 동작을 임의로 변경하지 않았다.
- V8은 기존 WebGL 시연용 프리뷰를 재현 가능하게 불러오는 별도 loader다. 오프라인 단독 페이지나 완성 게임 맵은 아니다.

## 실행 방법

저장소 루트에서 `python3 -m http.server 4173`을 실행하고 `http://127.0.0.1:4173/seven-map-horror/maps/apartment-corridor/apartment_corridor_v8_pinned.html`을 연다. 고정 v6 소스를 raw.githack에서 가져오므로 네트워크 연결이 필요하다. 별도 게임 엔진 빌드 명령은 없다.
