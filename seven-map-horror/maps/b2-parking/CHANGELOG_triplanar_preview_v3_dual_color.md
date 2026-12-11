# B2 triplanar dual-color lighting study v3

## Scope

This is a static material and lighting comparison preview. It is a technical test scene, not a playable demo or a completed B2 map. The wrapper loads the preserved `b2_triplanar_preview_v1.html` at runtime and applies comparison-only shader controls. It does not edit the source GLB, first-person demo, v1 preview, or texture files.

The wrapper provides baseline, teal-plus-red, and visibility presets, plus ambient, teal key-light, red fill-light, and fog sliders. Six existing Poly Haven CC0 textures are used by the preserved v1 preview. The repository manifest records their source and hashes.

## Run locally

From the repository root, serve the files over HTTP:

```sh
python3 -m http.server 4173
```

Open `http://127.0.0.1:4173/seven-map-horror/maps/b2-parking/b2_triplanar_preview_v3_dual_color.html`. Use the three preset buttons or the four sliders. Serve over HTTP rather than opening the HTML as `file://`, because the preview fetches the baseline HTML and texture files.

To repeat the automated smoke, run the `Pally B2 dual-color lighting preview smoke` workflow on branch `ai/pally-b2-light-study-8` using GitHub Actions `workflow_dispatch`. A push to that branch that changes the workflow, wrapper, v1 preview, first-person demo, or Poly Haven texture files also triggers the workflow. It installs Playwright 1.49.0 and Chromium, then writes `browser-results.json` and a PNG screenshot to the run artifact. There is no separate game build step.

## Directly verified

Actions run: https://github.com/IHWA964/HORROR-GAMES-1511/actions/runs/48703039971

The smoke job passed on Ubuntu 26.04 with Node.js 20.20.2, Playwright 1.49.0, Chromium 131.0.6778.33, a 1280x720 viewport, and headless SwiftShader software WebGL2. It reported WebGL 2.0, a ready linked shader program, 32 primitives, 32 draw calls, all 6 textures loaded, WebGL error 0, and no console, page, or HTTP errors. The baseline, dual-color, and visibility presets changed the expected lighting values; the red slider changed the shader input; mouse drag changed the preview camera yaw.

A 5,041.2 ms animation-frame sample measured 75 intervals, 14.88 FPS, 66.7 ms median frame time, and 83.4 ms p95. This was software rendering on the CI runner and is not a production-GPU performance result. The observed frame rate is low; it should not be treated as evidence that the preview meets a performance target.

The run uploaded a screenshot and JSON report. The artifact is listed on the Actions run page, but the provided artifact route returned GitHub's 404 page and the run-page row had no open/download control. The screenshot could not be visually inspected in this pass, so visual quality and screenshot-specific defects remain unverified.

## Not verified

This smoke covers a static comparison preview only. It does not test first-person movement, interaction, gameplay, narrow passages, collision or snagging around props, complete map circulation, final lighting or sightlines, sustained performance, or performance on a hardware GPU. No source-map GLB or first-person demo was changed. Do not present this preview as a finished map.

`WORK_QUEUE.md` is absent from the `ai/pally-maps-2` PR base (it exists on `main`), so this stacked PR does not copy or modify a stale queue file. The main-branch queue still lists Issue #8 as incomplete.