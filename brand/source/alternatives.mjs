// Die beiden Zweitplatzierten der schnellen Richtung, vollständig gezeichnet, und der Vergleich mit der gewählten Marke.
//   node brand/source/alternatives.mjs     (läuft auch in build.mjs mit)
// Schreibt brand/alternatives/<name>/ (Marke, Mono, Lockups, App-Icon samt kleiner Fassung, 1024er-PNG, Favicon,
// preview.png) und brand/alternatives/compare.png.
//   frame  : ein Velt-Squircle, eine Abtastzeile; die obere Hälfte wurde ein Bild später erfasst und ist schon voraus.
//   strobe : ein Velt-Squircle, von seinen letzten zwei Belichtungen zerschnitten; die Streifen werden nach vorn breiter.
// Beide nutzen das System der fertigen Marke: Velt-Squircle (Superellipse n = 4, Ecken h/4), 11° Neigung der Wortmarke.
// Die übrigen Alternativen (glass, continuum, field) stammen aus der früheren Richtung „Glas“, siehe glass/README.md.
import { writeFileSync, mkdirSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import * as G from './geo.mjs';
import { C, mark as finalMark, wordmark, lockupSvg, svgDoc, appIcons } from './brand.mjs';

const OUT = fileURLToPath(new URL('../alternatives/', import.meta.url));
const f = G.f;
/** Einen Pfad um die 11°-Schräge der Wortmarke neigen, Drehpunkt auf der Grundlinie (die Grundlinie bleibt stehen). */
const lean = (d, base) => G.move(d, { skew: 11, at: [0, base] });
const sq = (x, y, w, h, r) => G.vsq(x, y, w, h, r, 4);

/** Frame: ein Velt-Squircle, von einer Abtastzeile geteilt; der obere Teil ist um `shift` Höhen weiter, als er erfasst wird. */
export function frame({ h = 1000, ratio = 0.85, R = 0.25, cut = 0.46, gap = 0.08, shift = 0.24 } = {}) {
  const w = ratio * h, body = sq(0, 0, w, h, R * h), yc = cut * h;
  const top = G.intersect(body, G.rect(-h, -h, 4 * h, h + yc - (gap * h) / 2)), bot = G.intersect(body, G.rect(-h, yc + (gap * h) / 2, 4 * h, 2 * h));
  return lean(G.unite(G.move(top, { x: shift * h }), bot), h);
}
/** Strobe: ein Velt-Squircle, hinten von geraden Schnitten geteilt; die Streifen werden nach vorn breiter (der Körper beschleunigt). */
export function strobe({ h = 1000, ratio = 1.2, R = 0.25, slices = [0.09, 0.16], gap = 0.055 } = {}) {
  const w = ratio * h; let d = sq(0, 0, w, h, R * h), x = 0;
  for (const s of slices) { x += s * h; d = G.subtract(d, G.rect(x, -h, gap * h, 3 * h)); x += gap * h; }
  return lean(d, h);
}

export const ALTS = {
  frame: {
    title: 'Frame', line: 'One Velt squircle, one scanline: the top half was caught a frame later and is already a step ahead.',
    mark: () => frame({ ratio: 1.0, cut: 0.5, gap: 0.1, shift: 0.3 }), small: () => frame({ ratio: 1.0, cut: 0.5, gap: 0.15, shift: 0.32 }),
  },
  strobe: {
    title: 'Strobe', line: 'One Velt squircle sliced by its last two exposures: the slices widen toward the front as the body accelerates.',
    mark: () => strobe({ ratio: 1.1, slices: [0.13, 0.19], gap: 0.08 }), small: () => strobe({ ratio: 1.3, slices: [0.17, 0.21], gap: 0.19 }),
  },
};

// Gemessen am 9. 12. 2026 mit den Prüfwerkzeugen des auro-logo-Skills: Verwechslungsgefahr (Silhouette gegen rund 3000
// Marken aus Simple Icons, ab 0,65 wirken zwei Marken ähnlich) und Handwerkspunkte. Feste Zahlen, damit der Bau
// ohne diese Werkzeuge auskommt.
const LOOKALIKE = { blade: '0.61 (nearest bandcamp)', frame: '0.68 (nearest saltproject)', strobe: '0.75 (nearest hellofresh)' };
const NOTES = {
  blade: `One part, one curve, readable at 16 px. Lookalike ${LOOKALIKE.blade}, craft score 93. The lean is the fastest and the quietest of the three.`,
  frame: `The most engineered: one cut, one step. Two parts instead of one; the small master opens the cut for 16 px, and it can read as a slanted equals sign. Lookalike ${LOOKALIKE.frame}, craft score 85.`,
  strobe: `The most literal speed read, close to the delivery-app cliché of a box with speed lines. Its cuts fill in at 32 px even in the small master. Lookalike ${LOOKALIKE.strobe}, craft score 73.`,
};

const grad = G.linear('vg', 512, 100, 512, 924, [[0, C.blueTop], [1, C.blueBottom]]);
function iconFor(d, size, cy = 508) {
  const b = G.bounds(d), sc = size / Math.max(b.w, b.h * 1.15), ox = b.x + b.w / 2, oy = b.y + b.h / 2;
  return G.icon({ bg: 'url(#vg)', defs: grad, body: `<g transform="translate(${f(512 - ox * sc)} ${f(cy - oy * sc)}) scale(${+sc.toFixed(6)})"><path d="${d}" fill="#ffffff"/></g>` });
}
/** Dieselben Regeln wie beim fertigen Lockup: die Marke so hoch wie das l, auf der Grundlinie; gap in x-Höhen ab der Box der Marke. */
async function lockupFor(d, { size = 200, gap = 0.42, markFill, inkFill }) {
  const w = await wordmark(size), b = G.bounds(d), mh = w.asc, sc = mh / b.h, mw = b.w * sc;
  const wx = mw + gap * w.xh - w.b.x;
  const body = `<g transform="translate(${f(-b.x * sc)} ${f(-b.y * sc)}) scale(${+sc.toFixed(6)})"><path d="${d}" fill="${markFill}"/></g>` +
    `<path d="${w.d}" fill="${inkFill}" transform="translate(${f(wx)} ${f(mh)})"/>`;
  return { body, w: wx + w.b.x + w.b.w, h: mh + Math.max(0, w.b.y + w.b.h), baseline: mh };
}
const tight = (d, fill) => { const b = G.bounds(d); return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${f(b.x)} ${f(b.y)} ${f(b.w)} ${f(b.h)}"><path d="${d}" fill="${fill}"/></svg>`; };
const squareFav = (d, fill) => { const b = G.bounds(d), s = Math.max(b.w, b.h); return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${f(b.x + b.w / 2 - s / 2)} ${f(b.y + b.h / 2 - s / 2)} ${f(s)} ${f(s)}"><path d="${d}" fill="${fill}"/></svg>`; };

// ---------- Zeichenhilfen für Vorschau und Vergleich
const pngImg = (png, x, y, w, h, pix) => `<image href="${G.dataUri(png)}" x="${f(x)}" y="${f(y)}" width="${f(w)}" height="${f(h)}"${pix ? ' image-rendering="optimizeSpeed"' : ''}/>`;
const ftB = await G.font('archivo', 600), ftR = await G.font('archivo', 500);
const T = (s, x, y, size, fill, font = ftR) => `<path d="${G.word(font, s, size, 0, 0, 0).d}" fill="${fill}" transform="translate(${f(x)} ${f(y)})"/>`;
/** Einen Satz in Zeilen von höchstens `max` Zeichen umbrechen. */
const wrap = (s, max) => s.split(' ').reduce((ls, w) => { const l = ls.at(-1); if (l && (l + ' ' + w).length <= max) ls[ls.length - 1] = l + ' ' + w; else ls.push(w); return ls; }, []);

/** Eine Spalte: Name, Idee, Marke, App-Icon bei 1024 (klein gezeigt), 128, 32, 16 (echte Pixel + vergrößert), Lockup hell/dunkel. */
async function column({ title, line, markD, app, small, lockLight, lockDark, note, chosen }, x0, y0, cw) {
  let s = '', y = y0;
  if (chosen) s += `<rect x="${x0 - 20}" y="${y0 - 30}" width="${cw + 40}" height="1330" rx="28" fill="none" stroke="${C.blue}" stroke-width="3"/>`;
  s += T(title, x0, y + 40, 34, C.ink, ftB) + (chosen ? T('chosen', x0 + cw - 92, y + 36, 20, C.blue, ftB) : '');
  wrap(line, 52).forEach((l, i) => { s += T(l, x0, y + 82 + i * 26, 18, C.muteLight); });
  y += 170;
  const b = G.bounds(markD), sc = Math.min((cw - 40) / b.w, 220 / b.h);
  s += `<g transform="translate(${f(x0 + cw / 2 - (b.x + b.w / 2) * sc)} ${f(y + 120 - (b.y + b.h / 2) * sc)}) scale(${+sc.toFixed(6)})"><path d="${markD}" fill="${C.blue}"/></g>`;
  y += 280;
  s += pngImg(G.render(app, 512).png(), x0, y, 240, 240);
  s += pngImg(G.render(app, 128).png(), x0 + 270, y, 128, 128) + pngImg(G.render(small, 32).png(), x0 + 420, y + 48, 32, 32) + pngImg(G.render(small, 16).png(), x0 + 470, y + 56, 16, 16);
  s += pngImg(G.render(small, 32).png(), x0 + 270, y + 150, 96, 96, true) + pngImg(G.render(small, 16).png(), x0 + 380, y + 150, 96, 96, true);
  y += 280;
  for (const [svg, bg] of [[lockLight, '#ffffff'], [lockDark, C.night]]) {
    const vb = svg.match(/viewBox="([^"]+)"/)[1].split(' ').map(Number), w = cw, hh = 150, lw = Math.min(w - 80, (vb[2] / vb[3]) * 70), lh = (lw / vb[2]) * vb[3];
    s += `<rect x="${x0}" y="${y}" width="${w}" height="${hh}" rx="18" fill="${bg}" stroke="#e4e4e7"/>`;
    s += pngImg(G.render(svg, lw * 2).png(), x0 + w / 2 - lw / 2, y + hh / 2 - lh / 2, lw, lh);
    y += hh + 16;
  }
  y += 20;
  wrap(note, 54).forEach((l, i) => { s += T(l, x0, y + i * 24, 17, C.muteLight); });
  return s;
}

export async function buildAlternatives() {
  const cols = [];
  for (const [name, A] of Object.entries(ALTS)) {
    const a = { ...A, mark: A.mark(), small: A.small() };
    const dir = join(OUT, name); mkdirSync(dir, { recursive: true });
    const put = (file, data) => { writeFileSync(join(dir, file), data); console.log(`  brand/alternatives/${name}/${file}`); };
    put('mark.svg', tight(a.mark, C.blue));
    put('mark-mono.svg', tight(a.mark, C.ink));
    put('mark-mono-white.svg', tight(a.mark, '#ffffff'));
    const locks = {};
    for (const [file, mf, inkf] of [['lockup-light.svg', C.blue, C.ink], ['lockup-dark.svg', C.blueLight, C.paper]]) {
      const L = await lockupFor(a.mark, { size: 200, markFill: mf, inkFill: inkf }); locks[file] = svgDoc(L.body, L.w, L.h); put(file, locks[file]);
    }
    const app = iconFor(a.mark, 600), small = iconFor(a.small, 720);
    put('app-icon.svg', app); put('app-icon-small.svg', small);
    put('app-icon-1024.png', Buffer.from(G.render(app, 1024).png()));
    put('favicon.svg', squareFav(a.small, C.blue));
    cols.push({ name, title: a.title, line: a.line, markD: a.mark, app, small, lockLight: locks['lockup-light.svg'], lockDark: locks['lockup-dark.svg'], note: NOTES[name] });
  }
  // die gewählte Marke als erste Spalte
  const { app, small } = appIcons();
  const chosen = { title: 'Blade', line: 'The Velt squircle at speed: under constant acceleration the base is still at rest and the top already runs ahead.', markD: finalMark().d,
    app, small, lockLight: await lockupSvg(false), lockDark: await lockupSvg(true), note: NOTES.blade, chosen: true };
  // je Richtung eine Vorschau mit ihrer eigenen Spalte
  for (const c of cols) {
    const W = 640, H = 1340;
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}"><rect width="${W}" height="${H}" fill="${C.paper}"/>${await column(c, 50, 50, W - 100)}</svg>`;
    writeFileSync(join(OUT, c.name, 'preview.png'), G.render(svg, W).png());
    console.log(`  brand/alternatives/${c.name}/preview.png`);
  }
  // compare.png: die gewählte Marke und die beiden Zweitplatzierten
  const all = [chosen, ...cols], cw = 560, gapX = 80, W = all.length * cw + (all.length - 1) * gapX + 160, H = 1580;
  let body = `<rect width="${W}" height="${H}" fill="${C.paper}"/>` + T('Velt: three speed directions', 80, 86, 40, C.ink, ftB) +
    T('Same system for all three: Velt squircle (superellipse n = 4, corners h/4), Velt Blue, the oblique Archivo wordmark.', 80, 126, 19, C.muteLight);
  for (const [i, c] of all.entries()) body += await column(c, 80 + i * (cw + gapX), 200, cw);
  writeFileSync(join(OUT, 'compare.png'), G.render(`<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}">${body}</svg>`, W).png());
  console.log('  brand/alternatives/compare.png', W, '×', H);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) await buildAlternatives();
