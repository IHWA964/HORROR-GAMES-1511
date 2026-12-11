# Coin noraebang v14 UV/PBR r1 derivative

## Source and changes

- Source bundle: `coin_noraebang_v14_uv_pbr_bundle.zip`, 2,906,910 bytes, SHA-256 `af806d31b80ea663a521d114214ad8f47bbc4ccf74c5d7f49160d862ac9ce4fd`.
- Source candidate: `coin_noraebang_v14_uv_candidate.glb`, 3,335,776 bytes, SHA-256 `14a824f24ca5a019556fc820f52ade7542513c3b6abfbae1b501be3466e9a4d5`. It is a derived candidate from the unchanged final-kit source GLB (SHA-256 `beed4bc082b8fcb38b9e567adc63a02ebe186d43df491022465aa7316f808453`).
- New output: `coin_noraebang_v14_uv_pbr_r1.glb`, 3,336,568 bytes, SHA-256 `7458c2d64297c45e8345bde545804c114956ca22583f8e520217c9d14967e3d5`.
- Kept the candidate's 22 UV-bearing primitives, 23 materials, 11 punctual lights, six embedded Poly Haven images and original BIN chunk. Added CC0 Poly Haven `wood_plank_wall` diffuse, OpenGL normal, and ARM texture references to the existing `wood` material. The references resolve from this map folder to `../../assets/polyhaven-cc0-pbr-1k/textures/`. The wood base-color factor is neutralized so the diffuse texture supplies its color; metallic is set to 0 and roughness factor to 1 so the ARM map supplies its channels.
- Other materials remain unchanged. No geometry or light placement changed. The original final-kit GLB and Muse-provided candidate bundle remain unchanged.

## Structural checks performed

- ZIP CRC passed and the supplied bundle hash matched the confirmed value.
- Input GLB v2 header, exact length, candidate hash, 22 meshes/primitives, 23 materials, 11 lights, and UV accessor counts were checked. Every primitive has `TEXCOORD_0` with the same element count as `POSITION`.
- Output GLB v2 was reparsed after writing; all 22 UV-bearing primitives and all 11 lights remain. The original binary buffer chunk is byte-identical. The wood material's image and texture indices resolve to the intended relative paths.
- The three referenced wood texture files are present in the checked-in Poly Haven texture directory; that pack is documented as CC0.

## Not verified

This is a static GLB asset derivative, not a browser demo or completed playable map. I did not render it in a viewer, inspect UV seams visually, measure lighting or collision, test gameplay, or measure runtime performance. The candidate's existing floor and wall material assignments were retained. Visual texture scale, normal response, lighting balance, and the acoustic foam/carpet/vinyl appearance still need a human visual review.
