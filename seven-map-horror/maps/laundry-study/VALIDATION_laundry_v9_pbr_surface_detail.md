# Coin Laundry V9 static validation

## Directly observed V8 source

- Inspected the public `laundry_v8.glb` in iMeshh's browser viewer. It loaded without a remaining load error; the viewer reported 87 meshes, 11,402 triangles, 17,505 vertices, 32 materials, 0 animations, and dimensions 12.0 × 3.60 × 9.10 m.
- In the angles viewed, the fire-extinguisher-shaped red object was separate from the dryer row and appeared against the left wall/corner. The floor remained partly open around tables/benches and a cart; no obvious complete blockage was visible. A static orbit view cannot establish walkability. The scene read as consistently stylized/flat, without an obvious severe lighting or missing-material fault.

## V9 static checks run

- Input `laundry_v8.glb`: `708,124` bytes, SHA-256 `6538a5940ae800620b39fa2adcf08bc98156a24551f9e9b49c50dab617e6361a`; matches the V8 value recorded in the merged PR #59.
- Output `laundry_v9_pbr_surface_detail.glb`: `865,736` bytes, SHA-256 `0530e0a1819917391b9c83e334cd3ccd90b68541f9716269be1d5508b2640ae1`; glTF binary version 2; JSON and BIN chunk lengths checked.
- Meshes: 87 preserved; nodes: 87 and node transforms unchanged; accessors and mesh vertex/index attributes unchanged. All 87 source mesh primitives retain TEXCOORD_0.
- Materials: 32 source materials preserved; two new materials added. Only `laundry_floor` and `laundry_back_wall`, `laundry_left_rear_wall`, `laundry_right_rear_wall` are rebound to the new floor/plaster detail materials.
- Four 256 × 256 PNG images are embedded in the GLB buffer, decoded and verified. New textures reference the embedded images. Source BIN geometry bytes are an unchanged prefix of the new BIN.

## V9 browser appearance review

- Opened the branch-pinned V9 GLB in iMeshh's browser viewer: https://raw.githack.com/IHWA964/HORROR-GAMES-1511/ai/pally-laundry-v9-12/seven-map-horror/maps/laundry-study/laundry_v9_pbr_surface_detail.glb
- The viewer loaded the V9 scene and reported 87 meshes, 11,402 triangles, 17,505 vertices, 32 materials, and dimensions 12.0 × 3.60 × 9.10 m.
- In the angles inspected, floor tile seams and subtle wall surface variation were visible. No obvious material error, severe overlap, or route blockage was visible. This is an appearance check from a static viewer, not proof of walkability or collision behavior.

## Run, build, and limits

- Open the branch-pinned GLB URL above in a compatible GLB viewer such as iMeshh. The file is also available at `seven-map-horror/maps/laundry-study/laundry_v9_pbr_surface_detail.glb` on branch `ai/pally-laundry-v9-12`.
- No executable laundromat gameplay demo or build command is present in the reviewed package, so no game build was run and there is no build log.
- Not tested: in-game shader/render compatibility, player route, movement, interactions, capsule collision or snagging, dynamic lighting, long-session or real-GPU performance. This is a static material-detail variant, not a completed/playable map.
