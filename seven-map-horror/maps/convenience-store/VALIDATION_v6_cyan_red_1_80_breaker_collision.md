# Convenience-store V6 breaker-collision preview validation

Date: 2026-12-11 UTC

## Target and scope

- Tested the commit-pinned preview: `https://raw.githack.com/IHWA964/HORROR-GAMES-1511/242053dfdcc9c359b7b32fbbc5e750f2463a5ce3/seven-map-horror/maps/convenience-store/night_mart_v6_cyan_red_1_80_breaker_collision.html`.
- The V6 wrapper fetched its preserved V3 standalone source pinned to commit `7715d0769e9713c8c4a78bcdbafa44e436cb311b`; the resource returned HTTP 200. The page applies exact-match source transformations and is a procedural WebGL technical preview, not a static-GLB integration or completed map.
- The source keeps the inner entrance wall edges at x=-0.90 m and x=+0.90 m, a nominal 1.80 m opening. The browser view showed the entrance; its width was not independently measured in the browser.

## Direct browser results

- Environment reported by the browser: Chrome 158 on Linux x86_64, 412 × 915 CSS pixels, DPR 2.625; WebGL 1.0 (OpenGL ES 2.0 Chromium). `WEBGL_debug_renderer_info` reported ANGLE / NVIDIA L40S-2Q. Browser logs also showed a software-WebGL-fallback deprecation warning and repeated GPU-stall-due-to-ReadPixels warnings, so this does not establish production-device or sustained performance.
- The V6 page loaded with its V6 title and start card. The pinned V3 request returned HTTP 200. The WebGL context was live and not lost; vertex and fragment shaders compiled, the program linked, shader logs were empty, and `gl.getError()` returned 0. The on-page error area was blank and no page/runtime error-level console entry was observed. The HUD displayed 16 draw batches and `손전등 ON`.
- The running scene visibly retained the entrance and cyan/red store accents.
- Rear breaker collision, front approach: the player position advanced from (4.9198, -2.4443) to (4.9198, -2.6493); a further W input left the position unchanged at the tested boundary.
- Rear breaker collision, side approach: position advanced from (4.2023, -3.1961) to (4.5779, -3.1961); a further D input left it unchanged at the tested boundary. These two probes show the added housing collision stopped movement from both tested approaches.
- The tested route did not trap the player: A and S moved away to (3.6558, -2.2736).
- At the visible `후면 차단기 · E: 형광등 전원` prompt, E changed the HUD to `손전등 ON · 매장등 OFF` and displayed `차단기를 내렸다. 냉장고 컴프레서 소리만 남았다.`
- A read-only diagnostic after the movement test reported pointer lock inactive. During the actual movement probes, the browser recorded the player-position changes above. The diagnostic's first enum lookup generated four `INVALID_ENUM` warnings; after correcting that lookup, the WebGL context was live and `gl.getError()` returned 0. Those enum warnings came from the inspection query, not from the page's own runtime.

## Build and run instructions

- No game-engine or compile/build step is defined for this preview.
- From the repository root, run `python3 -m http.server 4173`, then open `http://127.0.0.1:4173/seven-map-horror/maps/convenience-store/night_mart_v6_cyan_red_1_80_breaker_collision.html`.
- The page fetches the pinned source from `raw.githack.com`; network access is required.

## Not verified

- This pass tested two approaches to the rear breaker and one exit route from that tested position. It did not test every aisle, prop, corner, diagonal route, all possible snagging, or full-map circulation.
- FPS, frame time, long-duration stability, touch controls, actual user-device GPU performance, full lighting balance, and integration with the static convenience-store GLB were not tested.
