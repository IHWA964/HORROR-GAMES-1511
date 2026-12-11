# 스터디카페 V8 1인칭 기술 데모 V3 변경 기록

- 입력 자료: `study_v8.glb` (원본 SHA-256 `1c7f4ac11e492babca7d06fbe3807da4537723fd95e2bb7190d533e5eb51f6d8`)와 기존 `study_v8_first_person_demo_v2.html`.
- 원본 GLB, 정적 뷰어, V2 데모는 수정하지 않았다.
- 새 파일: `study_v8_first_person_demo_v3_component_aabb.html`. 플레이어 반경 기반 근사 충돌에서 반복 소품 묶음의 통합 AABB가 빈 간격을 막던 문제를 줄이기 위해, 확인한 여섯 메시의 삼각형 연결 요소별 AABB를 만든다.
- 분할 대상과 브라우저에서 확인된 연결 요소 수: `group_room_frame_posts` 2, `study_plant_crowns` 3, `study_plant_pots` 3, `study_plant_stems` 3, `open_back_near` 6, `access_gate_posts` 2.
- 이 결과는 기존 스터디카페 맵의 충돌 기술 데모다. 완성된 맵이나 정밀 캡슐 충돌 구현으로 보지 않는다.
