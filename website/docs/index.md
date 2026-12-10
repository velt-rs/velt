# Velt documentation

> Velt is a GPU-native desktop UI framework in pure Rust for macOS, Windows and Linux. Start here for installation, the guides, the AI agent tools and the reference.

Source: https://velt.edgarkessler.de/docs/

Velt is a GPU-native desktop UI framework in pure Rust for macOS, Windows and Linux: declarative views built from signals, shadcn/ui components and Tailwind classes, spring animations, a headless test runner (screenshots, scripted clicks, UI-tree dumps) and signed delta updates.

A view function builds an `Element` tree from signals; Velt lays it out, paints it into one GPU scene and rebuilds only when state changed. Everything an app needs is in `use velt::prelude::*;`.

```sh
cargo install velt-cli
velt new my-app
cd my-app
velt dev
```

## Start

- [Installation](https://velt.edgarkessler.de/docs/start/installation/): The velt CLI and a Rust toolchain with one command, on macOS, Linux and Windows.
- [Quickstart](https://velt.edgarkessler.de/docs/start/quickstart/): Create a project, run it with live reload and check it headless with a screenshot.
- [Mental model](https://velt.edgarkessler.de/docs/start/mental-model/): One view function, signals, and why Velt only repeats work when something changed.
- [Recipes](https://velt.edgarkessler.de/docs/guide/recipes/): Copy-paste solutions for app shells, forms, tables, settings, toasts and more.

## Guides

- [Layout and styling](https://velt.edgarkessler.de/docs/guide/layout-and-styling/): Rows, columns, grids, spacing and colors, with builder methods or Tailwind classes.
- [Components](https://velt.edgarkessler.de/docs/guide/components/): Plain functions that return an Element, with hooks for local state.
- [Widgets catalog](https://velt.edgarkessler.de/docs/guide/widgets-catalog/): Every built-in widget and kit component with a short example.
- [State and data](https://velt.edgarkessler.de/docs/guide/state-and-data/): Signals, memos, background loading, persistence, files and the clipboard.
- [Testing and headless](https://velt.edgarkessler.de/docs/guide/testing-and-headless/): UI tests with cargo test, and screenshots, scripts and UI trees from every app binary.
- [Packaging and updates](https://velt.edgarkessler.de/docs/guide/packaging-and-updates/): velt bundle for every system and signed delta updates.

## For AI agents

- [AI agents overview](https://velt.edgarkessler.de/docs/ai/): Let your coding agent build, run, see and drive your app.
- [MCP server](https://velt.edgarkessler.de/docs/ai/mcp/): velt mcp: setup for Claude Code, Codex and Cursor, and every velt_* tool.
- [Docs for LLMs](https://velt.edgarkessler.de/docs/reference/llms/): llms.txt, the whole docs in one file, and every page as Markdown.
- [The velt CLI](https://velt.edgarkessler.de/docs/reference/cli/): Every command: new, dev, add, docs, devtools, mcp, bundle, release and more.
