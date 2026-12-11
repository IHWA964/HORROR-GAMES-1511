# Convenience-store V4 1.80 m technical preview validation

Date: 2026-12-11 UTC

## Scope and run steps

This test covers the V4 browser wrapper and the procedural V3 first-person demo it loads. It does not validate the separate static convenience-store GLB as a rendered game map, and it does not establish that this is a completed map.

From the repository root:

1. Run `python3 -m http.server 4173`.
2. Open `http://127.0.0.1:4173/seven-map-horror/maps/convenience-store/night_mart_v4_entrance_1_80.html` in a browser with network access to `raw.githack.com`.
3. Click the start card, test E at the entrance prompt, and test S/W movement near the entrance.

The page's source URL is pinned to V3 commit `7715d0769e9713c8c4a78bcdbafa44e436cb311b`. No separate build step is required. The tested hosted URL was `https://raw.githack.com/IHWA964/HORROR-GAMES-1511/ai/pally-convenience-v1/seven-map-horror/maps/convenience-store/night_mart_v4_entrance_1_80.html`.

## Direct browser observations

- Environment: Chrome 158.0.0.0 on Linux x86_64; CSS viewport 412 × 915; DPR 2.625; canvas 618 × 1372.
- The pinned V3 fetch returned HTTP 200. The page title changed from its loading title to `야간 편의점 V4 1.80m 출입구 기술 프리뷰`, and the V4 HUD rendered. The source transform completed without an error panel.
- WebGL 1.0 / OpenGL ES 2.0 and GLSL ES 1.0. Vertex shader compile, fragment shader compile, and program link succeeded with empty logs. `gl.getError()` was 0. The HUD showed 16 draw batches.
- Renderer reported `ANGLE (NVIDIA Corporation, NVIDIA L40S-2Q/PCI/SSE2, OpenGL 4.5.0)`. No JavaScript exception, logged console error, or `Network.loadingFailed` event was captured during the sampled interaction. Resource Timing showed `favicon.ico` status 0, which does not establish a failure cause.
- At the spawn point x=0, y=1.620, z=3.500, the hint was `출입문 · E: 유리문 밀기`. E produced `유리문이 잠겨 있다. 계산대 쪽 단말기를 확인해야 한다.` at about 0.12 seconds and again about 1.04 seconds after input. At about 2.69 seconds the proximity hint returned. This confirms the message survived the next-frame refresh and the prompt returned around the 2.5-second timeout.
- Holding S for 0.9 seconds moved from z=3.500 to z=4.559 at x=0. Another 0.75 seconds of S produced no further movement; holding W for 0.65 seconds returned to z=3.534. The character crossed the front wall plane at the doorway opening, then stopped at the demo's outer movement boundary and could move back inside. This is not an exterior traversal test.
- From a centered near-frontal view, the doorway looked tall and open between its side trims. The preview has no scale object to independently measure the real-world width: 1.80 m is verified as the V4 geometry parameter, not as a calibrated screen-space measurement.

## Limits and unverified items

- This demo is procedural box geometry and is not the static GLB rendered in a game. The separately supplied GLB has not been integrated or modified.
- The movement test covered the doorway only. Full aisles, all props, continuous collision/snaring, wall clipping elsewhere, and complete map routes remain untested.
- No FPS/frame-time measurement is provided by the page; 16 draw batches are not a performance result. Sustained performance and real-device GPU performance are unverified.
- This revision preserves the V3 lighting palette. The cyan/red palette decision remains open; no overall lighting or sightline review is claimed.
- No game-engine build is used. No standalone local-file run, mobile hardware run, or offline operation was tested.

Build log: no build step; the hosted browser runtime test above was run directly.