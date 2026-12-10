# RESEARCH_PERF — draft for issue #18 (IHWA964/HORROR-GAMES-1511)

Scope: low-spec / weak-model horror-game performance. Target: Rust + raylib
native and the `seven-map-horror/` WebGL track. Draft only — not yet placed
in the repo. Every factual claim below carries a source URL; anything
without one is marked [SPECULATION].

## 1. Real low-spec horror games — what they actually did

### Silent Hill (1999, PS1)
- Fog *was* the draw distance: fog was solid ~13.5 units ahead outdoors
  and ~14 units in interiors, and faces past the fog distance were not
  drawn at all. [https://frameadvance.net/games/silent-hill/]
- Geometry came in 40-unit square chunks, four active outdoors, two in
  interiors. [https://frameadvance.net/games/silent-hill/]
- Fog also hid polygon pop-in at the horizon, a limit the team turned
  into the game's identity. [https://pixelpress.news/en/story/silent-hill-and-the-fog-trick-that-defined-its-atmosphere]

### Resident Evil (1996, PS1)
- Fully 3D rooms could not run at acceptable frame rates, so Capcom
  pre-rendered every room as a static bitmap and composited low-polygon
  real-time characters on top. [http://videocue.io/looks/resident-evil-1-ps1-prerendered-room]
- Fixed camera angles were required by that technique and became a
  horror device: angles hid approach paths and staged blind spots.
  [http://videocue.io/looks/resident-evil-1-ps1-prerendered-room]
- The PS1 had 2 MB main RAM and 1 MB VRAM, so textures were small and
  low-colour. [https://www.zerocade.in/guides/why-ps1-graphics-wobble-affine-textures-vertex-snapping-explained]

### FAITH: The Unholy Trinity
- Strict constraints: 192×160 resolution, limited colour palette, and a
  15 fps cap, per a GDC talk summary. [https://gameindustrylibrary.com/topics/survival-horror?page=5]
- Sparse animation and limited visuals put the weight on sound, timing,
  text, and what the player imagines. [https://tellgamer.com/best-indie-games-pc/]
- Steam minimum is a dual-core CPU, 2 GB RAM, DirectX 11 graphics,
  800 MB storage. [https://tellgamer.com/best-indie-games-pc/]

### SIGNALIS (2022), Crow Country (2024), Alisa (2021)
- All three are modern Unity games imitating PS1 limits: low-polygon
  characters, small/compressed textures, short draw distances, fog,
  darkness, stiff animation, fixed cameras.
  [https://vgkami.com/can-your-pc-run-ps1-style-horror-games-requirements-length-and-accessibility-guide/]
- Published minimums: SIGNALIS and Crow Country need 4 GB RAM and a
  ~2011-era GPU (GeForce GTS 450 / Radeon HD 6570, ~1 GB VRAM);
  Alisa needs 2 GB RAM and any DirectX 9 GPU.
  [https://vgkami.com/can-your-pc-run-ps1-style-horror-games-requirements-length-and-accessibility-guide/]
- The PS1 recipe reused by these games: 320×240 render, 64–128 px
  textures, 15-bit colour, heavy fog plus near-darkness, 500–2,000
  triangles per character.
  [https://viblab-linayanses-projects.vercel.app/guides/ps1-horror-aesthetic]

### Darkwood (top-down, Unity)
- Minimum is a GeForce 8800 GT / Radeon HD 4850 with a Core 2 Duo and
  4 GB RAM; the game runs on integrated graphics.
  [https://gamepathguides.com/darkwood-settings-guide.html]
- Darkness is the mechanic: the player sees only a 45-degree arc and
  a vision cone; everything else is shrouded in darkness.
  [https://twinfinite.net/reviews/darkwood-review/]
- A stable, slightly lower frame rate feels better than a fast one
  that stutters, because enemy behaviour and player timing read off
  the same rhythm. [https://gamepathguides.com/darkwood-settings-guide.html]

### PS1 hardware budget (reference point, not a target)
- Realistic PS1 budget: ~180,000 textured, lit polygons per second,
  i.e. ~6,000 polygons at 30 fps / ~3,000 at 60 fps; playable
  characters typically took 300–900 polygons.
  [https://telegra.ph/Guide-for-authentic-PS1PSX-retro-game-look-05-31]
- Main characters were a few hundred to ~1,000 triangles; lighting
  was mostly baked into vertex colours, not computed per pixel.
  [https://imersastudios.com/blog/glossary/psx-graphics/]

## 2. Techniques usable in Rust + raylib and WebGL

### Draw-call reduction (highest impact)
- Every mesh is at least one draw call; every unique material adds
  another, even on the same geometry. Merge static geometry.
  [https://simplified.media/guides/webgl-threejs]
- Target under 200 draw calls/frame on desktop browsers and under 100
  on mobile; each WebGL draw call costs ~0.1–0.5 ms of CPU time.
  [https://abratabia.com/unity/unity-webgl-performance.php]
- A well-optimised WebGL scene should stay under 100 draw calls on
  desktop and under 50 on mobile.
  [https://rythmicai.com/blog/webgl-performance.html]
- Batching 500 identical cubes from 500 draw calls to 1 typically
  improves frame time from ~12 ms to under 2 ms on mid-range hardware
  (a benchmark reported in that guide, not measured in this repo).
  [https://rythmicai.com/blog/webgl-performance.html]
- In raylib, consecutive draws with one texture batch into a single
  draw call; every texture switch starts a new one. A test cited by
  the Rayzr docs measured 5,000 sprites over 4 textures ~11× slower
  than over one. [https://www.rayzr.app/docs/guides/atlas/]
- raylib is immediate-mode: you re-issue every draw every frame, and
  all culling/batching decisions are the game's responsibility.
  [https://repocritics.com/repos/github/raysan5/raylib/wiki]

### Texture atlases
- Pack many small images into one page (up to 2048×2048 in the Rayzr
  docs); sprites on one page group into one draw batch.
  [https://www.rayzr.app/docs/guides/atlas/]
- A single uncompressed 4096×4096 RGBA texture takes 64 MB of GPU
  memory. [https://simplified.media/guides/webgl-threejs]
- Use compressed textures (Basis/KTX2) and mipmaps; keep atlas pages
  ≤2048×2048 for mobile compatibility.
  [https://abratabia.com/unity/unity-webgl-performance.php]
- Grouping textures into a spritesheet/atlas is more performant
  because it helps batching draw calls.
  [https://docs.meatcorps.nl/raylibcs/textures/]

### LOD, culling, fog hiding
- LOD swaps higher/lower-polygon versions by on-screen size; low-poly
  assets typically need only LOD 0 plus a cull level.
  [https://canopy.procedural-worlds.com/tags/efficient/]
- Occlusion culling hides meshes obstructed by another mesh.
  [https://canopy.procedural-worlds.com/tags/efficient/]
- Keep a polygon guideline of ~100,000 vertices visible for mobile;
  hero props 500–2,000 triangles, background clutter 100–400.
  [https://canopy.procedural-worlds.com/tags/efficient/]
- For WebGL, use instancing for 100+ copies of the same mesh and
  geometry merging for static objects.
  [https://rythmicai.com/blog/webgl-performance.html]
- Fog hid the PS1 draw distance; today the same trick hides
  low-detail geometry — exponential fog with a short far plane.
  [https://viblab-linayanses-projects.vercel.app/guides/ps1-horror-aesthetic]

### Light-count limits
- Each shadow-casting light needs an extra render pass: two such
  lights mean the scene renders three times per frame.
  [https://simplified.media/guides/webgl-threejs]
- Use at most one directional shadow-casting light; supplement with
  ambient/hemisphere fill and bake static lighting into lightmaps.
  [https://simplified.media/guides/webgl-threejs]
- For WebGL, limit real-time lights to 1–2 per scene and shadow
  resolution to 512 or 1024, not 2048/4096.
  [https://abratabia.com/unity/unity-webgl-performance.php]
- Baked light costs zero runtime because illumination is stored in
  lightmap textures. [https://abratabia.com/unity/unity-webgl-performance.php]

### Resolution / fill rate
- Cap pixel ratio at 2 — retina displays at 3× hurt frame rate for
  no perceptible gain. [https://simplified.media/guides/webgl-threejs]
- Changing resolution helps when the bottleneck is fill rate (pixels
  rendered per frame). [https://canopy.procedural-worlds.com/tags/efficient/]
- Render the 3D scene at 320×240 into a render texture with point
  filtering, then upscale — the classic PS1 look and a large fill-rate
  saving. [https://dev.to/dregmill/get-the-ps1-horror-look-in-unity-in-10-minutes-2e73]

## 3. Keeping 30 fps while keeping the horror

- A consistent 60 fps usually feels better than an uncapped rate
  dropping through the 50s; if hardware cannot hold 60, a locked
  30 fps can still present coherently when frame pacing is even.
  [https://pcnmobile.com/the-best-graphics-and-audio-settings-for-a-modern-psychological-horror-game/]
- Silent Hill 2 (2024) lists Low/Medium at 1080p and a stable 30 fps
  as its minimum target — a floor for that hardware, not a universal
  rule. [https://pcnmobile.com/the-best-graphics-and-audio-settings-for-a-modern-psychological-horror-game/]
- Frame budget: 16.67 ms at 60 fps, 33.33 ms at 30 fps.
  [https://github.com/bilalamir97/hackathon02/blob/HEAD/.claude/skills/webgl-performance-optimizer/SKILL.md]
- Horror is 50% audio in one UE5 horror guide: layer a low drone
  (20–80 Hz), environmental ambience, and occasional random sounds.
  [https://www.easewwin.com/blog/horror-game-development-ue5]
- Build dread with a quiet drone/room-tone bed, save loud stingers
  for real payoffs, and cut ambience just before a scare — silence
  is a sound. [https://www.unlocksfx.com/guides/horror-sound-design]
- Put threats off-screen and let positional audio do the work;
  vary anything heard twice (footsteps, creaks, breathing).
  [https://www.unlocksfx.com/guides/horror-sound-design]
- Darkness is free atmosphere: exponential fog with a short far
  plane plus near-total darkness broken by a flashlight cone.
  [https://viblab-linayanses-projects.vercel.app/guides/ps1-horror-aesthetic]
- Low drone, distant static, reverbed footsteps sell low-poly
  visuals more than any shader.
  [https://viblab-linayanses-projects.vercel.app/guides/ps1-horror-aesthetic]

## 4. Recommended budget for this repo [SPECULATION — not measured]

- [SPECULATION] Aim for: ≤100 draw calls/frame on WebGL desktop,
  ≤50 on weak integrated graphics; one shadow light max (or none,
  baked only); 64–256 px textures, one atlas per map; 320×240 or
  480×360 internal render upscaled; fog far plane short enough that
  only the current room/corridor is drawn.
- [SPECULATION] Measure first in this repo before cutting: the
  guides above give budgets, but no draw-call, triangle, or frame-time
  numbers for `seven-map-horror/` or the Rust raylib game were
  verified in this research. Profile, then pick the cheapest win
  (usually draw calls, then texture memory, then lights).

## Sources (all URLs also cited inline above)

- https://frameadvance.net/games/silent-hill/ · https://pixelpress.news/en/story/silent-hill-and-the-fog-trick-that-defined-its-atmosphere · http://videocue.io/looks/resident-evil-1-ps1-prerendered-room · https://www.zerocade.in/guides/why-ps1-graphics-wobble-affine-textures-vertex-snapping-explained
- https://gameindustrylibrary.com/topics/survival-horror?page=5 · https://tellgamer.com/best-indie-games-pc/ · https://vgkami.com/can-your-pc-run-ps1-style-horror-games-requirements-length-and-accessibility-guide/ · https://viblab-linayanses-projects.vercel.app/guides/ps1-horror-aesthetic
- https://imersastudios.com/blog/glossary/psx-graphics/ · https://telegra.ph/Guide-for-authentic-PS1PSX-retro-game-look-05-31 · https://gamepathguides.com/darkwood-settings-guide.html · https://twinfinite.net/reviews/darkwood-review/
- https://simplified.media/guides/webgl-threejs · https://abratabia.com/unity/unity-webgl-performance.php · https://rythmicai.com/blog/webgl-performance.html · https://www.rayzr.app/docs/guides/atlas/
- https://repocritics.com/repos/github/raysan5/raylib/wiki · https://docs.meatcorps.nl/raylibcs/textures/ · https://canopy.procedural-worlds.com/tags/efficient/ · https://dev.to/dregmill/get-the-ps1-horror-look-in-unity-in-10-minutes-2e73
- https://pcnmobile.com/the-best-graphics-and-audio-settings-for-a-modern-psychological-horror-game/ · https://github.com/bilalamir97/hackathon02/blob/HEAD/.claude/skills/webgl-performance-optimizer/SKILL.md · https://www.easewwin.com/blog/horror-game-development-ue5 · https://www.unlocksfx.com/guides/horror-sound-design
