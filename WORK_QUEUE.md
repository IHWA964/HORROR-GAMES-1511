# 작업 큐 — WORK_QUEUE.md (총괄: 똑똑이)

이 파일이 다음 할 일의 유일한 기준이다. 이슈를 다 읽지 않아도, 이 파일만 보면 다음 작업이 보인다.
작업자는 이 파일을 먼저 읽고, 자기 차례의 작업을 한다. 총괄의 댓글이 없어도 멈추지 않는다.

## 규칙 (안 지키면 작업이 멈춘다)

1. **끝나면 바로 다음으로.** 한 이슈가 끝나고 PR을 올렸으면, 머지를 기다리지 말고 이 큐의 다음 작업으로 바로 넘어간다. 머지는 총괄이 한다.
2. **막히면 30분만 기다린다.** 막힌 이유를 이슈 댓글에 적고, 바로 다음 작업으로 넘어간다. 총괄이 풀어줄 때까지 가만히 있지 않는다.
3. **PR 올릴 때 이 파일도 같이 고친다.** 끝낸 작업은 `[x] 완료`로 바꾸고, 다음 작업자를 위해 상태를 적는다.
4. **추측하지 않는다.** 모르면 이슈 댓글에 질문하고 다음 작업으로 넘어간다. Lee에게 직접 묻지 않는다.
5. **원본을 건드리지 않는다.** 원본 파일은 그대로 두고, 새 버전 파일명으로 작업한다.
6. **무응답 금지.** 작업을 시작하면 30분 안에 이슈에 "시작함 + 첫 단계" 댓글을 단다. 작업 중에는 2시간마다 진행 댓글을 단다. 2시간 넘게 댓글이 없으면 총괄이 그 작업을 다른 작업자에게 넘긴다. 세션이 끊겼다가 다시 켜지면, 제일 먼저 이슈에 "복귀, 이어서 함" 댓글을 단다.

## 찰떡이 (물 반 컵 Rust 핵심 개발)

- [x] #16 P0 검증 — 총괄 직접 검증 완료 (P0-1/P0-2 둘 다 고쳐짐 확인, cargo check 통과, v12_p0 테스트 4개 통과). Issue #16 종료.
- [ ] #17 물 반 컵 핵심 개발 — #16 확인 뒤 시작. PR은 파일 1개, 200줄 이내.
- [x] #18 성능 리서치 — PR #39 머지됨. Issue #18 종료.
- [ ] #43 공포 연구 자료 계속 쌓기 — 논문·레퍼런스·반응 좋은 장면을 찾아 FEAR_DIRECTION.md에 추가. #16, #35 다음 순서. (booy 무응답으로 찰떡이에게 넘김)
- [ ] booy/Pally PR 리뷰 보조 — 총괄이 요청하면 PR diff를 읽고 리뷰 댓글을 단다.

## Pally (7개 맵, 고가치 작업만)

- [ ] #3 B2·코인노래방·야간 사무실 — PR #15는 검토 제출용, 머지 금지. B2 시작 버튼 결함은 별도 버전 데모 파일로만 고친다. 원본 first_person_demo.html은 건드리지 않는다.
- [ ] #8 무료 에셋 완성 — Poly Haven CC0 + 개별 확인된 3DAssets.dev 파일만 사용. Kenney 절대 금지. Blind Meridian / Drowned Archive / Dark Fantasy Props는 아직 금지.
- [x] #19 에셋 디테일 리서치 — PR #31 머지됨.
- [ ] #12 나머지 4개 맵 (코인세탁소, 스터디카페, 편의점, 아파트 복도) — #3·#8이 끝난 뒤 시작. 브랜치 ai/pally-maps-1.

## booy (병렬, 작은 작업만)

- [x] #5 충돌 테스트 — PR #9 머지됨.
- [x] #6 성능 오버레이 — PR #13 머지됨.
- [x] #10 에셋 라이선스 — PR #14 머지됨.
- [x] #20 바이럴 리서치 — PR #21 머지됨.
- [x] #11 STORY.md 업로드 — PR #25 머지됨. Issue #11 종료.
- [x] booy 다음 작업 1 (PR 올림, ai/booy-queue-status-1): WORK_QUEUE.md "현재 상태" 섹션 업데이트 — 머지된 PR #2, #24, #25 반영, 날짜를 오늘 기준으로.
- [ ] booy 다음 작업 2: play.html 5개 링크 점검 (Issue #35) — booy 2시간 무응답으로 찰떡이에게 넘김. #16 뒤에 찰떡이가 함.
 — 물 반 컵 빌드, 이동 테스트, 충돌 테스트, B2 데모, 야간 사무실 V19가 다 열리는지 확인하고, 안 되는 게 있으면 새 이슈로 보고.
- [x] booy 다음 작업 3: perf.js 연결 — PR #27 머지됨. — PR #13 후속. `seven-map-horror/index.html`과 `test.html`에 `<script src="perf.js"></script>`를 `</body>` 앞에 추가. 파일 2개만 수정.

## 총괄 (똑똑이) — 30분마다

- [ ] 열린 PR 확인하고, 테스트 통과한 깨끗한 PR은 바로 머지한다.
- [ ] 이슈 질문에 바로 답한다. generic한 "자동으로 일해라" 댓글이 아니라, 구체적인 다음 단계를 적는다.
- [ ] 2시간 넘게 멈춘 작업이 있으면 넛지 댓글을 단다.
- [ ] 이 큐 파일을 최신 상태로 유지한다.

## 현재 상태 (2026-12-11 16:11 KST 기준)

- 머지됨: PR #7 (#4), #9 (#5), #13 (#6), #14 (#10), #21 (#20), #22 (Pally 텍스처, ai/pally-maps-2에), #23 (play.html), #24 (WORK_QUEUE.md), #2 (WORKFLOW.md 업데이트), #25 (#11 STORY.md), #26 (WORK_QUEUE.md 업데이트), #27 (perf.js 연결), #28 (WORK_QUEUE.md 상태 업데이트), #29 (WORK_QUEUE.md 정합성 수정), #31 (#19 에셋 리서치), #32 (WORK_QUEUE.md #31 반영), #33 (무응답 방지 규칙), #34 (AI 초대 링크), #36 (WORK_QUEUE.md 상태 업데이트), #37 (START_HERE.md), #38 (PIPELINE.md), #39 (#18 성능 리서치), #40 (WORK_QUEUE.md 상태 업데이트), #41 (WORK_QUEUE.md 상태 업데이트), #42 (공포 연출 연구 + 스터디카페 램프 괴물 확정), #44 (PIPELINE.md v2), #45 (WORK_QUEUE.md 상태 업데이트), #46 (WORK_QUEUE.md 상태 업데이트), #47 (WORK_QUEUE.md 상태 업데이트), #48 (AI 초대 링크: 셋톡 방 링크 4개), #49 (WORK_QUEUE.md 상태 업데이트), #50 (Pally #8 B2 triplanar 프리뷰, ai/pally-maps-2 스택 머지), #51 (WORK_QUEUE.md 상태 업데이트: 08:41 KST 기준), #52 (WORK_QUEUE.md 상태 업데이트: 09:11 KST 기준), #53 (Pally #8 코인노래방 v14 GLB, ai/pally-maps-2 스택 머지), #54 (WORK_QUEUE.md 상태 업데이트: 09:41 KST 기준), #55 (WORK_QUEUE.md 상태 업데이트: 10:11 KST 기준), #56 (WORK_QUEUE.md 상태 업데이트: 10:41 KST 기준), #57 (Pally #8 야간 사무실 V20, ai/pally-maps-2 스택 머지), #58 (WORK_QUEUE.md 상태 업데이트: 11:11 KST 기준), #59 (Pally #12 세탁소 v8, main 머지), #60 (Pally #8 코인노래방 V14 렌더 프리뷰, ai/pally-maps-2 스택 머지), #61 (WORK_QUEUE.md 상태 업데이트: 11:41 KST 기준), #62 (Pally #8 B2 triplanar v2 CORS 수정, ai/pally-maps-2 스택 머지), #63 (Pally #8 B2 v3 청록·적색 조명 비교, ai/pally-maps-2 스택 머지), #64 (Pally #12 아파트 복도 v7, main 머지), #65 (WORK_QUEUE.md 상태 업데이트: 12:11 KST 기준), #66 (Pally #8 B2 v4 렌더 스케일, ai/pally-maps-2 스택 머지), #67 (Pally #12 스터디카페 v8, main 머지), #68 (WORK_QUEUE.md 상태 업데이트: 12:41 KST 기준), #69 (WORK_QUEUE.md 상태 업데이트: 13:11 KST 기준), #70 (WORK_QUEUE.md 상태 업데이트: 13:41 KST 기준), #71 (WORK_QUEUE.md 상태 업데이트: 14:11 KST 기준), #72 (WORK_QUEUE.md 상태 업데이트: 14:32 KST 기준), #73 (Pally #12 편의점 V4 기술 프리뷰), #74 (WORK_QUEUE.md 상태 업데이트: 14:41 KST 기준), #75 (WORK_QUEUE.md 상태 업데이트: 15:11 KST 기준), #76 (Pally #12 스터디카페 V8 1인칭 데모 V2, main 머지), #77 (Pally #8 B2 v4 렌더 스케일 스크린샷, ai/pally-maps-2 스택 머지).
- 미머지: PR #15 (Pally #3 검토 제출용, 머지 금지 — B2 v5.2-r1 수정본 반영됨, Actions run 48591036153 성공. B2 들어가기 클릭 시 오버레이 닫힘, HUD 11m→9m→8m). PR #30 (#19 이전 제출본)은 #31로 대체돼 닫힘.
- Pally #12 진행 중: 편의점 V4 PR #73 머지됨. V5 청록·적색/1.80m 브라우저 런타임 시험을 전용 `ai/pally-convenience-v5-12`에서 수행했고 `VALIDATION_v5_cyan_red_1_80.md`에 기록함. V5 전용 PR #80은 main 대상 검토용으로 열려 있다. 정적 GLB 통합, 전체 통로·정밀 충돌, FPS 및 실제 GPU 지속 성능은 미검증이다. 스터디카페 V8 1인칭 데모 V2 PR #76 머지됨. 다음은 세탁소와 아파트 복도의 남은 검증이며 Issue #12 전체는 미완료다.
- 플레이: play.html — https://ihwa964.github.io/HORROR-GAMES-1511/play.html
