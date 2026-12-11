# B2 triplanar material preview v1

## Scope

This is a static GLB material and shader preview, not a completed map or a playable demo. It preserves the source files and applies no changes to the original B2 GLB or first-person demo.

Source: B2 v5.2 `first_person_demo.html`, whose recorded SHA-256 is `759f11f88d1f36d0c246b51b6894d5e4ee477e285cb461ab31716fee999bc66a` (Issue #3 source verification). The preview reads the embedded GLB and maps textures at runtime. It classifies `concrete_floor` and `asphalt_patch` as worn concrete floor; `concrete_wall`, `concrete_ceiling`, and `beam_concrete` use worn plaster. Triplanar sampling avoids editing the source meshes, which have no UVs.

Textures are the checked-in 1K Poly Haven CC0 files: concrete floor diffuse, OpenGL normal, roughness; worn plaster diffuse, OpenGL normal, and AO/roughness/metal. The preview offers tile-density and normal-map toggles plus mouse-drag orbit and wheel zoom. Its lighting and fog are preview-only and are not the project's final horror lighting.

## Verification

GitHub Actions run: https://github.com/IHWA964/HORROR-GAMES-1511/actions/runs/48672228555

The `smoke` job passed on Ubuntu 26.04 with Playwright 1.49.0, Chromium 131.0.6778.33, 1280x720, WebGL 2.0 and SwiftShader software rendering. The run served the checked-in preview and texture files over a local HTTP server. It reported a linked shader program, 32 parsed primitives and draw calls, all 6 textures loaded, `gl.getError() == 0`, drag orbit changed the camera yaw, and no console or page errors. A roughly 5.04 second RAF sample measured 11.50 FPS, 83.4 ms median frame time, and 100.1 ms p95.

## Limitations

The run artifact contains a screenshot and JSON report, but the screenshot has not been visually reviewed in this pass. Texture scale, visual material quality, lighting balance, and sightline quality remain unverified. The test is a static preview smoke over local HTTP, not the first-person demo's `file://` gameplay test. It does not test movement, interaction, collision, or production-GPU performance. Do not treat this preview or its results as a finished B2 map.