# Coin noraebang source inspection

Date: 2026-12-10 UTC
Status: static-asset review only. No map geometry, light, or source file was modified.

## Inputs checked

- `05_coin_noraebang/coin_noraebang_map.glb` — final-kit static GLB, 379,188 bytes, SHA-256 `beed4bc082b8fcb38b9e567adc63a02ebe186d43df491022465aa7316f808453`.
- `05_coin_noraebang/separate_v13_assets/coin_noraebang_scene_v13.glb` — a distinct static GLB, 5,856,324 bytes, SHA-256 `babd810ac422f452834813d18155a21c4c8bf52d882a2091785d6d42a3bda48b`.
- `README`, `metrics.json`, `collision_plan.json`, shader source, and the package's offline previews.

## Verified source findings

- The final-kit GLB contains 33 nodes, 22 meshes, 23 materials, and 11 `KHR_lights_punctual` lights. The README says 10; `metrics.json` also records 11. This note records the discrepancy without editing the original README.
- The separate v13 GLB contains 8 nodes, 1 mesh, 13 materials, and 7 punctual lights. It is not the same asset or version as the final kit.
- The collision plan gives a 1.52 m corridor, a 0.98 m portal, and a player proxy radius of 0.28 m (0.56 m diameter); it records 0.96 m of centerline clearance after the radius and says the central route has no placed furniture. Its own physics/navigation, door interaction, photometric lux, glass-sorting, and GPU-frame-time checks are marked untested.
- There is no standalone browser game/demo in this package. The offline first-person preview is explicitly an approximation, not a game frame; it appears very low-lit and shows a clear central aisle. These are visual-review observations, not runtime findings.

## Runtime and change status

The GLBs were parsed and the package preview was reviewed offline. No browser game exists here to launch; no live collision, interaction, renderer-lighting, console, or performance test was performed. No map revision is claimed in this file. Do not treat either static GLB as a playable build or merge the v13 asset into the final kit.
