# Coin Laundry V9 validation

## Recorded source review

- The preserved `laundry_v8.glb` loaded in the iMeshh browser viewer: 87 meshes, 11,402 triangles, 17,505 vertices, 32 materials, dimensions 12.0 × 3.60 × 9.10 m, with no remaining load error.
- In the inspected angles the red extinguisher-shaped object was separate from the dryer row and against the left wall/corner. The viewed floor area had no obvious complete blockage. This static orbit view does not establish walkability or player collision.

## V9 static checks from the preserved candidate bundle

- Source `laundry_v8.glb`: 708,124 bytes, SHA-256 `6538a5940ae800620b39fa2adcf08bc98156a24551f9e9b49c50dab617e6361a`.
- Candidate `laundry_v9_pbr_surface_detail.glb`: 865,736 bytes, SHA-256 `0530e0a1819917391b9c83e334cd3ccd90b68541f9716269be1d5508b2640ae1`.
- GLB v2 chunk lengths checked; 87 meshes, 87 nodes, node transforms, accessors, mesh vertex/index attributes, and source BIN geometry bytes were preserved. All primitives retain TEXCOORD_0.
- The 32 source materials remain; two detail materials were added. Only the laundry floor and exposed rear/side plaster walls are rebound. Four embedded 256×256 PNGs decode and the textures reference the embedded images. No external images are required.

## Not yet verified

- The candidate V9 GLB is not present in this branch yet, so direct V9 browser appearance review has not run.
- No executable laundry gameplay demo or build command was available in the reviewed package. Player movement, capsule collision, route clearance, in-game lighting, shader compatibility, sustained performance, and real-device GPU behavior remain untested. This is a static material variant, not a completed or playable map.
- After the GLB is imported, open `laundry_v9_pbr_surface_detail.glb` in a compatible GLB viewer and append direct visual observations here. No engine build was run; there is no build log.
