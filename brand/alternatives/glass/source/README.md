# Glass sources (archived)

The single source of truth for every file of the archived "Glass" direction in `brand/alternatives/glass/` and its
runner-ups `brand/alternatives/field/` and `brand/alternatives/continuum/`.

| File | What it holds |
|---|---|
| `velt.mjs` | Geometry of the mark (circle + n = 5 squircle as 8 G2 cubics), colours in OKLCH, the hand-spaced Manrope wordmark, the lockup rule |
| `contours.mjs` | Contour lines of a distance field (EDT + marching squares) for the brand surface |
| `build.mjs` | Writes all files in `brand/alternatives/glass/`. It never touches `website/`: the site uses the current brand |
| `alternatives.mjs` | The runner-up directions in `brand/alternatives/field/` and `brand/alternatives/continuum/` |
| `board.mjs` | `board.png` and `compare.png` in this folder (needs the PNGs from `build.mjs` and Dock icons extracted locally into `.auro-logo/dock/`) |
| `geo.mjs` | Thin layer over the shared drawing library `brand/source/lib.mjs` |

```bash
node brand/alternatives/glass/source/build.mjs
node brand/alternatives/glass/source/alternatives.mjs
node brand/alternatives/glass/source/board.mjs
```

They use the same pinned tools as the current brand (`brand/source/package.json`, installed by `npm ci` on the first
run). Manrope is not bundled; it is fetched once from Fontsource (SIL OFL 1.1) into `brand/source/node_modules/.cache/`.
The PNG exports are not committed.
