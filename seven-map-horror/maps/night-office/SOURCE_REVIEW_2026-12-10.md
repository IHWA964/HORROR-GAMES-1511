# Seoul night office V19 source inspection

Date: 2026-12-10 UTC
Status: V19 is a self-contained WebGL2 browser demo with an embedded GLB. The original HTML and embedded scene are unchanged. Runtime smoke results are recorded below; no lighting or geometry fix is claimed.

## Inputs checked

- `06_night_office/seoul_night_office_v19_render_recovery.html` — 9,246,723 bytes, SHA-256 `631ce6946ce6a6ddc9b5024ff45809bb22af46b9d0d9c6caba91446bf294f83c`.
- `README_night_office_v19.txt`, `v19_static_report.json`, and `v19_visual_observation_note.md`.

## Verified source findings

- V19 contains an embedded GLB of 6,921,736 bytes, SHA-256 `bb930e41ea7b129c8dd75f5c87fda9ccb35ccccf6d8af9bd0b2f770cdc8b5b25`. The decoded scene has 40 nodes, 37 meshes, 30 materials, 7 images/textures, and 3 `KHR_lights_punctual` lights.
- Source inspection shows WebGL2 setup, a GLB loader, keyboard/mouse event handlers, and pointer-lock handling.
- The scene includes a dedicated `V10_pc_graphite_v6_batch` plus V15 detail meshes for black, metal, cyan, white, wood-dark, and paper surfaces. These named batches indicate source details beyond a single primitive box; this is metadata, not a visual quality verdict.
- The package's visual-observation note records a prior visible render, but does not establish full play, input, collision clearance, clean console, or performance.

## Runtime smoke — GitHub Actions run #3

Run: https://github.com/IHWA964/HORROR-GAMES-1511/actions/runs/48542978276

- Exact checked-in V19 demo hash verified before launch.
- Environment: GitHub Actions `ubuntu-latest` (runner reported Ubuntu 26.04.1), Node 20.20.2, Playwright 1.49.0, Chromium 131.0.6778.33, 1280×720 at device scale 1, `file://`; WebGL2 initialized as `WebGL 2.0 (OpenGL ES 3.0 Chromium)`. The workflow requested ANGLE/SwiftShader software rendering.
- Start button transitioned the demo to its running state. Canvas and WebGL2 checks passed; `gl.getError()` returned 0; console errors 0; page errors 0; one main-frame navigation.
- Five-second RAF sample: 5.083 s, 15.3 FPS, median frame time 66.6 ms, p95 166.7 ms.
- After sustained W input, diagnostics reported x=6.04, z=9.24 and 80 collision attempts; player position remained within the coded room bounds. This is a smoke assertion against the demo's own collision diagnostic, not a complete furniture-by-furniture clearance test.
- The saved Actions screenshot appears almost black aside from a floor region and HUD. Muse's separate cloud-browser check reported the desk, monitor, keyboard, chair, and ceiling lights visible and reported WASD movement plus contact with the desk. These views differ, so the screenshot alone does not establish a lighting defect. Mouse-look and pointer-lock behavior remain unverified.

## Remaining verification and change status

The Actions run verifies loading, WebGL2 context, the demo's start-button state, keyboard movement diagnostics, the coded collision counter/bounds, and browser error capture in the software-rendered setup. It does not establish mouse-look/pointer lock, complete collision clearance around each prop, or production-hardware performance. The V19 HTML and embedded GLB remain unchanged; no revised map or lighting correction is claimed.