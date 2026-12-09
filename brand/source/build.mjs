// Baut jede Datei in brand/ aus der Konstruktion (mark.mjs) und den Markenwerten (brand.mjs), kopiert den Web-Satz
// nach website/ und zeichnet zum Schluss board.png und die Alternativen (board.mjs, alternatives.mjs).
//   node brand/source/build.mjs
// Beim ersten Lauf installiert lib.mjs die gepinnten Werkzeuge (npm ci). Das .icns braucht macOS (iconutil).
import { writeFileSync, mkdirSync, rmSync, mkdtempSync, copyFileSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { fileURLToPath } from 'node:url';
import { execFileSync } from 'node:child_process';
import * as G from './geo.mjs';
import { C, MARK, mark, wordmark, lockup, lockupSvg, svgDoc, appIcons, favicon } from './brand.mjs';
import { velt } from './mark.mjs';

export const ROOT = fileURLToPath(new URL('../../', import.meta.url)); // das Repository
export const OUT = join(ROOT, 'brand');
const put = (name, data) => { writeFileSync(join(OUT, name), data); console.log('  brand/' + name); };
const f = G.f;
const png = (svg, s) => Buffer.from(G.render(svg, s).png());

/** Windows-.ico aus PNG-Einträgen. */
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
  return Buffer.concat([head, ...entries.map((e) => Buffer.from(e.png))]);
}

// ---------- Animation: das Squircle in Ruhe, dann von einer Feder losgeschickt. Die Oberkante beschleunigt voraus
// (A: 0 → 0,8 mit einem Überschwinger), die führende Ecke wird enger (lead: 1 → 0,4). Jedes Bild hat denselben
// Pfadaufbau, darum interpoliert SMIL Punkt für Punkt.
export const spring = (t, { hz = 1.55, zeta = 0.5 } = {}) => {
  if (t <= 0) return 0;
  const w = 2 * Math.PI * hz, wd = w * Math.sqrt(1 - zeta * zeta);
  return 1 - Math.exp(-zeta * w * t) * (Math.cos(wd * t) + ((zeta * w) / wd) * Math.sin(wd * t));
};
export function animFrames({ hold = 0.3, run = 1.3, fps = 40 } = {}) {
  const T = hold + run, n = Math.round(T * fps), frames = [];
  for (let i = 0; i <= n; i++) {
    const t = (i / n) * T, s = i === n ? 1 : spring(t - hold);
    frames.push({ t: t / T, d: velt({ h: 1000, at: [0, 0], ...MARK, A: MARK.A * s, lead: 1 + (MARK.lead - 1) * s }).d });
  }
  return { frames, T };
}

// ---------- Slogan als Konturen: Archivo Medium, aufrecht (der Name lehnt sich nach vorn, der Satz steht)
const TAGLINE = 'GPU-native desktop UI in pure Rust';
async function tagline(size, track = 0.004) {
  const ft = await G.font('archivo', 500), t = G.word(ft, TAGLINE, size, 0, 0, track);
  return { d: t.d, b: G.bounds(t.d), cap: G.capHeight(ft, size) };
}
/** Lockup mittig über dem Slogan, als SVG-Körper, dessen Zeichnung um (cx, cy) zentriert ist. */
async function stack({ size, tagSize, gapK, markFill, inkFill, tagFill, cx, cy }) {
  const L = await lockup({ size, markFill, inkFill }), T = await tagline(tagSize);
  const gap = gapK * L.word.xh, H = L.baseline + gap + T.cap, top = cy - H / 2;
  const lx = cx - L.w / 2, tx = cx - (T.b.x + T.b.w / 2), ty = top + L.baseline + gap + T.cap;
  return `<g transform="translate(${f(lx)} ${f(top)})">${L.body}</g><path d="${T.d}" fill="${tagFill}" transform="translate(${f(tx)} ${f(ty)})"/>`;
}

export async function buildBrand() {
  mkdirSync(OUT, { recursive: true });

  // ---------- Marke: enge viewBox um die Zeichnung, 1000 hoch
  const M = mark();
  const markSvg = (fill) => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${f(M.b.x)} ${f(M.b.y)} ${f(M.b.w)} ${f(M.b.h)}"><path d="${M.d}" fill="${fill}"/></svg>`;
  put('mark.svg', markSvg(C.blue));
  put('mark-mono.svg', markSvg(C.ink));
  put('mark-mono-white.svg', markSvg('#ffffff'));

  // ---------- Wortmarke allein (Ink)
  {
    const w = await wordmark(200), b = w.b;
    put('wordmark.svg', `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${f(b.x)} ${f(b.y)} ${f(b.w)} ${f(b.h)}"><path d="${w.d}" fill="${C.ink}"/></svg>`);
  }
  // ---------- Lockups
  put('lockup-light.svg', await lockupSvg(false));
  put('lockup-dark.svg', await lockupSvg(true));

  // ---------- App-Icon: SVG, PNGs, .icns (macOS) und .ico (Windows); kleine Größen mit der größeren Marke
  const { app, small, full } = appIcons();
  const drawApp = (s) => png(s <= 32 ? small : app, s);
  put('app-icon.svg', app);
  put('app-icon-1024.png', png(app, 1024));
  put('app-icon-512.png', png(app, 512));
  {
    const tmp = mkdtempSync(join(tmpdir(), 'velt-icns-')), set = join(tmp, 'AppIcon.iconset');
    mkdirSync(set);
    for (const s of [16, 32, 128, 256, 512]) {
      writeFileSync(join(set, `icon_${s}x${s}.png`), drawApp(s));
      writeFileSync(join(set, `icon_${s}x${s}@2x.png`), drawApp(s * 2));
    }
    execFileSync('iconutil', ['-c', 'icns', set, '-o', join(OUT, 'app-icon.icns')]);
    rmSync(tmp, { recursive: true, force: true });
    console.log('  brand/app-icon.icns');
  }
  put('app-icon.ico', ico([256, 128, 64, 48, 32, 24, 16].map((size) => ({ size, png: drawApp(size) }))));

  // ---------- Favicons: favicon.svg ist die nackte Marke (auf dunklen Tabs heller); favicon.ico nimmt die Kachel,
  // weil ein .ico die Farbe nicht wechseln kann und die Kachel auf hellen wie dunklen Tabs trägt
  put('favicon.svg', favicon().svg);
  put('favicon.ico', ico([48, 32, 16].map((size) => ({ size, png: drawApp(size) }))));
  put('apple-touch-icon.png', png(full, 180));
  put('icon-192.png', png(full, 192));
  put('icon-512.png', png(full, 512));

  // ---------- Open-Graph-Bild 1200 × 630: ruhige Nacht, das dunkle Lockup, der Slogan in Mute
  {
    const W = 1200, H = 630;
    const body = `<rect width="${W}" height="${H}" fill="${C.night}"/>` +
      await stack({ size: 200, tagSize: 34, gapK: 0.62, markFill: C.blueLight, inkFill: C.paper, tagFill: C.mute, cx: W / 2, cy: H / 2 - 6 });
    put('og-image.png', png(svgDoc(body, W, H), W));
  }
  // ---------- README-Header 880 × 200: eine Velt-Squircle-Karte, das Lockup über dem Slogan
  for (const [name, bg, line, markFill, inkFill, tagFill] of [
    ['readme-header-light.svg', C.paper, '#e4e4e7', C.blue, C.ink, C.muteLight],
    ['readme-header-dark.svg', C.night, '#232329', C.blueLight, C.paper, C.mute],
  ]) {
    const W = 880, H = 200, card = G.vsq(0.5, 0.5, W - 1, H - 1, 28);
    const body = `<path d="${card}" fill="${bg}" stroke="${line}" stroke-width="1"/>` +
      await stack({ size: 96, tagSize: 17, gapK: 0.6, markFill, inkFill, tagFill, cx: W / 2, cy: H / 2 - 2 });
    put(name, svgDoc(body, W, H));
  }

  // ---------- Animierte Marke (Hero): spielt einmal und bleibt auf der fertigen Marke stehen; wer reduzierte
  // Bewegung wünscht, sieht nur die Marke
  {
    const { frames, T } = animFrames();
    const bb = frames.map((fr) => G.bounds(fr.d)), x0 = Math.min(...bb.map((b) => b.x)), x1 = Math.max(...bb.map((b) => b.x + b.w));
    const pad = 20, vb = `${f(x0 - pad)} ${f(-pad)} ${f(x1 - x0 + 2 * pad)} ${f(1000 + 2 * pad)}`;
    const css = `.m{fill:${C.blue}}@media (prefers-color-scheme:dark){.m{fill:${C.blueLight}}}.still{display:none}` +
      `@media (prefers-reduced-motion:reduce){.run{display:none}.still{display:inline}}`;
    const anim = `<animate attributeName="d" dur="${T.toFixed(2)}s" fill="freeze" calcMode="linear" keyTimes="${frames.map((fr) => +fr.t.toFixed(4)).join(';')}" values="${frames.map((fr) => fr.d).join(';')}"/>`;
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${vb}"><style>${css}</style>` +
      `<path class="m run" d="${frames.at(-1).d}">${anim}</path><path class="m still" d="${M.d}"/></svg>`;
    put('mark-animated.svg', svg);
  }
}

/** Die Website bekommt Kopien, nie eigene Fassungen: Favicons, Touch- und Manifest-Icons, OG-Bild, Marke, Lockups. */
export function copyToWebsite() {
  const web = join(ROOT, 'website', 'assets', 'brand');
  mkdirSync(web, { recursive: true });
  for (const name of ['favicon.svg', 'favicon.ico', 'apple-touch-icon.png', 'icon-192.png', 'icon-512.png', 'og-image.png', 'mark.svg', 'mark-animated.svg', 'lockup-light.svg', 'lockup-dark.svg']) {
    copyFileSync(join(OUT, name), join(web, name));
    console.log('  website/assets/brand/' + name);
  }
  copyFileSync(join(OUT, 'favicon.svg'), join(ROOT, 'website', 'favicon.svg'));
  console.log('  website/favicon.svg');
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  await buildBrand();
  copyToWebsite();
  const { buildBoard } = await import('./board.mjs');
  await buildBoard();
  const { buildAlternatives } = await import('./alternatives.mjs');
  await buildAlternatives();
}
