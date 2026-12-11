# B2 triplanar material preview v2 CORS correction

## Scope

This is a separate static GLB material-preview wrapper for the B2 parking scene. It does not edit the original B2 GLB, `first_person_demo.html`, or the v1 preview. It fetches the checked-in v1 preview, verifies the expected texture-loader source fragment, and applies `img.crossOrigin = 'anonymous'` before setting each texture image URL. If the source fragment changes, the wrapper stops with an explicit error rather than silently patching different code.

The v1 preview failed in a real browser at `texImage2D` because the image element was cross-origin data. The v2 wrapper addresses that observed preview-loading failure. It remains a technical preview, not a finished map or playable game.

## Files and inputs

- New wrapper: `b2_triplanar_preview_v2_cors.html`
- Preserved source: `b2_triplanar_preview_v1.html`
- Runtime dependencies: the checked-in B2 first-person source HTML and six Poly Haven CC0 1K texture files referenced by v1.
- The v1 renderer still supplies the existing geometry, triplanar material logic, controls, and preview lighting. No mesh, collision, or original map data changed.

## Run

From the repository root, run `python3 -m http.server 8000` and open `http://localhost:8000/seven-map-horror/maps/b2-parking/b2_triplanar_preview_v2_cors.html`. The page needs the sibling v1 preview, the B2 source HTML, and texture paths already present in the repository.

## Browser verification

Commit-pinned browser URL: https://raw.githack.com/IHWA964/HORROR-GAMES-1511/f42cb9484feeb973b71ba8834b0f4cb6b37ef9a4/seven-map-horror/maps/b2-parking/b2_triplanar_preview_v2_cors.html

A managed browser read observed WebGL 2.0, the ready state, 32 primitives / 32 draw calls, all 6/6 textures loaded, HTTP 200 for the source HTML and six texture requests, no JavaScript error, and WebGL error 0. A drag changed camera yaw from 0.76 to 1.11. The density slider changed from 1.00 to 1.90 tiles/m and the displayed value updated.

In the shown camera view, the structure appears dark gray and mostly planar with subtle tonal/faceted surface variation under subdued, fairly even preview lighting. A narrow projecting paved section and small muted yellow/aqua details are visible. This is only one preview view and does not establish full-map sightlines or final horror lighting.

## Not verified

No first-person gameplay, start flow, movement, interaction, player collision, prop snagging, full-map path clearance, mobile behavior, GPU performance, or FPS benchmark was tested. No build was required or run. The v2 wrapper is a renderer-loading fix for the static preview; it is not a production map implementation.