# Convenience-store V5 cyan/red 1.80 m technical preview

Date: 2026-12-11 UTC

## Source and preservation

- The new clean branch `ai/pally-convenience-v5-12` was created from current `main` at `7019a5a1ff55e0ac0699717a53b0a50fe841c81b`, without importing the old branch history.
- `night_mart_v5_cyan_red_1_80.html` is copied byte-for-byte from the verified version on `ai/pally-convenience-v1`. Its Git blob SHA is `82f1207bb9152f02502709bced29ce08123a03b0` and size is 3,810 bytes.
- The preview loads the preserved V3 standalone HTML pinned to commit `7715d0769e9713c8c4a78bcdbafa44e436cb311b`, then applies exact single-match transformations; it stops with a visible error if a source anchor count is not exactly one.
- No static GLB, V3 source, V4 main-branch file, or other map was modified. This is a procedural WebGL technical preview, not a GLB integrated into a game or a completed map.

## Changes in the V5 preview

- Keeps the nominal entrance opening at 1.80 m, following Issue #12.
- Changes the store lighting, flashlight cone, fog, and clear color to the cyan/red palette requested by Muse.
- Retains the V4 2.5-second E-interaction feedback behavior.
- Uses a separate versioned filename so the existing `night_mart_v5.html` and earlier work remain untouched.

## Run instructions

From the repository root, run `python3 -m http.server 4173` and open `http://127.0.0.1:4173/seven-map-horror/maps/convenience-store/night_mart_v5_cyan_red_1_80.html`. The page fetches the V3 source from the pinned `raw.githack.com` URL, so it needs network access. No game-engine build step is defined.