// Velt geometry: the shapes a distance field makes, built on the auro-logo lib.
// Every exterior isoline of a sharp form is the form grown by d with corners rounded to radius d (|∇d| = 1).
import { createRequire } from 'node:module';
// the auro-logo skill's scripts (resvg-js, opentype.js, paper); override with AURO_LOGO=/path/to/scripts
export const SK = process.env.AURO_LOGO || (process.env.HOME + '/.claude/skills/auro-logo/scripts');
const L = await import(SK + '/lib.mjs');
export const { rect, rrect, circle, poly, unite, subtract, intersect, exclude, move, fit, repeat, mirror, stripes, cells, sector, bounds, anchors, icon, render, dataUri, png, font, word, capHeight, xHeight, lockup, TILE, linear, radial, f } = L;
const require = createRequire(SK + '/lib.mjs');
export const paper = require('paper');

/** Exterior isoline region of an axis-aligned box (half sizes hx, hy) at distance d: the box grown by d, corners radius d. */
export const box = (cx, cy, hx, hy, d = 0) => rrect(cx - hx - d, cy - hy - d, 2 * (hx + d), 2 * (hy + d), [d, d, d, d]);
/** The band of the field of a box between distances d0 and d1 (an "onion" ring). d0 = 0 and the box is sharp. */
export const band = (cx, cy, hx, hy, d0, d1) => subtract(box(cx, cy, hx, hy, d1), box(cx, cy, hx, hy, d0));

/** A thick segment with round caps: every point within r of segment pq. */
export function capsule([px, py], [qx, qy], r) {
  const dx = qx - px, dy = qy - py, L = Math.hypot(dx, dy), nx = (-dy / L) * r, ny = (dx / L) * r;
  const body = poly([[px + nx, py + ny], [qx + nx, qy + ny], [qx - nx, qy - ny], [px - nx, py - ny]]);
  return unite(unite(body, circle(px, py, r)), circle(qx, qy, r));
}
/** Region within d of a closed polygon (the polygon plus a capsule on every edge): the exterior isoline of any sharp polygon. */
export function grow(pts, d) {
  let s = poly(pts);
  if (!d) return s;
  for (let i = 0; i < pts.length; i++) s = unite(s, capsule(pts[i], pts[(i + 1) % pts.length], d));
  return s;
}
/** Region within d of an open polyline. */
export function near(pts, d) {
  let s = capsule(pts[0], pts[1], d);
  for (let i = 1; i < pts.length - 1; i++) s = unite(s, capsule(pts[i], pts[i + 1], d));
  return s;
}

/** Superellipse |x/a|^n + |y/b|^n = 1 as smooth cubic Béziers (sampled, then fitted by paper.js). n = 2 circle, 4–5 squircle. */
export function superellipse(cx, cy, a, b, n = 4, { samples = 256, tol = 0.6 } = {}) {
  const pts = [];
  for (let i = 0; i < samples; i++) {
    const t = (i / samples) * 2 * Math.PI, c = Math.cos(t), s = Math.sin(t);
    pts.push([cx + a * Math.sign(c) * Math.abs(c) ** (2 / n), cy + b * Math.sign(s) * Math.abs(s) ** (2 / n)]);
  }
  const p = new paper.Path({ segments: pts, closed: true });
  p.simplify(tol);
  const d = p.pathData; p.remove();
  return d;
}

/** Number formatting for hand-written SVG. */
export const n2 = (x) => +x.toFixed(2);
export const svg = (vb, body, extra = '') => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${vb}"${extra}>${body}</svg>`;

/** OKLab / OKLCH to sRGB hex (Björn Ottosson's matrices). L 0–1, C ~0–0.37, h in degrees. */
export function oklab2hex(L, a, b) {
  const l_ = L + 0.3963377774 * a + 0.2158037573 * b, m_ = L - 0.1055613458 * a - 0.0638541728 * b, s_ = L - 0.0894841775 * a - 1.291485548 * b;
  const l = l_ ** 3, m = m_ ** 3, s = s_ ** 3;
  const lin = [4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s, -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s, -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s];
  const g = (x) => { x = Math.max(0, Math.min(1, x)); return x <= 0.0031308 ? 12.92 * x : 1.055 * x ** (1 / 2.4) - 0.055; };
  return '#' + lin.map((x) => Math.round(g(x) * 255).toString(16).padStart(2, '0')).join('');
}
export const oklch = (L, C, h) => oklab2hex(L, C * Math.cos((h * Math.PI) / 180), C * Math.sin((h * Math.PI) / 180));
/** sRGB hex to OKLab [L, a, b]. */
export function hex2oklab(hex) {
  const v = [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255).map((c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4));
  const l = Math.cbrt(0.4122214708 * v[0] + 0.5363325363 * v[1] + 0.0514459929 * v[2]), m = Math.cbrt(0.2119034982 * v[0] + 0.6806995451 * v[1] + 0.1073969566 * v[2]), s = Math.cbrt(0.0883024619 * v[0] + 0.2817188376 * v[1] + 0.6299787005 * v[2]);
  return [0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s, 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s, 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s];
}
