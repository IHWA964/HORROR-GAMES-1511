# 아파트 복도 v10 변경 기록

- 기준 장면: 저장소의 `apartment_corridor_v6.html` (Git blob SHA-1 `d31585203f63899a213a2e44d93b630994652376`). v6/v7 파일과 기존 원본은 수정하지 않았다.
- 별도 파일 `apartment_corridor_v10.html`은 v6 HTML을 네트워크로 불러오는 기술 프리뷰 래퍼다. 원래 셰이더 precision 수정과 UI 표시는 유지한다.
- v8/v9는 v6에 없는 `</body>` 태그를 삽입 기준으로 가정해 프리뷰가 실패했다. v10은 실제 존재하는 유일한 `</html>` 기준으로 수정 코드를 주입한다.
- v10은 캡처 단계의 Escape 키 핸들러를 추가해 현재 iframe 문서의 pointer lock을 해제한다. 브라우저 재검증에서 Escape 후 pointerLockElement가 null이 되고 다시 클릭하면 캔버스가 잠기는 것을 확인했다.
- 기존 v6, v7, 실패한 v8/v9 파일은 그대로 보존했다. v10은 완성 맵이나 오프라인 단독 페이지가 아니다. 외부 네트워크로 `ai/pally-apartment-v6`의 v6 HTML을 읽는다.
