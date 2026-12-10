#!/usr/bin/env node
// Prüft nach dem Bau alle internen Links der Doku (../website/docs): Ziel vorhanden, Anker
// vorhanden. Links auf die übrige Website (/, /ai.html …) müssen in website/ existieren.
// Exit 1 bei kaputten Links.
import { readFileSync, readdirSync, existsSync, statSync } from 'node:fs';
import { join, resolve, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const WEBSITE = resolve(dirname(fileURLToPath(import.meta.url)), '../../website');
const DOCS = join(WEBSITE, 'docs');

const html = [];
(function walk(dir) {
  for (const name of readdirSync(dir)) {
    const p = join(dir, name);
    if (statSync(p).isDirectory()) {
      if (name !== 'pagefind' && name !== '_astro') walk(p);
    } else if (name.endsWith('.html')) html.push(p);
  }
})(DOCS);

const idsCache = new Map();
function ids(file) {
  if (!idsCache.has(file)) {
    const s = readFileSync(file, 'utf8');
    idsCache.set(file, new Set([...s.matchAll(/\sid="([^"]+)"/g)].map((m) => m[1])));
  }
  return idsCache.get(file);
}

/** URL-Pfad → Datei in website/ (oder null). */
function fileFor(path) {
  const p = decodeURIComponent(path);
  const candidates = p.endsWith('/') ? [join(WEBSITE, p, 'index.html')] : [join(WEBSITE, p), join(WEBSITE, p, 'index.html')];
  return candidates.find((c) => existsSync(c) && statSync(c).isFile()) ?? null;
}

const broken = [];
for (const file of html) {
  if (file.endsWith('404.html')) continue;
  const page = '/' + file.slice(WEBSITE.length + 1).replace(/index\.html$/, '');
  const src = readFileSync(file, 'utf8');
  for (const [, href] of src.matchAll(/<a\s[^>]*?href="([^"]+)"/g)) {
    if (/^[a-z]+:/i.test(href) || href.startsWith('//')) continue;
    const url = new URL(href.replaceAll('&amp;', '&'), `https://x${page}`);
    const target = url.pathname === page ? file : fileFor(url.pathname);
    if (!target) {
      broken.push(`${page}: ${href} (Ziel fehlt)`);
      continue;
    }
    const anchor = decodeURIComponent(url.hash.slice(1));
    if (anchor && target.endsWith('.html') && !ids(target).has(anchor)) broken.push(`${page}: ${href} (Anker fehlt)`);
  }
}

if (broken.length) {
  console.error(`check-links: ${broken.length} kaputte Links:\n  ${[...new Set(broken)].join('\n  ')}`);
  process.exit(1);
}
console.log(`check-links: ${html.length} Seiten, alle internen Links in Ordnung`);
