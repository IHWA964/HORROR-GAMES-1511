#!/usr/bin/env python3
"""Create a versioned B2 demo with a working start-button pointer-lock request."""
from pathlib import Path
import hashlib

SOURCE = Path("seven-map-horror/maps/b2-parking/first_person_demo.html")
OUTPUT = Path("seven-map-horror/maps/b2-parking/first_person_demo_v5_2_r1.html")
EXPECTED = "759f11f88d1f36d0c246b51b6894d5e4ee477e285cb461ab31716fee999bc66a"
OLD = "const keys={};let locked=false;canvas.addEventListener('click',()=>canvas.requestPointerLock?.());document.addEventListener('pointerlockchange',()=>{locked=document.pointerLockElement===canvas;document.getElementById('start').style.display=locked?'none':'grid'});"
NEW = "const keys={};let locked=false,started=false;const startOverlay=document.getElementById('start');const startButton=document.querySelector('#start button');startButton.addEventListener('click',()=>{started=true;startOverlay.style.display='none';let request;try{request=canvas.requestPointerLock?.()}catch(_){}if(request&&typeof request.catch==='function')request.catch(()=>{});});canvas.addEventListener('click',()=>canvas.requestPointerLock?.());document.addEventListener('pointerlockchange',()=>{locked=document.pointerLockElement===canvas;if(locked)startOverlay.style.display='none';else if(!started)startOverlay.style.display='grid'});"
source = SOURCE.read_bytes()
actual = hashlib.sha256(source).hexdigest()
if actual != EXPECTED:
    raise SystemExit(f"source hash mismatch: {actual}")
text = source.decode("utf-8")
if text.count(OLD) != 1:
    raise SystemExit(f"expected one exact start-handler anchor, found {text.count(OLD)}")
revised = text.replace(OLD, NEW, 1).encode("utf-8")
OUTPUT.write_bytes(revised)
print(f"source={SOURCE} bytes={len(source)} sha256={actual}")
print(f"revision={OUTPUT} bytes={len(revised)} sha256={hashlib.sha256(revised).hexdigest()}")
