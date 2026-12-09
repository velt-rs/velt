# Brand sources

The single source of truth for every file in `brand/`.

| File | What it holds |
|---|---|
| `velt.mjs` | Geometry of the mark (circle + n = 5 squircle as 8 G2 cubics), colours in OKLCH, the hand-spaced Manrope wordmark, the lockup rule |
| `contours.mjs` | Contour lines of a distance field (EDT + marching squares) for the brand surface |
| `build.mjs` | Writes all files in `brand/`; with `--web` it also copies the web set to `website/assets/brand/` and `website/favicon.svg` |
| `alternatives.mjs` | The runner-up directions in `brand/alternatives/` |
| `board.mjs` | `brand/board.png` and `brand/alternatives/compare.png` (needs Dock icons extracted locally into `.auro-logo/dock/`) |
| `geo.mjs` | Thin layer over the auro-logo skill library |

```bash
node brand/source/build.mjs --web
node brand/source/alternatives.mjs
node brand/source/board.mjs
```

These need the auro-logo skill's scripts (`resvg-js`, `opentype.js`, `paper`) at `~/.claude/skills/auro-logo/scripts`, or wherever `AURO_LOGO` points. Manrope is fetched once from Fontsource (SIL OFL 1.1).
