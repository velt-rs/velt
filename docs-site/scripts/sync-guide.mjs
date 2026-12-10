#!/usr/bin/env node
// Erzeugt die Starlight-Seiten aus den Markdown-Quellen des Repos. Quelle der Wahrheit bleiben:
//
//   crates/velt/src/guide/NN-*.md   der Guide (doc-getestet)          → guide/, start/, reference/
//   docs/install.md                 Installation                      → start/installation.md
//   docs/ai/{mcp,devtools,cloud-agents}.md   für KI-Agenten           → ai/…
//
// Bereinigung wie scripts/build-llms.sh: versteckte Doctest-Zeilen (`# …` in Rust-Blöcken)
// fallen weg, ```rust,no_run & Co. werden zu ```rust, Intra-Doc-Links (crate::guide::…) zeigen
// auf die passende Seite dieser Doku (sonst docs.rs). Zeile 1 (`# Titel`) wird zum
// Frontmatter-Titel, Zeile 3 (`> Zusammenfassung`) zur Beschreibung.
//
// Die erzeugten Dateien sind nicht eingecheckt; ihre Liste steht in
// src/content/docs/.gitignore (schreibt dieses Skript mit). Läuft automatisch vor
// `npm run dev` und `npm run build`.

import { readFileSync, writeFileSync, readdirSync, mkdirSync, rmSync, existsSync } from 'node:fs';
import { dirname, join, relative, resolve, posix } from 'node:path';
import { fileURLToPath } from 'node:url';

const HERE = dirname(fileURLToPath(import.meta.url));
const SITE_DIR = resolve(HERE, '..');
const ROOT = resolve(SITE_DIR, '..');
const GUIDE = join(ROOT, 'crates/velt/src/guide');
const OUT = join(SITE_DIR, 'src/content/docs');
const BASE = '/docs';
const DOCS_RS = 'https://docs.rs/velt/latest/velt';
const REPO = 'https://github.com/velt-rs/velt';

// Kapitel → Seite. Was hier fehlt, landet unter guide/<name>.
const CHAPTER_PAGES = {
  quickstart: 'start/quickstart',
  mental_model: 'start/mental-model',
  cli: 'reference/cli',
  api_index: 'reference/api-index',
  troubleshooting: 'reference/troubleshooting',
};

// Weitere Quellen ohne "> Zusammenfassung"-Zeile: Beschreibung und Titel kommen von hier.
const EXTRA_PAGES = [
  {
    src: 'docs/install.md',
    page: 'start/installation',
    title: 'Installation',
    description:
      'Install the `velt` CLI and a Rust toolchain with one command on macOS, Linux or Windows, other ways to install, prerequisites per system, updating and troubleshooting.',
  },
  {
    src: 'docs/ai/mcp.md',
    page: 'ai/mcp',
    title: 'MCP server',
    description:
      '`velt mcp` is a Model Context Protocol server over stdio: setup, the app session, every `velt_*` tool with example arguments, results, recipes, protocol, troubleshooting and security.',
  },
  {
    src: 'docs/ai/devtools.md',
    page: 'ai/devtools',
    title: 'DevTools',
    description:
      'See and drive a running Velt app: turning the devtools endpoint on, discovery, the protocol, selectors, commands, the UI tree, logs, headless scripts and the `velt devtools` command.',
  },
  {
    src: 'docs/ai/cloud-agents.md',
    page: 'ai/cloud-agents',
    title: 'Cloud agents and CI',
    description:
      'Build, test and screenshot Velt apps without GPU or display: what a Linux machine needs, the Velt dev image, Claude Code on the web, Codex cloud, Codespaces, GitHub Actions and known limits.',
  },
];

// ---------------------------------------------------------------- Kapitel einsammeln

const chapters = readdirSync(GUIDE)
  .filter((f) => /^\d\d-.+\.md$/.test(f))
  .sort()
  .map((file) => {
    const module = file.replace(/^\d\d-/, '').replace(/\.md$/, '').replaceAll('-', '_');
    const page = CHAPTER_PAGES[module] ?? `guide/${module.replaceAll('_', '-')}`;
    return { file, module, page, order: Number(file.slice(0, 2)) };
  });
if (chapters.length === 0) {
  console.error(`sync-guide: keine Kapitel in ${GUIDE}`);
  process.exit(1);
}
const pageOfModule = new Map(chapters.map((c) => [c.module, c.page]));
const pageOfSrc = new Map(EXTRA_PAGES.map((p) => [p.src, p.page]));
const url = (page) => `${BASE}/${page}/`;

// ---------------------------------------------------------------- Bereinigung

/** Versteckte Doctest-Zeilen entfernen, Info-Strings von Rust-Blöcken vereinheitlichen. */
function cleanCode(md) {
  const out = [];
  let code = false;
  let rust = false;
  let blank = 0;
  for (const line of md.split('\n')) {
    // Zäune dürfen eingerückt sein (Code-Block in einer Liste).
    const fence = /^(\s*)```(.*)$/.exec(line);
    if (fence) {
      if (!code) {
        code = true;
        const info = fence[2].trim();
        rust = info === '' || info.startsWith('rust');
        blank = 0;
        out.push(rust ? `${fence[1]}\`\`\`rust` : line);
      } else {
        // Leerzeilen vor dem schließenden Zaun (übrig von versteckten Zeilen) fallen weg.
        code = false;
        rust = false;
        blank = 0;
        out.push(line);
      }
      continue;
    }
    if (code && rust) {
      if (/^[ \t]*#([ \t]|$)/.test(line)) continue;
      if (/^[ \t]*$/.test(line)) {
        blank++;
        continue;
      }
      while (blank > 0) {
        out.push('');
        blank--;
      }
    }
    out.push(line);
  }
  return out.join('\n');
}

/** Links außerhalb von Code-Blöcken umschreiben (fn bekommt das Linkziel). */
function rewriteLinks(md, fn) {
  const parts = md.split(/(^[ \t]*```[\s\S]*?^[ \t]*```)/m);
  return parts
    .map((part, i) => (i % 2 === 1 ? part : part.replace(/\]\(([^)\s]+)\)/g, (m, target) => `](${fn(target)})`)))
    .join('');
}

/** crate::guide::modul[#anker] → Seite dieser Doku, sonst docs.rs. */
function guideLink(target) {
  const m = /^crate::guide(?:::([a-z0-9_]+))?(#.*)?$/.exec(target);
  if (!m) return target;
  const [, module, anchor = ''] = m;
  if (!module) return `${BASE}/${anchor}`;
  const page = pageOfModule.get(module);
  if (page) return url(page) + anchor;
  return `${DOCS_RS}/guide/${module}/index.html${anchor}`;
}

/** Relative Links in docs/…: andere synchronisierte Seiten, sonst die Datei auf GitHub. */
function repoLink(srcRel) {
  return (target) => {
    if (/^[a-z]+:/i.test(target) || target.startsWith('#') || target.startsWith('/')) return target;
    const [path, anchor = ''] = target.split(/(?=#)/);
    const abs = posix.normalize(posix.join(posix.dirname(srcRel), path));
    const page = pageOfSrc.get(abs);
    if (page) return url(page) + anchor;
    const isFile = existsSync(join(ROOT, abs)) && /\.[a-z0-9]+$/i.test(abs);
    return `${REPO}/${isFile ? 'blob' : 'tree'}/main/${abs}${anchor}`;
  };
}

const yaml = (s) => JSON.stringify(s); // JSON-Strings sind gültiges YAML

function frontmatter({ title, description, order, src }) {
  return [
    '---',
    `title: ${yaml(title)}`,
    `description: ${yaml(description)}`,
    ...(order != null ? [`sidebar:`, `  order: ${order}`] : []),
    `editUrl: ${yaml(`${REPO}/edit/main/${src}`)}`,
    '---',
    '',
    `<!-- Erzeugt von docs-site/scripts/sync-guide.mjs aus ${src} – dort ändern, nicht hier. -->`,
    '',
  ].join('\n');
}

// ---------------------------------------------------------------- Schreiben

const written = [];
function write(page, content) {
  const file = join(OUT, `${page}.md`);
  mkdirSync(dirname(file), { recursive: true });
  writeFileSync(file, content);
  written.push(relative(OUT, file));
}

// Alte Ausgabe weg (umbenannte Kapitel sollen nicht liegen bleiben).
const ignoreFile = join(OUT, '.gitignore');
if (existsSync(ignoreFile)) {
  for (const line of readFileSync(ignoreFile, 'utf8').split('\n')) {
    if (line && !line.startsWith('#')) rmSync(join(OUT, line.replace(/^\//, '')), { force: true });
  }
}

const problems = [];
for (const c of chapters) {
  const src = `crates/velt/src/guide/${c.file}`;
  const raw = readFileSync(join(ROOT, src), 'utf8');
  const lines = raw.split('\n');
  const title = /^# (.+)$/.exec(lines[0])?.[1];
  const description = /^> (.+)$/.exec(lines[2] ?? '')?.[1];
  if (!title || lines[1] !== '' || !description) {
    problems.push(`${src}: Zeile 1 '# Titel', Zeile 2 leer, Zeile 3 '> Zusammenfassung' erwartet`);
    continue;
  }
  let body = lines.slice(3).join('\n').replace(/^\n+/, '');
  body = rewriteLinks(cleanCode(body), guideLink);
  if (/\]\(crate::/.test(body)) problems.push(`${src}: Intra-Doc-Link außerhalb von crate::guide`);
  // Titel ohne Markdown-Backticks (`velt` CLI → velt CLI) für <title> und Sidebar.
  const plainTitle = title.replaceAll('`', '');
  write(c.page, frontmatter({ title: plainTitle, description, order: c.order, src }) + body);
}

for (const p of EXTRA_PAGES) {
  const raw = readFileSync(join(ROOT, p.src), 'utf8');
  let body = raw.replace(/^# .*\n+/, '');
  body = rewriteLinks(cleanCode(body), repoLink(p.src));
  write(p.page, frontmatter({ ...p, order: null }) + body);
}

if (problems.length) {
  console.error(`sync-guide: Quellen fehlerhaft:\n  - ${problems.join('\n  - ')}`);
  process.exit(1);
}

writeFileSync(
  ignoreFile,
  [
    '# Erzeugt von docs-site/scripts/sync-guide.mjs – diese Seiten entstehen aus dem Guide',
    '# (crates/velt/src/guide/) und docs/; dort ändern.',
    ...written.sort().map((f) => `/${f}`),
    '',
  ].join('\n'),
);
console.log(`sync-guide: ${written.length} Seiten → docs-site/src/content/docs/`);
