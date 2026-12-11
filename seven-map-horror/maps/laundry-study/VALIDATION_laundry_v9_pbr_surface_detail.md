# Coin Laundry V9 static validation

## Artifact identity and static checks

- Preserved source: `laundry_v8.glb`, 708,124 bytes, SHA-256 `6538a5940ae800620b39fa2adcf08bc98156a24551f9e9b49c50dab617e6361a`. The source remains unchanged.
- Output: `laundry_v9_pbr_surface_detail.glb`, 865,736 bytes, SHA-256 `0530e0a1819917391b9c83e334cd3ccd90b68541f9716269be1d5508b2640ae1`. The branch manifest records this hash and the four embedded texture hashes.
- Existing GLB static checks recorded in `MANIFEST_SHA256.json`: GLB v2 chunks and JSON/BIN lengths checked; 87 meshes and nodes preserved; node transforms and mesh accessors preserved; all source primitives retain UV0; source geometry BIN bytes remain an unchanged prefix; four embedded 256 × 256 PNGs decode; only floor and exposed plaster surfaces use the new detail materials.

## Browser appearance and extinguisher placement

- Opened the exact branch-pinned V9 GLB in the iMeshh browser viewer. It loaded without a viewer error. Inspector: 87 meshes, 11,402 triangles, 17,505 vertices, 32 materials, 0 animations, 845.4 KB, dimensions 12.0 × 3.60 × 9.10 m.
- Front/elevated and side/detail views showed a blue-gray tiled floor with dark grout and modest tone variation, pale lightly stippled interior walls, and a rougher tan/brown exposed side wall. No obvious missing-material or severe texture fault appeared in these views.
- Follow-up orbit/zoom inspection distinguished the coral-red extinguisher-shaped wall object from the nearby yellow/black folding warning sign. Source node metadata identifies the preserved object as `laundry_fire_extinguisher`; the viewer itself does not show individual node names. The red object is rendered on the left wall, visibly separate from the dryer row on the right and clear of the visible central entry approach.
- The original v7 placement issue was confirmed in the earlier static sample check: all 729/729 sampled extinguisher interior points were inside `dryer_lower_bodies`. The separate v8 GLB moved it to the left wall, and V9 preserves that object geometry and placement. PR #59 contains the V8 placement change and is merged. This V9 visual check supports separation from the dryers in the rendered view; it does not establish player-capsule clearance or every route.
- The inspected views showed no obvious complete route blockage. A static orbit view cannot establish walkability, gameplay collision, or all possible overlap.

## Run, build, and limits

- Public branch-pinned GLB: https://raw.githack.com/IHWA964/HORROR-GAMES-1511/ai/pally-laundry-v9-12/seven-map-horror/maps/laundry-study/laundry_v9_pbr_surface_detail.glb
- Viewer URL: https://imeshh.com/tools/gltf-viewer?src=https%3A%2F%2Fraw.githack.com%2FIHWA964%2FHORROR-GAMES-1511%2Fai%2Fpally-laundry-v9-12%2Fseven-map-horror%2Fmaps%2Flaundry-study%2Flaundry_v9_pbr_surface_detail.glb
- The current repository `play.html` has no laundry-specific playable demo; the laundry branch contains the static GLB and documentation, not an executable gameplay page. The general movement/collision test pages are not the laundry map. No laundry gameplay build command was present, so no build was run and no build log exists. This is a static material-detail variant, not a completed or playable map.
- Not tested: game-runtime shader/render compatibility, laundry player route, movement, interactions, capsule collision or snagging, dynamic lighting, complete route clearance, long-session performance, or real-GPU performance. Full gameplay clearance remains unverified.
