# B2 parking v5.2 source inspection

Date: 2026-12-10 UTC
Status: static GLB plus browser-demo candidate. Source geometry and shader are unchanged. Runtime smoke results are recorded below; no visual map fix is claimed.

## Inputs checked

- `04_b2_parking/B2_underground_parking.glb` — static GLB v2.0, 2,174,740 bytes, SHA-256 `49a46d863a09f1dc3c766df52da918ed7fd4ac58a724a5b92c0dffca06574ca2`.
- `04_b2_parking/B2_modular_assets.glb` — static modular asset library, 81,840 bytes, SHA-256 `47665366f73d9ede0b729f874bcbe041ba6483c96bb6f9bed601c720fafe9313`.
- `04_b2_parking/first_person_demo.html` — 2,915,518 bytes, SHA-256 `759f11f88d1f36d0c246b51b6894d5e4ee477e285cb461ab31716fee999bc66a`. It is a WebGL2 HTML demo with an inline base64 GLB; it is separate from the static GLB.
- `colliders.json` and `metrics.json` — collision proxy and static measurements.

## Verified source findings

- Main GLB has 32 nodes/meshes, 34 materials, and no `KHR_lights_punctual` lights. The demo shader supplies the visual lighting; the static GLB alone does not reproduce it.
- The metrics report an 18-stall layout, 6.5 m main aisle, 8.0 m ramp run, and 0.92 m rise.
- The ramp-width values refer to different planes in the decoded mesh: at the east-wall opening around X=13.76–14.0 m, the clear Z interval is -3.8 to 3.8 m (7.6 m); near the outer ramp end around X=21.9–22.2 m, the mesh leaves a 6.5 m central interval from Z=-3.25 to 3.25 m. The collider's 7.6 m east-wall opening agrees with the first measurement. The README/metrics 6.5 m value appears to describe the narrower outer throat, not the same plane; the original collider data is unchanged.
- The package's offline first-person preview looked very dark and showed a column-like form near the central sightline. That preview was only a review lead, not a runtime frame.

## Runtime smoke — GitHub Actions run #3

Run: https://github.com/IHWA964/HORROR-GAMES-1511/actions/runs/48542978276

- Exact checked-in demo hash verified before launch.
- Environment: GitHub Actions `ubuntu-latest` (runner reported Ubuntu 26.04.1), Node 20.20.2, Playwright 1.49.0, Chromium 131.0.6778.33, 1280×720 at device scale 1, `file://`; WebGL2 initialized as `WebGL 2.0 (OpenGL ES 3.0 Chromium)`. The workflow requested ANGLE/SwiftShader software rendering.
- Canvas and WebGL2 checks passed; `gl.getError()` returned 0; console errors 0; page errors 0; one main-frame navigation.
- Five-second RAF sample: 5.033 s, 9.9 FPS, median frame time 100 ms, p95 183.4 ms.
- Automated W-key check changed the HUD distance from 11 m to 10 m, then reached 8 m and remained at 8 m under additional W input. This verifies the HUD movement/boundary assertion used by the harness, not a full manual collision-clearance walk.
- The captured screenshot still shows the B2 start overlay. The smoke script clicked the canvas center rather than the start button, so it did not verify the start-button transition. Muse's separate cloud-browser check also reported the overlay remained after clicking the button and pointer lock did not engage; that report notes an automation/browser pointer-lock limitation is possible. Human click/start behavior remains unresolved.
- Both the Actions screenshot and Muse's cloud-browser observation describe the scene as very dark. The precise visibility/lighting defect and a safe correction are not yet isolated; no lighting change was made.

## Remaining verification and change status

The static mesh/collider measurements are source-level checks. The Actions run validates rendering context, WebGL2 initialization, keyboard HUD movement/boundary behavior, and the captured browser errors in this software-rendered setup. It does not establish wall clipping, complete narrow-route clearance, mouse-look/pointer lock, or production-hardware performance. The B2 GLB, demo source, shader, and collider files remain unchanged; no revised map is claimed. A human browser click test is still needed for the start overlay.