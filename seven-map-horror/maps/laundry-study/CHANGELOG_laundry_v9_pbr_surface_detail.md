# Coin Laundry V9 surface-detail pass

- Source: preserved `laundry_v8.glb`, SHA-256 `6538a5940ae800620b39fa2adcf08bc98156a24551f9e9b49c50dab617e6361a` (708,124 bytes). V8 remains unchanged.
- New asset: `laundry_v9_pbr_surface_detail.glb`, SHA-256 `0530e0a1819917391b9c83e334cd3ccd90b68541f9716269be1d5508b2640ae1` (865,736 bytes).
- Direct review of V8 in the iMeshh GLB viewer found a loaded 12.0 × 3.60 × 9.10 m static scene with 87 meshes and no visible load error. The colored surfaces read as consistently stylized and largely flat. No severe missing-material or lighting fault, obvious route blockage, or extinguisher/dryer overlap was visible in the angles checked.
- V9 addresses only the flat solid-color finish: it adds subtle tileable base-color and roughness variation to the floor tile and exposed warm-plaster wall surfaces. Existing UV0 coordinates are used. The teal wainscot, damp-floor/puddle detail, object placement, geometry, and original materials are preserved; no meshes are added or removed.
- The added PNG maps are packed inside the GLB; there are no external image files or runtime fetches.
- This is a static GLB material variant, not an executable game/demo.

## Inspection

- Opened the branch-pinned V9 GLB in iMeshh. The viewer reported 87 meshes, 11,402 triangles, 17,505 vertices, 32 materials, and dimensions 12.0 × 3.60 × 9.10 m. Floor-tile seams and subtle wall surface variation were visible; no obvious material error, severe overlap, or route blockage was visible in the angles inspected.
- Open `laundry_v9_pbr_surface_detail.glb` in a compatible GLB viewer. The public branch URL and viewing limits are recorded in `VALIDATION_laundry_v9_pbr_surface_detail.md`.
- No game-engine build step exists for this static asset. Gameplay, movement, collision, game-runtime lighting, and performance are not established by this material pass.
