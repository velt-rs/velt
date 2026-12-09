// Velt-eigene Bauteile über lib.mjs. Das Squircle hier ist das, was Velts Renderer zeichnet
// (crates/velt-render/src/shaders/ui.wgsl, sd_box): ein abgerundetes Rechteck, dessen Ecken Viertel einer
// Superellipse mit n = 2 + 2 · smoothing sind (n = 4 bei voller Glättung).
import { createRequire } from 'node:module';
export * from './lib.mjs';

const require = createRequire(import.meta.url);
const paper = require('paper');

export const f = (n) => +(+n).toFixed(2);

// Eine Kubik je Viertel einer Superellipse |x|^n + |y|^n = 1; k legt die Kurvenmitte genau auf die Superellipse.
export const kFor = (n) => (8 * Math.pow(0.5, 1 / n) - 4) / 3; // n = 2 → 0,5523, n = 4 → 0,9091

/** Velt-Squircle: w × h bei (x, y), Eckradius R, Ecken als n-Superellipsen-Viertel; radii je Ecke [tl, tr, br, bl]. */
export function vsq(x, y, w, h, R, n = 4, radii) {
  const [tl, tr, br, bl] = (radii || [R, R, R, R]).map((r) => Math.min(r, w / 2, h / 2));
  const k = kFor(n);
  let d = `M${f(x + tl)} ${f(y)}`;
  d += `H${f(x + w - tr)}`;
  if (tr) d += `C${f(x + w - tr + tr * k)} ${f(y)} ${f(x + w)} ${f(y + tr - tr * k)} ${f(x + w)} ${f(y + tr)}`;
  d += `V${f(y + h - br)}`;
  if (br) d += `C${f(x + w)} ${f(y + h - br + br * k)} ${f(x + w - br + br * k)} ${f(y + h)} ${f(x + w - br)} ${f(y + h)}`;
  d += `H${f(x + bl)}`;
  if (bl) d += `C${f(x + bl - bl * k)} ${f(y + h)} ${f(x)} ${f(y + h - bl + bl * k)} ${f(x)} ${f(y + h - bl)}`;
  d += `V${f(y + tl)}`;
  if (tl) d += `C${f(x)} ${f(y + tl - tl * k)} ${f(x + tl - tl * k)} ${f(y)} ${f(x + tl)} ${f(y)}`;
  return d + 'Z';
}

/** Punkte entlang eines Pfads (zum Messen, z. B. für den Flächenschwerpunkt). */
export function samples(d, n = 400) {
  const it = new paper.CompoundPath(d), out = [];
  for (const c of it.children) { const L0 = c.length; for (let i = 0; i < n; i++) { const p = c.getPointAt((L0 * i) / n); out.push([p.x, p.y]); } }
  it.remove();
  return out;
}
