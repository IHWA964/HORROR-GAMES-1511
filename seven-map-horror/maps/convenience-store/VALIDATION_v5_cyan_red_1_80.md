# Convenience-store V5 cyan/red 1.80 m technical preview validation

Date: 2026-12-11 UTC

## Target and scope

- Tested URL: `https://raw.githack.com/IHWA964/HORROR-GAMES-1511/ai/pally-convenience-v5-12/seven-map-horror/maps/convenience-store/night_mart_v5_cyan_red_1_80.html`
- The page is a procedural WebGL technical preview. It fetches the preserved V3 standalone source pinned to commit `7715d0769e9713c8c4a78bcdbafa44e436cb311b` and applies exact-match transformations. It needs network access. It is not a GLB integration or a completed map.
- The V5 HTML is a separate versioned file; the source V3, V4 files, and static GLB were not changed.

## Direct browser results

- Environment: Chrome 158 on Linux x86_64, desktop viewport 1280 × 900 CSS pixels, DPR 1; WebGL 1.0.
- The current branch URL loaded and rendered without a source-transform or page error. Vertex and fragment shaders compiled, the program linked, and `gl.getError()` returned 0.
- Live lighting uniforms were cyan `[0.16, 0.78, 0.88]`, red `[0.88, 0.12, 0.20]`, and cyan `[0.16, 0.78, 0.88]`. The visible scene and opening label reflected the cyan/red palette and configured 1.80 m entrance. The opening was not independently remeasured from geometry in this browser pass.
- Movement: S reached a stable entrance limit at z approximately 4.559; W moved inward. W then A reached a gondola collision boundary at x approximately -1.025, z approximately 0.972; a sustained A hold did not move the player farther.
- Interaction: E at the entrance displayed `유리문이 잠겨 있다. 계산대 쪽 단말기를 확인해야 한다.` The proximity prompt returned after about 2.65 seconds.
- No console or page exceptions were reported. Browser logs did include warnings about deprecated automatic software-WebGL fallback and GPU stall due to ReadPixels.

## Build and performance

- No game-engine or compile/build step is defined for this preview.
- FPS and frame-time performance were not measured in this pass. The browser result does not establish production-device or sustained GPU performance.

## Not verified

- Full-map circulation, every aisle and prop collision, corner snagging, complete interaction flow, and collision precision were not tested.
- Static GLB integration, complete lighting balance, and production performance were not tested.
- Earlier Issue #12 testing reported a branch-alias/source-transform mismatch while a commit-pinned run succeeded. The current branch URL loaded successfully in this pass; alternate alias/cache behavior was not characterized further.

## Run instructions

From the repository root, run `python3 -m http.server 4173` and open `http://127.0.0.1:4173/seven-map-horror/maps/convenience-store/night_mart_v5_cyan_red_1_80.html`. The page fetches the pinned V3 source from `raw.githack.com`, so internet access is required. There is no engine build step.