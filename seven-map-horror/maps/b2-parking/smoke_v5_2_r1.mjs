import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { chromium } from 'playwright';

const source = 'seven-map-horror/maps/b2-parking/first_person_demo_v5_2_r1.html';
const office = 'seven-map-horror/maps/night-office/seoul_night_office_v19_render_recovery.html';
fs.mkdirSync('artifacts', { recursive: true });
const results = [];
const errors = [];
const ok = (v, m) => { if (!v) throw new Error(m); };
const meters = text => { const m = text.match(/(-?\d+(?:\.\d+)?)\s*m/i); return m ? Number(m[1]) : NaN; };

async function startPage(browser, name, file, image) {
  const page = await browser.newPage({ viewport: { width: 1280, height: 720 }, deviceScaleFactor: 1 });
  const consoleErrors = [];
  const pageErrors = [];
  let navCount = 0;
  page.on('console', m => { if (m.type() === 'error') consoleErrors.push(m.text()); });
  page.on('pageerror', e => pageErrors.push(e.message));
  page.on('framenavigated', frame => { if (frame === page.mainFrame()) navCount++; });
  await page.addInitScript(() => {
    window.__pallyPointerLockRequests = 0;
    const original = HTMLCanvasElement.prototype.requestPointerLock;
    if (original) HTMLCanvasElement.prototype.requestPointerLock = function (...args) {
      window.__pallyPointerLockRequests++;
      document.documentElement.dataset.pallyPointerLockRequests = String(window.__pallyPointerLockRequests);
      return original.apply(this, args);
    };
  });
  const record = { name, file, passed: false, consoleErrors, pageErrors };
  const url = pathToFileURL(path.resolve(file)).href;
  await page.goto(url, { waitUntil: 'load', timeout: 120000 });
  await page.waitForLoadState('load');
  const loadedNavCount = navCount;
  await page.waitForTimeout(3000);
  ok(page.url() === url && navCount === loadedNavCount, `${name}: unexpected navigation after load`);
  await page.screenshot({ path: path.join('artifacts', image.replace('.png', '-before.png')) });
  record.pageUrl = page.url();
  record.initialNavigationCount = navCount;
  return { page, record, consoleErrors, pageErrors };
}

async function sampleFrames(page) {
  return page.evaluate(() => new Promise(resolve => {
    const canvas = document.querySelector('canvas');
    const gl = canvas && canvas.getContext('webgl2');
    const glInfo = { canvas: !!canvas, webgl2: !!gl, version: gl ? gl.getParameter(gl.VERSION) : null, error: gl ? gl.getError() : null };
    const frames = [];
    let start = null;
    function frame(t) {
      if (start === null) start = t;
      frames.push(t);
      if (t - start >= 5000) {
        const deltas = frames.slice(1).map((v, i) => v - frames[i]).sort((a,b) => a-b);
        const elapsed = frames.at(-1) - frames[0];
        const pct = p => deltas[Math.min(deltas.length - 1, Math.floor(deltas.length * p))] || 0;
        resolve({ ...glInfo, frameCount: frames.length, elapsedMs: +elapsed.toFixed(2),
          fps: +(deltas.length / (elapsed / 1000)).toFixed(1), medianFrameMs: +pct(.5).toFixed(2), p95FrameMs: +pct(.95).toFixed(2) });
      } else requestAnimationFrame(frame);
    }
    requestAnimationFrame(frame);
  }));
}

async function runB2(browser) {
  const { page, record, consoleErrors, pageErrors } = await startPage(browser, 'B2 v5.2 r1', source, 'b2-start.png');
  try {
    const button = page.locator('#start button');
    await button.waitFor({ state: 'visible' });
    await button.click();
    await page.locator('#start').waitFor({ state: 'hidden', timeout: 5000 });
    const lockCalls = Number(await page.locator('html').getAttribute('data-pally-pointer-lock-requests'));
    ok(lockCalls === 1, `B2 button did not request pointer lock exactly once (calls=${lockCalls})`);
    record.startButton = { clicked: true, pointerLockRequests: lockCalls, overlayHidden: true };
    await page.screenshot({ path: 'artifacts/b2-after-start.png' });
    record.performance = await sampleFrames(page);
    ok(record.performance.canvas && record.performance.webgl2 && record.performance.error === 0,
      `B2 WebGL2 check failed: ${JSON.stringify(record.performance)}`);
    ok(record.performance.elapsedMs >= 4900 && record.performance.elapsedMs <= 6500,
      `B2 RAF sample duration invalid: ${JSON.stringify(record.performance)}`);
    await page.keyboard.press('KeyR');
    await page.waitForTimeout(350);
    const t0 = await page.locator('#status').innerText();
    const x0 = meters(t0);
    await page.keyboard.down('KeyW'); await page.waitForTimeout(1800); await page.keyboard.up('KeyW');
    await page.waitForTimeout(400);
    const t1 = await page.locator('#status').innerText();
    const x1 = meters(t1);
    ok(Number.isFinite(x0) && Number.isFinite(x1) && x1 < x0, `B2 forward movement failed: ${t0} -> ${t1}`);
    await page.keyboard.down('KeyW'); await page.waitForTimeout(11500); await page.keyboard.up('KeyW');
    await page.waitForTimeout(400);
    const boundaryText = await page.locator('#status').innerText();
    const boundary = meters(boundaryText);
    await page.keyboard.down('KeyW'); await page.waitForTimeout(1300); await page.keyboard.up('KeyW');
    await page.waitForTimeout(400);
    const heldText = await page.locator('#status').innerText();
    const held = meters(heldText);
    ok(Number.isFinite(boundary) && boundary === held, `B2 boundary did not hold: ${boundaryText} -> ${heldText}`);
    record.movement = { start: t0, moved: t1, boundary: boundaryText, held: heldText };
    await page.screenshot({ path: 'artifacts/b2-final.png' });
    ok(consoleErrors.length === 0, `B2 console errors: ${consoleErrors.join('; ')}`);
    ok(pageErrors.length === 0, `B2 page errors: ${pageErrors.join('; ')}`);
    record.passed = true;
  } catch (e) { record.error = e.stack || String(e); errors.push(`B2: ${e.message}`); await page.screenshot({ path: 'artifacts/b2-failure.png' }).catch(()=>{}); }
  finally { await page.close(); results.push(record); }
}

async function runOffice(browser) {
  const { page, record, consoleErrors, pageErrors } = await startPage(browser, 'Seoul night office V19', office, 'office-v19.png');
  try {
    const go = page.locator('#go');
    await go.waitFor({ state: 'visible', timeout: 30000 });
    await go.click();
    await page.waitForFunction(() => (document.querySelector('#status')?.innerText || '').includes('실행 중'), null, { timeout: 15000 });
    await page.screenshot({ path: 'artifacts/office-v19-started.png' });
    record.performance = await sampleFrames(page);
    ok(record.performance.canvas && record.performance.webgl2 && record.performance.error === 0,
      `Office WebGL2 check failed: ${JSON.stringify(record.performance)}`);
    ok(record.performance.elapsedMs >= 4900 && record.performance.elapsedMs <= 6500,
      `Office RAF sample duration invalid: ${JSON.stringify(record.performance)}`);
    await page.keyboard.down('KeyW'); await page.waitForTimeout(10000); await page.keyboard.up('KeyW');
    await page.waitForTimeout(400);
    const diag = (await page.locator('#diag').innerText()).replace(/\s+/g, ' ');
    const m = diag.match(/x\s+(-?\d+(?:\.\d+)?)\s+z\s+(-?\d+(?:\.\d+)?).*충돌 시도\s*(\d+)/);
    ok(m, `Office diagnostics invalid: ${diag}`);
    const x = Number(m[1]), z = Number(m[2]), attempts = Number(m[3]);
    ok(attempts > 0 && x >= .25 && x <= 17.75 && z >= .25 && z <= 11.75, `Office collision/bounds check failed: ${diag}`);
    record.movement = { diagnostics: diag, x, z, collisionAttempts: attempts };
    await page.screenshot({ path: 'artifacts/office-v19-final.png' });
    ok(consoleErrors.length === 0, `Office console errors: ${consoleErrors.join('; ')}`);
    ok(pageErrors.length === 0, `Office page errors: ${pageErrors.join('; ')}`);
    record.passed = true;
  } catch (e) { record.error = e.stack || String(e); errors.push(`Office: ${e.message}`); await page.screenshot({ path: 'artifacts/office-v19-failure.png' }).catch(()=>{}); }
  finally { await page.close(); results.push(record); }
}

(async () => {
  let browser;
  try {
    browser = await chromium.launch({ headless: true, args: ['--use-gl=angle','--use-angle=swiftshader','--enable-webgl','--ignore-gpu-blocklist','--disable-dev-shm-usage'] });
    ok(browser.version().startsWith('131.'), `Unexpected Chromium ${browser.version()}`);
    await runB2(browser);
    await runOffice(browser);
    const report = { runner: process.env.RUNNER_OS, browser: `Chromium ${browser.version()}`, playwright: '1.49.0', viewport: '1280x720', webgl: 'SwiftShader/WebGL2', demos: 'file://', results, errors };
    fs.writeFileSync('artifacts/browser-results.json', JSON.stringify(report, null, 2));
    if (results.length === 2 && results.every(r => r.passed)) {
      const b2 = results.find(r => r.name === 'B2 v5.2 r1');
      const p = b2.performance;
      const ch = `# B2 v5.2 r1 changelog\n\nSource: \`first_person_demo.html\` v5.2, SHA-256 \`759f11f88d1f36d0c246b51b6894d5e4ee477e285cb461ab31716fee999bc66a\`.\n\nRevision: \`first_person_demo_v5_2_r1.html\`, SHA-256 \`f854c941a4c6aac41925d5dddb51e62878d54e52157f1b60d1a3a875aab74f2a\`. Original source is unchanged.\n\nChange: the visible \`들어가기\` button now requests pointer lock from the canvas. The overlay closes on click and stays closed if pointer lock is unavailable or rejected; keyboard start is not gated on pointer lock.\n\nVerification: GitHub Actions run \`${process.env.GITHUB_RUN_ID}\`, ${report.runner}, ${report.browser}, Playwright ${report.playwright}, 1280x720, file://, SwiftShader/WebGL2. Actual button click made ${b2.startButton.pointerLockRequests} pointer-lock request and hid the overlay. Forward movement: ${b2.movement.start} -> ${b2.movement.moved}; boundary stayed at ${b2.movement.boundary}. RAF sample: ${p.elapsedMs} ms, ${p.fps} FPS, median ${p.medianFrameMs} ms, p95 ${p.p95FrameMs} ms. See the run artifact for screenshots and full JSON.\n\nLimits: headless software-rendering smoke, not a GPU benchmark or manual full-route test. Pointer-lock availability and mouse-look remain environment-dependent.\n`;
      fs.writeFileSync('seven-map-horror/maps/b2-parking/CHANGELOG_v5_2_r1.md', ch);
    }
    console.log(JSON.stringify(report, null, 2));
    if (results.length !== 2 || results.some(r => !r.passed)) process.exitCode = 1;
  } catch (e) {
    const report = { error: e.stack || String(e), results, errors };
    fs.writeFileSync('artifacts/browser-results.json', JSON.stringify(report, null, 2));
    console.error(JSON.stringify(report, null, 2)); process.exitCode = 1;
  } finally { if (browser) await browser.close(); }
})();
