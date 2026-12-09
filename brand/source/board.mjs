// Präsentationstafel brand/board.png: Marke und Konstruktion, Lockups hell/dunkel, App-Icon bei 1024/128/32/16 px,
// Favicon im Browser-Tab (hell/dunkel), das Icon im macOS-Dock zwischen echten App-Marken, die Palette.
//   node brand/source/board.mjs        (läuft auch in build.mjs mit)
// Die Dock-Nachbarn kommen aus Simple Icons (CC0) und dienen nur dem Vergleich.
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import * as G from './geo.mjs';
import { C, MARK, mark, lockup, appIcons, favicon } from './brand.mjs';
import { velt } from './mark.mjs';

const OUT = fileURLToPath(new URL('../', import.meta.url)); // brand/
const SIMPLE_ICONS = join(G.MODULES, 'simple-icons', 'icons');

export async function buildBoard() {
  const { app: APP, small: SMALL } = appIcons(), FAV = favicon().plain;
  const FAV_DARK = FAV.replace(C.blue, C.blueLight);
  const img = (svg, x, y, w, h) => { const r = G.render(svg, w * 2); return `<image href="${G.dataUri(r.png())}" x="${x}" y="${y}" width="${w}" height="${h ?? (r.height / r.width) * w}"/>`; };
  const pngImg = (png, x, y, w, h, pix) => `<image href="${G.dataUri(png)}" x="${x}" y="${y}" width="${w}" height="${h}"${pix ? ' image-rendering="optimizeSpeed"' : ''}/>`;
  const px = (svg, size) => G.render(svg, size).png(); // in echter Pixelgröße gerastert
  const ft = await G.font('archivo', 600), ftR = await G.font('archivo', 500);
  const T = (s, x, y, size, fill, { font = ftR, anchor = 'start', track = 0 } = {}) => {
    const w = G.word(font, s, size, 0, 0, track), b = G.bounds(w.d), dx = anchor === 'middle' ? -(b.x + b.w / 2) : anchor === 'end' ? -(b.x + b.w) : 0;
    return `<path d="${w.d}" fill="${fill}" transform="translate(${G.f(x + dx)} ${G.f(y)})"/>`;
  };
  const label = (s, x, y, fill = '#71717a', o = {}) => T(s, x, y, 15, fill, o);

  const W = 2000, M = mark(), mb = M.b;
  let body = '', y = 0;

  // ---------- 1. Kopf, Marke und Konstruktion
  {
    const H = 880;
    body += `<rect x="0" y="${y}" width="${W}" height="${H}" fill="${C.paper}"/>`;
    body += T('Velt', 80, y + 92, 40, C.ink, { font: ft }) + T('The squircle at speed', 80, y + 132, 22, C.muteLight);
    // die Marke groß
    const s = 560 / mb.w;
    body += `<g transform="translate(${80 - mb.x * s} ${y + 230 - mb.y * s}) scale(${s})"><path d="${M.d}" fill="${C.blue}"/></g>`;
    body += label('mark.svg', 80, y + 230 + mb.h * s + 60);
    // Konstruktion: das 3:4-Velt-Squircle in Ruhe (Haarlinie), die Parabelbahnen seiner Kanten, das Ergebnis
    const cx0 = 1000, cs = 0.5, top = y + 230, h = 1000 * cs, rest = velt({ h, at: [cx0, top], ...MARK, A: 0, lead: 1 }).d;
    const swept = velt({ h, at: [cx0, top], ...MARK }).d, A = MARK.A, w = MARK.ratio * h;
    body += `<path d="${swept}" fill="${C.blue}" opacity="0.14"/>`;
    body += `<path d="${rest}" fill="none" stroke="#a1a1aa" stroke-width="1.5" stroke-dasharray="6 6"/>`;
    for (const fx of [0, w]) { // die beiden senkrechten Kanten werden Parabeln
      const pts = Array.from({ length: 41 }, (_, i) => { const t = i / 40; return [cx0 + fx + A * h * t * t, top + h - t * h]; });
      body += `<path d="M${pts.map((p) => p.map(G.f).join(' ')).join('L')}" fill="none" stroke="${C.blue}" stroke-width="1.5"/>`;
    }
    for (let i = 1; i <= 4; i++) { // Abtastzeilen: jede Zeile wird später erfasst und ist darum weiter voraus
      const t = i / 5, yy = top + h - t * h, x0 = cx0 - 30, x1 = cx0 + w + A * h * t * t;
      body += `<line x1="${x0}" y1="${yy}" x2="${G.f(x1 + 30)}" y2="${yy}" stroke="#d4d4d8" stroke-width="1"/>`;
      body += `<line x1="${cx0 + w}" y1="${yy}" x2="${G.f(cx0 + w + A * h * t * t)}" y2="${yy}" stroke="${C.blue}" stroke-width="3"/>`;
    }
    body += `<path d="${swept}" fill="none" stroke="${C.ink}" stroke-width="2"/>`;
    body += `<line x1="${cx0 - 60}" y1="${top + h}" x2="${cx0 + w + A * h + 60}" y2="${top + h}" stroke="${C.ink}" stroke-width="1"/>`;
    body += label('at rest: a 3:4 Velt squircle (superellipse n = 4, corners h/4)', cx0, top + h + 46, C.muteLight);
    body += label('at speed: every row moves on by 0.8 · h · t²  (t = height above the base)', cx0, top + h + 72, C.muteLight);
    body += label('the base is still at rest, the top is already ahead: one frame of constant acceleration', cx0, top + h + 98, C.muteLight);
    y += H;
  }
  // ---------- 2. Lockups auf hellem und dunklem Grund
  {
    const H = 340, half = W / 2;
    for (const [k, bg, mf, inkf, name] of [[0, '#ffffff', C.blue, C.ink, 'lockup-light.svg'], [1, C.night, C.blueLight, C.paper, 'lockup-dark.svg']]) {
      const L = await lockup({ size: 170, markFill: mf, inkFill: inkf });
      body += `<rect x="${k * half}" y="${y}" width="${half}" height="${H}" fill="${bg}"/>`;
      body += `<g transform="translate(${k * half + half / 2 - L.w / 2} ${y + H / 2 - L.baseline / 2 - 10})">${L.body}</g>`;
      body += label(name, k * half + 40, y + H - 30, k ? '#71717a' : '#a1a1aa');
    }
    y += H;
  }
  // ---------- 3. App-Icon bei 1024 / 128 / 32 / 16 auf hellem und dunklem Grund
  {
    const H = 640;
    for (const [k, bg, fg] of [[0, '#f4f4f5', '#71717a'], [1, '#18181b', '#a1a1aa']]) {
      const x0 = k * (W / 2), yy = y;
      body += `<rect x="${x0}" y="${yy}" width="${W / 2}" height="${H}" fill="${bg}"/>`;
      body += pngImg(G.render(APP, 1024).png(), x0 + 50, yy + 60, 440, 440) + label('1024 px (shown at 43 %)', x0 + 50, yy + 560, fg);
      body += pngImg(px(APP, 128), x0 + 540, yy + 60, 128, 128) + label('128', x0 + 540, yy + 222, fg);
      body += pngImg(px(SMALL, 32), x0 + 700, yy + 108, 32, 32) + label('32', x0 + 700, yy + 222, fg);
      body += pngImg(px(SMALL, 16), x0 + 760, yy + 116, 16, 16) + label('16', x0 + 760, yy + 222, fg);
      body += pngImg(px(SMALL, 32), x0 + 540, yy + 280, 192, 192, true) + label('32 px, every pixel ×6', x0 + 540, yy + 506, fg);
      body += pngImg(px(SMALL, 16), x0 + 760, yy + 280, 192, 192, true) + label('16 px, every pixel ×12', x0 + 760, yy + 506, fg);
    }
    y += H;
  }
  // ---------- 4. Favicon im Browser-Tab, hell und dunkel
  {
    const H = 340, tabs = [['#dfe1e5', '#ffffff', '#1f1f1f', '#5f6368', FAV], ['#1f1f1f', '#3c3c3c', '#e8eaed', '#9aa0a6', FAV_DARK]];
    body += `<rect x="0" y="${y}" width="${W}" height="${H}" fill="${C.paper}"/>`;
    tabs.forEach(([strip, tab, text, dim, fav], k) => {
      const x0 = 60 + k * 960, y0 = y + 60, w = 880;
      body += `<rect x="${x0}" y="${y0}" width="${w}" height="150" rx="12" fill="${strip}"/>`;
      body += `<path d="M${x0 + 16} ${y0 + 46}q8 0 8 -8v-14q0 -10 10 -10h220q10 0 10 10v14q0 8 8 8z" fill="${tab}"/>`;
      body += `<rect x="${x0}" y="${y0 + 46}" width="${w}" height="104" fill="${tab}"/><rect x="${x0}" y="${y0 + 138}" width="${w}" height="12" rx="0" fill="${tab}"/>`;
      body += pngImg(px(fav, 32), x0 + 44, y0 + 22, 16, 16); // 16 CSS-px bei 2×, wie ein Retina-Tab
      body += `<text x="${x0 + 68}" y="${y0 + 35}" font-size="12.5" font-family="Helvetica" fill="${text}">Velt — GPU-native desktop UI</text>`;
      body += `<text x="${x0 + 250}" y="${y0 + 35}" font-size="13" font-family="Helvetica" fill="${dim}">×</text>`;
      body += pngImg(px(FAV.replace(C.blue, k ? C.blueLight : C.blue), 16), x0 + 300, y0 + 22, 16, 16);
      body += `<text x="${x0 + 324}" y="${y0 + 35}" font-size="12.5" font-family="Helvetica" fill="${dim}">1x tab: favicon at 16 px</text>`;
      body += `<rect x="${x0 + 16}" y="${y0 + 62}" width="${w - 32}" height="34" rx="17" fill="${strip}"/>`;
      body += pngImg(px(fav, 16), x0 + 40, y0 + 230 - 60, 96, 96, true);
      body += `<text x="${x0 + 150}" y="${y0 + 222}" font-size="14" font-family="Helvetica" fill="#71717a">favicon.svg at 16 px, every pixel ×6</text>`;
    });
    y += H;
  }
  // ---------- 5. macOS-Dock zwischen echten App-Marken (Simple Icons, nur für Maßstab und Vergleich)
  {
    const H = 300;
    const peer = (slug, bg, fg = '#ffffff') => G.icon({ bg, body: `<g transform="translate(272 272) scale(20)"><path d="${readFileSync(join(SIMPLE_ICONS, slug + '.svg'), 'utf8').match(/ d="([^"]+)"/)[1]}" fill="${fg}"/></g>` });
    const icons = [['github', '#181717'], ['linear', '#5e6ad2'], ['raycast', '#ff6363'], ['zedindustries', '#084ccf'], ['figma', '#1e1e1e', '#f24e1e'], [null],
      ['warp', '#01a4ff'], ['vercel', '#000000'], ['discord', '#5865f2'], ['docker', '#2496ed'], ['notion', '#ffffff', '#000000']].map(([s, bg, fg]) => (s ? peer(s, bg, fg) : APP));
    const size = 104, gap = 14, dw = icons.length * (size + gap) + 30, dx = (W - dw) / 2, dy = y + 120;
    body += `<rect x="0" y="${y}" width="${W}" height="${H}" fill="url(#wall)"/>`;
    body += `<rect x="${dx}" y="${dy}" width="${dw}" height="${size + 28}" rx="30" fill="#ffffff" fill-opacity="0.22" stroke="#ffffff" stroke-opacity="0.3"/>`;
    icons.forEach((s, i) => { body += img(s, dx + 22 + i * (size + gap), dy + 14, size, size); });
    body += `<circle cx="${dx + 22 + 5 * (size + gap) + size / 2}" cy="${dy + size + 22}" r="3" fill="#ffffff" fill-opacity="0.85"/>`;
    body += label('In the Dock, between GitHub, Linear, Raycast, Zed, Figma, Warp, Vercel, Discord, Docker and Notion (Simple Icons, for comparison only)', 80, y + 50, '#e4e4e7');
    y += H;
  }
  // ---------- 6. Palette
  {
    const H = 230, sw = [['Velt Blue', C.blue, 'oklch(0.561 0.239 266)'], ['Blue Light', C.blueLight, 'oklch(0.715 0.147 267)'], ['Tile top', C.blueTop, 'oklch(0.609 0.212 262)'], ['Tile bottom', C.blueBottom, 'oklch(0.531 0.245 268)'], ['Ink', C.ink, 'oklch(0.141 0.004 286)'], ['Night', C.night, 'oklch(0.151 0.006 286)'], ['Paper', C.paper, 'oklch(0.985 0.001 286)']];
    body += `<rect x="0" y="${y}" width="${W}" height="${H}" fill="${C.paper}"/>`;
    const cw = (W - 160 - 6 * 20) / 7;
    sw.forEach(([n, hex, ok], i) => {
      const x = 80 + i * (cw + 20);
      body += `<rect x="${x}" y="${y + 40}" width="${cw}" height="90" rx="14" fill="${hex}" stroke="#e4e4e7"/>`;
      body += T(n, x, y + 162, 17, C.ink, { font: ft }) + label(hex, x, y + 186, C.muteLight) + label(ok, x, y + 208);
    });
    y += H;
  }
  const defs = `<defs><linearGradient id="wall" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#1e2a4a"/><stop offset="0.55" stop-color="#3b3f6b"/><stop offset="1" stop-color="#6b4f7a"/></linearGradient></defs>`;
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${y}" viewBox="0 0 ${W} ${y}">${defs}${body}</svg>`;
  writeFileSync(join(OUT, 'board.png'), G.render(svg, W).png());
  console.log('  brand/board.png', W, '×', y);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) await buildBoard();
