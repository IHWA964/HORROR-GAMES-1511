#!/usr/bin/env python3
"""Generate the tested B2 v5.2-r1 demo as a separate versioned file."""
from pathlib import Path
import hashlib

SOURCE = Path("seven-map-horror/maps/b2-parking/first_person_demo.html")
OUTPUT = Path("seven-map-horror/maps/b2-parking/first_person_demo_v5_2_r1.html")
CHANGELOG = Path("seven-map-horror/maps/b2-parking/CHANGELOG_v5_2_r1.md")
EXPECTED_SOURCE_SHA256 = "759f11f88d1f36d0c246b51b6894d5e4ee477e285cb461ab31716fee999bc66a"
EXPECTED_SOURCE_GIT_BLOB = "f684ac6f5f8e82b1a2938ce793c90e30ed452a89"
EXPECTED_OUTPUT_SHA256 = "f854c941a4c6aac41925d5dddb51e62878d54e52157f1b60d1a3a875aab74f2a"

OLD = b"const keys={};let locked=false;canvas.addEventListener('click',()=>canvas.requestPointerLock?.());document.addEventListener('pointerlockchange',()=>{locked=document.pointerLockElement===canvas;document.getElementById('start').style.display=locked?'none':'grid'});"
NEW = b"const keys={};let locked=false,started=false;const startOverlay=document.getElementById('start');const startButton=document.querySelector('#start button');startButton.addEventListener('click',()=>{started=true;startOverlay.style.display='none';let request;try{request=canvas.requestPointerLock?.()}catch(_){}if(request&&typeof request.catch==='function')request.catch(()=>{});});canvas.addEventListener('click',()=>canvas.requestPointerLock?.());document.addEventListener('pointerlockchange',()=>{locked=document.pointerLockElement===canvas;if(locked)startOverlay.style.display='none';else if(!started)startOverlay.style.display='grid'});"

source = SOURCE.read_bytes()
source_sha = hashlib.sha256(source).hexdigest()
source_blob = hashlib.sha1(b"blob " + str(len(source)).encode() + b"\0" + source).hexdigest()
if source_sha != EXPECTED_SOURCE_SHA256 or source_blob != EXPECTED_SOURCE_GIT_BLOB:
    raise SystemExit(f"source mismatch: sha256={source_sha} git_blob={source_blob}")
if source.count(OLD) != 1:
    raise SystemExit(f"expected one exact start-handler anchor, found {source.count(OLD)}")
if not CHANGELOG.is_file():
    raise SystemExit(f"expected existing tested changelog: {CHANGELOG}")

revised = source.replace(OLD, NEW, 1)
output_sha = hashlib.sha256(revised).hexdigest()
if output_sha != EXPECTED_OUTPUT_SHA256:
    raise SystemExit(f"generated output mismatch: sha256={output_sha}")
OUTPUT.write_bytes(revised)
print(f"source_bytes={len(source)} source_sha256={source_sha} source_git_blob={source_blob}")
print(f"revision={OUTPUT} bytes={len(revised)} sha256={output_sha}")
print(f"changelog_preserved={CHANGELOG}")
