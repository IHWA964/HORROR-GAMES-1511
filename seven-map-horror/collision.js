// seven-map-horror: 벽 1개 충돌 (기술 테스트)
// 벽은 x = 5 위치의 평면 하나뿐이다. 플레이어는 반지름 PLAYER_RADIUS인 원으로 보고,
// 벽 앞에서 멈춘다. 복잡한 충돌(모서리, 미끄러짐, 여러 벽)은 하지 않는다.
// 이 파일은 화면을 그리지 않는다. 순수 계산만 한다.
(function (root) {
  'use strict';

  var WALL_X = 5.0;          // 벽 평면의 x 위치(미터)
  var PLAYER_RADIUS = 0.3;   // 플레이어 반지름(미터). 벽 표면에서 이만큼 떨어져 선다.

  // 이전 x와 가고 싶은 x를 받아, 벽을 넘지 않는 x를 돌려준다.
  // 이전 위치가 벽의 어느 쪽인지로 판단하므로, 한 번에 크게 움직여도 벽을 통과하지 않는다.
  function resolveX(prevX, nextX) {
    if (prevX < WALL_X) {
      return Math.min(nextX, WALL_X - PLAYER_RADIUS);
    }
    return Math.max(nextX, WALL_X + PLAYER_RADIUS);
  }

  // 벽에 막혔는지(가려던 x와 결과 x가 다르면 막힌 것)
  function isBlocked(prevX, nextX) {
    return resolveX(prevX, nextX) !== nextX;
  }

  var api = {
    WALL_X: WALL_X,
    PLAYER_RADIUS: PLAYER_RADIUS,
    resolveX: resolveX,
    isBlocked: isBlocked
  };

  root.SevenMapCollision = api;
  if (typeof module !== 'undefined' && module.exports) {
    module.exports = api;
  }
})(typeof window !== 'undefined' ? window : globalThis);
