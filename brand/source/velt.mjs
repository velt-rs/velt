// Velt identity: the one source of geometry, colour and type. Everything in brand/ is built from here.
import { superellipse, circle, unite, subtract, intersect, exclude, bounds, font, oklch, hex2oklab, paper } from './geo.mjs';

// ---------------------------------------------------------------- colour (OKLab / OKLCH)
// One colour: the world. Everything else is ink, paper and the world seen through the pane.
export const OK = {
  blue: [0.6, 0.21, 262],        // Velt Blue, the world
  blueLight: [0.75, 0.135, 240], // the world's lit side (gradient start)
  blueDeep: [0.5, 0.24, 270],    // the world's far side (gradient end)
  lensDark: [0.84, 0.075, 257],  // the world seen through a white pane (on dark grounds)
  lensLight: [0.36, 0.14, 265],  // the world seen through an ink pane (on light grounds)
  tileTop: [0.25, 0.012, 268],
  tileBottom: [0.15, 0.008, 268],
};
export const COLOR = Object.fromEntries(Object.entries(OK).map(([k, v]) => [k, oklch(...v)]));
COLOR.ink = '#0b0b0d';
COLOR.paper = '#fafafb';
COLOR.paneLight = '#f6f6f8'; // the pane on dark grounds
/** An OKLab ramp as SVG stops: interpolated in OKLab, not in sRGB, so the light falls off evenly. */
export function okStops(from, to, n = 7) {
  const lab = (L, C, h) => [L, C * Math.cos((h * Math.PI) / 180), C * Math.sin((h * Math.PI) / 180)];
  const A = lab(...from), B = lab(...to), out = [];
  for (let i = 0; i < n; i++) {
    const t = i / (n - 1), L = A[0] + (B[0] - A[0]) * t, a = A[1] + (B[1] - A[1]) * t, b = A[2] + (B[2] - A[2]) * t;
    out.push([+t.toFixed(3), oklch(L, Math.hypot(a, b), (Math.atan2(b, a) * 180) / Math.PI)]);
  }
  return out;
}

// ---------------------------------------------------------------- the mark
// A world (circle, radius r) behind a pane (superellipse n = 5, half size a). r = a; the world's edge passes through
// the pane's centre, so the centres are r apart on the diagonal. The lens is where the world is seen through the pane.
export const N = 5;
export const SPAN = 2 + Math.SQRT1_2; // the mark is SPAN·a square
// The pane as eight cubic eighths of |x|^5 + |y|^5 = a^5, G2 at every joint: the first three control points of each
// eighth lie on the flat side, so the curvature is zero at the axes exactly like the true curve. Max radial error
// 0.14 % of a (0.3 px on the 1024 icon), 8 anchor points.
const SQ_T = 2 ** (-1 / N), SQ_H = 0.5575;
export function squircle(cx, cy, a) {
  const t = SQ_T * a, h = SQ_H * a, q = (2 * SQ_T - 1) * a;
  const eighths = [[[a, h], [a, q], [t, t]], [[q, a], [h, a], [0, a]]];
  const rot = ([x, y], k) => (k === 0 ? [x, y] : k === 1 ? [-y, x] : k === 2 ? [-x, -y] : [y, -x]);
  const P = ([x, y]) => `${+(cx + x).toFixed(3)} ${+(cy + y).toFixed(3)}`;
  let d = `M${P([a, 0])}`;
  for (let k = 0; k < 4; k++) for (const seg of eighths) d += `C${seg.map((p) => P(rot(p, k))).join(' ')}`;
  return d + 'Z';
}
/** The mark with its top left corner at (x, y), the pane's half size a. */
export function mark(a, x = 0, y = 0) {
  const r = a, s = a * Math.SQRT1_2;
  const wx = x + r, wy = y + r, px = x + r + s, py = y + r + s;
  const world = circle(wx, wy, r);
  const pane = squircle(px, py, a);
  return {
    world, pane,
    crescent: subtract(world, pane),   // the world outside the pane
    paneOnly: subtract(pane, world),   // the pane where nothing is behind it
    lens: intersect(world, pane),      // the world behind the pane
    // Draw order pane, lensDraw, crescent: every visible edge is drawn exactly once. lensDraw reaches 3 % past the
    // pane's edge, under the crescent, so the pane's antialiased edge never shows as a seam; the crescent on top
    // keeps the visible geometry exact at any size.
    lensDraw: intersect(world, squircle(px, py, a * 1.03)),
    xor: exclude(world, pane),         // one-colour mark: the lens knocked out
    union: unite(world, pane),
    box: { x, y, w: SPAN * a, h: SPAN * a },
    centers: { world: [wx, wy], pane: [px, py] },
  };
}

// ---------------------------------------------------------------- the wordmark
// Manrope 600 (SIL OFL), lowercase, outlined, hand spaced. The t's left arm is trimmed so "lt" breathes, the e's
// terminal is cut level. In the lockup the pane is exactly the x-height and the world reaches the l's ascender.
export const FACE = ['manrope', 600];
const GAP = { ve: 80, el: 172, lt: 148 };        // ink-to-ink gaps in font units (2000 upm): equal white area per pair (x-height band, depth capped at 160), then by eye
const T_ARM = 92;                                  // units cut from the t's left arm
export async function wordmark(size, x = 0, base = 0) {
  const ft = await font(...FACE), k = size / ft.unitsPerEm;
  const glyph = (c) => ft.charToGlyph(c);
  const outline = (c, gx) => {
    const cmds = glyph(c).getPath(0, 0, ft.unitsPerEm).commands;
    // font units, y up → drawn at gx along the baseline, y down
    const P = (X, Y) => `${+(x + (gx + X) * k).toFixed(2)} ${+(base + Y * k).toFixed(2)}`;
    return cmds.map((m) => m.type === 'Z' ? 'Z' : m.type === 'Q' ? `Q${P(m.x1, m.y1)} ${P(m.x, m.y)}` : m.type === 'C' ? `C${P(m.x1, m.y1)} ${P(m.x2, m.y2)} ${P(m.x, m.y)}` : `${m.type}${P(m.x, m.y)}`).join('');
  };
  const bb = (c) => glyph(c).getBoundingBox();
  // place glyphs ink-to-ink
  let pen = -bb('v').x1;
  const vx = pen; pen += bb('v').x2 + GAP.ve - bb('e').x1;
  const ex = pen; pen += bb('e').x2 + GAP.el - bb('l').x1;
  const lx = pen; pen += bb('l').x2 + GAP.lt - (bb('t').x1 + T_ARM);
  const tx = pen; const width = (tx + bb('t').x2) * k;
  let d = outline('v', vx) + outline('e', ex) + outline('l', lx) + outline('t', tx);
  // trim the t's left arm: cut away x < tx + 20 + T_ARM on the crossbar band
  const cut = (X0, Y0, X1, Y1) => `M${x + X0 * k} ${base - Y1 * k}H${x + X1 * k}V${base - Y0 * k}H${x + X0 * k}Z`;
  d = subtract(d, cut(tx + 20 - 5, 900, tx + 20 + T_ARM, 1095));
  // level the e's terminal: the slanted cut (890,339)→(1095,274) becomes level at y = 274
  d = subtract(d, cut(ex + 800, 274, ex + 1140, 470));
  return { d, right: x + width, width, xHeight: 1080 * k, ascender: 1470 * k, k };
}

// ---------------------------------------------------------------- the lockup
// The mark is as tall as the l: its top is the ascender, its bottom the baseline, so the pane is the x-height and the
// world rises to the ascender. Gap between mark and v: 0.42 x-height.
export const LOCKUP_GAP = 0.42;
export async function lockup(size, x = 0, base = 0) {
  const w0 = await wordmark(size, 0, 0), a = w0.ascender / SPAN;
  const M = mark(a, x, base - w0.ascender);
  const W = await wordmark(size, x + SPAN * a + w0.xHeight * LOCKUP_GAP, base);
  return { M, W, a, top: base - w0.ascender, right: W.right, height: w0.ascender };
}

// ---------------------------------------------------------------- the field (the brand surface)
/** Points of a superellipse with outward normals, for exact offsets (isolines) of the pane. */
function superellipsePoints(cx, cy, a, n, samples = 720) {
  const pts = [];
  for (let i = 0; i < samples; i++) {
    const t = (i / samples) * 2 * Math.PI, c = Math.cos(t), s = Math.sin(t);
    const x = a * Math.sign(c) * Math.abs(c) ** (2 / n), y = a * Math.sign(s) * Math.abs(s) ** (2 / n);
    // gradient of |x/a|^n + |y/a|^n is the outward normal
    const gx = Math.sign(x) * Math.abs(x / a) ** (n - 1), gy = Math.sign(y) * Math.abs(y / a) ** (n - 1), L = Math.hypot(gx, gy) || 1;
    pts.push([cx + x, cy + y, gx / L, gy / L]);
  }
  return pts;
}
function smoothPath(pts, tol = 0.3) {
  const p = new paper.Path({ segments: pts, closed: true }); p.simplify(tol); const d = p.pathData; p.remove(); return d;
}
/** The isoline of the mark's distance field at distance d (> 0): the world grown by d united with the pane grown by d. */
export function isoline(M, a, d) {
  const [wx, wy] = M.centers.world, [px, py] = M.centers.pane;
  const pane = smoothPath(superellipsePoints(px, py, a, N).map(([x, y, nx, ny]) => [x + nx * d, y + ny * d]), Math.max(0.2, a / 400));
  return unite(circle(wx, wy, a + d), pane);
}
