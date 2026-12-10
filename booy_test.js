const { chromium } = require('playwright');
const path = require('path'); const fs = require('fs');
(async () => {
  const out = { errors: [] };
  const browser = await chromium.launch({ args: ['--use-gl=angle','--use-angle=swiftshader','--enable-unsafe-swiftshader','--ignore-gpu-blocklist'] });
  out.browser = browser.version();
  fs.mkdirSync('out', { recursive: true });
  for (const name of ['index.html', 'test.html']) {
    const page = await browser.newPage({ viewport: { width: 960, height: 540 } });
    page.on('console', m => { if (m.type() === 'error' || m.type() === 'warning') out.errors.push(name + ' ' + m.type() + ': ' + m.text()); });
    page.on('pageerror', e => out.errors.push(name + ' pageerror: ' + e.message));
    await page.goto('file://' + path.resolve('seven-map-horror/' + name)); await page.waitForTimeout(500);
    await page.addScriptTag({ path: 'seven-map-horror/perf.js' });
    await page.waitForTimeout(2500);
    const txt = await page.evaluate(() => document.getElementById('fps').textContent);
    const v = await page.evaluate(() => window.__sevenMapFps());
    const box = await page.evaluate(() => { const r = document.getElementById('fps').getBoundingClientRect(); return [r.left, r.top]; });
    await page.waitForTimeout(2000); const v2 = await page.evaluate(() => window.__sevenMapFps());
    out[name] = { shown: txt, fps1: v, fps2: v2, pos: box };
    await page.screenshot({ path: 'out/' + name + '.png' });
    await page.close();
  }
  fs.writeFileSync('out/result.json', JSON.stringify(out, null, 2)); console.log(JSON.stringify(out));
  await browser.close();
})();
