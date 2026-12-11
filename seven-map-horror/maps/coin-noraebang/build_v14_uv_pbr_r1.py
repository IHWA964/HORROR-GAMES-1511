#!/usr/bin/env python3
"""Build a versioned static GLB derivative from the Muse-provided candidate."""
import hashlib
import json
import struct
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
MAP = Path(__file__).resolve().parent
BUNDLE = MAP / "coin_noraebang_v14_uv_pbr_bundle.zip"
OUT = MAP / "coin_noraebang_v14_uv_pbr_r1.glb"
CHANGELOG = MAP / "CHANGELOG_v14_uv_pbr_r1.md"
BUNDLE_SHA = "af806d31b80ea663a521d114214ad8f47bbc4ccf74c5d7f49160d862ac9ce4fd"
SOURCE_SHA = "beed4bc082b8fcb38b9e567adc63a02ebe186d43df491022465aa7316f808453"
CANDIDATE_SHA = "14a824f24ca5a019556fc820f52ade7542513c3b6abfbae1b501be3466e9a4d5"


def sha(data):
    return hashlib.sha256(data).hexdigest()


def parse_glb(data):
    if data[:4] != b"glTF":
        raise ValueError("not a GLB")
    version, declared_len = struct.unpack_from("<II", data, 4)
    if version != 2 or declared_len != len(data):
        raise ValueError("GLB version or declared length mismatch")
    offset = 12
    json_len, json_type = struct.unpack_from("<II", data, offset)
    offset += 8
    if json_type != 0x4E4F534A:
        raise ValueError("missing JSON chunk")
    doc = json.loads(data[offset:offset + json_len].decode("utf-8"))
    offset += json_len
    bin_len, bin_type = struct.unpack_from("<II", data, offset)
    offset += 8
    if bin_type != 0x004E4942 or len(data) != offset + bin_len:
        raise ValueError("missing or malformed BIN chunk")
    return doc, data[offset:offset + bin_len]


def main():
    bundle_bytes = BUNDLE.read_bytes()
    if sha(bundle_bytes) != BUNDLE_SHA:
        raise ValueError("verified source bundle SHA-256 mismatch")
    with zipfile.ZipFile(BUNDLE) as archive:
        if archive.testzip() is not None:
            raise ValueError("source ZIP CRC failed")
        validation = json.loads(archive.read("candidate_validation.json"))
        if validation.get("source_glb_sha256") != SOURCE_SHA:
            raise ValueError("source GLB hash in validation manifest mismatch")
        candidate = archive.read("coin_noraebang_v14_uv_candidate.glb")
    if sha(candidate) != CANDIDATE_SHA or len(candidate) != 3335776:
        raise ValueError("UV candidate hash or size mismatch")

    doc, original_bin = parse_glb(candidate)
    if len(doc.get("meshes", [])) != 22 or len(doc.get("materials", [])) != 23:
        raise ValueError("unexpected candidate mesh or material count")
    if len(doc.get("images", [])) != 6 or len(doc.get("textures", [])) != 6:
        raise ValueError("unexpected embedded source texture count")
    primitive_count = 0
    for mesh in doc["meshes"]:
        for primitive in mesh.get("primitives", []):
            primitive_count += 1
            attrs = primitive["attributes"]
            if "TEXCOORD_0" not in attrs:
                raise ValueError("candidate primitive is missing TEXCOORD_0")
            uv_count = doc["accessors"][attrs["TEXCOORD_0"]]["count"]
            position_count = doc["accessors"][attrs["POSITION"]]["count"]
            if uv_count != position_count:
                raise ValueError("UV and position accessor counts differ")
    if primitive_count != 22:
        raise ValueError("unexpected primitive count")
    lights = doc.get("extensions", {}).get("KHR_lights_punctual", {}).get("lights", [])
    if len(lights) != 11:
        raise ValueError("expected 11 preserved punctual lights")

    texture_dir = ROOT / "seven-map-horror/assets/polyhaven-cc0-pbr-1k/textures"
    wood_files = [
        "wood_plank_wall_diff_1k.jpg",
        "wood_plank_wall_nor_gl_1k.jpg",
        "wood_plank_wall_arm_1k.jpg",
    ]
    for filename in wood_files:
        if not (texture_dir / filename).is_file():
            raise FileNotFoundError(f"required checked-in texture is missing: {filename}")
    tex_root = "../../assets/polyhaven-cc0-pbr-1k/textures/"
    image_labels = [
        "Poly Haven CC0 wood_plank_wall diffuse",
        "Poly Haven CC0 wood_plank_wall normal OpenGL",
        "Poly Haven CC0 wood_plank_wall ARM",
    ]
    image_indices = []
    for filename, label in zip(wood_files, image_labels):
        image_indices.append(len(doc["images"]))
        doc["images"].append({"name": label, "uri": tex_root + filename, "mimeType": "image/jpeg"})
    texture_indices = []
    texture_labels = ["Poly Haven wood plank diffuse", "Poly Haven wood plank normal", "Poly Haven wood plank ARM"]
    for image_index, label in zip(image_indices, texture_labels):
        texture_indices.append(len(doc["textures"]))
        doc["textures"].append({"name": label, "source": image_index, "sampler": 0})

    wood = next((m for m in doc["materials"] if m.get("name") == "wood"), None)
    if wood is None:
        raise ValueError("wood material not found")
    pbr = wood["pbrMetallicRoughness"]
    pbr["baseColorTexture"] = {"index": texture_indices[0]}
    wood["normalTexture"] = {"index": texture_indices[1]}
    pbr["metallicRoughnessTexture"] = {"index": texture_indices[2]}
    wood["occlusionTexture"] = {"index": texture_indices[2], "strength": 1.0}
    pbr["baseColorFactor"] = [1.0, 1.0, 1.0, 1.0]
    pbr["metallicFactor"] = 0.0
    pbr["roughnessFactor"] = 1.0

    json_chunk = json.dumps(doc, separators=(",", ":"), ensure_ascii=False).encode("utf-8")
    json_chunk += b" " * ((-len(json_chunk)) % 4)
    total_len = 12 + 8 + len(json_chunk) + 8 + len(original_bin)
    output = (b"glTF" + struct.pack("<II", 2, total_len)
              + struct.pack("<II", len(json_chunk), 0x4E4F534A) + json_chunk
              + struct.pack("<II", len(original_bin), 0x004E4942) + original_bin)
    parsed, output_bin = parse_glb(output)
    if output_bin != original_bin:
        raise ValueError("candidate BIN chunk changed")
    if len(parsed["images"]) != 9 or len(parsed["textures"]) != 9:
        raise ValueError("unexpected output image or texture count")
    wood_out = next(m for m in parsed["materials"] if m.get("name") == "wood")
    for key in ("baseColorTexture", "metallicRoughnessTexture"):
        if key not in wood_out["pbrMetallicRoughness"]:
            raise ValueError(f"wood material missing {key}")
    if wood_out.get("normalTexture", {}).get("index") != texture_indices[1]:
        raise ValueError("wood normal texture binding mismatch")
    for texture_index, filename in zip(texture_indices, wood_files):
        image_index = parsed["textures"][texture_index]["source"]
        if parsed["images"][image_index].get("uri") != tex_root + filename:
            raise ValueError("wood texture URI mismatch")

    output_sha = sha(output)
    OUT.write_bytes(output)
    CHANGELOG.write_text(f"""# Coin noraebang v14 UV/PBR r1 derivative

## Source and changes

- Source bundle: `coin_noraebang_v14_uv_pbr_bundle.zip`, 2,906,910 bytes, SHA-256 `{BUNDLE_SHA}`.
- Source candidate: `coin_noraebang_v14_uv_candidate.glb`, 3,335,776 bytes, SHA-256 `{CANDIDATE_SHA}`. It is a derived candidate from the unchanged final-kit source GLB (SHA-256 `{SOURCE_SHA}`).
- New output: `{OUT.name}`, {len(output):,} bytes, SHA-256 `{output_sha}`.
- Kept the candidate's 22 UV-bearing primitives, 23 materials, 11 punctual lights, six embedded Poly Haven images and original BIN chunk. Added CC0 Poly Haven `wood_plank_wall` diffuse, OpenGL normal, and ARM texture references to the existing `wood` material. The references resolve from this map folder to `../../assets/polyhaven-cc0-pbr-1k/textures/`. The wood base-color factor is neutralized so the diffuse texture supplies its color; metallic is set to 0 and roughness factor to 1 so the ARM map supplies its channels.
- Other materials remain unchanged. No geometry or light placement changed. The original final-kit GLB and Muse-provided candidate bundle remain unchanged.

## Structural checks performed

- ZIP CRC passed and the supplied bundle hash matched the confirmed value.
- Input GLB v2 header, exact length, candidate hash, 22 meshes/primitives, 23 materials, 11 lights, and UV accessor counts were checked. Every primitive has `TEXCOORD_0` with the same element count as `POSITION`.
- Output GLB v2 was reparsed after writing; all 22 UV-bearing primitives and all 11 lights remain. The original binary buffer chunk is byte-identical. The wood material's image and texture indices resolve to the intended relative paths.
- The three referenced wood texture files are present in the checked-in Poly Haven texture directory; that pack is documented as CC0.

## Not verified

This is a static GLB asset derivative, not a browser demo or completed playable map. I did not render it in a viewer, inspect UV seams visually, measure lighting or collision, test gameplay, or measure runtime performance. The candidate's existing floor and wall material assignments were retained. Visual texture scale, normal response, lighting balance, and the acoustic foam/carpet/vinyl appearance still need a human visual review.
""", encoding="utf-8")
    print(f"output={OUT.relative_to(ROOT)} bytes={len(output)} sha256={output_sha}")
    print(f"checks=GLBv2,22_UV_primitives,23_materials,11_lights,9_images,9_textures,original_BIN_identical")


if __name__ == "__main__":
    main()
