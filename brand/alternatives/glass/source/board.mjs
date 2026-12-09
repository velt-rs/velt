// The identity board (brand/alternatives/glass/board.png) and the comparison of the three glass directions
// (brand/alternatives/glass/compare.png). Every picture on them is rendered at the pixel size it is shown at, nothing
// is scaled by the board, except the marked pixel zooms (nearest neighbour). node brand/alternatives/glass/source/board.mjs
// Braucht erst build.mjs (PNGs) und die Dock-Icons in .auro-logo/dock (lokal aus /Applications, nicht eingecheckt).
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { render, dataUri, font, word } from './geo.mjs';
import { COLOR, OK } from './velt.mjs';

const ROOT = new URL('../../../../', import.meta.url).pathname.replace(/\/$/, ''), B = join(ROOT, 'brand', 'alternatives', 'glass'), DOCK = join(ROOT, '.auro-logo', 'dock'); // Dock icons: extracted locally from /Applications, not committed
const read = (f) => readFileSync(join(B, f), 'utf8');
const f2 = (v) => +v.toFixed(2);
const pngOf = (svg, w, bg) => render(svg, w, bg).png();
const img = (png, x, y, w, h, pixel = false) => `<image href="${dataUri(png)}" x="${f2(x)}" y="${f2(y)}" width="${f2(w)}" height="${f2(h)}"${pixel ? ' image-rendering="optimizeSpeed"' : ''}/>`;
// an SVG rendered at exactly the width it is shown at
function place(svg, x, y, w) { const r = render(svg, w); return { s: img(r.png(), x, y, r.width, r.height), h: r.height, w: r.width }; }
const ratio = (svg) => { const m = svg.match(/viewBox="([^"]+)"/)[1].split(/\s+/).map(Number); return m[3] / m[2]; };
const M5 = await font('manrope', 500), M6 = await font('manrope', 600), M4 = await font('manrope', 400);
function text(s, x, y, size, fill, { weight = 500, anchor = 'start' } = {}) {
  const ft = weight >= 600 ? M6 : weight <= 400 ? M4 : M5, w = word(ft, s, size, 0, 0, 0).right;
  const x0 = anchor === 'middle' ? x - w / 2 : anchor === 'end' ? x - w : x;
  return `<path d="${word(ft, s, size, x0, y, 0).d}" fill="${fill}"/>`;
}
const plate = (x, y, w, h, fill, r = 20) => `<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="${r}" fill="${fill}"/>`;
const LIGHT = '#fafafb', DARK = '#09090b', MUTED = '#6b6b74', MUTED_D = '#8b8b94';
const svgOf = (W, H, body) => `<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}" viewBox="0 0 ${W} ${H}">${body}</svg>`;

// the favicon in each colour scheme (the shipped favicon.svg switches with prefers-color-scheme)
const fav = read('favicon.svg');
const favLight = fav.replace(/<style>.*<\/style>/, '').replace('class="p"', `fill="${COLOR.ink}"`).replace('class="l"', `fill="${COLOR.lensLight}"`);
const favDark = fav.replace(/<style>.*<\/style>/, '').replace('class="p"', `fill="${COLOR.paneLight}"`).replace('class="l"', `fill="${COLOR.lensDark}"`);
const SI = join(ROOT, 'brand', 'source', 'node_modules', 'simple-icons', 'icons') + '/'; // dieselben Werkzeuge wie brand/source
const simple = (slug, color) => readFileSync(SI + slug + '.svg', 'utf8').replace('<svg ', `<svg fill="${color}" `);

// ---------------------------------------------------------------- browser tab mock, drawn at scale k (1 or 2)
function browser(dark, k, width) {
  const strip = dark ? '#1f1f23' : '#dee1e6', tab = dark ? '#35363a' : '#ffffff', ink = dark ? '#e8eaed' : '#1f1f1f', dim = dark ? '#9aa0a6' : '#5f6368';
  const field = dark ? '#202124' : '#f1f3f4';
  const H = 84 * k;
  let s = `<rect width="${width * k}" height="${H}" fill="${strip}"/>`;
  // tabs: ours active, then two neighbours with their real favicons, for honest scale
  const tabs = [
    { t: 'Velt – GPU-native desktop UI in pure Rust', icon: dark ? favDark : favLight, active: true },
    { t: 'velt – GitHub', icon: simple('github', dark ? '#e8eaed' : '#181717') },
    { t: 'velt – Docs.rs', icon: simple('docsdotrs', dark ? '#e8eaed' : '#000000') },
  ];
  let x = 8 * k;
  const tw = 164 * k;
  for (const T of tabs) {
    if (T.active) s += `<path d="M${x} ${40 * k}V${12 * k}q0 -${8 * k} ${8 * k} -${8 * k}H${x + tw - 8 * k}q${8 * k} 0 ${8 * k} ${8 * k}V${40 * k}Z" fill="${tab}"/>`;
    const fp = render(T.icon, 16 * k).png();
    s += img(fp, x + 12 * k, 14 * k, 16 * k, 16 * k);
    s += `<text x="${x + 36 * k}" y="${26.5 * k}" font-family="Helvetica Neue, Helvetica, Arial" font-size="${12 * k}" fill="${T.active ? ink : dim}">${T.t.length > 16 ? T.t.slice(0, 15) + '…' : T.t}</text>`;
    s += `<text x="${x + tw - 22 * k}" y="${26 * k}" font-family="Helvetica Neue, Helvetica, Arial" font-size="${12 * k}" fill="${dim}">×</text>`;
    if (!T.active) s += `<rect x="${x + tw}" y="${14 * k}" width="${1 * k}" height="${16 * k}" fill="${dim}" opacity="0.4"/>`;
    x += tw;
  }
  // toolbar with the address field
  s += `<rect y="${40 * k}" width="${width * k}" height="${44 * k}" fill="${tab}"/>`;
  s += `<rect x="${96 * k}" y="${46 * k}" width="${(width - 120) * k}" height="${32 * k}" rx="${16 * k}" fill="${field}"/>`;
  s += `<text x="${118 * k}" y="${66.5 * k}" font-family="Helvetica Neue, Helvetica, Arial" font-size="${13.5 * k}" fill="${ink}">velt.edgarkessler.de</text>`;
  for (let i = 0; i < 3; i++) s += `<circle cx="${(20 + i * 24) * k}" cy="${62 * k}" r="${6 * k}" fill="none" stroke="${dim}" stroke-width="${1.4 * k}"/>`;
  return { svg: svgOf(width * k, H, s), w: width * k, h: H };
}

// ---------------------------------------------------------------- Dock row with real app icons
function dock(dark, s, candidate) {
  const apps = ['Finder', 'Safari', 'Xcode', 'Terminal', null, 'Raycast', 'Google-Chrome', 'Claude', 'Spotify', 'Notes', 'System-Settings'];
  const pad = Math.round(s * 0.14), w = apps.length * (s + pad) + pad, h = s + 2 * pad;
  let body = `<rect width="${w}" height="${h}" rx="${h * 0.3}" fill="${dark ? '#1e1e22' : '#e9e9ee'}" stroke="${dark ? '#3a3a40' : '#ffffff'}" stroke-opacity="0.6"/>`;
  apps.forEach((a, i) => {
    const x = pad + i * (s + pad);
    if (a) {
      // the Dock's own pictures, shrunk by the renderer from 512 px like macOS does
      const p = readFileSync(join(DOCK, a + '.png'));
      body += `<image href="${dataUri(p)}" x="${x}" y="${pad}" width="${s}" height="${s}"/>`;
    } else body += img(render(candidate, s).png(), x, pad, s, s);
  });
  return { svg: svgOf(w, h, body), w, h };
}

// ================================================================ board.png
{
  const W = 2400, M = 72, G = 32, CW = (W - 2 * M - G) / 2;
  let y = M, body = '';
  body += text('Velt', M, y + 44, 48, '#0b0b0d', { weight: 600 });
  body += text('Identity board · the world behind a pane', M + 132, y + 44, 26, MUTED);
  body += text('GPU-native desktop UI in pure Rust', W - M, y + 44, 22, MUTED, { anchor: 'end' });
  y += 100;
  // 1. the mark on light and dark
  {
    const h = 620;
    body += plate(M, y, CW, h, LIGHT) + plate(M + CW + G, y, CW, h, DARK);
    const a = place(read('mark.svg'), M + CW / 2 - 190, y + h / 2 - 190, 380), b = place(read('mark-dark.svg'), M + CW + G + CW / 2 - 190, y + h / 2 - 190, 380);
    body += a.s + b.s;
    body += text('mark.svg', M + 28, y + h - 28, 18, MUTED) + text('mark-dark.svg', M + CW + G + 28, y + h - 28, 18, MUTED_D);
    y += h + G;
  }
  // 2. lockups on light and dark
  {
    const h = 340, lw = 720;
    body += plate(M, y, CW, h, LIGHT) + plate(M + CW + G, y, CW, h, DARK);
    const l = read('lockup-light.svg'), d = read('lockup-dark.svg'), lh = lw * ratio(l);
    body += place(l, M + (CW - lw) / 2, y + (h - lh) / 2, lw).s + place(d, M + CW + G + (CW - lw) / 2, y + (h - lh) / 2, lw).s;
    body += text('lockup-light.svg', M + 28, y + h - 28, 18, MUTED) + text('lockup-dark.svg', M + CW + G + 28, y + h - 28, 18, MUTED_D);
    // small lockups: the smallest size the README allows
    const sw = 120, sh = sw * ratio(l);
    body += place(l, M + CW - 28 - sw, y + 28, sw).s + place(d, M + CW + G + CW - 28 - sw, y + 28, sw).s;
    y += h + G;
  }
  // 3. the app icon at 1024, 128, 64, 32, 16 and the pixels at 32 and 16
  {
    const h = 1112, app = read('app-icon.svg'), small = read('app-icon-small.svg');
    body += plate(M, y, CW, h, '#e4e4e8');
    body += place(app, M + (CW - 1024) / 2, y + (h - 1024) / 2, 1024).s;
    body += text('app-icon.svg at 1024 px', M + 28, y + h - 24, 18, MUTED);
    const x0 = M + CW + G, rows = [['#1e1e22', MUTED_D], ['#f4f4f6', MUTED]];
    let yy = y;
    for (const [bg, lab] of rows) {
      body += plate(x0, yy, CW, 252, bg);
      let x = x0 + 48;
      for (const s of [128, 64, 32, 16]) {
        body += place(s <= 32 ? small : app, x, yy + 40 + (128 - s) / 2, s).s;
        body += text(`${s}`, x + s / 2, yy + 214, 16, lab, { anchor: 'middle' });
        x += s + 56;
      }
      // the same at 32 and 16, eight times enlarged, pixel for pixel
      for (const [s, zx] of [[32, x0 + 640], [16, x0 + 900]]) {
        const p = render(small, s, bg === '#1e1e22' ? '#1e1e22' : '#f4f4f6').png();
        const z = s === 32 ? 192 : 160;
        body += img(p, zx, yy + 30, z, z, true) + text(`${s} px × ${z / s}`, zx + z / 2, yy + 236, 14, lab, { anchor: 'middle' });
      }
      yy += 252 + 24;
    }
    // favicon at 16 and 32 on both grounds, enlarged; then favicon.ico (the tile) and the touch icon
    const ph = h - (yy - y);
    body += plate(x0, yy, CW, ph, '#ffffff');
    body += plate(x0 + CW / 2, yy, CW / 2, ph, DARK, 20);
    body += `<rect x="${x0 + CW / 2}" y="${yy}" width="20" height="${ph}" fill="${DARK}"/>`;
    const fy = yy + 36, tile = readFileSync(join(B, 'favicon-tile.svg'), 'utf8');
    const touch = readFileSync(join(B, 'apple-touch-icon.png'));
    for (const [i, [svg, bg, lab]] of [[favLight, '#ffffff', MUTED], [favDark, DARK, MUTED_D]].entries()) {
      const bx = x0 + i * (CW / 2) + 36;
      body += img(render(svg, 16, bg).png(), bx, fy, 160, 160, true) + img(render(svg, 32, bg).png(), bx + 184, fy, 160, 160, true);
      body += place(svg, bx + 372, fy + 64, 16).s + place(svg, bx + 404, fy + 56, 32).s;
      body += text('favicon.svg · 16 px ×10 · 32 px ×5 · true size', bx, fy + 196, 14, lab);
      const ty = fy + 236;
      body += img(render(tile, 16, bg).png(), bx, ty, 128, 128, true) + img(render(tile, 32, bg).png(), bx + 148, ty, 128, 128, true);
      body += place(tile, bx + 300, ty + 56, 16).s + place(tile, bx + 328, ty + 48, 32).s + place(tile, bx + 372, ty + 40, 48).s;
      body += text('favicon.ico · 16 · 32 · 48', bx, ty + 160, 14, lab);
      body += `<image href="${dataUri(touch)}" x="${bx + 300}" y="${ty + 108}" width="90" height="90"/>`;
      body += text('apple-touch-icon (iOS rounds it)', bx + 300, ty + 220, 13, lab);
    }
    y += h + G;
  }
  // 4. the favicon in a browser tab, light and dark, at 2x (Retina) and 1x
  {
    const h = 330;
    for (const [i, dark] of [false, true].entries()) {
      const x = M + i * (CW + G);
      body += plate(x, y, CW, h, dark ? '#2a2a2e' : '#d4d4d8');
      const b2 = browser(dark, 2, 512), b1 = browser(dark, 1, 512);
      body += img(render(b2.svg, b2.w).png(), x + 32, y + 32, b2.w, b2.h);
      body += img(render(b1.svg, b1.w).png(), x + 32, y + 32 + b2.h + 24, b1.w, b1.h);
      body += text(dark ? 'dark tab bar · 2x (Retina) and 1x' : 'light tab bar · 2x (Retina) and 1x', x + CW - 28, y + h - 24, 16, dark ? MUTED_D : '#52525b', { anchor: 'end' });
    }
    y += h + G;
  }
  // 5. the Dock: the icon among real app icons, dark and light, at 128 and 64
  {
    const app = read('app-icon.svg'), d1 = dock(true, 128, app), d2 = dock(false, 128, app), d3 = dock(true, 64, app), d4 = dock(false, 64, app);
    const h = 2 * d1.h + d3.h + 4 * 28 + 40;
    body += plate(M, y, W - 2 * M, h, '#6b6f7a');
    const cx = M + (W - 2 * M - d1.w) / 2;
    body += img(render(d1.svg, d1.w).png(), cx, y + 28, d1.w, d1.h) + img(render(d2.svg, d2.w).png(), cx, y + 56 + d1.h, d2.w, d2.h);
    const sx = M + (W - 2 * M - 2 * d3.w - 28) / 2, sy = y + 84 + 2 * d1.h;
    body += img(render(d3.svg, d3.w).png(), sx, sy, d3.w, d3.h) + img(render(d4.svg, d4.w).png(), sx + d3.w + 28, sy, d4.w, d4.h);
    body += text('Dock, 128 and 64 px, next to Finder, Safari, Xcode, Terminal, Raycast, Chrome, Claude, Spotify, Notes, Settings', M + 28, y + h - 22, 16, '#e4e4e7');
    y += h + G;
  }
  // 6. colour, one-colour marks, and the surface
  {
    const h = 584;
    body += plate(M, y, CW, h, LIGHT);
    const sw = [
      ['Velt Blue', COLOR.blue, OK.blue], ['Lens on dark', COLOR.lensDark, OK.lensDark], ['Lens on light', COLOR.lensLight, OK.lensLight],
      ['Ink', COLOR.ink, null], ['Pane on dark', COLOR.paneLight, null], ['Tile', 'url(#tileg)', null],
    ];
    body += `<defs><linearGradient id="tileg" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${COLOR.tileTop}"/><stop offset="1" stop-color="${COLOR.tileBottom}"/></linearGradient></defs>`;
    sw.forEach(([name, hex, lch], i) => {
      const cx = M + 40 + (i % 3) * 340, cy = y + 40 + Math.floor(i / 3) * 170;
      body += `<rect x="${cx}" y="${cy}" width="96" height="96" rx="22" fill="${hex}" stroke="#d4d4d8"/>`;
      body += text(name, cx + 112, cy + 30, 18, '#0b0b0d', { weight: 600 });
      body += text(name === 'Tile' ? `${COLOR.tileTop} – ${COLOR.tileBottom}` : hex, cx + 112, cy + 58, 16, MUTED);
      if (lch) body += text(`oklch(${lch[0]} ${lch[1]} ${lch[2]})`, cx + 112, cy + 84, 14, MUTED);
      if (name === 'Tile') body += text(`oklch L ${OK.tileTop[0]} – ${OK.tileBottom[0]}, hue ${OK.tileTop[2]}`, cx + 112, cy + 84, 14, MUTED);
    });
    const my = y + 380;
    body += place(read('mark-mono.svg'), M + 40, my, 150).s;
    body += plate(M + 230, my - 10, 170, 170, '#0b0b0d', 16) + place(read('mark-mono-white.svg'), M + 240, my, 150).s;
    body += text('one colour: the lens is cut out', M + 440, my + 70, 18, '#0b0b0d', { weight: 600 });
    body += text('mark-mono.svg, mark-mono-white.svg', M + 440, my + 98, 16, MUTED);
    // the surface: og-image
    const og = readFileSync(join(B, 'og-image.png'));
    body += `<clipPath id="ogc"><rect x="${M + CW + G}" y="${y}" width="${CW}" height="${h}" rx="20"/></clipPath><image href="${dataUri(og)}" x="${M + CW + G}" y="${y}" width="${CW}" height="${f2(CW * 630 / 1200)}" clip-path="url(#ogc)"/>`;
    y += h + G;
  }
  // 7. README headers on GitHub's light and dark page
  {
    const h = 264;
    body += plate(M, y, CW, h, '#ffffff') + plate(M + CW + G, y, CW, h, '#0d1117');
    body += place(read('readme-header-light.svg'), M + (CW - 880) / 2, y + 32, 880).s + place(read('readme-header-dark.svg'), M + CW + G + (CW - 880) / 2, y + 32, 880).s;
    y += h + M;
  }
  const svg = svgOf(W, y, `<rect width="${W}" height="${y}" fill="#ececef"/>` + body);
  writeFileSync(join(B, 'board.png'), render(svg, W).png());
  console.log('board.png', W, 'x', y);
}

// ================================================================ compare.png
{
  const A = join(B, '..'); // brand/alternatives: field/ und continuum/ liegen neben glass/
  const dirs = [
    { name: 'Glass', tag: 'chosen', dir: B, idea: 'A world behind a pane of glass: Welt, seen through', idea2: 'Velt’s squircle. The lens is the world through the pane.', score: 'craft 85 · idea 4 · system 5 · ownership 4 · poster 4', look: 'one-colour lookalike: 0.73 mintlify (unrelated)' },
    { name: 'Field', tag: 'runner-up', dir: join(A, 'field'), idea: 'Radius = distance: a sharp square and two bands', idea2: 'of its own distance field. Corners round with distance.', score: 'craft 70 · idea 5 · system 5 · ownership 2 · poster 4', look: 'reads as Square / a target; bands merge at 32 px' },
    { name: 'Continuum', tag: 'runner-up', dir: join(A, 'continuum'), idea: 'Feld › Velt › Welt: square, squircle, circle', idea2: 'stepping down the diagonal, each in front of the last.', score: 'craft 75 · idea 4 · system 4 · ownership 3 · poster 3', look: 'lookalike 0.76 spectrum; reads as layers / copy' },
  ];
  const W = 2400, M = 64, G = 32, CW = (W - 2 * M - 2 * G) / 3;
  let body = '', H = 0;
  dirs.forEach((D, i) => {
    const x = M + i * (CW + G), r = (f) => readFileSync(join(D.dir, f), 'utf8');
    let y = M;
    body += text(D.name, x, y + 40, 40, '#0b0b0d', { weight: 600 });
    body += text(D.tag, x + CW, y + 40, 20, D.tag === 'chosen' ? COLOR.blue : MUTED, { anchor: 'end', weight: 600 });
    body += text(D.idea, x, y + 80, 19, '#3f3f46') + text(D.idea2, x, y + 106, 19, '#3f3f46');
    y += 132;
    // icon at 384
    body += plate(x, y, CW, 440, '#e4e4e8') + place(r('app-icon.svg'), x + (CW - 384) / 2, y + 28, 384).s;
    y += 440 + 16;
    // true sizes on dark and light
    let small;
    try { small = r('app-icon-small.svg'); } catch { small = r('app-icon.svg'); }
    for (const bg of ['#1e1e22', '#f4f4f6']) {
      body += plate(x, y, CW, 176, bg);
      let xx = x + 32;
      for (const s of [128, 64, 32, 16]) { body += place(s <= 32 ? small : r('app-icon.svg'), xx, y + 24 + (128 - s) / 2, s).s; xx += s + 40; }
      const p = render(small, 16, bg).png();
      body += img(p, x + CW - 32 - 128, y + 24, 128, 128, true);
      y += 176 + 12;
    }
    y += 4;
    // the mark on light and dark, one colour
    const hw = (CW - 12) / 2;
    body += plate(x, y, hw, 300, LIGHT) + plate(x + hw + 12, y, hw, 300, DARK);
    body += place(r('mark.svg'), x + hw / 2 - 110, y + 40, 220).s + place(r('mark-dark.svg'), x + hw + 12 + hw / 2 - 110, y + 40, 220).s;
    y += 300 + 12;
    body += plate(x, y, CW, 200, '#ffffff') + place(r('mark-mono.svg'), x + 40, y + 30, 140).s;
    body += text('one colour', x + 220, y + 96, 18, MUTED);
    y += 200 + 12;
    // lockups
    for (const [f, bg] of [['lockup-light.svg', LIGHT], ['lockup-dark.svg', DARK]]) {
      const s = r(f), lw = 480, lh = lw * ratio(s);
      body += plate(x, y, CW, 190, bg) + place(s, x + (CW - lw) / 2, y + (190 - lh) / 2, lw).s;
      y += 190 + 12;
    }
    y += 12;
    body += text(D.score, x, y + 24, 19, '#0b0b0d', { weight: 600 }) + text(D.look, x, y + 54, 17, MUTED);
    H = Math.max(H, y + 54 + M);
  });
  const svg = svgOf(W, H, `<rect width="${W}" height="${H}" fill="#ececef"/>` + body);
  writeFileSync(join(B, 'compare.png'), render(svg, W).png()); // neben board.png, brand/alternatives/compare.png gehört der schnellen Richtung
  console.log('compare.png', W, 'x', H);
}
