// Builds every file in brand/ from velt.mjs, and copies the web set to website/. node brand/source/build.mjs
// The geometry, colours and type live in velt.mjs; this file only places and exports them.
import { writeFileSync, mkdirSync, rmSync, copyFileSync, mkdtempSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { execFileSync } from 'node:child_process';
import { render, icon, TILE, linear, bounds, font, word, dataUri } from './geo.mjs';
import { mark, wordmark, lockup, squircle, COLOR, OK, okStops, SPAN } from './velt.mjs';
import { contours } from './contours.mjs';

const ROOT = new URL('../../', import.meta.url).pathname.replace(/\/$/, ''); // the repository
const OUT = join(ROOT, 'brand');
mkdirSync(OUT, { recursive: true });
const put = (name, data) => writeFileSync(join(OUT, name), data);
const n2 = (v) => +v.toFixed(2);
const svgDoc = (vb, body, size = '') => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${vb}"${size}>${body}</svg>`;
const png = (svg, w) => render(svg, w).png();

// ---------------------------------------------------------------- fills
// The pane takes the ink of its ground; the lens is the world seen through it.
export const ink = (dark) => (dark ? COLOR.paneLight : COLOR.ink);
export const lensOf = (dark) => (dark ? COLOR.lensDark : COLOR.lensLight);
// Drawn back to front: the whole pane, the lens (reaching under the crescent), the crescent of the world on top.
export const fills = (M, dark, world = COLOR.blue) =>
  `<path d="${M.pane}" fill="${ink(dark)}"/><path d="${M.lensDraw}" fill="${lensOf(dark)}"/><path d="${M.crescent}" fill="${world}"/>`;

// ---------------------------------------------------------------- the mark
const A = 100, M = mark(A), V = n2(SPAN * A), VB = `0 0 ${V} ${V}`;
put('mark.svg', svgDoc(VB, fills(M, false)));
put('mark-dark.svg', svgDoc(VB, fills(M, true)));
put('mark-mono.svg', svgDoc(VB, `<path d="${M.xor}" fill="#000000"/>`));
put('mark-mono-white.svg', svgDoc(VB, `<path d="${M.xor}" fill="#ffffff"/>`));

// ---------------------------------------------------------------- wordmark and lockups
{
  const W = await wordmark(200), b = bounds(W.d);
  put('wordmark.svg', svgDoc(`${n2(b.x)} ${n2(b.y)} ${n2(b.w)} ${n2(b.h)}`, `<path d="${W.d}" fill="${COLOR.ink}"/>`));
  put('wordmark-white.svg', svgDoc(`${n2(b.x)} ${n2(b.y)} ${n2(b.w)} ${n2(b.h)}`, `<path d="${W.d}" fill="#ffffff"/>`));
}
export async function lockupSvg(dark, size = 200) {
  const L = await lockup(size, 0, 0), wb = bounds(L.W.d);
  const y0 = L.top, y1 = Math.max(0, wb.y + wb.h);
  return svgDoc(`0 ${n2(y0)} ${n2(L.right)} ${n2(y1 - y0)}`, fills(L.M, dark) + `<path d="${L.W.d}" fill="${ink(dark)}"/>`);
}
put('lockup-light.svg', await lockupSvg(false));
put('lockup-dark.svg', await lockupSvg(true));

// ---------------------------------------------------------------- app icon (macOS tile on the 1024 canvas)
// The mark is 556 wide (0.54 of the canvas), its visual centre a touch above and left of the geometric one.
export const ICON = { size: 556, dx: -6, dy: -10 };
export function iconBody({ size = ICON.size, dx = ICON.dx, dy = ICON.dy } = {}) {
  const a = size / SPAN, x = 512 - size / 2 + dx, y = 512 - size / 2 + dy, I = mark(a, x, y);
  const [wx, wy] = I.centers.world;
  // the world lit from the top left, ramped in OKLab
  const defs = linear('w', n2(wx - a * 0.8), n2(wy - a * 0.8), n2(wx + a * 0.7), n2(wy + a * 0.7), okStops(OK.blueLight, OK.blueDeep));
  return { defs, body: `<path d="${I.pane}" fill="${COLOR.paneLight}"/><path d="${I.lensDraw}" fill="${COLOR.lensDark}"/><path d="${I.crescent}" fill="url(#w)"/>` };
}
const tileDefs = linear('t', 0, 100, 0, 924, [[0, COLOR.tileTop], [1, COLOR.tileBottom]]);
export function appIcon(opts = {}, tile = true) {
  const { defs, body } = iconBody(opts);
  return icon({ bg: 'url(#t)', defs: tileDefs + defs, body, tile });
}
const APP = appIcon();
// small sizes: the mark grows to 0.62 of the canvas so the lens stays a shape at 16 and 32 px
const APP_SMALL = appIcon({ size: 640, dx: -4, dy: -6 });
put('app-icon.svg', APP);
put('app-icon-small.svg', APP_SMALL);
put('app-icon-1024.png', png(APP, 1024));
put('app-icon-512.png', png(APP, 512));
const draw = (s) => png(s <= 32 ? APP_SMALL : APP, s);

// macOS .icns from an .iconset with every size
{
  const tmp = mkdtempSync(join(tmpdir(), 'velt-icns-')), set = join(tmp, 'AppIcon.iconset');
  mkdirSync(set);
  for (const s of [16, 32, 128, 256, 512]) {
    writeFileSync(join(set, `icon_${s}x${s}.png`), draw(s));
    writeFileSync(join(set, `icon_${s}x${s}@2x.png`), draw(s * 2));
  }
  execFileSync('iconutil', ['-c', 'icns', set, '-o', join(OUT, 'AppIcon.icns')]);
  rmSync(tmp, { recursive: true, force: true });
}

// Windows .ico: the same tile with less margin (Windows icons fill their frame), 16 to 256
function ico(entries) {
  const head = Buffer.alloc(6 + 16 * entries.length);
  head.writeUInt16LE(1, 2); head.writeUInt16LE(entries.length, 4);
  let offset = head.length;
  entries.forEach(({ size, png }, i) => {
    const o = 6 + 16 * i;
    head[o] = head[o + 1] = size >= 256 ? 0 : size;
    head.writeUInt16LE(1, o + 4); head.writeUInt16LE(32, o + 6);
    head.writeUInt32LE(png.length, o + 8); head.writeUInt32LE(offset, o + 12);
    offset += png.length;
  });
  return Buffer.concat([head, ...entries.map((e) => e.png)]);
}
const crop = (svg) => svg.replace('viewBox="0 0 1024 1024"', 'viewBox="80 80 864 864"');
put('app-icon.ico', ico([256, 128, 64, 48, 32, 24, 16].map((s) => ({ size: s, png: png(crop(s <= 32 ? APP_SMALL : APP), s) }))));

// ---------------------------------------------------------------- web icons
// favicon.svg: the bare mark, its pane follows the browser's colour scheme.
const FAV = svgDoc(VB, `<style>.p{fill:${COLOR.ink}}.l{fill:${COLOR.lensLight}}@media (prefers-color-scheme:dark){.p{fill:${COLOR.paneLight}}.l{fill:${COLOR.lensDark}}}</style>` +
  `<path class="p" d="${M.pane}"/><path class="l" d="${M.lensDraw}"/><path d="${M.crescent}" fill="${COLOR.blue}"/>`);
put('favicon.svg', FAV);
// for renders of the favicon in either scheme (resvg does not read media queries)
export const favicon = (dark) => svgDoc(VB, fills(M, dark));
// favicon.ico: a dark squircle tile edge to edge, so it holds on light and dark tab bars alike
export function faviconTile({ size = 0.7 } = {}) {
  const s = 1024 * size, a = s / SPAN, I = mark(a, 512 - s / 2 - 4, 512 - s / 2 - 6);
  return svgDoc('0 0 1024 1024', `<defs>${linear('t', 0, 0, 0, 1024, [[0, COLOR.tileTop], [1, COLOR.tileBottom]])}</defs><path d="${squircle(512, 512, 512)}" fill="url(#t)"/>` + fills(I, true));
}
const FAV_TILE = faviconTile();
put('favicon-tile.svg', FAV_TILE);
put('favicon.ico', ico([48, 32, 16].map((s) => ({ size: s, png: png(FAV_TILE, s) }))));
// apple-touch-icon and web app icons: full bleed (the system cuts the corners), the mark inside the round safe zone
const FULL = appIcon({}, false);
put('apple-touch-icon.png', png(FULL, 180));
put('icon-192.png', png(FULL, 192));
put('icon-512.png', png(FULL, 512));

// ---------------------------------------------------------------- the field: the brand surface
// Contour lines of the lockup's distance field: the same field Velt draws every pixel from, made visible. Close to the
// shapes the lines follow every letter; farther out they merge into one calm outline, with sharp creases where two
// shapes are equally near. The tagline sits in the field like a label on a map: the lines stop short of it.
export const TAGLINE = 'GPU-native desktop UI in pure Rust';
export async function banner({ W, H, size, tag, gapTag, step, count, op, stroke, dark, radius = 0, lift = 0 }) {
  const probe = await lockup(size, 0, 0);
  const tf = await font('manrope', 500), tw = word(tf, TAGLINE, tag, 0, 0, 0).right;
  // the lockup and the tagline as one block, centred; the block's top is the mark's top, its bottom the tagline's baseline
  const block = probe.height + gapTag, top = (H - block) / 2 - lift;
  const L = await lockup(size, (W - probe.right) / 2, top + probe.height);
  const T = word(tf, TAGLINE, tag, (W - tw) / 2, top + block, 0);
  const levels = Array.from({ length: count }, (_, i) => (i + 1) * step);
  const C = contours(`<path d="${L.M.union}"/><path d="${L.W.d}"/>`, W, H, levels, { scale: 3, pad: 40 });
  const bg = dark ? '#09090b' : '#fafafb', line = dark ? COLOR.blueLight : COLOR.blue, sub = dark ? '#8b8b94' : '#6b6b74';
  const knock = `<path d="${T.d}" fill="#000" stroke="#000" stroke-width="${n2(tag * 1.1)}" stroke-linejoin="round"/>`;
  let body = `<defs>${radius ? `<clipPath id="c"><rect width="${W}" height="${H}" rx="${radius}"/></clipPath>` : ''}<mask id="k" maskUnits="userSpaceOnUse" x="0" y="0" width="${W}" height="${H}"><rect width="${W}" height="${H}" fill="#fff"/>${knock}</mask></defs>`;
  body += `<g${radius ? ' clip-path="url(#c)"' : ''}><rect width="${W}" height="${H}" fill="${bg}"/><g mask="url(#k)" fill="none" stroke="${line}" stroke-width="${stroke}">`;
  C.forEach(({ d }, i) => { body += `<path d="${d}" stroke-opacity="${+(op * (1 - i / count) ** 1.6).toFixed(3)}"/>`; });
  body += `</g></g>` + fills(L.M, dark) + `<path d="${L.W.d}" fill="${ink(dark)}"/><path d="${T.d}" fill="${sub}"/>`;
  return svgDoc(`0 0 ${W} ${H}`, body, ` width="${W}" height="${H}"`);
}
// og-image: 1200 × 630 on a calm dark ground
{
  const og = await banner({ W: 1200, H: 630, size: 168, tag: 32, gapTag: 92, step: 19, count: 15, op: 0.3, stroke: 1.5, dark: true, lift: 6 });
  put('og-image.png', png(og, 1200));
}
// README headers: 880 × 200, for GitHub's light and dark themes
export const header = (dark) => banner({ W: 880, H: 200, size: 84, tag: 16, gapTag: 46, step: 11, count: 12, op: 0.32, stroke: 1, dark, radius: 16 });
put('readme-header-light.svg', await header(false));
put('readme-header-dark.svg', await header(true));

// ---------------------------------------------------------------- website copies
if (process.argv.includes('--web')) {
  const web = join(ROOT, 'website', 'assets', 'brand');
  mkdirSync(web, { recursive: true });
  for (const f of ['favicon.svg', 'favicon.ico', 'apple-touch-icon.png', 'icon-192.png', 'icon-512.png', 'og-image.png', 'mark.svg', 'lockup-light.svg', 'lockup-dark.svg']) copyFileSync(join(OUT, f), join(web, f));
  copyFileSync(join(OUT, 'favicon.svg'), join(ROOT, 'website', 'favicon.svg'));
  console.log('web copies written');
}
console.log('brand built');
