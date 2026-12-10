#!/usr/bin/env python3
"""Generate a separate B2 demo revision with a start-button fallback."""
from pathlib import Path
import hashlib

SOURCE = Path("seven-map-horror/maps/b2-parking/first_person_demo.html")
OUTPUT = Path("seven-map-horror/maps/b2-parking/first_person_demo_v5_2-r1.html")
CHANGELOG = Path("seven-map-horror/maps/b2-parking/CHANGELOG_B2_v5.2-r1.md")
EXPECTED_SHA256 = "759f11f88d1f36d0c246b51b6894d5e4ee477e285cb461ab31716fee999bc66a"
EXPECTED_GIT_BLOB = "f684ac6f5f8e82b1a2938ce793c90e30ed452a89"
OLD = b"const keys={};let locked=false;canvas.addEventListener('click',()=>canvas.requestPointerLock?.());document.addEventListener('pointerlockchange',()=>{locked=document.pointerLockElement===canvas;document.getElementById('start').style.display=locked?'none':'grid'});"
NEW = b"const keys={};let locked=false,started=false;const startOverlay=document.getElementById('start'),startButton=startOverlay.querySelector('button');function requestLookLock(){if(typeof canvas.requestPointerLock!=='function')return;try{const pending=canvas.requestPointerLock();if(pending&&typeof pending.catch==='function')pending.catch(()=>{locked=false;});}catch(_){locked=false;}}startButton.addEventListener('click',()=>{started=true;startOverlay.style.display='none';requestLookLock();});canvas.addEventListener('click',()=>{if(started&&!locked)requestLookLock()});document.addEventListener('pointerlockchange',()=>{locked=document.pointerLockElement===canvas;if(locked)startOverlay.style.display='none';else if(!started)startOverlay.style.display='grid'});document.addEventListener('pointerlockerror',()=>{locked=false;if(started)startOverlay.style.display='none'});"

source = SOURCE.read_bytes()
actual_sha = hashlib.sha256(source).hexdigest()
actual_blob = hashlib.sha1(b"blob " + str(len(source)).encode() + b"\0" + source).hexdigest()
if actual_sha != EXPECTED_SHA256 or actual_blob != EXPECTED_GIT_BLOB:
    raise SystemExit(f"source mismatch: sha256={actual_sha} git_blob={actual_blob}")
if source.count(OLD) != 1:
    raise SystemExit(f"expected one exact start-handler anchor, found {source.count(OLD)}")
revised = source.replace(OLD, NEW, 1)
OUTPUT.write_bytes(revised)
output_sha = hashlib.sha256(revised).hexdigest()
CHANGELOG.write_text(
    f"# B2 v5.2-r1 change log\n\n"
    f"Source: `first_person_demo.html`; {len(source):,} bytes; SHA-256 `{actual_sha}`; Git blob `{actual_blob}`.\n\n"
    f"Output: `{OUTPUT.name}`; {len(revised):,} bytes; SHA-256 `{output_sha}`.\n\n"
    "Change: the `들어가기` button starts the demo and hides the overlay before requesting pointer lock. Unsupported APIs, rejected promises, synchronous errors, and pointer-lock errors do not restore the overlay. Keyboard movement is independent of pointer lock in the existing movement loop. Geometry, colliders, lighting, shader, GLB, and original HTML are unchanged.\n\n"
    "Static source/hash and exact-anchor checks run during generation. Browser verification is recorded by the dedicated GitHub Actions run and this changelog is updated only after that run.\n",
    encoding="utf-8",
)
print(f"source_bytes={len(source)} source_sha256={actual_sha} source_git_blob={actual_blob}")
print(f"revision={OUTPUT} bytes={len(revised)} sha256={output_sha}")
