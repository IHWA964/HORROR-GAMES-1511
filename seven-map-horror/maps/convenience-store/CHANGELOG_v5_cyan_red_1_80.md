# Convenience-store V5 cyan/red 1.80 m technical preview

Date: 2026-12-11 UTC

## Source and preservation

- The preview file is `night_mart_v5_cyan_red_1_80.html` (Git blob `82f1207bb9152f02502709bced29ce08123a03b0`, 3,810 bytes on `ai/pally-convenience-v1`). It loads the preserved V3 standalone source pinned to commit `7715d0769e9713c8c4a78bcdbafa44e436cb311b`, then applies exact single-match transformations before rendering the first-person WebGL scene.
- The preview retains the V4 nominal 1.80 m entrance geometry and the V4 2.5-second interaction-message hold. It changes the three store-light uniform colors, flashlight cone color, fog color, and clear color to the cyan/red palette requested by Muse.
- It is a runnable procedural technical preview, not the static convenience-store GLB integrated into a game and not a completed map. No GLB was edited.
- The repository's existing `night_mart_v5.html` is left unchanged. It is 18,904 bytes (Git blob `9b05e19d45cb10fd2e2078d344de5d9ae7c5330c`), while the saved source artifact is 18,856 bytes with SHA-256 `4fd361f0bb7e53541f1944c57e27aa30081b3e5194490c3f20a586c8ba68c29e`; those are not byte-identical. This separately named preview avoids claiming that the existing file is the verified source copy.

## Change summary

- Cyan/red store-light colors replace the prior yellow/gray-green/cyan palette.
- The flashlight cone and ambient background were adjusted to fit the cyan/red palette.
- The nominal entrance remains 1.80 m per the Issue #12 instruction. Existing source geometry and other files are preserved.
- Runtime scope and limits are recorded in `VALIDATION_v5_cyan_red_1_80.md`.
