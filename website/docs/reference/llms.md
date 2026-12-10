# Docs for LLMs

> The Velt documentation in the forms a model reads fastest — `llms.txt`, the whole docs in one Markdown file, every page as Markdown, and offline search with the `velt` CLI.

Source: https://velt.edgarkessler.de/docs/reference/llms/

Velt's names are close to shadcn/ui and Tailwind, but not identical. Agents do best when they look
things up first, so these docs come in forms that fit a model's context window.

## Files for the whole site

| URL | What it is |
|---|---|
| [`/docs/llms.txt`](https://velt.edgarkessler.de/docs/llms.txt) | Index in the [llmstxt.org](https://llmstxt.org/) format: one line per page, plus links to the files below |
| [`/docs/llms-full.txt`](https://velt.edgarkessler.de/docs/llms-full.txt) | Every page of these docs in one Markdown file |
| [`/docs/llms-small.txt`](https://velt.edgarkessler.de/docs/llms-small.txt) | The same, compacted for smaller context windows |
| [`/llms.txt`](/llms.txt) | Index of the guide chapters (generated from the guide by `scripts/build-llms.sh`) |
| [`/llms-full.txt`](/llms-full.txt) | The whole guide in one Markdown file, identical to `velt docs --llms` |

## Every page as Markdown

Every page is also served as plain Markdown: take its URL, drop the trailing slash and append
`.md`. For example [`/docs/guide/components.md`](https://velt.edgarkessler.de/docs/guide/components.md) for
[Components](https://velt.edgarkessler.de/docs/guide/components/), and [`/docs/index.md`](https://velt.edgarkessler.de/docs/index.md) for the overview.
The **Copy page** button next to each page title copies that Markdown to the clipboard; **.md**
opens it.

Rust samples in these files are the guide's doctests with the hidden setup lines removed, so they
show exactly the code an app needs.

## Offline, for the installed version

The `velt` CLI carries the guide for the version you have installed:

```sh
velt docs                       # list the chapters
velt docs --search "modal form" # the best-matching sections with working examples
velt docs --llms                # the whole guide as one Markdown file
```

The MCP server offers the same search as the `velt_docs` tool, see [MCP server](https://velt.edgarkessler.de/docs/ai/mcp/).
Every project from `velt new` also starts with an `AGENTS.md`, a `CLAUDE.md` and a `.mcp.json`.
