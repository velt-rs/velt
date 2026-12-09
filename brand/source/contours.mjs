// Contour lines of a distance field, as vector paths. The shapes are rendered to a mask, the exact Euclidean distance
// transform gives the field (Felzenszwalb & Huttenlocher), marching squares walks each level, paper smooths the lines.
// This is the brand surface: the same field Velt draws every pixel from, made visible.
import { render, paper } from './geo.mjs';

function edt1d(f, n, d, v, z) {
  let k = 0; v[0] = 0; z[0] = -Infinity; z[1] = Infinity;
  for (let q = 1; q < n; q++) {
    let s = ((f[q] + q * q) - (f[v[k]] + v[k] * v[k])) / (2 * q - 2 * v[k]);
    while (s <= z[k]) { k--; s = ((f[q] + q * q) - (f[v[k]] + v[k] * v[k])) / (2 * q - 2 * v[k]); }
    k++; v[k] = q; z[k] = s; z[k + 1] = Infinity;
  }
  k = 0;
  for (let q = 0; q < n; q++) { while (z[k + 1] < q) k++; d[q] = (q - v[k]) * (q - v[k]) + f[v[k]]; }
}
/** Distance (in pixels) from every pixel to the nearest inside pixel. */
function distance(inside, w, h) {
  const INF = 1e20, g = new Float64Array(w * h);
  for (let i = 0; i < w * h; i++) g[i] = inside[i] ? 0 : INF;
  const n = Math.max(w, h), f = new Float64Array(n), d = new Float64Array(n), v = new Int32Array(n), z = new Float64Array(n + 1);
  for (let x = 0; x < w; x++) { for (let y = 0; y < h; y++) f[y] = g[y * w + x]; edt1d(f, h, d, v, z); for (let y = 0; y < h; y++) g[y * w + x] = d[y]; }
  for (let y = 0; y < h; y++) { for (let x = 0; x < w; x++) f[x] = g[y * w + x]; edt1d(f, w, d, v, z); for (let x = 0; x < w; x++) g[y * w + x] = Math.sqrt(d[x]); }
  return g;
}
/**
 * Contours of the exterior distance field of `body` (SVG shapes, any fill) on a W × H canvas, at the given levels
 * (in canvas units). Returns [{ level, d }]. `scale` is the field's resolution in pixels per unit.
 */
export function contours(body, W, H, levels, { scale = 2, pad = 0, smooth = 0.6 } = {}) {
  const w = Math.round((W + 2 * pad) * scale), h = Math.round((H + 2 * pad) * scale);
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${-pad} ${-pad} ${W + 2 * pad} ${H + 2 * pad}" width="${w}" height="${h}">${body}</svg>`;
  const px = render(svg, w).pixels, inside = new Uint8Array(w * h);
  for (let i = 0; i < w * h; i++) inside[i] = px[i * 4 + 3] >= 128 ? 1 : 0;
  // the mask edge sits half a pixel outside the inside pixels' centres
  const D = distance(inside, w, h).map((v, i) => (inside[i] ? -0.5 : v - 0.5));
  const out = [];
  for (const level of levels) {
    const L = level * scale, segs = new Map(), at = (x, y) => D[y * w + x];
    // edges keyed by cell edge: horizontal edge (x,y)-(x+1,y) = 'h' + x + ',' + y, vertical = 'v' ...
    const P = (key, x0, y0, x1, y1) => { const a = at(x0, y0), b = at(x1, y1), t = (L - a) / (b - a); return { key, x: x0 + (x1 - x0) * t, y: y0 + (y1 - y0) * t }; };
    const lines = [];
    for (let y = 0; y < h - 1; y++) for (let x = 0; x < w - 1; x++) {
      const c = (at(x, y) > L ? 1 : 0) | (at(x + 1, y) > L ? 2 : 0) | (at(x + 1, y + 1) > L ? 4 : 0) | (at(x, y + 1) > L ? 8 : 0);
      if (c === 0 || c === 15) continue;
      const T = () => P(`h${x},${y}`, x, y, x + 1, y), R = () => P(`v${x + 1},${y}`, x + 1, y, x + 1, y + 1);
      const B = () => P(`h${x},${y + 1}`, x, y + 1, x + 1, y + 1), Lf = () => P(`v${x},${y}`, x, y, x, y + 1);
      const pairs = { 1: [[Lf, T]], 2: [[T, R]], 3: [[Lf, R]], 4: [[R, B]], 5: [[Lf, T], [R, B]], 6: [[T, B]], 7: [[Lf, B]],
        8: [[B, Lf]], 9: [[B, T]], 10: [[T, R], [B, Lf]], 11: [[B, R]], 12: [[R, Lf]], 13: [[R, T]], 14: [[T, Lf]] }[c];
      for (const [p, q] of pairs) lines.push([p(), q()]);
    }
    // stitch segments into polylines through their shared edge keys
    const ends = new Map();
    for (const s of lines) for (const e of s) { if (!ends.has(e.key)) ends.set(e.key, []); ends.get(e.key).push(s); }
    const used = new Set(), paths = [];
    for (const s of lines) {
      if (used.has(s)) continue;
      used.add(s);
      const chain = [s[0], s[1]];
      for (const dir of [1, 0]) {
        for (;;) {
          const tip = dir ? chain[chain.length - 1] : chain[0];
          const next = (ends.get(tip.key) || []).find((o) => !used.has(o));
          if (!next) break;
          used.add(next);
          const other = next[0].key === tip.key ? next[1] : next[0];
          if (dir) chain.push(other); else chain.unshift(other);
        }
      }
      if (chain.length < 4) continue;
      const closed = chain[0].key === chain[chain.length - 1].key;
      const pts = (closed ? chain.slice(0, -1) : chain).map((p) => [(p.x + 0.5) / scale - pad, (p.y + 0.5) / scale - pad]);
      const path = new paper.Path({ segments: pts, closed });
      path.simplify(smooth);
      paths.push(path.pathData.replace(/-?\d*\.\d+/g, (m) => String(+(+m).toFixed(1))));
      path.remove();
    }
    out.push({ level, d: paths.join('') });
  }
  return out;
}
