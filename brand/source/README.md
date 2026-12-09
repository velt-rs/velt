# Brand sources

The single source of truth for every file in `brand/` and for the brand copies in `website/`. Run from the repository
root:

```sh
node brand/source/build.mjs
```

| File | What it holds |
|---|---|
| `mark.mjs` | The construction: a 3:4 Velt squircle (superellipse n = 4) swept by `x' = x + A · h · t²`, as 8 anchors with exact parabolic sides |
| `brand.mjs` | The brand values: palette, mark parameters, the spaced and slanted Archivo wordmark, the lockup rule, app icon and favicon layouts |
| `build.mjs` | Writes every file in `brand/`, copies the web set to `website/assets/brand/` and `website/favicon.svg`, then runs `board.mjs` and `alternatives.mjs` |
| `board.mjs` | `brand/board.png`; the Dock row draws real app marks from Simple Icons (CC0) for scale only |
| `alternatives.mjs` | The runner-ups `brand/alternatives/frame/` and `strobe/`, and `brand/alternatives/compare.png` |
| `color.mjs` | OKLab/OKLCH ↔ hex and WCAG contrast, the source of the numbers in `brand/README.md` |
| `lib.mjs` | Shared drawing library: macOS tile, gradients, text as outlines, boolean path operations, rasterising, PNG |
| `geo.mjs` | Velt-squircle helpers on top of `lib.mjs` |
| `fonts/` | Archivo 500, 600 and 800 as WOFF, with its licence (`OFL.txt`, SIL Open Font License 1.1) |
| `package.json`, `package-lock.json` | The pinned tools: `@resvg/resvg-js` 2.6.2, `opentype.js` 2.0.0, `paper` 0.17.0, `simple-icons` 16.36.0 |

- Node 18 or later. The first run installs the tools with `npm ci` (exact versions from the lock file) into
  `node_modules/`, which is git-ignored. After that the build is offline.
- The `.icns` is made by `iconutil`, so a full build needs macOS.
- The output is deterministic. Rebuilding an unchanged source leaves `git status` clean; a change shows up as exactly
  the files it affects.
- `board.mjs` and `alternatives.mjs` also run on their own (`node brand/source/board.mjs`).
- The archived Glass direction has its own sources in `brand/alternatives/glass/source/`; they share `lib.mjs` and the
  tools installed here.
