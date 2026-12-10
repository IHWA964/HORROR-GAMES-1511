# B2 v5.2 r1 changelog

Source: `first_person_demo.html` v5.2, SHA-256 `759f11f88d1f36d0c246b51b6894d5e4ee477e285cb461ab31716fee999bc66a`.

Revision: `first_person_demo_v5_2_r1.html`, SHA-256 `f854c941a4c6aac41925d5dddb51e62878d54e52157f1b60d1a3a875aab74f2a`. Original source is unchanged.

Change: the visible `들어가기` button now requests pointer lock from the canvas. The overlay closes on click and stays closed if pointer lock is unavailable or rejected; keyboard start is not gated on pointer lock.

Verification: GitHub Actions run `48590111435`, Linux, Chromium 131.0.6778.33, Playwright 1.49.0, 1280x720, file://, SwiftShader/WebGL2. Actual button click made 1 pointer-lock request and hid the overlay. Forward movement: FPS 31 · 11m / B2 · 주차구역 -> FPS 25 · 10m / B2 · 주차구역; boundary stayed at FPS 25 · 8m / B2 · 주차구역. RAF sample: 5016.5 ms, 11.6 FPS, median 83.3 ms, p95 166.6 ms. See the run artifact for screenshots and full JSON.

Limits: headless software-rendering smoke, not a GPU benchmark or manual full-route test. Pointer-lock availability and mouse-look remain environment-dependent.
