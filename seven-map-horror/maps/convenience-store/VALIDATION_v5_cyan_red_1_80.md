# Convenience-store V5 cyan/red 1.80 m browser validation

Date: 2026-12-11 UTC

## Target and run steps

- Tested file: `night_mart_v5_cyan_red_1_80.html` on `ai/pally-convenience-v1` at commit `6deefc8797542ff745a362d7b8b9a402f5016381`.
- Hosted URL: https://raw.githack.com/IHWA964/HORROR-GAMES-1511/6deefc8797542ff745a362d7b8b9a402f5016381/seven-map-horror/maps/convenience-store/night_mart_v5_cyan_red_1_80.html
- The page loads the V3 demo pinned to commit `7715d0769e9713c8c4a78bcdbafa44e436cb311b`; allow network access to `raw.githack.com`. No build step is defined or required.

## Direct browser observations

- The tested V5 preview loaded, the WebGL shaders compiled and linked, and `gl.getError()` returned 0. No JavaScript console error was observed during the sampled interactions. The HUD reported 16 draw batches; this is not an FPS measurement.
- Short forward/backward movement was observed. Sampled movement toward and around shelf boundaries stopped at the tested boundary. This is limited evidence for those positions only, not a full collision/path-clearance test.
- F toggled the flashlight. E at the entry showed the locked-door response. The cyan/red palette was visible in the sampled view.
- The V5 geometry retains the 1.80 m nominal entrance parameter. No calibrated screen measurement was made.

## Limits

- The complete aisle network, all turns and props, exterior traversal, full player collision coverage, and wall clipping across the whole map remain untested.
- Cyan/red colors were visually seen in the browser preview; this does not establish final game-engine light behavior or separate per-light contribution tests.
- FPS, frame time, long-session performance, and other hardware were not measured. The reported 16 draw batches are not performance evidence.
- This is a procedural browser demo loaded through a wrapper, not the handoff static GLB rendered in the game. It is not a completed map.
- No game-engine build ran. Build log: no build step.
