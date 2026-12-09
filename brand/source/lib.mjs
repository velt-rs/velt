// Gemeinsame Zeichen-Bibliothek: Geometrie, die macOS-Kachel, Text als Konturen, Boolesche Operationen, Rastern.
// Übernommen aus den Werkzeugen des auro-logo-Skills. Geändert gegenüber dem Original (alles andere unverändert,
// darum englische Kommentare darunter):
//   - Abhängigkeiten kommen aus package.json/package-lock.json dieses Ordners (`npm ci` beim ersten Lauf),
//   - Schriften liegen in fonts/ (Archivo, SIL OFL 1.1); was dort fehlt, wird einmal von Fontsource in
//     node_modules/.cache/fonts geladen,
//   - kein Cache im Home-Verzeichnis.
import { readFileSync, writeFileSync, mkdirSync, existsSync } from 'node:fs';
import { createRequire } from 'node:module';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { execFileSync } from 'node:child_process';

export const HERE = dirname(fileURLToPath(import.meta.url));
/** Mitgelieferte Schriften (`<familie>-<gewicht>.woff`). */
export const FONTS = join(HERE, 'fonts');
/** Abhängigkeiten aus package.json. */
export const MODULES = join(HERE, 'node_modules');

// Fehlt eine Abhängigkeit, einmal `npm ci` (genau die Versionen aus package-lock.json).
export function need() {
  const deps = Object.keys(JSON.parse(readFileSync(join(HERE, 'package.json'), 'utf8')).dependencies);
  const missing = deps.filter((d) => !existsSync(join(MODULES, d, 'package.json')));
  if (!missing.length) return;
  console.error(`brand: installiere einmalig die Werkzeuge (npm ci: ${missing.join(', ')}) …`);
  execFileSync('npm', ['ci', '--no-audit', '--no-fund', '--silent'], { cwd: HERE, stdio: 'inherit' });
}
need();
const require = createRequire(import.meta.url);
const { Resvg } = require('@resvg/resvg-js');
const opentype = require('opentype.js');
const paper = require('paper');
paper.setup(new paper.Size(1024, 1024));

// ---------- numbers and paths
export const f = (n) => +n.toFixed(2);
export const poly = (pts) => 'M' + pts.map((p) => f(p[0]) + ' ' + f(p[1])).join('L') + 'Z';

// The macOS app tile on the 1024 canvas: 824 wide, a superellipse of n = 5 meets Apple's corner to about a pixel.
export const TILE = (() => {
  const a = [];
  for (let i = 0; i < 360; i++) {
    const t = (i / 360) * 2 * Math.PI, c = Math.cos(t), s = Math.sin(t);
    a.push([512 + 412 * Math.sign(c) * Math.abs(c) ** 0.4, 512 + 412 * Math.sign(s) * Math.abs(s) ** 0.4]);
  }
  return poly(a);
})();

const stops = (s) => s.map(([o, c, a]) => `<stop offset="${o}" stop-color="${c}"${a !== undefined ? ` stop-opacity="${a}"` : ''}/>`).join('');
export const linear = (id, x1, y1, x2, y2, s) => `<linearGradient id="${id}" gradientUnits="userSpaceOnUse" x1="${x1}" y1="${y1}" x2="${x2}" y2="${y2}">${stops(s)}</linearGradient>`;
export const radial = (id, cx, cy, r, s) => `<radialGradient id="${id}" gradientUnits="userSpaceOnUse" cx="${cx}" cy="${cy}" r="${r}">${stops(s)}</radialGradient>`;

/** An app icon on the 1024 canvas. `tile: false` gives the full square for systems that mask it themselves (iOS, Icon Composer, Android). */
export function icon({ bg, body, defs = '', tile = true }) {
  const shape = tile ? TILE : 'M0 0H1024V1024H0Z';
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024"><defs><clipPath id="tile"><path d="${shape}"/></clipPath>${defs}</defs><g clip-path="url(#tile)"><path d="${shape}" fill="${bg}"/>${body}</g></svg>`;
}

// ---------- booleans that keep curves
const item = (d) => new paper.CompoundPath(d);
const op = (name) => (a, b) => { const r = item(a)[name](item(b)); const d = r.pathData; r.remove(); return d; };
export const unite = op('unite'), subtract = op('subtract'), intersect = op('intersect'), exclude = op('exclude');

// ---------- construction: build a mark from a system, not by freehand
// Primitives. Every one returns path data on the 1024 canvas unless you pass other numbers.
export const rect = (x, y, w, h) => `M${f(x)} ${f(y)}H${f(x + w)}V${f(y + h)}H${f(x)}Z`;
export const circle = (cx, cy, r) => `M${f(cx - r)} ${f(cy)}A${f(r)} ${f(r)} 0 1 0 ${f(cx + r)} ${f(cy)}A${f(r)} ${f(r)} 0 1 0 ${f(cx - r)} ${f(cy)}Z`;
/** A rectangle with its own radius per corner [top left, top right, bottom right, bottom left]: one rounded corner gives a block letter its voice. */
export function rrect(x, y, w, h, [tl = 0, tr = 0, br = 0, bl = 0] = []) {
  const A = (r, X, Y) => (r ? `A${f(r)} ${f(r)} 0 0 1 ${f(X)} ${f(Y)}` : `L${f(X)} ${f(Y)}`);
  return `M${f(x + tl)} ${f(y)}H${f(x + w - tr)}${A(tr, x + w, y + tr)}V${f(y + h - br)}${A(br, x + w - br, y + h)}H${f(x + bl)}${A(bl, x, y + h - bl)}V${f(y + tl)}${A(tl, x + tl, y)}Z`;
}
const pt = (cx, cy, r, a) => [cx + r * Math.cos((a * Math.PI) / 180), cy + r * Math.sin((a * Math.PI) / 180)];
/** A ring sector from angle a0 to a1 (degrees, 0 = right, clockwise), between radius r0 (0 = a pie slice) and r1. Blades, apertures, crescents. */
export function sector(cx, cy, r0, r1, a0, a1) {
  const big = Math.abs(a1 - a0) % 360 > 180 ? 1 : 0, [x1, y1] = pt(cx, cy, r1, a0), [x2, y2] = pt(cx, cy, r1, a1);
  if (!r0) return `M${f(cx)} ${f(cy)}L${f(x1)} ${f(y1)}A${f(r1)} ${f(r1)} 0 ${big} 1 ${f(x2)} ${f(y2)}Z`;
  const [x3, y3] = pt(cx, cy, r0, a1), [x4, y4] = pt(cx, cy, r0, a0);
  return `M${f(x1)} ${f(y1)}A${f(r1)} ${f(r1)} 0 ${big} 1 ${f(x2)} ${f(y2)}L${f(x3)} ${f(y3)}A${f(r0)} ${f(r0)} 0 ${big} 0 ${f(x4)} ${f(y4)}Z`;
}

/** Extent of a path: { x, y, w, h, cx, cy }. */
export function bounds(d) { const it = item(d), b = it.bounds; it.remove(); return { x: b.x, y: b.y, w: b.width, h: b.height, cx: b.center.x, cy: b.center.y }; }

/** Move, turn, scale, slant or flip a path. `at` is the pivot (default the canvas centre). skew in degrees leans it like italics. */
export function move(d, { x = 0, y = 0, rotate = 0, scale = 1, skew = 0, flip, at = [512, 512] } = {}) {
  const it = item(d), c = new paper.Point(at[0], at[1]);
  if (flip === 'x') it.scale(-1, 1, c);
  if (flip === 'y') it.scale(1, -1, c);
  if (skew) it.skew(new paper.Point(-skew, 0), c);
  if (scale !== 1) Array.isArray(scale) ? it.scale(scale[0], scale[1], c) : it.scale(scale, c);
  if (rotate) it.rotate(rotate, c);
  if (x || y) it.translate(new paper.Point(x, y));
  const out = it.pathData; it.remove(); return out;
}

/** Scale a path so its longer side is `size` and centre it on `at`: the last step before icon(). Mark size in an app icon: 0.45–0.6 of 1024. */
export function fit(d, size = 520, at = [512, 512]) {
  const b = bounds(d), k = size / Math.max(b.w, b.h);
  return move(move(d, { scale: k, at: [b.cx, b.cy] }), { x: at[0] - b.cx, y: at[1] - b.cy });
}

/** n copies turned around `at` and united: one module, rotational symmetry (petals, blades, arrows, a pinwheel). */
export function repeat(d, n, { at = [512, 512], offset = 0, join = true } = {}) {
  const copies = Array.from({ length: n }, (_, i) => move(d, { rotate: offset + (360 / n) * i, at }));
  return join ? copies.reduce((a, b) => unite(a, b)) : copies.join('');
}

/** The path and its mirror image, united: bilateral symmetry from one drawn half. */
export const mirror = (d, axis = 'x', at = [512, 512]) => unite(d, move(d, { flip: axis, at }));

/**
 * Cut a shape into n parallel bands (an inline-stripe letter, a striped shield). angle 0 = horizontal stripes,
 * gap = space between bands as a share of one band. Each band must stay ≥ 1 px at 16 px or needs a small version.
 */
export function stripes(d, n, { angle = 0, gap = 0.4 } = {}) {
  const b = bounds(d), at = [b.cx, b.cy], flat = bounds(move(d, { rotate: -angle, at }));
  const unit = flat.h / (n + (n - 1) * gap);
  let bands = '';
  for (let i = 0; i < n; i++) bands += rect(flat.x - 10, flat.y + i * unit * (1 + gap), flat.w + 20, unit);
  return intersect(d, move(bands, { rotate: angle, at }));
}

/**
 * A shape from a grid, drawn as text: one character per cell of `unit` size. Block monograms (J, K, R, Z) in a few lines.
 *   # full cell   . or space empty   ● circle
 *   ╭ ╮ ╰ ╯ cell with that corner rounded to a quarter circle of radius unit
 *   ◢ ◣ ◤ ◥ half cell, the triangle the character shows
 * Centred on the canvas unless x, y (top left) are given.
 */
export function cells(rows, unit = 100, { x, y } = {}) {
  const cols = Math.max(...rows.map((r) => [...r].length));
  const X = x ?? 512 - (cols * unit) / 2, Y = y ?? 512 - (rows.length * unit) / 2, u = unit;
  const parts = [];
  rows.forEach((row, j) => [...row].forEach((c, i) => {
    const a = X + i * u, b = Y + j * u, A = (x2, y2) => `A${u} ${u} 0 0 1 ${f(x2)} ${f(y2)}`;
    const p = {
      '#': rect(a, b, u, u), '●': circle(a + u / 2, b + u / 2, u / 2),
      '╭': `M${f(a + u)} ${f(b + u)}L${f(a)} ${f(b + u)}${A(a + u, b)}Z`,
      '╮': `M${f(a)} ${f(b + u)}L${f(a)} ${f(b)}${A(a + u, b + u)}Z`,
      '╯': `M${f(a)} ${f(b)}L${f(a + u)} ${f(b)}${A(a, b + u)}Z`,
      '╰': `M${f(a + u)} ${f(b)}L${f(a + u)} ${f(b + u)}${A(a, b)}Z`,
      '◢': poly([[a + u, b], [a + u, b + u], [a, b + u]]), '◣': poly([[a, b], [a, b + u], [a + u, b + u]]),
      '◤': poly([[a, b], [a + u, b], [a, b + u]]), '◥': poly([[a, b], [a + u, b], [a + u, b + u]]),
    }[c];
    if (p) parts.push(p);
  }));
  if (!parts.length) throw new Error('cells(): no filled cells');
  return parts.reduce((s, p) => unite(s, p));
}

/** Anchor points in a path: fewer is cleaner. Reference marks of a studio level sit around 8–40 per part. */
export function anchors(d) { const it = item(d), n = (it.children || [it]).reduce((s, c) => s + (c.segments ? c.segments.length : 0), 0); it.remove(); return n; }

// ---------- text as outlines
const fonts = new Map();
/**
 * Eine Schrift als opentype.js-Font: ein Dateipfad, sonst `fonts/<familie>-<gewicht>.woff` (mitgeliefert), sonst einmal
 * von Fontsource nach node_modules/.cache/fonts geladen (nur für Schriften, die hier nicht liegen).
 */
export async function font(family, weight = 400) {
  const key = `${family}-${weight}`;
  if (fonts.has(key)) return fonts.get(key);
  let file = existsSync(family) ? family : join(FONTS, `${key}.woff`);
  if (!existsSync(file)) {
    file = join(MODULES, '.cache', 'fonts', `${key}.woff`);
    if (!existsSync(file)) {
      const url = `https://cdn.jsdelivr.net/npm/@fontsource/${family}/files/${family}-latin-${weight}-normal.woff`;
      const res = await fetch(url);
      if (!res.ok) throw new Error(`Font ${family} ${weight} not found on Fontsource (${res.status}). Check the name at fontsource.org.`);
      mkdirSync(dirname(file), { recursive: true });
      writeFileSync(file, Buffer.from(await res.arrayBuffer()));
    }
  }
  const buf = readFileSync(file);
  const ft = opentype.parse(buf.buffer.slice(buf.byteOffset, buf.byteOffset + buf.length));
  fonts.set(key, ft);
  return ft;
}

// opentype.js toPathData can print NaN for some numbers, so the path is written here.
const pathData = (cmds) => cmds.map((c) => (c.type === 'Z' ? 'Z' : c.type + (c.type === 'C' ? [c.x1, c.y1, c.x2, c.y2, c.x, c.y] : c.type === 'Q' ? [c.x1, c.y1, c.x, c.y] : [c.x, c.y]).map(f).join(' '))).join('');

/** A word as one path. `track` is in em, kerning from the font is kept. Returns { d, right }. */
export function word(ft, text, size, x = 0, base = 0, track = 0) {
  const sc = size / ft.unitsPerEm, gl = [...text].map((c) => ft.charToGlyph(c));
  let d = '', px = x;
  gl.forEach((g, i) => {
    d += pathData(g.getPath(px, base, size).commands);
    px += g.advanceWidth * sc + (gl[i + 1] ? ft.getKerningValue(g, gl[i + 1]) * sc + track * size : 0);
  });
  if (d.includes('NaN')) throw new Error(`The outline of "${text}" has NaN in it`);
  return { d, right: px };
}
export const capHeight = (ft, size) => (ft.tables.os2.sCapHeight / ft.unitsPerEm) * size;
export const xHeight = (ft, size) => (ft.tables.os2.sxHeight / ft.unitsPerEm) * size;

/**
 * Mark left, name right, the mark centred on the cap height. `box` is the mark's own extent in its coordinates,
 * `k` its height in cap heights, `gap` the space in em.
 */
export function lockup(mark, box, ft, text, { size = 200, track = -0.015, k = 1.5, gap = 0.28, ink = '#000', defs = '' } = {}) {
  const cap = capHeight(ft, size), mh = cap * k, sc = mh / box.h, mw = box.w * sc;
  const base = Math.max(mh / 2 + cap / 2, cap * 1.16), my = base - cap / 2 - mh / 2;
  const t = word(ft, text, size, mw + gap * size, base, track);
  const w = f(t.right), h = f(Math.max(my + mh, base + size * 0.04));
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${w} ${h}">${defs ? `<defs>${defs}</defs>` : ''}<g transform="translate(${f(-box.x * sc)} ${f(my - box.y * sc)}) scale(${+sc.toFixed(5)})">${mark}</g><path d="${t.d}" fill="${ink}"/></svg>`;
}

// ---------- rendering
/** RGBA pixels of an SVG at a width; transparent unless `background` is given. */
export function render(svg, width, background) {
  const r = new Resvg(svg, { fitTo: { mode: 'width', value: Math.round(width) }, background, font: { loadSystemFonts: svg.includes('<text') } }).render();
  return { width: r.width, height: r.height, pixels: r.pixels, png: () => r.asPng() };
}
export const dataUri = (png) => `data:image/png;base64,${Buffer.from(png).toString('base64')}`;

// ---------- pixels
import { deflateSync } from 'node:zlib';
const CRC = new Int32Array(256).map((_, n) => { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; return c; });
const crc = (buf) => { let c = -1; for (const b of buf) c = CRC[(c ^ b) & 255] ^ (c >>> 8); return (c ^ -1) >>> 0; };
const chunk = (type, data) => { const len = Buffer.alloc(4), body = Buffer.concat([Buffer.from(type), data]), sum = Buffer.alloc(4); len.writeUInt32BE(data.length); sum.writeUInt32BE(crc(body)); return Buffer.concat([len, body, sum]); };
/** RGBA pixels as a PNG, for masks drawn here rather than by resvg. */
export function png(width, height, rgba) {
  const head = Buffer.alloc(13); head.writeUInt32BE(width, 0); head.writeUInt32BE(height, 4); head.set([8, 6, 0, 0, 0], 8);
  const rows = Buffer.alloc((width * 4 + 1) * height);
  for (let y = 0; y < height; y++) rows.set(rgba.subarray(y * width * 4, (y + 1) * width * 4), y * (width * 4 + 1) + 1);
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', head), chunk('IDAT', deflateSync(rows)), chunk('IEND', Buffer.alloc(0))]);
}

/** Connected parts of a mask (8 neighbours), smaller than `min` pixels ignored. Returns sizes and the label map. */
export function parts(mask, w, h, min = 1) {
  const label = new Int32Array(w * h), sizes = [], stack = [];
  let n = 0;
  for (let i = 0; i < w * h; i++) {
    if (!mask[i] || label[i]) continue;
    n++; let size = 0; stack.push(i); label[i] = n;
    while (stack.length) {
      const p = stack.pop(), x = p % w, y = (p - x) / w; size++;
      for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) {
        const X = x + dx, Y = y + dy, q = Y * w + X;
        if (X >= 0 && Y >= 0 && X < w && Y < h && mask[q] && !label[q]) { label[q] = n; stack.push(q); }
      }
    }
    sizes.push(size);
  }
  return { count: sizes.filter((s) => s >= min).length, sizes, label };
}

/** Distance of every mask pixel to the nearest pixel outside it (chamfer 3-4, divided back to pixels). */
export function inside(mask, w, h) {
  const d = new Float32Array(w * h).map((_, i) => (mask[i] ? 1e9 : 0));
  const at = (x, y) => (x < 0 || y < 0 || x >= w || y >= h ? 0 : d[y * w + x]);
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) { const i = y * w + x; if (d[i]) d[i] = Math.min(d[i], at(x - 1, y) + 3, at(x, y - 1) + 3, at(x - 1, y - 1) + 4, at(x + 1, y - 1) + 4); }
  for (let y = h - 1; y >= 0; y--) for (let x = w - 1; x >= 0; x--) { const i = y * w + x; if (d[i]) d[i] = Math.min(d[i], at(x + 1, y) + 3, at(x, y + 1) + 3, at(x + 1, y + 1) + 4, at(x - 1, y + 1) + 4); }
  return d.map((v) => v / 3);
}

const lin = (c) => { c /= 255; return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4; };
export const luminance = (r, g, b) => 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b);
export const contrast = (a, b) => (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
