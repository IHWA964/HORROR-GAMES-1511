# B2 v5.2-r1 메시·텍스처 바인딩 검토

## 범위와 확인 방법

- 대상: `seven-map-horror/maps/b2-parking/first_person_demo_v5_2_r1.html` on `ai/pally-maps-2`
- 확인한 사본: 2,915,893 bytes, SHA-256 `f854c941a4c6aac41925d5dddb51e62878d54e52157f1b60d1a3a875aab74f2a`
- 이번 검토는 소스의 메시/텍스처 슬롯과 바인딩을 읽기 전용으로 확인했다. 게임 런타임 렌더링, 조명 효과, 동선·충돌 및 성능은 이 조사에서 시험하지 않았다.
- 저장소의 B2 데모, 원본 맵 파일, 물 반 컵 Rust 트랙은 수정하지 않았다.

## 현재 바인딩

| 메시/텍스처 슬롯 | 현재 연결 |
| --- | --- |
| `MAP_concrete_floor` | `concrete_floor` |
| `MAP_concrete_ceiling` | `concrete_ceiling` |
| `MAP_concrete_wall` | `concrete_wall` |
| `MAP_beam_concrete` | `beam_concrete` |

`wet_concrete`와 `water_glint`는 기존의 별도 표면 악센트로 유지된다.

## 제안 1안

`concrete_floor`를 바닥의 기본 표면으로 유지하고, 기존 `wet_concrete`와 `water_glint` 악센트도 별도로 둔다. 바닥 슬롯 전체를 젖은 콘크리트 텍스처로 다시 바인딩하지 않는다. 이 검토에서는 바인딩 변경을 적용하지 않았다.

## 재현 및 결과

저장소에서 위 경로의 HTML을 읽고 슬롯 연결을 정적으로 확인하면 된다. 별도 빌드 단계는 없으며, 이번 결과물은 검토 문서만 추가한다. 브라우저/런타임 테스트와 빌드 로그는 없다. 따라서 텍스처가 실제 실행 화면에 표시되는지, 이 제안이 시각적으로 적합한지는 확인되지 않았다.