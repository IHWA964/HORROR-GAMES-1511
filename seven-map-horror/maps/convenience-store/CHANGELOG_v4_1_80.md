# Convenience-store V4 technical preview changes

Date: 2026-12-11 UTC

## Source and preservation

- Source demo: `seven-map-horror/maps/convenience-store/v3_standalone/index.html` on `ai/pally-convenience-v1`, Git blob SHA-1 `1572fc80602d15648f33c5dd88957806dadb341d` (source commit pinned by V4: `7715d0769e9713c8c4a78bcdbafa44e436cb311b`). The handoff review records source HTML SHA-256 `3b11514e3d6206cbabb2611a2d041bcd287e3a54c99f2c3d5fff8ad4e93800db`.
- Original V3 and static source GLB were not overwritten or modified.
- V4 is a browser-loaded derivative wrapper, not a bundled/standalone copy: it fetches the pinned V3 HTML and applies checked, single-occurrence source replacements before running it. It needs HTTPS access to `raw.githack.com` (or an HTTP server with network/CORS access).

## Changes in `night_mart_v4_entrance_1_80.html`

- Set the front wall opening from the V3 wall-segment coordinates at x = ±0.96 m to x = ±0.90 m, yielding a nominal 1.80 m opening in the demo geometry.
- Adjust the entrance side trim and threshold to fit that 1.80 m wall opening, and align the front-wall collision segments to the updated edges.
- Keep the existing V3 lighting palette and geometry elsewhere unchanged. No color-palette decision was made in this revision.
- Keep E interaction feedback visible for 2.5 seconds so the per-frame proximity prompt no longer replaces it immediately.

## Status

V4 is a runnable browser technical preview derived from the V3 demo's procedural geometry. It is not the final GLB integrated into a game and is not a completed map. Direct runtime checks are recorded in `VALIDATION_v4_1_80.md`.