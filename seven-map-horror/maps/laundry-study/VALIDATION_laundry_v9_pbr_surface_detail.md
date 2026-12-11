# Coin Laundry V9 static validation

## Artifact identity and static checks

- Preserved source: `laundry_v8.glb`, 708,124 bytes, SHA-256 `6538a5940ae800620b39fa2adcf08bc98156a24551f9e9b49c50dab617e6361a`. The source remains unchanged.
- Output: `laundry_v9_pbr_surface_detail.glb`, 865,736 bytes, SHA-256 `0530e0a1819917391b9c83e334cd3ccd90b68541f9716269be1d5508b2640ae1`. After the owner imported V9, I fetched the branch's raw GitHub file and independently calculated this SHA-256; it matches the manifest and recorded candidate.
- Existing GLB static checks recorded in `MANIFEST_SHA256.json`: GLB v2 chunks and JSON/BIN lengths checked; 87 meshes and nodes preserved; node transforms and mesh accessors preserved; all source primitives retain UV0; source geometry BIN bytes remain an unchanged prefix; four embedded 256 × 256 PNGs decode; only floor and exposed plaster surfaces use the new detail materials.

## Fresh V9 browser appearance review

- Opened the branch-pinned V9 URL below in the iMeshh browser viewer. The scene loaded without a viewer error. Inspector: 87 meshes, 11,402 triangles, 17,505 vertices, 32 materials, 0 animations, 845.4 KB, dimensions 12.0 × 3.60 × 9.10 m.
- From front/elevated and side/detail angles, the floor shows a blue-gray square tile grid with dark grout and modest tone variation. The interior wall appears pale cream with light stippling; the exposed side wall has a rougher tan/brown mottled texture. I saw no obvious missing-material or severe texture fault in these views.
- A small yellow or yellow-black A-frame-like object appeared near the aisle/table/machine group. I could not identify it confidently as the fire extinguisher or verify its clearance from the dryers in the rendered views. Therefore this V9 review does not establish extinguisher placement; the existing object geometry was not changed based on an uncertain visual identification.
- The angles inspected showed no obvious complete route blockage, but a static orbit view cannot establish walkability, collision clearance, or every possible overlap.

## Run, build, and limits

- Public branch-pinned GLB: https://raw.githack.com/IHWA964/HORROR-GAMES-1511/ai/pally-laundry-v9-12/seven-map-horror/maps/laundry-study/laundry_v9_pbr_surface_detail.glb
- Open that URL in a compatible GLB viewer such as iMeshh. The GLB is also at `seven-map-horror/maps/laundry-study/laundry_v9_pbr_surface_detail.glb` on branch `ai/pally-laundry-v9-12`.
- No executable laundromat gameplay demo or game build command is present in the reviewed package; no game build was run and no build log exists. This is a static material-detail variant, not a completed or playable map.
- Not tested: game-runtime shader/render compatibility, player route, movement, interactions, capsule collision or snagging, dynamic lighting, long-session performance, or real-GPU performance. Full route clearance and the extinguisher's visual identity/placement remain unverified.
