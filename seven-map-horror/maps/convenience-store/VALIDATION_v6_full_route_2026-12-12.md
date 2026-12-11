# Convenience-store V6 full-route browser validation

Date: 2026-12-12 (Asia/Seoul)

## Target and scope

- Tested the merged V6 technical preview: `seven-map-horror/maps/convenience-store/night_mart_v6_cyan_red_1_80_breaker_collision.html`.
- Browser URL used: `https://raw.githack.com/IHWA964/HORROR-GAMES-1511/main/seven-map-horror/maps/convenience-store/night_mart_v6_cyan_red_1_80_breaker_collision.html`.
- The URL used the `main` alias, not a commit-pinned URL. The V6 page fetched `v3_standalone/index.html` with HTTP 200.
- This was a read-only route and interaction test. No source, preview, or original map was changed. This is a technical preview, not a completed map or a static-GLB integration.

## Browser environment and runtime

- Browser-reported user agent: Chrome 158 on Linux x86_64; viewport 412 × 915 CSS pixels; DPR 2.625.
- WebGL 1.0 / GLSL ES 1.0 context stayed live. Both attached shaders compiled, the program linked, and `gl.getError()` returned 0. The page and V3 fetch each reported HTTP 200.
- The inspected CDP event stream had no Console, exception, Log-entry, or Network-loading-failed events; the in-page error element was blank. A favicon timing entry had status 0 with zero transfer/encoded bytes, which alone does not establish a network failure.
- The HUD showed 16 GL draw batches. The browser reported renderer string `ANGLE (NVIDIA Corporation, NVIDIA L40S-2Q/PCI/SSE2, OpenGL 4.5.0)`. This string identifies the browser-reported environment only; it does not establish physical hardware or real-device performance.

## Route and observed contact stops

The player started near `(x=0, y=1.62, z=3.50)` facing into the store. The tested route was entrance/center aisle → right-gondola contact → around its front → left aisle → rear cross-passage → rear breaker → right-side aisle → narrow checkout-side passage → around the aisle front → entrance. The player returned near `(x=0.014, y=1.62, z=3.62)`.

- Right gondola: at `z≈1.47`, movement stopped at `x≈1.012`; a repeated push did not advance. Moving left escaped to `x≈0.192`. The player then went around the front end near `z≈2.70` and traversed the left aisle from `z≈2.70` to `z≈-3.04` at about `x=-2.99`.
- Checkout: near `(x≈3.157, z≈2.082)`, a rightward push stopped at `x≈3.294`; repeating it did not advance. Moving left escaped to `x≈2.679`, and the player continued through the narrow side passage.
- Rear breaker housing: at `(x≈4.592, z≈-3.043)`, repeated movement toward the housing did not advance. Moving away reached `x≈3.362` and cleared the contact.
- Entrance: the jamb probe stopped near `(x≈0.629, z≈4.166)` and the player moved inward to `x≈0.014`. The forward boundary held at `z≈4.542` on a repeated push; backing away returned to `z≈3.619`.
- On the tested route, no wall or prop pass-through, player trap, or camera-through-geometry clipping was observed. At grazing angles, nearby surfaces sometimes filled much of the view and cleared after turning or backing away.

These checks demonstrate movement stops and escape on the sampled contacts, not exhaustive continuous collision coverage of every aisle, prop, diagonal, or corner.

## Breaker interaction and lighting

At the rear breaker prompt, E changed the HUD from `손전등 ON` to `손전등 ON · 매장등 OFF`; the live `uPower` uniform changed from 1 to 0 and the same-view render became dimmer. Pressing E again restored `손전등 ON · 매장등 ON` and `uPower` to 1. The local preview ended with the store lights on. The entrance interaction prompt was visible on return, but its E action was not tested in this pass.

## Performance and build

- The V6 page exposes no FPS or frame-time instrumentation, so no live FPS/frame-time sample or duration is available.
- The browser-reported renderer string is not a real-device benchmark. Sustained performance, physical GPU behavior, and user-device performance were not measured.
- No game-engine or compile/build step is defined for this preview; there is no build log.
- To run locally, from the repository root start `python3 -m http.server 4173` and open `/seven-map-horror/maps/convenience-store/night_mart_v6_cyan_red_1_80_breaker_collision.html`. The preview requires network access to fetch the V3 source.

## Remaining limits

This pass did not test every aisle, shelf face, prop, corner, diagonal approach, all possible snags, touch controls, long-duration stability, full lighting balance, or integration with the static convenience-store GLB. The test is limited to the route and contacts listed above.