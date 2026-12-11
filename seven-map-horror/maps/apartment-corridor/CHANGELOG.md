# 아파트 복도 v6 변경 기록

- 보존한 입력: 원본 `walkthrough.html` v5, SHA-256 `32951c2d3bbacad01928fd706fcb01e6af3fc2b5bbf5ac0cdb387220cb81d762` (1,420,421 bytes).
- 별도 출력: `apartment_corridor_v6.html`, SHA-256 `0251e3bbc387b30bab2d4ae489d051062712e3d727c62f22142ff02381758327`. 원본 HTML과 `apartment_corridor.glb`는 수정하지 않았다.
- 확인한 시각 수정: ambient fill `vec3(.12,.14,.14)` → `vec3(.15,.16,.16)`; fog density `.026` → `.022`. 기존 포인트 라이트, 1개 라이트 flicker, 손전등 조작, 장애물 충돌 경계는 유지했다.
- 이유: 정면 시야의 먼 문과 복도 끝을 더 읽기 쉽게 하되, 점광원 대비와 어두운 외부 창은 유지하려는 제한적 셰이더 튜닝이다. 이는 게임 내 최종 조명 인증이 아니다.

## v7 브라우저 수정본
- `apartment_corridor_v7.html`을 새 파일로 추가했다. v6 HTML을 fetch한 뒤 vertex shader에 `precision mediump float;`를 넣어 `uEye` uniform precision mismatch를 해결하고, UI를 v7로 표시한다. v6 원본과 GLB는 수정하지 않았다.
- 첫 브라우저 응답에서 fallback의 `[hidden]` 상태와 `display:grid`가 충돌해 오류 안내가 화면 전체를 덮었다. v7에 `#fallback[hidden]{display:none}` 규칙을 추가했다. 캐시 무시 브라우저 확인에서는 fallback이 `display:none`으로 계산되고 canvas가 표시됐다.
- runtime 검증 결과와 실행 주소는 `VALIDATION.md`에 기록했다. raw.githack 응답에서 CDN `STALE` 헤더가 관찰되어 최신 commit이 그대로 제공됐는지는 별도 caveat로 남겼다.
- v7은 브라우저에서 원본 v6 소스를 가져오므로 공개 raw.githack URL과 네트워크 연결이 필요하다. 오프라인 standalone 패키지로 보장하지 않는다.