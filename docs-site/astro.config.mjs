// Velt-Doku mit Astro Starlight. Die Seiten unter guide/, start/, reference/ und ai/ (außer
// ai/index.md) erzeugt scripts/sync-guide.mjs aus dem Guide – siehe dort.
// Ausgabe: ../website/docs (die statische Website hat keinen Build-Schritt beim Deploy).
import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';
import starlightLlmsTxt from 'starlight-llms-txt';
import { readFileSync, existsSync } from 'node:fs';

const SITE = 'https://velt.edgarkessler.de';
const REPO = 'https://github.com/velt-rs/velt';

const CONTENT = new URL('./src/content/docs/', import.meta.url);

// Seitenliste für llms.txt: Titel und Beschreibung aus dem Frontmatter, Reihenfolge wie in
// der Seitenleiste, Link auf die Markdown-Fassung. (Läuft nach sync-guide, siehe package.json.)
function pageIndex(sidebar) {
  const lines = [];
  const visit = (items, group) => {
    for (const item of items) {
      if (typeof item === 'string') {
        const file = ['md', 'mdx'].map((ext) => new URL(`${item}.${ext}`, CONTENT)).find((u) => existsSync(u));
        if (!file) continue;
        const fm = readFileSync(file, 'utf8').split('---')[1] ?? '';
        const field = (k) => {
          const v = new RegExp(`^${k}: (.*)$`, 'm').exec(fm)?.[1]?.trim() ?? '';
          return v.startsWith('"') ? JSON.parse(v) : v;
        };
        lines.push(`- [${field('title')}](${SITE}/docs/${item}.md)${group ? ` (${group})` : ''}: ${field('description')}`);
      } else if (item.items) {
        visit(item.items, item.label);
      } else if (item.link?.startsWith('/')) {
        const slug = item.link.replace(/^\/|\/$/g, '') || 'index';
        const file = ['md', 'mdx'].map((ext) => new URL(`${slug === 'index' ? 'index' : `${slug}/index`}.${ext}`, CONTENT)).find((u) => existsSync(u));
        if (!file) continue;
        const fm = readFileSync(file, 'utf8').split('---')[1] ?? '';
        const title = /^title: (.*)$/m.exec(fm)?.[1] ?? item.label;
        const desc = /^description: (.*)$/m.exec(fm)?.[1] ?? '';
        lines.push(`- [${title}](${SITE}/docs/${slug}.md)${group ? ` (${group})` : ''}: ${desc}`);
      }
    }
  };
  visit(sidebar);
  return lines.join('\n');
}

const sidebar = [
  { label: 'Overview', link: '/' },
  {
    label: 'Start',
    items: ['start/installation', 'start/quickstart', 'start/mental-model'],
  },
  {
    label: 'Guides',
    items: [
      {
        label: 'Building UI',
        items: [
          'guide/layout-and-styling',
          'guide/components',
          'guide/widgets-catalog',
          'guide/theming-and-motion',
          'guide/images-and-vector',
        ],
      },
      {
        label: 'State and input',
        items: ['guide/state-and-data', 'guide/routing-forms-i18n', 'guide/text-input-and-accessibility'],
      },
      {
        label: 'Desktop apps',
        items: ['guide/multiple-windows', 'guide/desktop-integration', 'guide/packaging-and-updates'],
      },
      { label: 'Testing', items: ['guide/testing-and-headless'] },
      'guide/recipes',
    ],
  },
  {
    label: 'AI agents',
    items: [{ label: 'Overview', link: '/ai/' }, 'ai/mcp', 'ai/devtools', 'ai/cloud-agents'],
  },
  {
    label: 'Reference',
    items: [
      'reference/api-index',
      'reference/cli',
      'reference/troubleshooting',
      { label: 'Rust API on docs.rs', link: 'https://docs.rs/velt/latest/velt/', attrs: { target: '_blank' } },
      'reference/llms',
    ],
  },
];

export default defineConfig({
  site: SITE,
  base: '/docs',
  trailingSlash: 'always',
  outDir: '../website/docs',
  build: { format: 'directory' },
  integrations: [
    starlight({
      title: 'Velt',
      // Fehlende Seiten fängt die 404.html der Website ab.
      disable404Route: true,
      description:
        'Documentation for Velt, the GPU-native desktop UI framework in pure Rust: declarative views from signals, shadcn/ui components and Tailwind classes, spring animations, a headless test runner and signed delta updates.',
      logo: { src: './src/assets/mark.svg', alt: 'Velt' },
      favicon: '/favicon.svg',
      titleDelimiter: '·',
      social: [{ icon: 'github', label: 'GitHub', href: REPO }],
      editLink: { baseUrl: `${REPO}/edit/main/docs-site/` },
      customCss: ['./src/styles/velt.css'],
      components: {
        ThemeProvider: './src/components/ThemeProvider.astro',
        ThemeSelect: './src/components/ThemeSelect.astro',
        PageTitle: './src/components/PageTitle.astro',
        SocialIcons: './src/components/SocialIcons.astro',
      },
      head: [
        { tag: 'meta', attrs: { name: 'theme-color', content: '#08090a' } },
        // Für Agenten: Index und Volltext der Doku als Markdown.
        { tag: 'link', attrs: { rel: 'alternate', type: 'text/plain', title: 'llms.txt', href: '/docs/llms.txt' } },
      ],
      expressiveCode: {
        themes: ['github-dark-default', 'github-light'],
        styleOverrides: {
          borderRadius: '10px',
          borderColor: 'var(--velt-line)',
          codeFontFamily: 'ui-monospace, SFMono-Regular, Menlo, Consolas, monospace',
          uiFontFamily: 'var(--sl-font)',
          frames: { shadowColor: 'transparent' },
        },
      },
      sidebar,
      plugins: [
        starlightLlmsTxt({
          projectName: 'Velt',
          description:
            'Velt is a GPU-native desktop UI framework in pure Rust for macOS, Windows and Linux: declarative views built from signals, shadcn/ui components and Tailwind classes, spring animations, a headless test runner (screenshots, scripted clicks, UI-tree dumps) and signed delta updates.',
          details: [
            '- Start a project with `cargo install velt-cli && velt new my-app && cd my-app && velt dev`, or add the library with `cargo add velt`.',
            '- Everything an app needs is in `use velt::prelude::*;`. The UI is a function of signals: handlers change a `Signal`, Velt rebuilds the view.',
            '- Every app binary can test itself without a window: `--screenshot shot.png`, `--script "click-id save; assert-text Saved"`, `--dump-tree`.',
            '- Offline docs that match the installed CLI: `velt docs`, `velt docs --search "<terms>"`, `velt docs --llms`.',
            `- Every page is also available as Markdown: append \`.md\` to its URL without the trailing slash, e.g. ${SITE}/docs/guide/components.md.`,
            '',
            'Pages (Markdown versions):',
            '',
            pageIndex(sidebar),
          ].join('\n'),
          optionalLinks: [
            { label: 'API reference', url: 'https://docs.rs/velt/latest/velt/', description: 'crate documentation on docs.rs' },
            { label: 'Source code', url: REPO, description: 'repository with examples and the guide sources (crates/velt/src/guide/)' },
          ],
          customSets: [
            { label: 'Start', paths: ['start/**'], description: 'installation, quickstart and the mental model' },
            { label: 'Guides', paths: ['guide/**'], description: 'every guide chapter: layout, components, widgets, state, routing, input, theming, images, windows, desktop integration, testing, packaging, recipes' },
            { label: 'AI agents', paths: ['ai/**'], description: 'velt mcp, the devtools protocol and cloud/CI setups for coding agents' },
            { label: 'Reference', paths: ['reference/**'], description: 'API index, CLI and troubleshooting' },
          ],
          promote: ['index*', 'start/**'],
          demote: ['reference/llms*'],
          exclude: ['reference/llms'],
        }),
      ],
    }),
  ],
});
