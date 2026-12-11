# 아파트 복도 v6 변경 기록

- 보존한 입력: 원본 `walkthrough.html` v5, SHA-256 `32951c2d3bbacad01928fd706fcb01e6af3fc2b5bbf5ac0cdb387220cb81d762` (1,420,421 bytes).
- 별도 출력: `apartment_corridor_v6.html`, SHA-256 `0251e3bbc387b30bab2d4ae489d051062712e3d727c62f22142ff02381758327`. 원본 HTML과 `apartment_corridor.glb`는 수정하지 않았다.
- 확인한 시각 수정: ambient fill `vec3(.12,.14,.14)` → `vec3(.15,.16,.16)`; fog density `.026` → `.022`. 기존 포인트 라이트, 1개 라이트 flicker, 손전등 조작, 장애물 충돌 경계는 유지했다.
- 이유: 정면 시야의 먼 문과 복도 끝을 더 읽기 쉽게 하되, 점광원 대비와 어두운 외부 창은 유지하려는 제한적 셰이더 튜닝이다. 이는 게임 내 최종 조명 인증이 아니다.
