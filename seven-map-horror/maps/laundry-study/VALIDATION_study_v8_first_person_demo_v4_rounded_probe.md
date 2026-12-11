# 스터디카페 V8 1인칭 기술 데모 V4 검증

## 실행 방법

저장소 루트에서 `python3 -m http.server 4173`을 실행하고 아래 파일을 연다.

`http://127.0.0.1:4173/seven-map-horror/maps/laundry-study/study_v8_first_person_demo_v4_rounded_probe.html`

V4 wrapper는 같은 디렉터리의 V3 HTML과 `study_v8.glb`를 불러온다. Three.js와 GLTFLoader는 V3 페이지에서 jsDelivr로 요청되므로 인터넷 연결이 필요하다. 별도 빌드나 번들 단계는 없다.

## 커밋 고정 브라우저 확인

2026-12-11에 아래 커밋 고정 V4 URL을 관리 브라우저에서 열었다.

`https://raw.githack.com/IHWA964/HORROR-GAMES-1511/1aefbe560785048980d54ffdb2b6052c60e4c6a1/seven-map-horror/maps/laundry-study/study_v8_first_person_demo_v4_rounded_probe.html`

문서 제목은 “스터디카페 V8 1인칭 충돌 기술 데모 V4”, 화면 표제는 “스터디카페 · V8 1인칭 기술 데모 V4”였다. GLB와 WebGL 장면이 준비 상태에 도달했다. WebGL 2, `getError() = 0`, context lost 없음, 관찰된 페이지·콘솔 오류 없음이 보고됐다. 소프트웨어 WebGL fallback 및 GPU stall/ReadPixels 경고는 있었다.

## 반올림 좌표 재검사

식물 수관 gap probe가 `(x=2.230, z=3.130)`을 반환했고, 똑같은 값으로 호출한 `window.__studyDemo.canOccupy(2.23, 3.13)`은 `true`였다. 다른 비어 있지 않은 probe의 반환점도 `canOccupy`에서 `true`였다. V3에서 문제가 된 `(1.280, 3.130)`은 V4 probe 결과로 반환되지 않았다.

V4는 0.05m 격자에서 후보를 찾은 뒤 좌표를 소수점 셋째 자리로 반올림한다. 이어 그 반올림된 값으로 이전 통합 AABB와의 간격 및 현재 충돌 검사(`overlaps`)를 재확인하고, 통과한 동일 값만 반환한다. 이는 진단 probe 출력의 좌표 불일치를 수정한다. 충돌 자체는 반경 기반 근사 AABB 검사이며 정밀 캡슐 충돌이나 모든 통로의 이동 가능성을 증명하지 않는다.

## 조작 스모크 테스트

- 시작 버튼으로 포인터 잠금을 얻었다.
- W 입력에서 z가 약 `-0.02`에서 `-0.72`로 바뀌었다. W를 더 누르자 z=`-1.20125`에서 멈췄고, 반복 입력 동안 `blocked=true` 및 충돌 표본 증가가 관찰됐다.
- F를 눌렀을 때 `flashlightOn`이 `true`에서 `false`로 바뀌었다.
- 표시된 관찰 FPS 표본 하나는 `15.0`이었다. 장시간·실기기 GPU 성능으로 일반화할 수 없다.

## 빌드 로그와 범위

빌드 단계가 없으므로 빌드 로그는 없다. 검증은 위의 브라우저 런타임 스모크 테스트에 한정한다. 소프트웨어 WebGL fallback과 GPU stall/ReadPixels 경고가 있어 표시 FPS는 테스트 세션의 짧은 값으로만 기록한다. 전체 맵 동선·전수 충돌·좁은 통로·벽 관통·실제 사용자 GPU/장시간 FPS, 조명의 시각적 효과는 다시 검증하지 않았다. 이 파일은 study_v8.glb를 불러오는 플레이 가능한 기술 데모이며 완성된 맵이 아니다. V3, V2, GLB와 정적 뷰어는 수정하지 않았다.