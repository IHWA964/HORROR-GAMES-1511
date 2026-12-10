// seven-map-horror: 1인칭 이동 + 마우스 룩 (raw WebGL, 엔진 없음)
// 기술 테스트 장면이다. 완성된 맵이 아니다. 바닥은 테스트용 회색 평면 하나뿐이다.
(function () {
  'use strict';

  var canvas = document.getElementById('game');
  document.body.style.margin = '0';
  document.body.style.overflow = 'hidden';
  document.body.style.background = '#000';
  canvas.style.display = 'block';

  var gl = canvas.getContext('webgl');
  if (!gl) {
    throw new Error('WebGL을 사용할 수 없습니다.');
  }

  // ---------- 설정 ----------
  var EYE_HEIGHT = 1.6;       // 눈높이(미터)
  var MOVE_SPEED = 3.0;       // 초당 이동 거리(미터)
  var LOOK_SENS = 0.0022;     // 마우스 한 픽셀당 회전(라디안)
  var PITCH_LIMIT = 1.5;      // 위아래 시선 한계(라디안, 약 86도)
  var FLOOR_HALF = 100.0;     // 바닥 한 변의 절반(미터)

  // ---------- 플레이어 상태 ----------
  // yaw 0은 -z 방향을 본다. yaw가 늘면 오른쪽(+x)으로 돈다.
  var player = { x: 0.0, z: 0.0, yaw: 0.0, pitch: 0.0 };
  var keys = { KeyW: false, KeyA: false, KeyS: false, KeyD: false };

  // ---------- 셰이더 ----------
  var VS = [
    'attribute vec3 aPos;',
    'uniform mat4 uVP;',
    'varying vec3 vPos;',
    'void main() {',
    '  vPos = aPos;',
    '  gl_Position = uVP * vec4(aPos, 1.0);',
    '}'
  ].join('\n');

  // 회색 바닥. 멀수록 어두워진다(수평선이 보이게).
  var FS = [
    'precision mediump float;',
    'uniform vec3 uEye;',
    'varying vec3 vPos;',
    'void main() {',
    '  float f = clamp(1.0 - distance(vPos, uEye) / 60.0, 0.0, 1.0);',
    '  vec3 c = mix(vec3(0.02), vec3(0.5), f);',
    '  gl_FragColor = vec4(c, 1.0);',
    '}'
  ].join('\n');

  function compile(type, src) {
    var sh = gl.createShader(type);
    gl.shaderSource(sh, src);
    gl.compileShader(sh);
    if (!gl.getShaderParameter(sh, gl.COMPILE_STATUS)) {
      throw new Error('셰이더 오류: ' + gl.getShaderInfoLog(sh));
    }
    return sh;
  }

  var prog = gl.createProgram();
  gl.attachShader(prog, compile(gl.VERTEX_SHADER, VS));
  gl.attachShader(prog, compile(gl.FRAGMENT_SHADER, FS));
  gl.linkProgram(prog);
  if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) {
    throw new Error('링크 오류: ' + gl.getProgramInfoLog(prog));
  }
  gl.useProgram(prog);

  var aPos = gl.getAttribLocation(prog, 'aPos');
  var uVP = gl.getUniformLocation(prog, 'uVP');
  var uEye = gl.getUniformLocation(prog, 'uEye');

  // 바닥 평면 하나(삼각형 두 개)
  var h = FLOOR_HALF;
  var floor = new Float32Array([
    -h, 0, -h,   h, 0, -h,   h, 0, h,
    -h, 0, -h,   h, 0, h,   -h, 0, h
  ]);
  var buf = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, buf);
  gl.bufferData(gl.ARRAY_BUFFER, floor, gl.STATIC_DRAW);
  gl.enableVertexAttribArray(aPos);
  gl.vertexAttribPointer(aPos, 3, gl.FLOAT, false, 0, 0);

  gl.enable(gl.DEPTH_TEST);
  gl.clearColor(0.02, 0.02, 0.02, 1.0);

  // ---------- 행렬(열 우선) ----------
  function mul(a, b) {
    var o = new Float32Array(16);
    for (var c = 0; c < 4; c++) {
      for (var r = 0; r < 4; r++) {
        var s = 0;
        for (var k = 0; k < 4; k++) {
          s += a[k * 4 + r] * b[c * 4 + k];
        }
        o[c * 4 + r] = s;
      }
    }
    return o;
  }

  function perspective(fovy, aspect, near, far) {
    var f = 1.0 / Math.tan(fovy / 2);
    var nf = 1.0 / (near - far);
    return new Float32Array([
      f / aspect, 0, 0, 0,
      0, f, 0, 0,
      0, 0, (far + near) * nf, -1,
      0, 0, 2 * far * near * nf, 0
    ]);
  }

  function norm(v) {
    var l = Math.sqrt(v[0] * v[0] + v[1] * v[1] + v[2] * v[2]);
    return [v[0] / l, v[1] / l, v[2] / l];
  }
  function cross(a, b) {
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
  }
  function dot(a, b) {
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
  }

  // 눈 위치와 바라보는 방향으로 뷰 행렬을 만든다.
  function viewMatrix(eye, dir) {
    var z = norm([-dir[0], -dir[1], -dir[2]]);
    var x = norm(cross([0, 1, 0], z));
    var y = cross(z, x);
    return new Float32Array([
      x[0], y[0], z[0], 0,
      x[1], y[1], z[1], 0,
      x[2], y[2], z[2], 0,
      -dot(x, eye), -dot(y, eye), -dot(z, eye), 1
    ]);
  }

  // ---------- 화면 크기 ----------
  function resize() {
    var w = window.innerWidth;
    var hgt = window.innerHeight;
    canvas.width = w;
    canvas.height = hgt;
    gl.viewport(0, 0, w, hgt);
  }
  window.addEventListener('resize', resize);
  resize();

  // ---------- 입력 ----------
  window.addEventListener('keydown', function (e) {
    if (e.code in keys) {
      keys[e.code] = true;
      e.preventDefault();
    }
  });
  window.addEventListener('keyup', function (e) {
    if (e.code in keys) {
      keys[e.code] = false;
    }
  });
  window.addEventListener('blur', function () {
    for (var k in keys) {
      keys[k] = false;
    }
  });

  // 클릭하면 포인터 잠금
  canvas.addEventListener('click', function () {
    if (document.pointerLockElement !== canvas && canvas.requestPointerLock) {
      canvas.requestPointerLock();
    }
  });

  // 포인터가 잠겨 있을 때만 시점이 돈다.
  document.addEventListener('mousemove', function (e) {
    if (document.pointerLockElement !== canvas) {
      return;
    }
    player.yaw += e.movementX * LOOK_SENS;
    player.pitch -= e.movementY * LOOK_SENS;
    if (player.pitch > PITCH_LIMIT) { player.pitch = PITCH_LIMIT; }
    if (player.pitch < -PITCH_LIMIT) { player.pitch = -PITCH_LIMIT; }
  });

  // ---------- 갱신과 그리기 ----------
  function update(dt) {
    var fx = Math.sin(player.yaw);
    var fz = -Math.cos(player.yaw);
    var rx = Math.cos(player.yaw);
    var rz = Math.sin(player.yaw);
    var mx = 0;
    var mz = 0;
    if (keys.KeyW) { mx += fx; mz += fz; }
    if (keys.KeyS) { mx -= fx; mz -= fz; }
    if (keys.KeyD) { mx += rx; mz += rz; }
    if (keys.KeyA) { mx -= rx; mz -= rz; }
    var len = Math.sqrt(mx * mx + mz * mz);
    if (len > 0) {
      player.x += (mx / len) * MOVE_SPEED * dt;
      player.z += (mz / len) * MOVE_SPEED * dt;
    }
  }

  function draw() {
    var eye = [player.x, EYE_HEIGHT, player.z];
    var cp = Math.cos(player.pitch);
    var dir = [Math.sin(player.yaw) * cp, Math.sin(player.pitch), -Math.cos(player.yaw) * cp];
    var proj = perspective(70 * Math.PI / 180, canvas.width / canvas.height, 0.05, 300.0);
    var vp = mul(proj, viewMatrix(eye, dir));
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    gl.uniformMatrix4fv(uVP, false, vp);
    gl.uniform3f(uEye, eye[0], eye[1], eye[2]);
    gl.drawArrays(gl.TRIANGLES, 0, 6);
  }

  var last = 0;
  function frame(now) {
    var dt = last ? (now - last) / 1000 : 0;
    last = now;
    if (dt > 0.1) { dt = 0.1; }
    update(dt);
    draw();
    requestAnimationFrame(frame);
  }
  requestAnimationFrame(frame);

  // 자동 테스트가 현재 상태를 읽는 창구(화면에는 아무것도 그리지 않는다)
  window.__sevenMapState = function () {
    return { x: player.x, z: player.z, yaw: player.yaw, pitch: player.pitch };
  };
})();
