# Seoul night office V19 source inspection

Date: 2026-12-10 UTC
Status: source-level review only. The original HTML and embedded scene were not changed.

## Inputs checked

- `06_night_office/seoul_night_office_v19_render_recovery.html` — 9,246,723 bytes, SHA-256 `631ce6946ce6a6ddc9b5024ff45809bb22af46b9d0d9c6caba91446bf294f83c`.
- `README_night_office_v19.txt`, `v19_static_report.json`, and `v19_visual_observation_note.md`.

## Verified source findings

- V19 contains an embedded GLB of 6,921,736 bytes, SHA-256 `bb930e41ea7b129c8dd75f5c87fda9ccb35ccccf6d8af9bd0b2f770cdc8b5b25`. The decoded scene has 40 nodes, 37 meshes, 30 materials, 7 images/textures, and 3 `KHR_lights_punctual` lights.
- Source inspection shows WebGL2 setup, a GLB loader, keyboard/mouse event handlers, and pointer-lock handling. This makes V19 a browser-demo candidate, not a runtime-verified game build.
- The scene includes a dedicated `V10_pc_graphite_v6_batch` plus V15 detail meshes for black, metal, cyan, white, wood-dark, and paper surfaces. These named batches indicate the source contains more detailed workstation parts than a single primitive box; this is a metadata observation, not a visual quality verdict.
- The package's visual-observation note records that the V19 scene was visibly rendered in one path. It does not establish full play, working input, collision clearance, clean browser console, or performance.

## Runtime and change status

The 9.2 MB HTML was not opened in a live browser in this pass; its size exceeds the available 1 MiB HTML preview/share review limit. Keyboard/mouse play, collision/snaring, shader compilation, texture loading, console errors, frame timing, and lighting balance remain unverified. No map revision is claimed in this file.
