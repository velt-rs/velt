<picture>
  <source media="(prefers-color-scheme: dark)" srcset="brand/readme-header-dark.svg">
  <img alt="Velt: GPU-native desktop UI in pure Rust" src="brand/readme-header-light.svg" width="880">
</picture>

<p align="center">
  <a href="https://github.com/velt-rs/velt/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/velt-rs/velt/actions/workflows/ci.yml/badge.svg"></a>
  <a href="https://crates.io/crates/velt"><img alt="crates.io" src="https://img.shields.io/crates/v/velt.svg"></a>
  <a href="https://docs.rs/velt"><img alt="docs.rs" src="https://img.shields.io/docsrs/velt"></a>
  <img alt="MSRV 1.89" src="https://img.shields.io/badge/rust-1.89%2B-orange.svg">
  <img alt="License: MIT OR Apache-2.0" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg">
</p>

<p align="center">
  <b>Rust desktop apps that look designed and feel instant.</b><br>
  Own renderer, own layout, own animation engine. No WebView, no JavaScript, no Electron.
</p>

<p align="center">
  <a href="https://velt.edgarkessler.de">Website</a> ·
  <a href="https://docs.rs/velt/latest/velt/guide/index.html">Guide</a> ·
  <a href="https://velt.edgarkessler.de/components.html">Components</a> ·
  <a href="https://velt.edgarkessler.de/benchmarks.html">Benchmarks</a> ·
  <a href="https://github.com/velt-rs/velt/discussions">Discussions</a>
</p>

---

```rust
use velt::prelude::*;

fn main() {
    let count = Signal::new(0); // a Copy handle: move it into closures freely

    App::new(move |_cx| {
        col().full().center().gap(16.0)
            .child(text(count.get().to_string()).font_size(72.0).bold().tabular())
            .child(button_primary("+1").on_click(move |_| count.update(|n| *n += 1)))
    })
    .title("Hello Velt")
    .run();
}
```

| | |
|---|---|
| ![Dashboard with the live inspector](docs/screenshots/shadcn-overview.png) | ![Component gallery](docs/screenshots/shadcn-components.png) |
| ![Light mode with a dialog](docs/screenshots/shadcn-light-dialog.png) | ![Command palette](docs/screenshots/shadcn-cmd.png) |
| ![One million rows, virtualised](docs/screenshots/liste-1m.png) | ![Frosted glass](docs/screenshots/glas.png) |

<sub>Every image above was rendered headless by Velt itself (`--screenshot`). The demo app's UI text is German.</sub>

## Why Velt

- **Small and fast.** A finished “hello” app is about **8 MB**, starts in **~90 ms** and uses
  **0 % CPU when idle**: no event, no frame. A dense dashboard frame costs **0.5–1.4 ms** of CPU,
  so 120 Hz has room to spare.
- **Looks good by default.** shadcn/ui themes, OKLCH colours, squircle corners, analytic shadows,
  frosted glass, physical springs, and Tailwind classes via `.tw("flex gap-2 p-4 rounded-lg")`.
- **Just Rust.** A view is a function that returns an `Element`, and state is a `Signal`. There is
  no DSL, no macro language and no build step besides `cargo`.
- **Built for AI agents too.** `velt mcp` lets Claude Code, Codex and others build, run, see and click
  your app. Every app can also render headless into a PNG, which makes UI tests one CLI line.
- **Ships for you.** `velt bundle` builds a signed and notarised `.app`/`.dmg`, a Windows installer,
  or `.deb`/AppImage. Updates work like electron-updater: `velt updates init --github you/app` once,
  then every pushed tag builds, signs and publishes to GitHub Releases, and installed apps update
  themselves (Ed25519-signed; delta patches and automatic rollback on macOS, Windows installer updates).

## Get started

```sh
# macOS / Linux
curl -fsSL https://github.com/velt-rs/velt/releases/latest/download/install.sh | sh
# Windows (PowerShell)
irm https://github.com/velt-rs/velt/releases/latest/download/install.ps1 | iex
```

The installer verifies the SHA-256 checksum, puts `velt` next to `cargo`, and offers to install Rust
(on Windows also the C++ Build Tools) if it is missing. You can also run `cargo install velt-cli --locked`. Details: [docs/install.md](docs/install.md).

```sh
velt doctor                              # checks Rust, toolchain, GPU (exit code ≠ 0 if blocked)
velt new my-app --template dashboard     # minimal | dashboard | ai-chat | plugin
cd my-app && velt dev                    # hot reload: spacing, colours, text without a restart
velt add command-palette auth-modal      # ready-made building blocks, copied into your project
velt bundle --dmg                        # .app/.dmg · .zip + installer · .tar.gz/.deb/AppImage
```

Or try the demo from this repository: `cargo run --release -p showcase`
(<kbd>⌘⇧I</kbd> opens the inspector, <kbd>⌘K</kbd> the command palette).

## The `velt` CLI

| | |
|---|---|
| **Project** | `new` · `add` · `list` · `search` |
| **Develop** | `dev` (hot patch / rebuild) · `docs` (the guide offline, searchable) · `doctor` |
| **See and drive a running app** | `devtools tree / screenshot / click / type / assert / perf …` · `mcp` (MCP server for AI agents) |
| **Ship** | `bundle` · `install` · `updates init` · `publish` (signed updates via GitHub Releases) · `keygen` · `release` · `self-update` |

## Packages

Velt's core stays small: layout, styling, state, core widgets. Everything else is an opt-in package.

```sh
velt add kit               # component kit: toasts, menus, combobox, date picker, sheets, tree …
velt add data-table        # source templates land in your project, yours to edit (like shadcn/ui)
velt search charts         # community plugins on crates.io (keyword `velt-plugin`)
velt add charts            # installs `velt-charts` with cargo add
velt add --crate printpdf  # and any crate from the Rust ecosystem
```

**Templates:** `analytics` · `command-palette` · `data-table` · `kanban` · `ai-chat` ·
`settings-panel` · `auth-modal` · `cloud-sync` · `updater-ui`

**Write your own plugin** and publish it for everyone:

```sh
velt new kpi --template plugin   # creates `velt-kpi`: component, demo, test, README
cd kpi && cargo run --example demo
cargo publish                    # from now on: `velt add kpi`
```

## What's inside

| Area | Highlights |
|---|---|
| **Renderer** | wgpu (Metal / DirectX 12 / Vulkan) · SDF shapes with squircles · hairlines · OKLab gradients with dithering · analytic Gaussian shadows (no blur pass) · frosted glass · glyph atlas with colour emoji · headless capture |
| **Text** | shaping, kerning, ligatures, bidi, emoji, fallback for Arabic, CJK … · variable weights · tabular numbers · IME · undo/redo · multi-line editing |
| **Layout** | flexbox and grid · wrap, gap, min/max, aspect ratio, absolute positioning · scroll with momentum and rubber band · **virtual lists (1,000,000 rows)** · portals for dialogs, popovers and menus |
| **State** | `Signal<T>` (Copy, 8 bytes) · `use_state`, `use_memo`, `use_resource` · rebuilds only on change |
| **Motion** | analytic springs (exact at any frame rate, interruptible) · `.transition()` · FLIP layout animations · theme cross-fade in OKLab |
| **Apps** | router with history · forms with validation · i18n with plurals and locale-aware numbers · multiple windows · tray · notifications · deep links · single instance |
| **Accessibility** | AccessKit on by default: VoiceOver, Narrator, Orca · keyboard focus with focus traps · roles derived from widgets |
| **Images** | PNG, JPEG, GIF, WebP (animated), SVG · 2000+ Lucide icons (only those you use end up in the binary) · vector paths |
| **Robustness** | a `panic!` in a handler doesn't kill the app: Velt shows an error and keeps the last good state |
| **Security** | secrets in the OS keychain · Ed25519-signed updates, checked before anything is written · no downgrades · see [SECURITY.md](SECURITY.md) |

## Measured

MacBook Air M1, Retina, release build, CPU time per frame (build + layout + paint + GPU submit, median):

| Scene | Elements | GPU instances | CPU / frame |
|---|---:|---:|---:|
| 1 million rows, virtualised | 253 | 945 | **0.48 ms** |
| Dashboard with glass | 216 | 915 | **0.64 ms** |
| Glass, two blur chains over a live background | 106 | 415 | **1.27 ms** |
| Stress: 2,188 elements **rebuilt from scratch every frame** | 2,188 | 1,075 | **1.39 ms** |

The frame budget at 120 Hz is 8.33 ms. These are measurements on one machine, not a comparison with
other frameworks. To measure yourself: `VELT_BENCH=5 cargo run --release -p showcase -- --page lists`.
Method and history: [docs/perf.md](docs/perf.md).

## Headless screenshots and UI tests

Every Velt app can render into a PNG without a window, and can replay input on the way:

```sh
hello --screenshot flow.png --script "click-text +1; wait 10; assert-text 1"
```

The exit codes are `0` (passed), `1` (an assertion failed) and `2` (script error), so UI tests run in
plain CI. The guide chapter [Testing and headless](crates/velt/src/guide/10-testing-and-headless.md)
lists every step.

## Platforms

| | Status |
|---|---|
| **macOS** (Metal) | used daily |
| **Windows** (Vulkan, DirectX 12 as fallback) | tested in CI and on real hardware (AMD integrated graphics); installer and in-app updates included ([Velt Check](examples/velt-check) helps test yours) |
| **Linux** (Vulkan) | builds and is tested in CI, `.deb` and AppImage; little real-hardware mileage yet |

In-app updates install on macOS (delta patches, automatic rollback) and on Windows (the new
installer runs silently when the app quits, no admin prompt). On Linux and for portable Windows
copies the updater reports new versions.

## Repository

```
crates/
  velt          facade: `use velt::prelude::*;` and the guide
  velt-core     geometry, OKLCH colours, signals, springs (no dependencies)
  velt-render   wgpu renderer, WGSL shaders, glyph atlas, blur, capture
  velt-text     fonts, shaping, layout cache (cosmic-text)
  velt-ui       elements, layout, paint, input, widgets, theme, router, forms, i18n
  velt-kit      optional component kit
  velt-shell    windows and event loop (winit), headless runner, devtools, OS integration
  velt-update   signed delta updates (Ed25519 + bsdiff) with automatic rollback
  velt-build    build-script helper: icon and version info for the Windows .exe
  velt-cli      the `velt` command
examples/       showcase, hello, harness (an AI chat app), velt-check, benchmarks
```

How it works inside: [ARCHITECTURE.md](ARCHITECTURE.md) (German) · working on Velt: [AGENTS.md](AGENTS.md).

## Contributing

Issues, ideas and pull requests are welcome. Start with [CONTRIBUTING.md](CONTRIBUTING.md), ask questions
in [Discussions](https://github.com/velt-rs/velt/discussions), and report vulnerabilities privately as
described in [SECURITY.md](SECURITY.md). Code comments and commit messages in this repository are
German for historical reasons; contributions in English are just as welcome.

## License

Velt is dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
