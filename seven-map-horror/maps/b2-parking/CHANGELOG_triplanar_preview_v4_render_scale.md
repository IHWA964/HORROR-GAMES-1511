# B2 triplanar render-scale preview v4

## Scope

This is a versioned static technical preview that adds an adjustable internal WebGL drawing-buffer scale to the preserved B2 triplanar v1 preview. It defaults to 0.75x and offers 1.0x, 0.75x, and 0.5x presets plus a slider. The visible canvas remains at the same CSS size while the internal drawing buffer and WebGL viewport are resized. It also keeps the known CORS loader patch required by the browser preview.

Source: `seven-map-horror/maps/b2-parking/b2_triplanar_preview_v1.html` on `ai/pally-maps-2` at base commit `67a0f53ec2f81f324ce22a2e0ee73290e784d2c1`. The source HTML, B2 GLB, first-person demo, v1 preview, and v2/v3 previews are unchanged. This is an adjustable renderer test, not a playable demo or completed map. It does not change material or lighting values.

## Run

From the repository root:

```sh
python3 -m http.server 4173
```

Open `http://127.0.0.1:4173/seven-map-horror/maps/b2-parking/b2_triplanar_preview_v4_render_scale.html`. HTTP is required because the wrapper fetches the v1 HTML and texture files. No separate game-engine or build step is required.

## Verification status

The dedicated Playwright/WebGL2 smoke workflow will compare 1.0x and 0.5x in the same headless Chromium/SwiftShader environment, check that the drawing-buffer dimensions respond while the CSS viewport remains fixed, verify the six textures and 32 primitives, check orbit interaction and browser/WebGL errors, capture both settings, and measure frame intervals. Results and exact environment will be recorded in `VERIFICATION_triplanar_preview_v4_render_scale.json` after the run. No performance improvement or hardware-GPU result is claimed before measurement.

First-person movement, interaction, collision, snagging, complete route clearance, final map lighting, sustained performance, and hardware-GPU performance are outside this static test and remain unverified.