// Velt-Marke: Farben, Parameter und die Bausteine (Marke, Wortmarke, Lockup, App-Icon, Favicon).
// build.mjs, board.mjs und alternatives.mjs bauen alles daraus.
import * as G from './geo.mjs';
import { velt } from './mark.mjs';

export const C = {
  blue: '#3260fe', // oklch(0.561 0.239 266) Velt Blue: die Marke auf hellem Grund, die App-Kachel
  blueLight: '#7a9eff', // oklch(0.715 0.147 267) die Marke auf dunklem Grund
  blueTop: '#3379ff', // oklch(0.609 0.212 262) Verlauf der Kachel, oben
  blueBottom: '#3452f6', // oklch(0.531 0.245 268) Verlauf der Kachel, unten
  // oklch(0.500 0.239 266) Velt Blue dunkler, nur für Text auf hellem Grund (Website: --brand-text-light). Velt Blue
  // selbst hat dort 4,95 : 1 auf Weiß, fällt aber auf hellen Flächen und der 14-%-Tönung unter 4,5 : 1.
  blueText: '#234be8',
  ink: '#09090b', // zinc-950, die Textfarbe des Projekts
  paper: '#fafafb', // der helle Grund des Projekts
  night: '#0b0b0e', // ruhiger dunkler Grund für OG-Bild und dunklen Header
  mute: '#a1a1aa', // zinc-400, Nebentext auf dunklem Grund
  muteLight: '#52525b', // zinc-600, Nebentext auf hellem Grund
};
// Ein Velt-Squircle 3:4 (Ecken h/4, die führende Ecke h/10); seine Oberkante läuft 0,8 h voraus.
export const MARK = { ratio: 0.75, A: 0.8, R: 0.25, lead: 0.4 };
let theMark;
/** Die Marke normiert: Höhe 1000, die unverschobene Box von (0, 0) bis (ratio · 1000, 1000), Unterkante bei y = 1000. */
export function mark(p = MARK) {
  if (p === MARK && theMark) return theMark;
  const m = velt({ h: 1000, at: [0, 0], ...p }), out = { d: m.d, b: G.bounds(m.d) };
  if (p === MARK) theMark = out;
  return out;
}
export const shear = (d, f) => d.replace(/(-?\d+\.?\d*) (-?\d+\.?\d*)/g, (s, xs, ys) => `${G.f(+xs + f(-ys))} ${G.f(+ys)}`);

// Wortmarke: Archivo ExtraBold (OFL), klein, 11° schräg gestellt, Paare optisch ausgeglichen (Abstände gemessen auf
// halber x-Höhe).
export const WORD = { family: 'archivo', weight: 800, slant: 11, sweep: 0.0, pairs: { ve: -0.065, el: -0.025, lt: -0.045 } };
/** „velt“ als Konturen in `size` (em), Grundlinie y = 0, Start x = 0. Gibt { d, w, xh, asc } (asc = Oberkante des l). */
export async function wordmark(size = 1000, o = WORD) {
  const ft = await G.font(o.family, o.weight), sc = size / ft.unitsPerEm, text = 'velt';
  let x = 0, d = '';
  const gl = [...text].map((c) => ft.charToGlyph(c));
  gl.forEach((g, i) => {
    d += G.word(ft, text[i], size, x, 0, 0).d;
    x += g.advanceWidth * sc + (gl[i + 1] ? (o.pairs[text[i] + text[i + 1]] || 0) * size : 0);
  });
  const xh = (ft.tables.os2.sxHeight / ft.unitsPerEm) * size, asc = (gl[2].getBoundingBox().y2 / ft.unitsPerEm) * size;
  const t = Math.tan((o.slant * Math.PI) / 180);
  const out = shear(d, (h) => h * t + o.sweep * asc * Math.pow(Math.max(0, h) / asc, 2));
  return { d: out, xh, asc, b: G.bounds(out) };
}
/**
 * Lockup: die flache Unterkante der Marke auf der Grundlinie, die flache Oberkante auf der Oberkante des l; gap in
 * x-Höhen. Gibt { body, w, h } in einem System, in dem die Grundlinie bei y = asc liegt (Oberkante der Zeichnung bei 0).
 */
export async function lockup({ size = 200, gap = 0.12, markFill = C.blue, inkFill = C.ink, pad = 0, markParams = MARK } = {}) {
  const w = await wordmark(size), m = mark(markParams), mh = w.asc, sc = mh / 1000;
  const mw = m.b.w * sc, x0 = pad - m.b.x * sc, wx = pad + mw + gap * w.xh - w.b.x;
  const body = `<g transform="translate(${G.f(x0)} ${G.f(pad + mh)}) scale(${+sc.toFixed(6)})"><path d="${m.d}" fill="${markFill}" transform="translate(0 -1000)"/></g>` +
    `<path d="${w.d}" fill="${inkFill}" transform="translate(${G.f(wx)} ${G.f(pad + mh)})"/>`;
  const W = wx + w.b.x + w.b.w + pad, H = pad * 2 + mh + Math.max(0, w.b.y + w.b.h);
  return { body, w: W, h: H, baseline: pad + mh, word: w, markW: mw };
}
export const svgDoc = (body, w, h, extra = '') => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${G.f(w)} ${G.f(h)}" width="${G.f(w)}" height="${G.f(h)}"${extra}>${body}</svg>`;
/** lockup-light.svg / lockup-dark.svg: Velt Blue und Ink auf hellem, Blue Light und Paper auf dunklem Grund. */
export async function lockupSvg(dark) {
  const L = await lockup({ size: 200, markFill: dark ? C.blueLight : C.blue, inkFill: dark ? C.paper : C.ink });
  return svgDoc(L.body, L.w, L.h);
}

// ---------- App-Icon: die weiße Marke auf der blauen Kachel (der einzige Behälter, den die Marke bekommt)
/** Optischer Mittelpunkt: Flächenschwerpunkt der Marke (über ein abgetastetes Polygon). */
export function centroid(d) {
  const p = G.samples(d, 1200); let a = 0, cx = 0, cy = 0;
  for (let i = 0; i < p.length; i++) { const [x0, y0] = p[i], [x1, y1] = p[(i + 1) % p.length], c = x0 * y1 - x1 * y0; a += c; cx += (x0 + x1) * c; cy += (y0 + y1) * c; }
  return [cx / (3 * a), cy / (3 * a)];
}
/** Die Marke für eine Icon-Fläche: Breite `size`, ihre Mitte bei (cx, cy). */
export function placed(size, cx = 512, cy = 512) {
  const M = mark(), sc = size / M.b.w, [gx, gy] = centroid(M.d);
  // Mitte zwischen Box-Mitte und Schwerpunkt (der reine Schwerpunkt zieht die breite Spitze zu weit nach rechts)
  const ox = (gx + (M.b.x + M.b.w / 2)) / 2, oy = (gy + (M.b.y + M.b.h / 2)) / 2;
  return G.move(G.move(M.d, { scale: sc, at: [ox, oy] }), { x: cx - ox, y: cy - oy });
}
const tileGrad = G.linear('vg', 512, 100, 512, 924, [[0, C.blueTop], [1, C.blueBottom]]);
const tileIcon = (size, { tile = true, cy = 506 } = {}) => G.icon({ bg: 'url(#vg)', defs: tileGrad, tile, body: `<path d="${placed(size, 512, cy)}" fill="#ffffff"/>` });
let icons;
/**
 * Die App-Icons auf dem 1024er-Raster: `app` (macOS-Kachel), `small` (größere Marke, für 32 px und kleiner) und
 * `full` (randlos, für Systeme, die selbst maskieren: iOS, Web-Manifest).
 */
export function appIcons() {
  icons ??= { app: tileIcon(600), small: tileIcon(720, { cy: 508 }), full: tileIcon(620, { tile: false }) };
  return icons;
}

// ---------- Favicon: die nackte Marke in einem Quadrat, auf dunklen Tabs heller
/** `svg` folgt `prefers-color-scheme`; `plain` ist dieselbe Marke fest in Velt Blue (resvg liest keine Media-Queries). */
export function favicon() {
  const M = mark(), b = M.b, side = b.w * 1.0, x = b.x, y = b.y + b.h / 2 - side / 2;
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${G.f(x)} ${G.f(y)} ${G.f(side)} ${G.f(side)}"><style>path{fill:${C.blue}}@media (prefers-color-scheme:dark){path{fill:${C.blueLight}}}</style><path d="${M.d}"/></svg>`;
  const plain = svg.replace(/<style>.*<\/style>/, '').replace('<path d=', `<path fill="${C.blue}" d=`);
  return { svg, plain };
}
