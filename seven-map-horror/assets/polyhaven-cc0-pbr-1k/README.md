# Poly Haven CC0 PBR starter textures (1K)

Nine unmodified official Poly Haven 1024 x 1024 JPEG downloads: diffuse, OpenGL tangent-space normal and packed AO/roughness/metal maps for `wood_plank_wall` and `worn_plaster_wall`, plus diffuse, OpenGL normal and roughness for `concrete_floor_worn_001`.

## License and provenance
Poly Haven's license page states its assets are CC0, may be used commercially and redistributed, and require no attribution (credit is appreciated). Exact official asset pages, CDN URLs, byte counts and SHA-256 values are in `ASSET_MANIFEST.json`. The import workflow stops if any byte count or SHA-256 differs.

Sources: https://polyhaven.com/license, https://polyhaven.com/a/wood_plank_wall, https://polyhaven.com/a/worn_plaster_wall, https://polyhaven.com/a/concrete_floor_worn_001

## Candidate use only; not bound to map geometry yet
- B2 parking: concrete on floor surfaces; plaster on exposed concrete walls and columns.
- Coin noraebang: wood laminate on existing booth doors/trim; plaster on entry/service walls.
- Night office: wood on existing desk/cabinet surfaces; plaster on selected walls.

Confirm target mesh/material slots, UV direction and texel scale before binding. These source textures are not yet attached to a map mesh or demo. Preserve every original; later map changes need new versioned output files. This 1K starter is separate from the downloaded 8K source set.
