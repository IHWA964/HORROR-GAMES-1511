# 아파트 복도 v11 변경 기록

- 기준 장면은 보존된 `apartment_corridor_v6.html`이며, Git blob SHA-1은 `d31585203f63899a213a2e44d93b630994652376`이다. v6, v7, v10 및 그 밖의 원본 파일은 수정하지 않았다.
- 새 파일 `apartment_corridor_v11.html`은 v6 HTML을 외부에서 가져와 iframe `srcdoc`으로 실행하는 별도 기술 프리뷰다. V11 iframe은 `allow="pointer-lock"` 권한 속성을 선언하지 않는다. 렌더 프레임의 실제 소스에도 해당 문자열이 없음을 실행 확인했다.
- 래퍼는 고유한 셰이더 앵커를 검사한 뒤 `precision mediump float;`를 삽입하고, 안내 문구를 V11로 갱신하며, Escape 입력에 `document.exitPointerLock()`을 호출하는 핸들러를 추가한다. 앵커 개수가 예상과 다르면 프리뷰를 중단하고 오류 안내를 보인다.
- 실행 환경의 렌더 경고를 없애기 위해 권한을 더 부여하지 않고, 포인터 잠금 해제와 재획득을 직접 확인했다. 장면 지오메트리나 조명을 의도적으로 변경하지 않았다.
- V11은 외부 네트워크로 `ai/pally-apartment-v6` 브랜치의 v6 파일을 가져온다. 오프라인 단독 페이지나 완성 맵이 아니다.
