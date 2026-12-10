# 7개 공간 공포 연출 리서치: 소품·무료 에셋·셰이더

기준일: 2026-12-11 KST
대상: 코인세탁소, 스터디카페, 편의점, 아파트 복도, 지하주차장, 코인노래방, 야간 사무실

실제 시설의 형태는 점포·건물마다 다르다. 아래는 출처에서 확인된 사례와 게임용 연출 제안을 구분한 참고 자료이며, 모든 공간의 공통 규격을 주장하지 않는다. 사진은 시각 참고 링크만 제공하고 복사·재배포하지 않는다. 브랜드 표기와 실제 개인 정보는 게임에 옮기지 않는다.

## 자료 상태와 검증 범위

인수인계 문서는 정적 GLB, 실행 가능한 브라우저 HTML, 그리고 미검증 자료를 구분한다. 이 PR은 리서치 문서만 수정했다. 맵, 코드, 셰이더, GLB는 수정·실행하지 않았다.

| 공간 | 인수인계에서 확인한 자료 | 실행 상태와 한계 |
|---|---|---|
| 코인세탁소 | `01_laundry_study/laundry_v7.glb` 정적 장면 | 플레이어·게임플레이 스크립트·엔진 충돌 없음. FP 이미지는 오프라인 투영 |
| 스터디카페 | `01_laundry_study/study_v7.glb` 정적 장면 | 중앙 group 구역은 문 없는 반개방 공간. 실제 게임 플레이 검증 아님 |
| 편의점 | `02_night_mart/night_store.glb`, `generator.py`, `v3_standalone/index.html` | 독립 HTML 데모 포함. 연속 충돌·실제 FPS는 미검증. 실행 경로는 `v3_standalone/index.html` |
| 아파트 복도 | `03_apartment_corridor/` v5 `walkthrough.html`, `apartment_corridor.glb`와 생성 자료 | 파일 존재가 전체 플레이 검증을 뜻하지 않음. 별도 v10 사본과 번들 v5 원본을 구분 |
| 지하주차장 | `04_b2_parking/` v5.2 GLB와 `first_person_demo.html` | 브라우저 실행·전체 경로·충돌·FPS 미검증. 별도 버전의 측정값을 v5.2 결과로 쓰지 않음 |
| 코인노래방 | `05_coin_noraebang/` 최종 키트 GLB와 별도 `separate_v13_assets/coin_noraebang_scene_v13.glb` | 정적 에셋. 브라우저 데모 없음. README 조명 10개와 metrics 11개가 불일치 |
| 야간 사무실 | `06_night_office/seoul_night_office_v19_render_recovery.html`, `v19_static_report.json` | V19 장면이 표시된 관찰은 기록됨. 전체 플레이·상호작용·충돌·전체 콘솔·FPS 미검증 |

B2·코인노래방·야간 사무실의 별도 검토는 미병합 PR #15에 있다. PR #15 검토는 B2와 코인노래방 GLB의 UV 부재, 야간 사무실 V19의 UV 존재를 기록했지만 main에 반영된 사실로 취급하지 않는다. 실제 텍스처 적용 전에 대상 primitive의 `TEXCOORD_n`과 UV 방향을 검사해야 한다. 정적 장면, 렌더되는 HTML, 플레이 가능한 게임은 서로 다른 상태다.

## 공간별 공포 디테일 10개

항목은 출처에서 확인한 공간 단서와 제작 제안을 연결한다. 공포 연출은 실제 시설에서 흔하다는 주장이 아니다.

### 1. 코인세탁소
참고 [1], [2]
1. 대형 업소용 세탁기의 금속 외곽과 큰 원형 유리문을 사용한다. [1]
2. 세탁기·건조기를 나누고 조작부, 투입구, 남은 시간 표시를 따로 모델링한다. [1]
3. 창문 표기는 `셀프빨래방`, `코인세탁` 같은 실제 용례를 참고한다. [1]
4. 유리창에 서비스 목록과 운영 안내를 작은 글씨로 둔다. [1]
5. 건조기 시간 단위 가격표를 참고하되 게임용 가상 가격을 쓴다. [1]
6. 개인이 가져온 세제통과 계량 뚜껑을 둔다. 매장에서 세제를 판다고 일반화하지 않는다. [1]
7. 결제 투입구와 사용 설명은 선택한 기기 유형에 맞춘다. 코인·카드 결제 방식을 확인 전 단정하지 않는다. [1]
8. 번들 v7에 기록된 물자국과 바닥 반짝임을 제한적으로 사용한다. [2]
9. v7의 접이식 주의 표지와 발광 재질 단서를 후보로 삼고 emissive 면적을 절제한다. [2]
10. 세탁 바구니는 벽 쪽에 두고 세탁기 앞 통로와 플레이어 회전 공간을 남긴다. 이는 게임 동선 제안이다.

### 2. 스터디카페
참고 [3], [4]
1. 개인 학습 좌석과 책상 행을 만든다. [3]
2. 낮은 칸막이 개인석과 개방형 공용 테이블을 함께 둔다. [4]
3. 책상 조명, 콘센트, USB 충전 포트를 각각 작은 디테일로 나눈다. [4]
4. 번호판과 잠금장치가 반복되는 사물함을 둔다. [3], [4]
5. 입구에 좌석 선택·연장 키오스크를 둔다. [3], [4]
6. CCTV가 좌석과 보관 물품을 향하게 배치한다. [3]
7. 학습실과 휴게 구역을 나누고 음식·대화 안내를 붙인다. [3]
8. 휴게 구역에 소파, 냉장고, 정수기, 커피메이커와 간식 선반을 둔다. [3]
9. 공기청정기와 식물 또는 인공 나무를 학습 좌석 주변에 둔다. [3]
10. 24시간 운영 표시는 해당 사례나 맵 설정에 한정하고 모든 점포의 운영시간처럼 쓰지 않는다. [3]

### 3. 편의점
참고 [5], [6], [7]
1. 입구에서 유리문 냉장 쇼케이스와 음료·간편식 진열이 먼저 보이게 한다. [5], [6]
2. 냉장 선반의 상품별 가격표와 `1+1` 표찰을 분리하고 적용 기간을 표시한다. [6]
3. 컵라면 진열, 자동 조리기, 온수, 전자레인지를 한 조리 구역으로 구성한다. [5], [6]
4. 전자레인지·온수기는 고객 동선에서 찾기 쉬운 벽면에 둔다. [6]
5. 라면 국물통, 캔·병 재활용, 일반 쓰레기통의 표기를 구분한다. [6]
6. 창가 바 좌석이나 작은 테이블은 선택 요소로 두며 모든 점포에 있다고 가정하지 않는다. [6]
7. ATM은 입구나 계산대 근처 서비스 코너에 둔다. 서울 매장 사진 가이드가 ATM을 보여준다. [6]
8. 충전 케이블과 휴대폰 액세서리 벽면은 해당 사진 가이드의 현장 사례를 참고한다. [6]
9. POS·셀프 계산·카드 또는 QR 출입 인증은 서로 다른 기기·UI로 만든다. 무인점포 인증 사례는 [7]을 참고한다. [7]
10. 브랜드 없는 가격표와 쇼핑용 봉투 안내를 쓴다. 특정 매장의 쇼핑 봉투 제공·가격은 다를 수 있다. 종량제 봉투 판매로 바꾸어 주장하지 않는다. [6]

### 4. 아파트 복도
참고 [8], [9]
1. 복도식 공동주택의 길고 반복되는 공용 복도로 시야축을 만든다. [8]
2. 현관문, 호수판, 문 옆 인터폰을 층 단위로 반복한다. [9]
3. 계단 방화문은 닫힌 상태를 기본으로 하고 열린 문은 한 구간의 이상 징후로만 쓴다. [8], [9]
4. 자전거·유모차·상자·화분은 생활 흔적으로 벽면에 배치하고 중앙 통로는 비운다. [8], [9]
5. 옥내 소화전함과 호스, 낡은 사용 안내문을 벽에 둔다. [8]
6. 우산꽂이와 분리수거함은 벽 쪽 소품으로 둔다. [8]
7. 잠긴 옥상 철문에 관리 안내문과 잠금장치를 둔다. [8]
8. 적치 금지 안내와 그 옆의 자전거 대비를 사용하되 실제 피난로를 막지 않는다. [8]
9. 복도 끝 창고문·가림막은 특이 사례로 한정하고 표준 구조처럼 표현하지 않는다. [8]
10. 반복되는 문과 끝의 철문으로 시야를 끊되 실제 출구와 최소 통행 폭을 확보한다. [8], [9]

### 5. 지하주차장 B2
참고 [10], [11], [12], [13]
1. 진입 램프의 경사 변화와 차량·보행자 시야 가림을 설계 기준으로 삼는다. [10]
2. 램프 전후에 방향 화살표, `B2`, 출구 표지를 배치한다. [11]
3. 기둥에 층 표기와 구역 코드를 두어 위치를 찾게 한다. [11]
4. 주차면, 차로, 분기 표식을 색과 폭으로 구분한다. [11]
5. CCTV가 출입구·보행로·사각지대를 보고 차량에 가려지지 않게 한다. [12]
6. 램프 회전부나 코너의 반사경으로 보행자 시야를 보완한다. [12]
7. 경남도 가이드라인은 소화전·소화기 기둥을 주황색으로 표시하고 상단에 붉은 표시등을 제안한다. 지역 가이드의 설계 제안으로만 참고하고 전국 공통 규격으로 일반화하지 않는다. [13]
8. 천장의 배관·스프링클러·보온재를 공간 소품으로 나누어 표현한다. 배관 색·사양은 해당 지역·건물 자료 확인 전 임의의 규정으로 단정하지 않는다. [13]
9. 차량은 상자 대신 휠 아치, 고무 타이어 옆면·트레드, 림과 허브를 따로 만든다. 3DAssets.dev의 CC0 밴은 네 바퀴 노드와 wheel-roll 클립을 설명하지만 한국 차종과 동일하다고 보지 않는다. [14]
10. 바닥 반사는 국소적으로 두고 기둥 접촉 그림자를 살린다. 헤드라이트로 멀리까지 밝히지 말고 시야와 프레임 시간을 측정할 조명 제안이다.

### 6. 코인노래방
참고 [15]
1. 1~2인용 개별 룸의 작은 크기와 닫히는 문을 표현한다. [15]
2. 무선 마이크와 화면을 방마다 둔다. 출처가 설명한 무선 마이크를 참고하며 Bluetooth로 한정하지 않는다. [15]
3. 방 앞에 가격표를 두되 지점별 요금을 일반화하지 않는다. [15]
4. 곡·가수 검색과 예약 목록을 화면 UI에서 구분한다. [15]
5. 동전 투입기·지폐 투입구·버튼·잔액창을 각각 형상화한다. [15]
6. 좁은 문틀과 반복되는 부스가 보이는 복도 시점을 만든다. [15]
7. 마이크 손잡이·그릴·스탠드·충전 거치대를 따로 모델링한다. 소품 형태는 제작 제안이다.
8. 작은 좌석과 벽, 화면이 가까운 압박감을 주되 문이 열릴 때 시야를 완전히 막지 않는다. [15]
9. 벽의 흡음 패널은 반복 패턴과 낮은 광택으로 만든다. 특정 기사에서 재질을 확인했다는 주장은 아니다.
10. 화면 반사와 마이크 상태등은 제한적으로 두어 시선을 모은다. 이는 조명 제안이며 현장 조도 측정값이 아니다.

### 7. 야간 사무실
참고 [16], [23]
1. 밤늦게 컴퓨터 앞에서 일하는 사람과 책상 위 모니터를 중심에 둔다. [16]
2. 같은 층 일부만 켜진 사무실 조명으로 야간 대비를 만든다. [16]
3. 자동 소등과 야간 근무·청소로 일부 불이 남은 장면을 병치하되 특정 회사 사례로 한정한다. [16]
4. 근태 단말, 퇴근 안내 스피커, 조명 스위치 패널을 소품 후보로 둔다. [16]
5. 모니터 화면과 본체를 분리한다. CC0 모니터 후보는 얇은 베젤, 기울기 조절부, 기둥형 스탠드, 받침판과 상태 표시등을 가진 모델이다. [23]
6. 의자 바퀴·팔걸이·등받이 프레임과 책상 다리·케이블을 분리해 만든다. 모델링 제안이다.
7. 유리 회의실과 예약 패널로 회의실·빈 사무실 조명 차이를 보여준다. [16]
8. 청소 근무 흔적은 작은 점등 구역으로 표현한다. [16]
9. 빈 화면과 켜진 화면을 섞되 한 화면만 켜지는 현상은 게임 연출이라고 표시한다.
10. 밤 9시 근무·자동 소등은 기사에 나온 건물 사례 범위에서만 쓴다. 한국 모든 회사의 관행처럼 단정하지 않는다. [16]

## 무료 CC0 에셋 후보

Poly Haven은 자사 텍스처·HDRI·3D 모델 전체가 CC0이고 상업 이용·재배포가 가능하며 출처 표시는 선택이라고 안내한다. 3DAssets.dev 모델은 각 개별 페이지에서 CC0 1.0을 확인했다. 아래는 후보로, 다운로드·맵 적용·메시 바인딩이 끝났다는 뜻이 아니다. Kenney는 금지이며 Blind Meridian, Drowned Archive, Dark Fantasy Props는 이 작업에서 사용하지 않는다.

| 적용 후보 | 에셋·URL | 확인·주의 |
|---|---|---|
| 세탁소·복도 타일 | Poly Haven, Floor Tiles 08 — https://polyhaven.com/a/floor_tiles_08 | CC0. 타일 반복과 그라우트 크기를 UV에서 확인 |
| 세탁소·복도 벽 | Poly Haven, Worn Plaster Wall — https://polyhaven.com/a/worn_plaster_wall | CC0. 새 건물 전체에 박락을 과하게 쓰지 않음 |
| 스터디카페·노래방 목재 | Poly Haven, Wood Plank Wall — https://polyhaven.com/a/wood_plank_wall | CC0. 문·책상 일부 재질 참고 |
| 편의점·복도 콘크리트 | Poly Haven, Concrete Wall 001 — https://polyhaven.com/a/concrete_wall_001 | CC0. 색·roughness를 맵에 맞춰 조정 |
| B2 바닥 | Poly Haven, Garage Floor — https://polyhaven.com/a/garage_floor | CC0. UV 반복·반사 범위를 확인 |
| B2 바닥 세부 | Poly Haven, Concrete Floor Worn 001 — https://polyhaven.com/a/concrete_floor_worn_001 | CC0. 바닥 텍스처 후보이며 맵에 적용됐다고 보지 않음 |
| B2 분위기 참고 | Poly Haven, Parking Garage HDRI — https://polyhaven.com/a/parking_garage | CC0 HDRI 후보. 실내 배경에 그대로 붙이지 않음 |
| 복도 소화기 | Poly Haven, Korean Fire Extinguisher 01 — https://polyhaven.com/a/korean_fire_extinguisher_01 | CC0 모델 후보. 충돌·상호작용 데이터가 제공된다고 보지 않음 |
| B2 차량 | 3DAssets.dev, Car-derived small van — https://3dassets.dev/assets/car-park-and-road-vehicle-fleet-car-derived-van-d1c7b7eb | 개별 페이지 CC0 1.0, 바퀴 노드·wheel-roll 클립 설명. collision/navigation 없음; 특정 한국 차종 아님 |
| 야간 사무실 모니터 | 3DAssets.dev, 24 inch desktop monitor (Downtown Office Interiors) — https://3dassets.dev/assets/downtown-office-interiors-monitor-24-inch-cd110e8d | 개별 페이지 CC0 1.0, 0.54 × 0.48 × 0.18m, 506 triangles. 얇은 베젤·기울기 조절부·스탠드·표시등. 정적이며 collision/navigation 없음 |
| 편의점 소품 참고 | 3DAssets.dev, Filling station and forecourt shop — https://3dassets.dev/assets/petrol-station-and-forecourt-shop-fillin-e7147b85-starter-scene | 개별 페이지 CC0 1.0. 냉장고·진열대·계산대 요소만 참고하고 영국·미국 주유소를 한국 점포로 복사하지 않음 |

Poly Haven은 출처 이미지·로고·설명문까지 CC0라고 한 것이 아니다. 여기서는 모델·텍스처 출처와 라이선스 URL만 기재한다. 세탁기·건조기와 코인노래방 마이크는 개별 CC0 모델 페이지를 확인하지 못했으므로 구체적인 모델을 확인된 후보로 제시하지 않는다.

## 엔진 없는 셰이더·조명 제안

- PBR 맵의 base color는 보존하고 표면에 따라 roughness·normal·AO를 분리한다. 텍스처를 연결하기 전 glTF primitive의 해당 `TEXCOORD_n` 존재 여부를 검사한다. [17]
- 거리 안개는 WebGL2 셰이더에서 view-space 위치 길이와 `smoothstep` 또는 지수형 밀도를 계산해 `mix(surfaceColor, fogColor, fogAmount)`로 합성한다. 캔버스 clear 색을 fog 색에 맞추고 안내문·문틀이 안개에 묻히지 않게 한다. [18]
- 청록색·빨간색 point light는 위치·색·강도·반경을 별도 uniform으로 전달하고 normal-dot diffuse와 거리 감쇠로 계산한다. 읽기 쉬운 표지·출구는 fill light로 보존하고, 색을 겹쳐 흰색으로 뭉개지 않게 clamp/tone-map한다. [19]
- Grain과 vignette는 장면을 offscreen framebuffer texture에 그린 뒤 화면 공간 후처리로 적용한다. grain은 시간에 따라 바꾸고, vignette는 화면 바깥쪽만 약하게 어둡게 하며 HUD·표지를 보호한다. [20], [21], [22]
- 후처리는 조명 결함을 가리는 용도로 쓰지 않는다. on/off 비교와 프레임 시간을 실제 브라우저에서 확인해야 한다. 현재 PR에서 셰이더를 구현하거나 성능을 측정하지 않았다.

## 출처

[1] Institute for Basic Science, “Coin Wash” — 대형 세탁기, 자체 세제 지참 안내, 건조 시간·요금 표기와 사진. https://centers.ibs.re.kr/html/living_en/housing/clothes.html ; 사진 https://centers.ibs.re.kr/img/living_en/housing/wash-coin-full.jpg
[2] 인수인계 문서 — laundry/study v7 GLB와 정적·실행 검증 범위. https://github.com/IHWA964/HORROR-GAMES-1511/blob/main/assets/external/HORROR_MAPS_HANDOFF_KO_v2.md
[3] Stars and Stripes, “Study cafes are an oasis from distraction in South Korea” (2026-01-15) — Bomnal 좌석·락커·키오스크·CCTV·휴게실 사례. https://www.stripes.com/living/pacific_travel/after_hours/2026-01-15/study-cafe-south-korea-20349934.html
[4] 서울시, “고급 스터디카페에 온 듯 공부가 술술~ '마포나루 스페이스'” (2023-06-16) — 개인석·개방 테이블·조명·키오스크. https://mediahub.seoul.go.kr/archives/2008235
[5] The Korea Herald, “Inside K-food-themed CU convenience store in Myeong-dong” (2024-11-27) — 냉장 진열과 라면 조리 구역. https://www.koreaherald.com/article/10011780
[6] Hey Korea Trip, “Korean Convenience Store Guide 2026” (2026-08-31, 2026-11 Seoul 7-Eleven 현장 사진) — 1+1, 라면 조리, 쓰레기 분리, 창가 좌석, ATM, 충전기 벽; 지점별 차이를 밝힌 개인 현장 가이드. https://www.heykoreatrip.com/2026/08/korea-convenience-store-guide-2026.html
[7] Korea JoongAng Daily, “Service without a smile: The popularity and problems of unstaffed stores” (2026-03-13) — 무인 점포의 카드·QR 인증과 보안 사례. https://www.koreajoongangdaily.com/kjd-special/why-service-without-a-smile-the-popularity-and-problems-of-unstaffed-stores/12614154
[8] 연합뉴스, “'부천 호텔 화재' 그 후…서울 아파트는 안전할까” (2024-09-07) — 옥상문·안내문·방화문·소화전 호스·우산꽂이 사례. https://www.yna.co.kr/view/AKR20240903149800505
[9] 연합뉴스, “내집 앞에 마음대로 물건 두면 불법?…아파트 전층 돌아보니” (2023-07-07) — 복도 적치물·자전거·유모차·방화문 사례. https://www.yna.co.kr/view/AKR20230707070600505
[10] 건축공간연구원, “보행자 안전을 위한 지하주차장 출입구 개선 방안” (2024-06-21) — 램프 완화 구간과 보행자 시야. https://www.auri.re.kr/publication/view.es?mid=a10313000000&nPage=1&publication_id=2087&publication_type=brief&sch_report=&sch_text=%EC%B6%9C%EC%9E%85%EA%B5%AC&sch_type=K&sch_year=
[11] 서울시 공영주차장 디자인가이드라인 PDF (2018-03-28) — 층·구역 표기, 화살표와 램프 안내 참고. https://www.designdb.com/usr/upload/board/zboardphotogallery176/20230417102022181_8961.0.pdf
[12] “상업시설 지하주차장의 CPTED계획요소에 관한 연구” (2016) — CCTV 시야와 코너 반사경 검토. https://koreascience.kr/article/JAKO201620853200288.pdf
[13] 경상남도 공동주택 지하주차장 화재예방 가이드라인 (2024-01 제정, 2025-05 개정) — 소화전·소화기 기둥의 주황색 도색과 상단 붉은 표시등 등 지역 설계 제안. 전국 공통 규격이 아니다. https://www.gimhae.go.kr/board/download.do?idx=2562212&fnum=2&gcode=1095&fsiz=
[14] 3DAssets.dev, “Car-derived small van (Car Park and Road Vehicle Fleet)” — CC0 1.0, 치수·바퀴 노드·회전 클립, collision/navigation 없음. https://3dassets.dev/assets/car-park-and-road-vehicle-fleet-car-derived-van-d1c7b7eb
[15] The Korea Herald, “[Feature] Young Koreans redefine play culture at noraebang” (2018-06-04) — 1~2인 룸, 가격표, 무선 마이크, 곡 검색·예약. https://www.koreaherald.com/article/1690713
[16] 아시아경제, “오늘도 야근합니다…밤9시 빛나는 주식회사 한국의 등대” (2023-05-02) — 서울 사옥의 야간 업무·일부 자동 소등·청소 예외 사례. https://www.asiae.co.kr/article/2023042810131459804
[17] Khronos, glTF 2.0 Specification — 재질 텍스처에 필요한 `TEXCOORD_n`의 primitive attribute 조건. https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html
[18] WebGL2 Fundamentals, “Fog” — 거리 안개, `smoothstep`, 색 혼합과 clear 색. https://webgl2fundamentals.org/webgl/lessons/webgl-fog.html
[19] WebGL2 Fundamentals, “Point Lighting” — normal·광원 방향·색 기반 점광원 계산. https://webgl2fundamentals.org/webgl/lessons/webgl-3d-lighting-point.html
[20] WebGL2 Fundamentals, “Image Processing” — framebuffer texture 후처리. https://webgl2fundamentals.org/webgl/lessons/webgl-image-processing.html
[21] mattdesl, `glsl-film-grain` — 시간 변화 노이즈 참고. 코드 재사용 전 라이선스와 GLSL ES 3.00 호환성을 별도 확인. https://github.com/mattdesl/glsl-film-grain
[22] Maxim McNair, “Vignette” — UV 거리·`smoothstep` WebGL 예시. 원문은 WebGL1 스타일이므로 WebGL2로 이식해야 함. https://maximmcnair.com/p/webgl-vignette
[23] 3DAssets.dev, “24 inch desktop monitor (Downtown Office Interiors)” — 개별 페이지에서 CC0 1.0, 치수 0.54 × 0.48 × 0.18m, 506 triangles, 얇은 베젤·틸트 힌지·기둥 스탠드·상태 표시등 확인. 정적이며 collision/navigation 없음. https://3dassets.dev/assets/downtown-office-interiors-monitor-24-inch-cd110e8d

Poly Haven 라이선스 페이지: https://polyhaven.com/license. 에셋은 CC0; 사이트는 asset preview image, 로고 및 설명문이 자산 라이선스와 별도라고 명시한다.

## 이번 PR에서 확인한 범위와 남은 검증

- Issue #19 본문·댓글, `WORK_QUEUE.md`, `WORKFLOW.md`, 인수인계 문서와 SHA-256 체크섬 파일, 미병합 PR #15를 읽었다.
- 이번 라운드에서 문서 출처와 CC0 라이선스·개별 3D 모델 페이지를 다시 확인했다. 편의점 ATM 사진 근거는 [6]으로 바로잡고, [7]은 무인점포 인증 설명에만 연결했다. 쇼핑 봉투 안내를 종량제 봉투 판매라고 단정하던 문장을 제거했다. 사무실 모니터 근거를 자동차 모델 [14]에서 실제 24인치 모니터 페이지 [23]으로 바로잡았다.
- 조사 문서 전용 변경이다. 게임 빌드·브라우저 플레이·셰이더·이동·충돌·상호작용·실제 기기 성능 테스트는 실행하지 않았다. 빌드 로그는 문서 전용이라 해당 없음이다.
- 에셋은 후보로만 제시했고, 저장소 맵에 다운로드하거나 메시·재질에 연결하지 않았다. 이후 UV, 동선, 시야, 조명, 충돌과 브라우저 프레임 시간을 별도로 검증해야 한다.
