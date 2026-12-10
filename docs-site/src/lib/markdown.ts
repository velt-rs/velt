// Markdown-Fassung jeder Seite: /docs/<slug>.md (Startseite: /docs/index.md).
import type { CollectionEntry } from 'astro:content';

export const markdownSlug = (id: string) => (id === '' || id === 'index' ? 'index' : id.replace(/\/index$/, ''));
export const markdownPath = (id: string) => `${import.meta.env.BASE_URL.replace(/\/$/, '')}/${markdownSlug(id)}.md`;

const SITE = 'https://velt.edgarkessler.de';

/** Seite als eigenständiges Markdown: Titel, Zusammenfassung, Quelle, Inhalt. */
export function toMarkdown(entry: CollectionEntry<'docs'>): string {
	const { title, description } = entry.data;
	let body = (entry.body ?? '')
		.replace(/<!--[\s\S]*?-->\n?/g, '')
		// MDX-Seiten (die Startseite): Importe weg, LinkCards als Listenpunkte.
		.replace(/^import .*\n/gm, '')
		.replace(
			/^[ \t]*<LinkCard\s+title="([^"]*)"\s+href="([^"]*)"\s+description="([^"]*)"\s*\/>/gm,
			(_, t, h, d) => `- [${t}](${h}): ${d}`,
		)
		.replace(/^\s*<\/?CardGrid[^>]*>\s*$/gm, '')
		.replace(/\n{3,}/g, '\n\n')
		.trim();
	// Seiteninterne Links absolut machen, damit die Datei auch losgelöst funktioniert.
	body = body.replace(/\]\((\/docs\/[^)\s]*)\)/g, `](${SITE}$1)`);
	const url = `${SITE}/docs/${entry.id === 'index' ? '' : `${markdownSlug(entry.id)}/`}`;
	return `# ${title}\n\n${description ? `> ${description}\n\n` : ''}Source: ${url}\n\n${body}\n`;
}
