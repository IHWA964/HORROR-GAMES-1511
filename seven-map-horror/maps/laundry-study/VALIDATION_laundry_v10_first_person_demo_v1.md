# 코인세탁소 V10 1인칭 기술 데모 V1 검증

## 입력과 구분

- 정적 에셋 입력: `laundry_v10_waiting_bench_clearance.glb`, 865,796 bytes, SHA-256 `b4beb65b10cade274f2f7bf00add2596720d9efc14e3cfe180edd137392a4b5f`.
- 브라우저 데모: `laundry_v10_first_person_demo_v1.html`. GLB를 실행 장면에 불러오지만, 완성 게임이나 완료된 맵은 아니다.
- V10 기존 검증 문서는 원본 GLB의 정적 렌더만 확인하고 플레이 이동·충돌·FPS는 미검증으로 적었다. 이 문서는 그 GLB를 사용하는 새 기술 데모의 제한된 런타임 표본을 별도로 기록한다.

## 실행 방법

저장소 루트에서 다음을 실행한다.

```sh
python3 -m http.server 4173
```

브라우저에서 `http://localhost:4173/seven-map-horror/maps/laundry-study/laundry_v10_first_person_demo_v1.html`을 연다. Three.js 0.170.0와 GLTFLoader는 jsDelivr CDN에서 불러오므로 인터넷 연결이 필요하다. 별도 패키지 설치, 게임 엔진, 빌드 명령은 없다.

## 직접 실행한 브라우저 검증

갱신된 파일을 다음 커밋 고정 주소에서 열었다.

`https://raw.githack.com/IHWA964/HORROR-GAMES-1511/1857222256441952906d7f40e1048f4e37a30ca9/seven-map-horror/maps/laundry-study/laundry_v10_first_person_demo_v1.html`

- 환경: Chrome 158.0.0.0, Linux x86_64, CSS 412×915, DPR 2.625, 캔버스 버퍼 618×1372. 컨텍스트 WebGL 2.0 / OpenGL ES 3.0 Chromium. 이번 세션에서 확인된 renderer/vendor는 `WebKit WebGL / WebKit`; 브라우저 로그에는 software WebGL fallback 사용 중단 안내와 `GPU stall due to ReadPixels` 경고가 있었다.
- Three.js 0.170.0, GLTFLoader와 V10 GLB 요청은 Resource Timing에서 200이었다. HUD는 GLB 렌더 완료 상태, 크기 12.02×3.60×9.10m, 87 meshes, AABB 후보 30개, GLB lights 0을 표시했다. `window.__laundryDemo.glError()`는 0이었다. 페이지 오류 요소와 수집된 런타임 예외·콘솔 오류는 없었다.
- 시작 버튼으로 canvas 포인터 잠금을 얻었다. WASD 이동으로 좌표가 변했다. 같은 A 입력 표본에서 좌표 `(-0.5202, -1.0972)`가 유지되는 동안 충돌 카운터가 24에서 66으로 늘고 `blocked=true`가 관찰됐다. 이후 표본의 충돌 카운터는 102였다. 세탁기 옆 방향에서도 x=4.33에서 D 이동이 정지하는 것이 관찰됐다.
- 세탁기 쪽으로 접근하고 마우스로 조준한 뒤 E를 눌러 `조사 · 세탁기 · 1.99 m` 안내를 확인했다. 이는 메쉬 이름과 거리 표기 시험이며 게임 상태 변화는 없다.
- F 손전등을 끄고 다시 켰을 때 상태가 참→거짓→참으로 바뀌었다. 같은 화면 영역의 계산된 평균 휘도 표본은 켜짐 64.01, 꺼짐 29.77이었다.
- Esc 후 `document.pointerLockElement`가 null이 되고 포인터 해제 안내가 표시됐다. 시작 버튼을 다시 눌러 canvas로 포인터 잠금을 재획득했다.
- 재획득 뒤 5.14초 표본에서 HUD 순간 FPS는 19.0, 19.35, 19.05, 20.0, 20.0이었다. 이 값은 해당 Chrome 세션의 짧은 관찰이며 평균 FPS나 일반 기기 성능 보증이 아니다. software WebGL fallback 및 GPU stall 경고가 있어 지속 GPU 성능은 미검증이다.

## 빌드 로그와 미검증 범위

- 빌드 단계가 없는 단일 HTML 프리뷰이므로 별도 빌드 로그는 없다. 실행 결과는 위 브라우저 직접 검사다.
- 충돌은 메쉬 AABB 근사다. 모든 통로·코너·소품 주위, 캡슐 정밀 충돌, 벽 관통·카메라 클리핑을 전수 시험하지 않았다. AABB 때문에 실제 형상보다 넓게 막거나 빈 공간을 통과시키는 오차가 남을 수 있다.
- E는 가까이 바라보는 메쉬 이름을 표시하는 시험 상호작용일 뿐, 세탁기 기능·퍼즐·저장·진행/종료 흐름은 없다.
- 런타임 장면에서 V10에 GLB light가 0개로 표시됐다. 데모의 차가운 ambient/hemisphere fill과 카메라 손전등만 확인했다. 맵별 실제 조도 계측, 텍스처별 재질 판독, 모든 시점의 공포 분위기, 모바일, 장시간 구동 및 실사용 기기별 성능은 미검증이다.
- 이 결과는 기술 데모의 제한된 동작 확인이다. 상업용 완성 게임, 전 맵 동선 통과, 정밀 충돌 또는 상업 이용 권리 확정을 뜻하지 않는다.
