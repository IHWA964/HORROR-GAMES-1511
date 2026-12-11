# Convenience-store V6 breaker-collision preview

Date: 2026-12-11 UTC

## Source and preservation

- `night_mart_v6_cyan_red_1_80_breaker_collision.html` is a separate 3,964-byte versioned preview on `ai/pally-convenience-v6-12` (Git blob SHA `9ccc5f39f299c319c8d6bc812f8d56fb27847f93`).
- The page fetches the preserved V3 standalone source pinned to commit `7715d0769e9713c8c4a78bcdbafa44e436cb311b` and applies exact single-match transformations. It shows a visible error if a required source anchor is missing or duplicated.
- V6 retains the V5 cyan/red palette and nominal 1.80 m entrance opening. The rear breaker housing box is now marked solid so its bounds are added to the preview's collision list.
- The V3 source, V5 preview, static GLB, and other map/tracks are unchanged. This is a procedural WebGL technical preview, not a GLB-integrated or completed map.

## Run instructions

From the repository root, run `python3 -m http.server 4173` and open `http://127.0.0.1:4173/seven-map-horror/maps/convenience-store/night_mart_v6_cyan_red_1_80_breaker_collision.html`. The page fetches the pinned V3 source from `raw.githack.com`, so it needs network access. No game-engine build step is defined.
