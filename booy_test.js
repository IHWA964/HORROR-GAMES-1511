const { chromium } = require('playwright');
const path = require('path'); const fs = require('fs');
(async () => {
  const out = { errors: [], notes: [] };
  const browser = await chromium.launch({ args: ['--use-gl=angle','--use-angle=swiftshader','--enable-unsafe-swiftshader','--ignore-gpu-blocklist'] });
  out.browser = browser.version();
  const page = await browser.newPage({ viewport: { width: 960, height: 540 } });
  page.on('console', m => { if (m.type() === 'error' || m.type() === 'warning') out.errors.push(m.type() + ': ' + m.text()); });
  page.on('pageerror', e => out.errors.push('pageerror: ' + e.message));
  const url = 'file://' + path.resolve('seven-map-horror/index.html');
  await page.goto(url); await page.waitForTimeout(800);
  const st = () => page.evaluate(() => window.__sevenMapState());
  out.webgl = await page.evaluate(() => { const c = document.getElementById('game'); return { w: c.width, h: c.height, ctx: !!c.getContext('webgl') }; });
  fs.mkdirSync('out', { recursive: true });
  await page.screenshot({ path: 'out/start.png' });
  out.s0 = await st();
  const hold = async (k, ms) => { await page.keyboard.down(k); await page.waitForTimeout(ms); await page.keyboard.up(k); await page.waitForTimeout(100); };
  await hold('KeyW', 1000); out.afterW = await st();
  await hold('KeyS', 1000); out.afterS = await st();
  await hold('KeyD', 1000); out.afterD = await st();
  await hold('KeyA', 1000); out.afterA = await st();
  await page.click('#game'); await page.waitForTimeout(500);
  out.pointerLocked = await page.evaluate(() => document.pointerLockElement === document.getElementById('game'));
  const before = await st();
  await page.mouse.move(480, 270); await page.mouse.move(580, 230, { steps: 5 }); await page.waitForTimeout(200);
  out.lookBefore = before; out.lookAfter = await st();
  out.synth = [];
  for (const [dx, dy] of [[100,0],[-100,0],[0,100],[0,-100],[0,5000]]) { const b = await st(); await page.evaluate(([dx, dy]) => document.dispatchEvent(new MouseEvent('mousemove', { movementX: dx, movementY: dy })), [dx, dy]); const a = await st(); out.synth.push({ move: [dx, dy], dyaw: +(a.yaw - b.yaw).toFixed(4), dpitch: +(a.pitch - b.pitch).toFixed(4), pitch: +a.pitch.toFixed(4) }); }
  out.seq = [];
  for (const [x, y] of [[480,270],[500,270],[540,270],[540,300],[540,260],[500,260],[460,260]]) { await page.mouse.move(x, y); await page.waitForTimeout(150); const s = await st(); out.seq.push({ to: [x, y], yaw: s.yaw, pitch: s.pitch }); }
  await page.screenshot({ path: 'out/after.png' });
  fs.writeFileSync('out/result.json', JSON.stringify(out, null, 2));
  console.log(JSON.stringify(out, null, 2));
  await browser.close();
})();
