// seven-map-horror: FPS 표시 (화면 왼쪽 위에 숫자 하나만)
// 사용법: 보여줄 페이지의 </body> 앞에 <script src="perf.js"></script> 한 줄을 넣는다.
// 0.5초마다 평균 FPS(초당 프레임 수)를 갱신한다. 다른 정보는 보여주지 않는다.
(function () {
  'use strict';

  var el = document.createElement('div');
  el.id = 'fps';
  el.textContent = '--';
  el.style.cssText = 'position:fixed;left:8px;top:8px;color:#ddd;font:14px monospace;pointer-events:none;z-index:10';

  function mount() {
    document.body.appendChild(el);
  }
  if (document.body) {
    mount();
  } else {
    document.addEventListener('DOMContentLoaded', mount);
  }

  var fps = 0;
  var frames = 0;
  var last = 0;

  function tick(now) {
    if (!last) {
      last = now;
    }
    frames++;
    var span = now - last;
    if (span >= 500) {
      fps = Math.round((frames * 1000) / span);
      el.textContent = String(fps);
      frames = 0;
      last = now;
    }
    requestAnimationFrame(tick);
  }
  requestAnimationFrame(tick);

  // 자동 테스트가 현재 값을 읽는 창구
  window.__sevenMapFps = function () {
    return fps;
  };
})();
