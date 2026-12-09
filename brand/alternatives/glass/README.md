# Glass (archived direction)

> [!NOTE]
> This was Velt's first logo direction. It is kept here for reference only. The brand is the fast logo in
> [`brand/`](../../README.md); use those files everywhere. Field and Continuum, the runner-ups of this direction,
> are in `../field/` and `../continuum/`.

![Velt](readme-header-light.svg)

## Concept

A world behind a pane of glass. The circle is the *Welt*; the squircle in front of it is Velt's own continuous-curvature pane, and where they overlap you see the world through frosted glass, just like Velt's glass panes over content. The mark is built like Velt draws: two signed-distance primitives and one boolean. The world's radius equals the pane's half size, and the world's edge passes exactly through the pane's centre.

The brand surface is the same idea at a larger scale: contour lines of the lockup's distance field (`og-image.png`, README headers). Close to the shapes they follow every letter. Farther out they merge into one calm outline, with sharp creases where two shapes are equally near.

## Files

| File | Use |
|---|---|
| `mark.svg` | Mark for light grounds (ink pane) |
| `mark-dark.svg` | Mark for dark grounds (white pane) |
| `mark-mono.svg`, `mark-mono-white.svg` | One colour; the lens is cut out. For print, embossing, single-colour UI |
| `wordmark.svg`, `wordmark-white.svg` | The name alone |
| `lockup-light.svg`, `lockup-dark.svg` | Mark and name, for light and dark grounds |
| `app-icon.svg`, `app-icon-small.svg` | macOS tile on the 1024 grid; the small version (larger mark) is used at 32 px and below |
| `AppIcon.icns`, `app-icon.ico` | App icon exports (icns 16–1024 incl. @2x, ico 16–256) |
| `favicon.svg` | Bare mark that follows `prefers-color-scheme` |
| `favicon.ico`, `favicon-tile.svg` | Dark tile version for legacy browsers, 16/32/48 |
| `readme-header-light.svg`, `readme-header-dark.svg` | 880 × 200 README banners |

The PNG exports (`app-icon-1024.png`, `app-icon-512.png`, `apple-touch-icon.png`, `icon-192.png`, `icon-512.png`, the 1200 × 630 `og-image.png`), the identity `board.png` and `compare.png` (Glass, Field and Continuum side by side) are not committed. `source/build.mjs` and `source/board.mjs` rebuild them into this folder.

## Colour

One colour, the world. Everything else is ink, paper, and the world seen through the pane.

| Name | Hex | OKLab (L a b) | OKLCH | Role |
|---|---|---|---|---|
| Velt Blue | `#3376fb` | 0.600 −0.029 −0.208 | 0.60 0.21 262 | The world |
| Lens on dark | `#accdfc` | 0.841 −0.017 −0.073 | 0.84 0.075 257 | The world through a white pane |
| Lens on light | `#173485` | 0.359 −0.012 −0.140 | 0.36 0.14 265 | The world through an ink pane |
| Ink | `#0b0b0d` | 0.151 0.001 −0.004 | 0.15 0.004 286 | Pane and text on light grounds |
| Paper | `#fafafb` | 0.985 0.000 −0.001 | 0.985 0.001 286 | Light ground |
| Pane on dark | `#f6f6f8` | 0.974 0.001 −0.003 | 0.974 0.003 286 | Pane and text on dark grounds |
| World, lit | `#50b8fa` | 0.749 −0.067 −0.117 | 0.75 0.135 240 | App icon gradient start |
| World, far | `#3646e8` | 0.499 0.000 −0.240 | 0.50 0.24 270 | App icon gradient end |
| Tile | `#1f2228` → `#0a0b0f` | 0.251 −0.001 −0.012 → 0.150 0.001 −0.009 | 0.25 0.012 268 → 0.15 0.008 268 | App icon ground |

The app icon's world is a ramp interpolated in OKLab, not sRGB, so the light falls off evenly. The flat marks have no gradient. The lens is always the lens colour of its ground: on dark, light glass; on light, dark glass.

## Construction

- Pane: superellipse |x|⁵ + |y|⁵ = a⁵, as eight G2-continuous cubic segments (max. error 0.14 % of a).
- World: circle of radius r = a. Its centre sits r from the pane's centre on the 45° diagonal, up-left, so its edge runs through the pane's centre.
- The mark is a square of (2 + √½)·a. Layer order: pane, lens, then the visible part of the world on top.
- Wordmark: Manrope SemiBold (SIL OFL 1.1), lowercase, outlined. The *t*'s left arm is shortened, the *e*'s terminal is cut level, and the pairs are hand spaced (ve 80, el 172, lt 148 units of 2000) for equal white area.
- Lockup: the mark is exactly as tall as the *l* and sits on the baseline, so the pane is the x-height and the world rises to the ascender. The gap between mark and *v* is 0.42 x-height.

## Clear space

- Lockup: one x-height (= the pane's height) of free space on every side.
- Mark alone: half the pane (= the world's radius, 37 % of the mark's size) on every side.

## Minimum sizes

| Asset | Screen | Print |
|---|---|---|
| Mark | 16 px (`favicon.svg` is drawn for it) | 5 mm |
| Lockup | 80 px wide (mark about 22 px tall); below that, use the mark alone | 20 mm wide |
| App icon | Exports include a small version for 16–32 px | — |

## Do

- Use `mark.svg` / `lockup-light.svg` on light grounds and the `-dark` files on dark grounds.
- Use the one-colour mark when there is only one ink. The lens becomes a cut-out, never a tint.
- Keep the world Velt Blue. Use the contour-line field as the surface: thin lines, low contrast, and lines that stop short of text.
- Use the exported files. Rebuild them with `node brand/alternatives/glass/source/build.mjs`, never by hand.

## Don't

- Don't recolour the world, add a gradient to the flat mark, or fake the lens with opacity.
- Don't add outlines, glows, blurs, shadows or highlights.
- Don't rotate or mirror. The world is always top-left and behind; the pane always bottom-right and in front.
- Don't change the overlap or the proportions, and don't pull the shapes apart.
- Don't put the mark in a box. The only container is the app icon tile.
- Don't retype the name in another face or with the font's default spacing.
- Don't place the white-pane mark on light grounds or the ink-pane mark on dark ones.

## Notes

- The lookalike check against about 3000 known marks puts the one-colour mark at 0.73 at most (Mintlify), and the shapes are unrelated. That is not legal clearance. Run a trademark search (EUIPO, USPTO, DPMA, classes 9 and 42) before the launch.
- Sources are in `source/` (see `source/README.md`): `velt.mjs` holds the geometry, colour and type; `build.mjs` writes this folder; `alternatives.mjs` builds the runner-ups; `board.mjs` makes the boards. They share the drawing library and the pinned tools of `brand/source/`. Working notes and every sketch round are in `.auro-logo/` (not committed).
