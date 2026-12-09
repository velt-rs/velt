// Farben nachrechnen: OKLab/OKLCH ↔ sRGB-Hex (Matrizen von Björn Ottosson) und der WCAG-Kontrast zweier Farben.
// Daraus stammen die Werte der Farbtabelle in brand/README.md.
//   node brand/source/color.mjs "#3260fe" "#7a9eff"        OKLab und OKLCH
//   node brand/source/color.mjs oklch 0.561 0.239 266      OKLCH → Hex
//   node brand/source/color.mjs contrast "#3260fe" "#09090b"
import { fileURLToPath } from 'node:url';

const lin = (c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
const gam = (c) => (c <= 0.0031308 ? 12.92 * c : 1.055 * c ** (1 / 2.4) - 0.055);
const rgb = (hex) => { const n = parseInt(hex.replace('#', ''), 16); return [(n >> 16) & 255, (n >> 8) & 255, n & 255].map((v) => v / 255); };
export function hexToOklab(hex) {
  const [r, g, b] = rgb(hex).map(lin);
  const l = Math.cbrt(0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b);
  const m = Math.cbrt(0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b);
  const s = Math.cbrt(0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b);
  return [0.2104542553 * l + 0.793617785 * m - 0.0040720468 * s, 1.9779984951 * l - 2.428592205 * m + 0.4505937099 * s, 0.0259040371 * l + 0.7827717662 * m - 0.808675766 * s];
}
export function oklabToHex([L, a, b]) {
  const l = (L + 0.3963377774 * a + 0.2158037573 * b) ** 3, m = (L - 0.1055613458 * a - 0.0638541728 * b) ** 3, s = (L - 0.0894841775 * a - 1.291485548 * b) ** 3;
  const out = [4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s, -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s, -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s];
  const inGamut = out.every((c) => c >= -1e-4 && c <= 1 + 1e-4);
  return { hex: '#' + out.map((c) => Math.round(Math.min(1, Math.max(0, gam(Math.min(1, Math.max(0, c))))) * 255).toString(16).padStart(2, '0')).join(''), inGamut };
}
export const lchToLab = (L, C, h) => [L, C * Math.cos((h * Math.PI) / 180), C * Math.sin((h * Math.PI) / 180)];
export const labToLch = ([L, a, b]) => [L, Math.hypot(a, b), ((Math.atan2(b, a) * 180) / Math.PI + 360) % 360];
/** Relative Leuchtdichte nach WCAG 2. */
export const luminance = (hex) => { const [r, g, b] = rgb(hex).map(lin); return 0.2126 * r + 0.7152 * g + 0.0722 * b; };
/** Kontrastverhältnis nach WCAG 2 (1 bis 21). */
export const contrast = (a, b) => { const [x, y] = [luminance(a), luminance(b)].sort((p, q) => q - p); return (x + 0.05) / (y + 0.05); };
export const fmt = (hex) => { const lab = hexToOklab(hex), [L, C, h] = labToLch(lab); return `${hex}  oklab(${L.toFixed(3)} ${lab[1].toFixed(3)} ${lab[2].toFixed(3)})  oklch(${L.toFixed(3)} ${C.toFixed(3)} ${h.toFixed(1)})`; };

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const a = process.argv.slice(2);
  if (a[0] === 'oklch') { const r = oklabToHex(lchToLab(+a[1], +a[2], +a[3])); console.log(r.hex, r.inGamut ? '' : '(clipped)', '->', fmt(r.hex)); }
  else if (a[0] === 'contrast') console.log(`${a[1]} on ${a[2]}: ${contrast(a[1], a[2]).toFixed(2)} : 1`);
  else a.forEach((h) => console.log(fmt(h)));
}
