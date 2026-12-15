# AGENTS.md — working on Velt itself

This file is for coding agents (and humans) changing the Velt framework in this repository.
Building an *app* with Velt? Read the guide instead: `velt docs`, `crates/velt/src/guide/`, or
<https://docs.rs/velt/latest/velt/guide/index.html>. New projects get their own app-level
`AGENTS.md` from `velt new`.

Velt is a GPU-native desktop UI framework in pure Rust: a view function builds an `Element`
tree from signals; Velt lays it out, paints it into one GPU scene (wgpu) and rebuilds only when
state changed. It has layout primitives, core widgets, a Tailwind class parser, springs and a
headless test runner. The component kit and signed delta updater are opt-in. Background and
design decisions: `ARCHITECTURE.md`
(German).

## Repository map

| Path | What lives there |
|---|---|
| `crates/velt-core` | no dependencies: `Signal` (`signal.rs`), geometry (`geom.rs`), OKLCH `Color` (`color.rs`), `Spring` (`motion.rs`), hot-patch registry for `velt dev` (`hot.rs`), devtools discovery files shared by app and CLI (`devtools.rs`) |
| `crates/velt-text` | text shaping and layout cache on cosmic-text, `FontFamily`, `TextAlign` |
| `crates/velt-render` | wgpu renderer: scene (`scene.rs`), pipelines (`renderer.rs`), glyph atlas, WGSL shaders in `shaders/`, adapter choice for offscreen rendering incl. software GPUs (`offscreen.rs`) |
| `crates/velt-ui` | the UI runtime: `element.rs` (builder API), `layout.rs`, `paint.rs`, `ui.rs` (frame loop, input, focus, hit-testing, tree dump), `component.rs` (hooks, memo), `widgets.rs` (core widgets), `theme.rs`, `tw.rs` (Tailwind parser), `style.rs`, `overlay.rs` (portals), `charts.rs`, `form.rs`, `router.rs`, `i18n.rs`, `a11y.rs`, `inspector.rs`, `devtools.rs` (selectors, tree text/JSON, logs for the devtools) |
| `crates/velt-kit` | optional component kit (feature `kit`): toasts, menus, pickers (combobox, date), overlays (sheet, drawer, hover card), navigation, inputs, glyphs, `Date` |
| `crates/velt-shell` | platform layer: `App` + winit event loop (`lib.rs`), headless runner and server (`headless.rs`), one command executor for script steps and live devtools commands (`devtools_exec.rs`), the devtools endpoint (`devtools.rs`), macOS specifics, AccessKit bridge, `cloud`, `os`, `secrets`, in-app updater (`updater.rs`) |
| `crates/velt-update` | update library: manifest, Ed25519 keys, bsdiff patches, atomic bundle swap, rollback guard (installs into macOS `.app` bundles, on Windows through the installer; Linux checks only), `build.rs` embeds the config `velt bundle` passes in from flags or `[package.metadata.velt.updates]` (`Config::embedded`, `Config::embedded_auto_update`) |
| `crates/velt-build` | build-script helper for apps (`velt new` adds it): icon and version info into the Windows `.exe` as a pure-Rust `.res`; no-op elsewhere |
| `crates/velt` | facade crate: re-exports, `prelude`, crate docs (`lib.rs`) and the **guide** (`src/guide/*.md`) |
| `crates/velt-cli` | the `velt` binary: `main.rs` (dispatch, `velt --help`, keygen), `release.rs` (`velt release`), `publish.rs` + `github.rs` (`velt publish`: GitHub Releases over the REST API, local mirror), `updates.rs` (`velt updates init`, release workflow), `appmeta.rs` (`[package.metadata.velt]`), `bundle/` (`velt bundle`/`install` per host OS: `macos.rs` .app/.dmg/signing, `windows.rs` .zip/Inno Setup, `linux.rs` .tar.gz/.deb/AppImage, `icon.rs`, `archive.rs`), `new.rs` + `extras.rs` (`velt new`, project extras), `templates/project-extras/` (AGENTS.md, CLAUDE.md, .mcp.json, CI, devcontainer for new projects), `registry.rs` (add, list, search, installable component sources), `plugin.rs` (plugin template), `dev.rs` (`velt dev`), `docs.rs` + `guide/` (`velt docs`, generated copy of the guide), `doctor.rs`, `selfupdate.rs`, `devtools_cli.rs` (`velt devtools`), `mcp.rs` + `mcp/` (`velt mcp`) |
| `examples/hello` | minimal app used by CI click tests |
| `examples/showcase` | every component on pages (`--page overview|components|motion|lists|typography|glass|media|data|controls|kit`) |
| `examples/good-harness`, `examples/bench-app`, `examples/bench` | larger demo app and benchmarks (not published) |
| `examples/harness` | Good Harness rebuilt as a real chat app: Claude Code, Codex and Antigravity through their CLIs (`claude`, `codex`, `agy`); `--demo` shows sample chats without starting an agent (not published) |
| `website/` | static website, `llms.txt`, `llms-full.txt` (generated), `docs/` (built docs site, generated) |
| `docs-site/` | docs website source (Astro Starlight); pages generated from the guide by `docs-site/scripts/sync-guide.mjs` |
| `scripts/build-llms.sh` | regenerates `velt-cli/guide/` and the llms files from the guide |
| `docs/ai/` | for AI agents: `devtools.md` (endpoint protocol, `velt devtools`), `mcp.md` (`velt mcp` tools), `cloud-agents.md` (containers, CI, software rendering) |
| `docker/dev/Dockerfile`, `.devcontainer/`, `scripts/cloud-setup.sh` | dev image and setup for machines without GPU or display (Codespaces, cloud agents, CI) |
| `install.sh`, `install.ps1`, `docs/install.md` | one-line installers for the CLI |
| `scripts/release.sh`, `scripts/release-package.sh`, `scripts/release-rehearsal.sh`, `docs/release.md` | release checks, archives, a full local rehearsal; `.github/workflows/release.yml` and `docker.yml` |

Dependencies point downwards only: `velt-text` and `velt-render` build on `velt-core`;
`velt-ui` on those three; `velt-kit` and `velt-shell` on `velt-ui` (the shell also on
`velt-update`); the `velt` facade on everything. `velt-cli` uses `velt-core` and `velt-update`;
`velt-build` has no dependencies and nothing in the workspace depends on it (apps use it in
`[build-dependencies]`).

## Where to change what

| Task | Files to touch |
|---|---|
| new element builder method | `velt-ui/src/element.rs` (+ `style.rs`/`layout.rs`/`paint.rs` if it needs new data) |
| new core widget | `velt-ui/src/widgets.rs` → it is in the prelude via `widgets::*` |
| new kit component | `velt-kit/src/<area>.rs`, export in `velt-kit/src/lib.rs` **and** add it to the explicit kit list in `crates/velt/src/lib.rs` (`prelude`) |
| new Tailwind class | `parse_token` in `velt-ui/src/tw.rs` + the class table in guide chapter 03 (`scripts/build-llms.sh --check` fails otherwise) |
| new theme token | `velt-ui/src/theme.rs` (`Theme` fields, `token()`, `token_names()`, CSS parsing) |
| new headless script step or flag | `velt-shell/src/headless.rs` / `devtools_exec.rs` (parser, validation, tests) + guide chapter 10 |
| new devtools command | `velt-shell/src/devtools_exec.rs`, then `velt-cli/src/devtools_cli.rs`, the MCP tool in `velt-cli/src/mcp/tools.rs` and `docs/ai/devtools.md` / `mcp.md` |
| new CLI command or flag | `velt-cli/src/main.rs` (`COMMANDS`, dispatch, `HELP`) + the command's own `print_help` + guide chapter 11 |
| files every new project gets | `velt-cli/templates/project-extras/` (placeholders in `extras.rs`) |
| MSRV | `rust-version` in `Cargo.toml` and the copies in `install.sh`, `install.ps1`, `scripts/cloud-setup.sh`, guide chapter 01, this file, `docs/ai/cloud-agents.md` (`scripts/release.sh check` and a `velt doctor` test compare them) |
| text shown to users | built-in strings go through `i18n` keys with English and German texts |

Every public API change also updates the guide (chapters 05/15 list every widget and prelude
item) — see "Documentation" below.

## Build, test, check

The CI (`.github/workflows/ci.yml`) runs on macOS, Windows and Linux with
`RUSTFLAGS=-D warnings`. Run the same gates locally before you finish:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked
cargo clippy --workspace --all-targets --all-features --locked
cargo clippy -p velt -p velt-shell --no-default-features --locked
cargo test --workspace --all-features --locked
scripts/build-llms.sh --check
```

Faster loops while working on one crate: `cargo test -p velt-ui`, `cargo test -p velt --doc`
(the guide's code samples), `cargo clippy -p velt-cli --all-targets -- -D warnings`.
Linux needs `libxkbcommon-dev libwayland-dev libx11-dev libxcursor-dev libxrandr-dev libxi-dev
libdbus-1-dev pkg-config`. The toolchain is stable Rust, edition 2024, MSRV 1.89 (CI job `msrv`
checks the workspace with exactly that version). Without GPU or display (containers, cloud
agents): `bash scripts/cloud-setup.sh` or the dev image, see `docs/ai/cloud-agents.md`.

The CLI also ships for Windows and Linux: `scripts/release-cross-clippy.sh` runs clippy for
`velt-cli`, `velt-update` and `velt-build` (with their tests) on `x86_64-pc-windows-msvc` and
`x86_64-unknown-linux-gnu` from any host (stand-ins replace the target C compiler that `qbsdiff`'s
C code would need; details in `docs/release.md`).

Workflows (`.github/workflows/*.yml`) are linted with actionlint:
`docker run --rm -v "$PWD:/repo:ro" --workdir /repo rhysd/actionlint:latest`.

## Visual verification (headless)

Every Velt binary renders without a window. Use it after any visual change — look at the
PNG, don't assume:

```sh
cargo run -p hello -- --screenshot /tmp/hello.png
cargo run -p showcase -- --screenshot /tmp/kit.png --page kit --size 1320x900
cargo run -p showcase -- --screenshot /tmp/kit-dark.png --page kit --script "theme dark; wait 30"
cargo run -p hello -- --script "click-text +1; click-text +1; wait 10; assert-text 2" --dump-tree /tmp/tree.json
```

Script steps, flags, exit codes and the tree schema are in guide chapter 10
(`velt docs testing`). CI renders the showcase pages and runs click tests in the `headless` job
(macOS with Metal, Linux with software rendering, `--locale de-DE`); keep those scripts passing.
Screenshots in `docs/screenshots/` are committed on purpose; other `*.png` files are git-ignored.
No GPU? `VELT_GPU=software` with Mesa's lavapipe installed renders the same way.

To drive a *running* app instead of a one-shot script, start it with devtools and talk to it:

```sh
cargo run -p velt-cli -- dev --bin hello           # or without a window: VELT_HEADLESS=1 cargo run -p hello
cargo run -p velt-cli -- devtools tree             # UI tree with #test_ids and coordinates
cargo run -p velt-cli -- devtools click "Dialog testen"
cargo run -p velt-cli -- devtools screenshot /tmp/now.png
```

`velt mcp` offers the same as MCP tools (`docs/ai/mcp.md`); `velt_run {"bin": "showcase"}`
starts an example of this workspace.

## Conventions

- **Language:** code comments, doc comments in the engine crates and commit messages are
  **German**. Everything a user reads is **English**: CLI output (help, progress, errors,
  hints), runtime warnings and errors of the libraries, panic messages, `velt::testing`
  failures, devtools/MCP responses, files `velt new`/`velt add` generate, and the documentation
  for app developers (the guide in `crates/velt/src/guide/`, the `velt` crate front page,
  `llms.txt`). Built-in UI strings exist in English and German via `i18n` keys. Keep messages
  short and put the fix in them.
- **Formatting:** `rustfmt.toml` (max width 120, `use_small_heuristics = "Max"`); run
  `cargo fmt --all`.
- **Lints:** no warnings; clippy must pass in all three feature configurations above.
- **Tests:** logic gets unit tests next to the code (`#[cfg(test)] mod tests`); UI behavior gets
  a test through `Ui` (see the tests at the end of `velt-ui/src/ui.rs`) or a headless script.
- **API style:** builder methods take `f32` in logical points; widget labels take `&str`, text
  helpers take `impl IntoText`; two-way bound widgets take a `Signal`; handlers are
  `Fn(..) + 'static`. Prefer extending existing builders over new parallel APIs.
- **Performance:** idle apps render no frames; don't add per-frame work to the idle path, and
  keep `velt-core` dependency-free.
- **Commits:** the orchestrating human/agent commits; keep changes focused and describe them in
  German.

## Documentation

- The guide in `crates/velt/src/guide/NN-*.md` is the single source for app-developer docs. It
  is compiled into rustdoc as `velt::guide::*` and every Rust code block is a doctest
  (`no_run` for code that opens a window; hidden `# ` lines for setup). Feature-gated samples
  wrap their code in `# velt::__doc_cloud! {` … `# }` (also `__doc_kit!`, `__doc_updater!`, `__doc_secrets!`).
- After editing the guide: `cargo test -p velt --doc`, `cargo test -p velt --doc --features full`,
  then `scripts/build-llms.sh` (regenerates `crates/velt-cli/guide/`, `website/llms.txt`,
  `website/llms-full.txt`) and commit the generated files. A new chapter also needs an entry in
  `crates/velt/src/guide/mod.rs` and `crates/velt-cli/src/docs.rs`.
- Chapter format: line 1 `# Title`, line 2 empty, line 3 `> one-line summary`; link chapters
  as `[Text](crate::guide::module_name)`.
- Item docs (`///`) in the engine crates stay short and German; the `velt` crate front page is
  English.
- The docs website (<https://velt.edgarkessler.de/docs/>) is Astro Starlight in `docs-site/`:
  `cd docs-site && npm install && npm run build`. `docs-site/scripts/sync-guide.mjs` (runs before every
  build/dev) turns the guide, `docs/install.md` and `docs/ai/*.md` into pages; only the overview,
  `ai/index.md` and `reference/llms.md` are hand-written there. The build writes
  `website/docs/` (HTML, Pagefind index, `llms.txt`/`llms-full.txt`/`llms-small.txt`, every page
  as `<slug>.md`) and checks all internal links. The website has no build step on deploy, so
  `website/docs/` is committed: rebuild and commit it after every change to the guide or `docs/`.

## Releases

`docs/release.md` describes the whole path. Before a release, rehearse it locally as a fresh user
(installer, `velt doctor`, `velt new`, build, screenshot, `velt dev`, `velt add`, `velt bundle`,
`velt self-update`) – nothing is uploaded:

```sh
scripts/release-rehearsal.sh start        # build, package crates, serve the release locally
scripts/release-rehearsal.sh run          # --no-bundle skips the macOS .app step
scripts/release-rehearsal.sh clean
```
