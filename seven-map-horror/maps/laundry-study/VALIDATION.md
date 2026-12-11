# 코인세탁소 v8 검증 기록

## 정적 검증

- 입력 번들의 CRC 오류: 없음
- 인수인계 manifest 체크섬: 27개 모두 통과
- 원본 `laundry_v7.glb` SHA-256: `44ea7b7e5838c9874d27069471f7c7b462bbe958be5497041b01a97110880091`
- v7 내부 배치 확인: `laundry_fire_extinguisher`의 내부 샘플 729/729개가 `dryer_lower_bodies` 메시 내부에 있었다.
- 수정본 GLB 재파싱 및 JSON/BIN 길이, mesh/accessor/index 범위, 조명 참조 검사: 통과
- v8 건조기 사이 간격: 10.29m
- 소화기와 왼쪽 벽 사이 거리: 0.00m
- 소화기와 다른 메시 간 AABB 겹침: 0건
- v8 GLB SHA-256: `6538a5940ae800620b39fa2adcf08bc98156a24551f9e9b49c50dab617e6361a`
- 검토 ZIP SHA-256: `67320123c98abf8837749e0f46d7f6b98baa6ae0bc4e1f1edb62e4d9256da32a`
- GitHub 저장소 GLB: 708,124 bytes, Git blob SHA `7c333694f7e930b098c37b4685f0a255f772ef45`. 원본 검토 ZIP 내부 `laundry_v8.glb`에서 계산한 SHA-256과 Git blob SHA가 저장소 파일 메타데이터와 일치한다.

## 실행 및 미검증 범위

- 검토 자료에는 실행 가능한 세탁소 브라우저 데모가 확인되지 않았다. GLB를 GLB 뷰어에서 열어 정적 배치를 확인할 수 있지만, 이 작업에는 재현 가능한 실행 명령이나 빌드 스크립트가 없다.
- 플레이어 캡슐/엔진 충돌, 카메라 클리핑, 실제 게임 조명, 이동 동선, 브라우저 렌더, FPS, 콘솔은 미검증이다.
- 빌드는 실행하지 않았으며 빌드 로그도 없다. 위 결과는 정적 GLB/번들 검사 기록이지, 게임 플레이 테스트 결과가 아니다.
- 이 기록만으로 완성 맵이나 플레이 가능 상태라고 간주하지 않는다.

## 저장소 반입 상태

`laundry_v8.glb`와 이 검증 기록은 `ai/pally-laundry-v8`에 있다. GitHub의 파일 크기와 Git blob SHA를 별도 검토 ZIP에서 계산한 원본과 대조해 일치했다.
