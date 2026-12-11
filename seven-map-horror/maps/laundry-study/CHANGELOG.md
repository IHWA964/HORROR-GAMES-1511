# 코인세탁소 v8 변경 기록

- 원본: `laundry_v7.glb` (SHA-256 `44ea7b7e5838c9874d27069471f7c7b462bbe958be5497041b01a97110880091`). 원본 파일은 수정하지 않았다.
- 별도 결과물: `laundry_v8.glb`. 세탁소 소화기 배치만 바꾼 새 버전이다.
- 확인된 수정: v7의 `laundry_fire_extinguisher` 메시 내부 샘플 729/729개가 `dryer_lower_bodies` 안에 들어가 있었다. v8에서는 소화기를 왼쪽 벽의 빈 구간으로 옮겼다.
- 저장소 반입 확인: Issue #12 검토 ZIP에서 가져온 GLB가 `ai/pally-laundry-v8`에 있다. 파일 크기는 708,124 bytes, SHA-256 `6538a5940ae800620b39fa2adcf08bc98156a24551f9e9b49c50dab617e6361a`이며, 저장소 Git blob SHA는 `7c333694f7e930b098c37b4685f0a255f772ef45`이다.
- 검토 ZIP SHA-256: `67320123c98abf8837749e0f46d7f6b98baa6ae0bc4e1f1edb62e4d9256da32a`.
