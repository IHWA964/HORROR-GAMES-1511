# B2 parking v5.2 source inspection

Date: 2026-12-10 UTC
Status: source-level review only. No map geometry or source file was modified.

## Inputs checked

- `04_b2_parking/B2_underground_parking.glb` — static GLB v2.0, 2,174,740 bytes, SHA-256 `49a46d863a09f1dc3c766df52da918ed7fd4ac58a724a5b92c0dffca06574ca2`.
- `04_b2_parking/B2_modular_assets.glb` — static modular asset library, 81,840 bytes, SHA-256 `47665366f73d9ede0b729f874bcbe041ba6483c96bb6f9bed601c720fafe9313`.
- `04_b2_parking/first_person_demo.html` — 2,915,518 bytes, SHA-256 `759f11f88d1f36d0c246b51b6894d5e4ee477e285cb461ab31716fee999bc66a`. Source inspection shows a WebGL2 canvas, an inline base64 GLB, pointer-lock and keyboard/mouse handlers. This is a runnable-demo candidate, not a runtime-verified build.
- `colliders.json` and `metrics.json` — collision proxy and static measurements.

## Verified source findings

- Main GLB has 32 nodes/meshes, 34 materials, and no `KHR_lights_punctual` lights. Its visual lighting is supplied by the demo shader, so the static GLB alone does not reproduce that lighting.
- The metrics report an 18-stall layout, 6.5 m main aisle, 8.0 m ramp run, and 0.92 m rise.
- The ramp-width values refer to different planes in the decoded mesh: at the east wall opening around X=13.76–14.0 m, the clear Z interval is -3.8 to 3.8 m (7.6 m); near the outer ramp end around X=21.9–22.2 m, the mesh leaves a 6.5 m central interval from Z=-3.25 to 3.25 m. The collision boxes' 7.6 m east-wall opening agrees with the first measurement. The README/metrics 6.5 m value therefore appears to describe the narrower outer throat, not the same plane. Keep both measurements explicit; do not overwrite the source collider data on this evidence alone.
- The offline first-person preview from the package looks very dark and shows a column-like form near the central sightline. This is a visual-review lead only; it is not a browser frame and does not prove a visibility or collision defect.

## Runtime and change status

The archived HTML was not run in a browser here. The available file-preview route rejected the 2.9 MB HTML because its safety review limit is 1 MiB. Movement, collision/snaring, shader compilation, console errors, FPS, and actual in-game sightlines remain unverified. No map revision is claimed in this file.
