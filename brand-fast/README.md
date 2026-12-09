# Velt brand

![Velt](readme-header-light.svg)

## Concept

The mark is Velt's own squircle in motion. A 3:4 Velt squircle is drawn the way a rolling shutter catches a body under constant acceleration. The base is still at rest. Every row above it has already moved on by `0.8 · h · t²`, so the straight sides bend into parabolas and the top edge runs ahead. There are no speed lines and no arrow, because the shape itself is one frame of acceleration. The wordmark leans with it.

## Construction

| | |
|---|---|
| Body at rest | Velt squircle: superellipse corners, n = 4. Width 0.75 h. Corner radius h/4; the leading top corner is h/10 |
| Motion | every point moves `x' = x + 0.8 · h · t²`, where t is the height above the base in units of h |
| Result | 8 anchor points. The top and bottom stay straight and the sides are exact parabolas. Each corner is one cubic fitted to the swept corner, within 0.53 % of h |
| Proportion | the mark is 1.5 : 1 (width : height) |

Every file in this folder is generated. To rebuild them, run `node .auro-logo-fast/build.mjs` and `node .auro-logo-fast/board.mjs` from the repository root. The construction lives in `.auro-logo-fast/mark.mjs` and the parameters in `.auro-logo-fast/brand.mjs`.

## Wordmark and lockup

- **Wordmark:** "velt" in lowercase Archivo ExtraBold 800 (SIL Open Font License).
  - Slanted to an 11° oblique and converted to outlines, so no font is needed.
  - Pairs are spaced by eye: ve −65, el −25 and lt −45 units per em.
- **Lockup:**
  - The mark's flat top lines up with the top of the **l**, and its base sits on the baseline. The mark is therefore exactly as tall as the ascender.
  - The tip of the mark stops 0.12 x-height before the **v**.
  - The mark leans harder than the type: the body moves and the name follows.
- **Tagline** (OG image, README header): Archivo Medium 500, upright.

## Colours

| Name | Hex | OKLab (L a b) | OKLCH | Use |
|---|---|---|---|---|
| Velt Blue | `#3260fe` | 0.561 −0.017 −0.239 | 0.561 0.239 266.0 | mark on light; 4.75 : 1 on Paper |
| Blue Light | `#7a9eff` | 0.715 −0.007 −0.147 | 0.715 0.147 267.3 | mark on dark; 7.6 : 1 on Night |
| Tile top | `#3379ff` | 0.609 −0.031 −0.210 | 0.609 0.212 261.7 | app icon gradient, top |
| Tile bottom | `#3452f6` | 0.531 −0.008 −0.244 | 0.531 0.245 268.0 | app icon gradient, bottom |
| Ink | `#09090b` | 0.141 0.001 −0.004 | 0.141 0.004 285.8 | wordmark on light, text |
| Paper | `#fafafb` | 0.985 0.000 −0.001 | 0.985 0.001 286.4 | light background, wordmark on dark |
| Night | `#0b0b0e` | 0.151 0.002 −0.006 | 0.151 0.006 285.6 | dark background (OG image, dark header) |
| Mute | `#a1a1aa` | 0.712 0.004 −0.012 | 0.712 0.013 286.1 | secondary text on dark |
| Mute Light | `#52525b` | 0.442 0.004 −0.014 | 0.442 0.015 285.8 | secondary text on light |

The only gradient is on the app tile. It runs from Tile top to Tile bottom and stays within one hue. The mark itself is always flat.

## Clear space

Let **V** be the height of the mark, which is also the height of the **l** in the lockup.

- Keep **V/2** free on every side of the lockup and of the mark alone.
- Measure from the outermost point of the art, which on the right is the leading tip.
- The app icon brings its own margin; use it as supplied.

## Minimum sizes

| | Screen | Print |
|---|---|---|
| Mark | 16 px wide (favicon) | 6 mm wide |
| Lockup | 80 px wide (mark 20 px high) | 25 mm wide |
| App icon | 16 px. The `.icns` and `.ico` use a larger glyph at 32 px and below | n/a |

Below the lockup minimum, use the mark alone.

## Do

- Use the supplied files:
  - Velt Blue on light and Blue Light on dark.
  - White (`mark-mono-white.svg`) on the blue tile, on photos or on strong colour.
  - `mark-mono.svg` where only one ink is possible.
- Keep the mark running forward, left to right, with the base on the ground.
- Give it space. The mark is the motion, and it needs room to move into.
- Use `mark-animated.svg` for a hero. It plays once (squircle at rest, then launched by a spring) and shows the still mark to people who ask for reduced motion.

## Don't

- Don't add speed lines, trails, motion blur, glows or drop shadows. The shape already moves.
- Don't mirror, rotate, skew further or stretch the mark, and don't redraw its curve. The sides are parabolas, not arcs.
- Don't outline it, put it in a circle or box (the app tile is the only container), or fill it with gradients or images.
- Don't set "velt" in live type or in another face. Always use the outlined wordmark.
- Don't place Velt Blue on mid-tone or busy backgrounds. Below 4.5 : 1, switch to white or Ink.
- Don't rebuild the lockup by eye. Use `lockup-light.svg` or `lockup-dark.svg`.

## Files

| File | What |
|---|---|
| `mark.svg`, `mark-mono.svg`, `mark-mono-white.svg` | the mark in Velt Blue, Ink and white |
| `wordmark.svg` | "velt", outlined, Ink |
| `lockup-light.svg`, `lockup-dark.svg` | mark and wordmark for light and dark backgrounds (transparent) |
| `app-icon.svg`, `app-icon-1024.png`, `app-icon-512.png` | macOS (Big Sur and later) icon: continuous-curvature tile on the 1024 grid |
| `AppIcon.icns`, `app-icon.ico` | macOS icon set (16–1024) and Windows icon (16–256). Small sizes use the larger glyph |
| `favicon.svg`, `favicon.ico` | `favicon.svg` is the bare mark and switches to Blue Light in dark mode. `favicon.ico` (16, 32, 48) uses the blue app tile, because an `.ico` cannot switch colour and the tile reads on light and dark tabs |
| `apple-touch-icon.png`, `icon-192.png`, `icon-512.png` | full-bleed icons for iOS and the web manifest (inside the maskable safe zone) |
| `og-image.png` | 1200 × 630 social card |
| `readme-header-light.svg`, `readme-header-dark.svg` | 880 × 200 headers |
| `mark-animated.svg` | 1.6 s SMIL animation; respects `prefers-reduced-motion` and `prefers-color-scheme` |
| `board.png` | presentation board |
| `alternatives/` | the two runner-up directions and `compare.png` |

## Snippets

```html
<!-- README header that follows the GitHub theme -->
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="brand-fast/readme-header-dark.svg">
  <img alt="Velt: GPU-native desktop UI in pure Rust" src="brand-fast/readme-header-light.svg" width="880">
</picture>

<!-- favicons -->
<link rel="icon" href="/favicon.ico" sizes="48x48">
<link rel="icon" href="/favicon.svg" type="image/svg+xml">
<link rel="apple-touch-icon" href="/apple-touch-icon.png">
<meta property="og:image" content="/og-image.png">
```

The mark's silhouette was compared with about 3,000 known brand marks from Simple Icons. The closest match overlaps by 0.61, below the 0.65 point where two marks start to look alike. That is not legal clearance. Before launch, search the trademark registers for the mark and the name: EUIPO TMview, USPTO and WIPO Global Brand Database, in Nice classes 9 and 42.
