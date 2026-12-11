# 아파트 복도 v6 검증 기록 (진행 중)

## 입력/원본
- ZIP 추출본 `verified_map_source_extract.zip`: SHA-256 `b21695271950067f41628bfdcd6a9a075ee009c4fce431856cefe9276e1e1b42`, CRC 오류 없음.
- 원본 GLB `apartment_corridor.glb`: 847,764 bytes, SHA-256 `22687df635d109ebaa7c7bfcc5b1c8e2ccefac0660d66aa5b18d47af97e91945`, GLB v2, 433 nodes/meshes. 원본 보존.
- 원본 브라우저 시연 `walkthrough.html`: 1,420,421 bytes, SHA-256 `32951c2d3bbacad01928fd706fcb01e6af3fc2b5bbf5ac0cdb387220cb81d762`. UI는 v5 초안이며 문이 고정된 시연이라고 명시한다.

## 정적 점검
- `metrics.json`: 내부 복도 폭 2.4m, 길이 18.4m, 눈높이 1.62m, 충돌 반경 0.3m. 표시된 geometric_checks 8개는 모두 true로 기록돼 있다.
- 브라우저 시연은 시작점 x=0, z=-8, radius-based obstacle checks, WASD 이동, F 손전등, 마우스 시점을 포함한다. 소스의 소화기, 재활용통, 택배 상자, 우산꽂이 배치와 demo blocker 좌표가 대응하며, 중심 이동 경로의 장애물 없음은 정적 좌표로 확인했다. 연속 플레이에서 벽/물체 충돌은 아직 검증하지 않았다.
- 수정본의 exact-source guard와 shader anchor uniqueness 검사 통과. 수정은 ambient fill과 fog density 2개 값만 바꿨다. 수정본 SHA-256: `0251e3bbc387b30bab2d4ae489d051062712e3d727c62f22142ff02381758327`.

## 실행/미검증
- 브라우저 실행 및 실제 시점 화면, 동선 전체 통과, 충돌, 콘솔, FPS는 아직 실행하지 않았다. 브라우저 확인 후 이 항목을 갱신한다.
- 빌드 명령/CI build가 없고 빌드하지 않았다. 지금 기록은 정적 자료 검사만이다.
