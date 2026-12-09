// The two runner-up directions, drawn to the same standard as the chosen one: mark (light, dark, mono), lockups,
// app icon. node brand/alternatives/glass/source/alternatives.mjs → brand/alternatives/<name>/ (field, continuum)
import { writeFileSync, mkdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { render, icon, linear, bounds, unite, subtract, rrect, circle, oklch } from './geo.mjs';
import { wordmark, squircle, COLOR } from './velt.mjs';

const ROOT = new URL('../../../../', import.meta.url).pathname.replace(/\/$/, ''), OUT = join(ROOT, 'brand', 'alternatives');
const n2 = (v) => +v.toFixed(2);
const U = (...ds) => ds.filter(Boolean).reduce((a, b) => unite(a, b));
const svgDoc = (vb, body) => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${vb}">${body}</svg>`;
// a box with half size h grown by d: the exterior isoline of a sharp square, corner radius = d
const box = (cx, cy, h, d = 0) => rrect(cx - h - d, cy - h - d, 2 * (h + d), 2 * (h + d), [d, d, d, d]);

// ---------------------------------------------------------------- Field: radius = distance
// A sharp square and two bands of its own distance field. Every band keeps the square's straight length; only its
// corners round, with a radius equal to the distance. Parts: core, band 58–118, band 178–238 (core half size 104).
function fieldParts(s, x, y, small = false) {
  // s = the mark's side; geometry in units of a 684 box. Small (32 px and below): one band, bolder, same outer size.
  const k = s / 684, cx = x + s / 2, cy = y + s / 2, h = (small ? 130 : 104) * k;
  const band = (d0, d1) => subtract(box(cx, cy, h, d1 * k), box(cx, cy, h, d0 * k));
  return small ? { core: box(cx, cy, h), inner: band(100, 212), outer: '' } : { core: box(cx, cy, h), inner: band(58, 118), outer: band(178, 238) };
}
const FIELD = {
  light: { core: COLOR.ink, inner: oklch(0.55, 0.22, 264), outer: oklch(0.76, 0.12, 252) },
  dark: { core: COLOR.paneLight, inner: oklch(0.72, 0.15, 250), outer: oklch(0.52, 0.2, 266) },
};
const fieldFill = (P, c) => (P.outer ? `<path d="${P.outer}" fill="${c.outer}"/>` : '') + `<path d="${P.inner}" fill="${c.inner}"/><path d="${P.core}" fill="${c.core}"/>`;
const fieldMono = (P, ink) => `<path d="${U(P.core, P.inner, P.outer)}" fill="${ink}"/>`;

// ---------------------------------------------------------------- Continuum: Feld → Velt → Welt
// Three shapes of one size step down the diagonal: the square (field), the squircle (Velt), the circle (world). Each
// sits in front of the last, cut back by its own isoline (gap 26 of a 150 half size).
function continuumParts(s, x, y, small = false) {
  // small (32 px and below): the gaps double so the three shapes stay apart
  const a0 = 150, st = 128, g = small ? 52 : 26, span = 2 * a0 + 2 * st, k = s / span, a = a0 * k;
  const c0 = x + a, c1 = c0 + st * k, c2 = c1 + st * k;
  const sq = (d = 0) => box(c0, c0 - x + y, a, d);
  const sqc = (d = 0) => squircle(c1, c1 - x + y, a + d);
  const ci = (d = 0) => circle(c2, c2 - x + y, a + d);
  return { square: subtract(sq(), U(sqc(g * k), ci(g * k))), squircle: subtract(sqc(), ci(g * k)), circle: ci() };
}
const CONT = {
  light: { square: oklch(0.8, 0.008, 265), squircle: COLOR.blue, circle: COLOR.ink },
  dark: { square: oklch(0.42, 0.012, 265), squircle: COLOR.blue, circle: COLOR.paneLight },
};
const contFill = (P, c) => `<path d="${P.square}" fill="${c.square}"/><path d="${P.squircle}" fill="${c.squircle}"/><path d="${P.circle}" fill="${c.circle}"/>`;
const contMono = (P, ink) => `<path d="${U(P.square, P.squircle, P.circle)}" fill="${ink}"/>`;

const DIRS = {
  field: { parts: fieldParts, fill: fieldFill, mono: fieldMono, colors: FIELD, title: 'Field', line: 'radius = distance: a sharp square and two bands of its own distance field' },
  continuum: { parts: continuumParts, fill: contFill, mono: contMono, colors: CONT, title: 'Continuum', line: 'Feld › Velt › Welt: square, squircle, circle stepping down the diagonal' },
};

// the lockup rule of the chosen direction: mark as tall as the l, sitting on the baseline, gap 0.42 x-height
async function lockupSvg(D, dark, size = 200) {
  const w0 = await wordmark(size, 0, 0), s = w0.ascender, P = D.parts(s, 0, -s);
  const W = await wordmark(size, s + w0.xHeight * 0.42, 0), wb = bounds(W.d);
  const ink = dark ? COLOR.paneLight : COLOR.ink;
  return svgDoc(`0 ${n2(-s)} ${n2(W.right)} ${n2(Math.max(0, wb.y + wb.h) + s)}`, D.fill(P, dark ? D.colors.dark : D.colors.light) + `<path d="${W.d}" fill="${ink}"/>`);
}
function appIcon(D, size = 560, small = false) {
  const P = D.parts(size, 512 - size / 2, 512 - size / 2 - 6, small);
  return icon({ bg: 'url(#t)', defs: linear('t', 0, 100, 0, 924, [[0, COLOR.tileTop], [1, COLOR.tileBottom]]), body: D.fill(P, D.colors.dark) });
}

const built = {};
for (const [name, D] of Object.entries(DIRS)) {
  const dir = join(OUT, name);
  mkdirSync(dir, { recursive: true });
  const P = D.parts(300, 0, 0), VB = '0 0 300 300';
  const files = {
    'mark.svg': svgDoc(VB, D.fill(P, D.colors.light)),
    'mark-dark.svg': svgDoc(VB, D.fill(P, D.colors.dark)),
    'mark-mono.svg': svgDoc(VB, D.mono(P, '#000000')),
    'lockup-light.svg': await lockupSvg(D, false),
    'lockup-dark.svg': await lockupSvg(D, true),
    'app-icon.svg': appIcon(D, name === 'field' ? 548 : 580),
    'app-icon-small.svg': appIcon(D, name === 'field' ? 600 : 620, true),
  };
  for (const [f, s] of Object.entries(files)) writeFileSync(join(dir, f), s);
  writeFileSync(join(dir, 'app-icon-1024.png'), render(files['app-icon.svg'], 1024).png());
  built[name] = files;
}
console.log('alternatives built');
