# B2 triplanar render-scale preview v4

## Scope

This versioned static technical preview adds an adjustable internal WebGL drawing-buffer scale to the preserved B2 triplanar v1 preview. It defaults to 0.75x and offers 1.0x, 0.75x, and 0.5x presets plus a slider. The visible CSS canvas remains fixed while the internal drawing buffer and WebGL viewport are resized. The wrapper also retains the CORS loader patch required by the browser preview.

Source: `seven-map-horror/maps/b2-parking/b2_triplanar_preview_v1.html` from `ai/pally-maps-2` at base commit `67a0f53ec2f81f324ce22a2e0ee73290e784d2c1`. The source HTML, B2 GLB, first-person demo, v1/v2/v3 previews, and textures are unchanged. This is a renderer test, not a playable demo or completed map. It does not change material or lighting values.

## Run

From the repository root:

```sh
python3 -m http.server 4173
```

Open `http://127.0.0.1:4173/seven-map-horror/maps/b2-parking/b2_triplanar_preview_v4_render_scale.html`. HTTP is required because the wrapper fetches the v1 HTML and texture files. No game-engine or separate build step is required.

## Directly verified

GitHub Actions run: https://github.com/IHWA964/HORROR-GAMES-1511/actions/runs/48704703975
Job log: https://github.com/IHWA964/HORROR-GAMES-1511/actions/runs/48704703975/job/149712818040

The `Pally B2 render-scale preview smoke` job succeeded on Ubuntu 26.04.1 LTS with Node.js 20.20.2, Playwright 1.49.0, Chromium 131.0.6778.33, a 1280x720 CSS viewport, device scale factor 1, and headless SwiftShader software WebGL2. It reported a ready WebGL2 shader, 32 primitives and 32 draw calls, all 6 textures loaded, WebGL error 0, and no console, page, or HTTP errors. The render-scale controls changed the drawing buffer from 640x360 at 0.5x to 1280x720 at 1.0x while the CSS viewport stayed 1280x720; the 0.75x default was also checked. Dragging changed the preview camera yaw.

Two 5-second animation-frame samples were recorded:

- 0.5x: 5,039.3 ms, 115 intervals, 22.82 FPS, 49.9 ms median, 66.6 ms p95.
- 1.0x: 5,024.2 ms, 59 intervals, 11.74 FPS, 83.3 ms median, 100.0 ms p95.

The measured software-rendering sample was 94.33% higher at 0.5x in this run. This is a short SwiftShader CI comparison, not a hardware-GPU benchmark or a production performance guarantee. The lower scale also reduces drawing-buffer pixel count and can soften image detail. No performance target is claimed as met.

The run uploaded `b2-render-scale-0-5x.png`, `b2-render-scale-1-0x.png`, and `browser-results.json`. I could not visually inspect the screenshots: opening the artifact download in the managed browser redirected to GitHub sign-in and returned an authentication requirement. The logged browser checks and frame measurements are available in the Actions job log and structured verification file; visual quality remains unreviewed.

## Not verified

First-person movement, interaction, gameplay, collision or snagging, narrow passage clearance, complete map circulation, final lighting and sightlines, sustained performance, and hardware-GPU performance are not tested by this static preview. Do not present it as a finished map.