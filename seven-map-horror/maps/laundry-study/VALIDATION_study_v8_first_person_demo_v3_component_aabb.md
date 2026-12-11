# 스터디카페 V8 1인칭 기술 데모 V3 검증

## 실행

저장소 루트에서 `python3 -m http.server 4173`을 실행하고 아래 파일을 연다.

`http://127.0.0.1:4173/seven-map-horror/maps/laundry-study/study_v8_first_person_demo_v3_component_aabb.html`

Three.js 0.170.0과 GLTFLoader를 jsDelivr에서 가져오므로 인터넷 연결이 필요하다. 별도 게임 엔진이나 빌드 명령은 없다.

브라우저 검증 주소(검증한 커밋 고정):

`https://raw.githack.com/IHWA964/HORROR-GAMES-1511/7ac888b1313e0250abe9f5f7061d302f701757fd/seven-map-horror/maps/laundry-study/study_v8_first_person_demo_v3_component_aabb.html`

## 직접 확인한 결과

2026-12-11 공개 브라우저 세션에서 고정 커밋 페이지와 sibling `study_v8.glb`가 로드됐다. WebGL 2.0, `gl.getError() = 0`, JavaScript 예외·페이지 오류·콘솔 오류·콘솔 경고 0건을 관찰했다. GLB는 114 meshes로 표시됐고 충돌 상자는 총 61개였다.

연결 요소 분할 수가 각 메시에서 기대값과 일치했다.

- `group_room_frame_posts`: 2
- `study_plant_crowns`: 3
- `study_plant_pots`: 3
- `study_plant_stems`: 3
- `open_back_near`: 6
- `access_gate_posts`: 2

시작 버튼의 포인터 잠금이 성공했다. W/A/S/D 각각에서 위치가 변했고 마우스 이동으로 시점이 바뀌었다. A 이동 중 가구/패널 경계에서 x=0.209m에 멈추고 `blocked=true`가 관찰됐다. F 입력은 손전등을 끄고 켰다.

기둥 묶음 gap probe는 `(x=0.233, z=-1.175)`를 제시했고, 해당 샘플은 이전 통합 AABB에 막히며 현재 충돌 검사에서는 비어 있다고 확인됐다. 식물 수관 gap probe는 `(x=1.280, z=3.130)`을 `oldAggregateBlocked=true`, `allCurrentCollidersClear=true`로 반환했지만, 반환한 반올림 좌표를 `canOccupy(1.280, 3.130)`으로 다시 검사했을 때는 비어 있지 않았다. 따라서 식물 수관 간격은 통행 가능으로 검증 완료 처리하지 않는다. 진단 좌표와 재검사 결과의 불일치가 남아 있다.

Escape 키를 보냈을 때 포인터 잠금은 해제되지 않았다. 별도 `document.exitPointerLock()` 호출은 잠금을 해제했고, 시작 버튼 클릭으로 다시 획득했다. 따라서 이 세션은 Escape 키 자체의 해제를 검증하지 못했다.

5.627초 표본의 관찰 FPS는 12.38~13.13이었다. 이 값은 해당 브라우저 세션에서의 짧은 관찰치이며 실제 사용자 기기의 GPU 성능 벤치마크가 아니다. 전체 맵 동선, 모든 좁은 통로와 소품, 정밀 캡슐 충돌, 장시간 성능은 검증하지 않았다.

## 콘텐츠 URL 불일치

브랜치 별칭 URL을 열었을 때의 분할 수/충돌 상자 수 결과가 고정 커밋 URL 결과와 일치하지 않았다. 원인은 확인하지 못했다. 최종 검증은 커밋 고정 URL에서 수행했다.

## 빌드 및 범위

빌드 단계는 없다. 브라우저에서 HTML을 실행해 GLB 로드, 렌더러, 이동, 충돌 경계, 손전등과 진단 인터페이스를 확인했다. 이 파일은 플레이 가능한 기술 데모이며 완성된 맵은 아니다. 조명별 효과, 모든 배치와 충돌, 벽 관통 전수, Escape 키 포인터 해제, 장시간 및 실제 GPU 성능은 미검증이다.
