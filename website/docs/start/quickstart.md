# Quickstart

> Install the `velt` CLI, create a project, run it with live reload and check it headless with a screenshot — in five minutes.

Source: https://velt.edgarkessler.de/docs/start/quickstart/

## Requirements

- Rust 1.89 or newer (`rustup update stable`).
- macOS, Windows or Linux with a GPU driver for Metal, DirectX 12 or Vulkan.
- Linux only: the windowing development packages. On Debian/Ubuntu:

```sh
sudo apt-get install libxkbcommon-dev libwayland-dev libx11-dev libxcursor-dev \
  libxrandr-dev libxi-dev libdbus-1-dev pkg-config
```

## Install the CLI

```sh
cargo install velt-cli   # installs the `velt` binary
velt doctor              # checks Rust, the C toolchain, GPU and the environment
```

Every GitHub release also has prebuilt binaries and a one-line installer (`install.sh`,
`install.ps1`) that sets up Rust as well. The CLI is optional — Velt is a normal crate
(`cargo add velt`) — but it creates projects, rebuilds on save, patches literals live, lets you
and AI agents drive the running app (`velt devtools`, `velt mcp`), bundles `.app`/`.dmg` files
and prints this guide (`velt docs`).

## Create a project

```sh
velt new my-app                          # minimal counter app
velt new my-dash --template dashboard    # other templates: ai-chat, plugin
cd my-app
velt dev                                 # run; rebuild on save, live-patch literals
```

`velt new` writes `Cargo.toml` (with the `velt` dependency and tuned build profiles),
`src/main.rs`, `README.md`, a `.gitignore`, `AGENTS.md`/`CLAUDE.md` with instructions for
coding agents, `.mcp.json` for `velt mcp`, a CI workflow with headless screenshots and a dev
container – see [The `velt` CLI](https://velt.edgarkessler.de/docs/reference/cli/).

To add Velt to an existing crate instead: `cargo add velt`.

The standard dependency includes layout, styling, signals and basic widgets such as buttons,
inputs and dialogs. For menus, date pickers, toasts and other kit components, run
`velt add kit` in your project or enable `features = ["kit"]` on your `velt` dependency.

## Your first app

The generated app includes a counter, a theme switcher and UI tests. Run `cargo test` once locally and commit the reference trees in `tests/snapshots/` before pushing. CI rejects missing references.

Here is a smaller version of the same counter. If you replace `src/main.rs` with it, review and refresh the tree snapshots with `VELT_UPDATE_SNAPSHOTS=1 cargo test`.

```rust
use velt::prelude::*;

fn main() {
    // App state: a signal created once, before the window opens.
    let count = Signal::new(0);

    App::new(move |_cx| {
        // The view function. It runs again whenever a signal it uses changes.
        col()
            .full()
            .center()
            .gap(12.0)
            .child(titlebar_spacer())
            .child(title("Counter"))
            .child(text(format!("Klicks: {}", count.get())).font_size(48.0).bold().tabular())
            .child(
                row()
                    .gap(8.0)
                    .child(button_outline("Reset").test_id("reset-btn").on_click(move |_| count.set(0)))
                    .child(button_primary("+1").test_id("inc-btn").on_click(move |_| count.update(|n| *n += 1))),
            )
    })
    .title("Counter")
    .size(480.0, 320.0)
    .run();
}
```

What happens here:

1. `Signal::new(0)` creates a reactive value. A `Signal` is a tiny `Copy` handle, so the
   `move` closures can all capture it without `clone()`.
2. `App::new(view)` takes the *view function*: it builds the whole UI as a tree of `Element`s
   from the current state. It is not called every frame — only when something changed.
3. `count.update(..)` in the click handler changes the value and marks the UI dirty; the next
   frame calls the view again and the label shows the new number.
4. `.test_id("inc-btn")` gives the button a stable name for scripts and agents.
5. `titlebar_spacer()` keeps content clear of the macOS traffic lights (Velt draws under the
   transparent title bar; on Windows/Linux the spacer has zero height).

## Run it

```sh
cargo run              # or: velt dev
```

`velt dev` watches your sources. Changing a literal such as a padding, a font size, a button
label or a `.tw("…")` class string is patched into the running window in milliseconds — state,
focus and scroll positions stay. Anything else triggers a normal rebuild and restart.

Press **⌘⇧I** (Ctrl+Shift+I, or F12) in a running app to open the inspector with frame timings.

## Check it without a screen

Every Velt app understands a few command-line flags. They make the app render headless — no
window — which is how agents and CI look at a UI:

```sh
# Screenshot (PNG, 2x scale by default)
cargo run -- --screenshot shot.png --size 480x320

# Click through a script with assertions; the exit code is 0 only if every step passed
cargo run -- --script "click-id inc-btn; click-id inc-btn; assert-text Klicks: 2" --screenshot after.png

# The whole UI tree as JSON (texts, test ids, roles, rectangles)
cargo run -- --dump-tree tree.json
```

See [Testing and headless](https://velt.edgarkessler.de/docs/guide/testing-and-headless/) for the full script language.

## Where to go next

- [Mental model](https://velt.edgarkessler.de/docs/start/mental-model/) — how a frame works and what triggers a rebuild.
- [Layout and styling](https://velt.edgarkessler.de/docs/guide/layout-and-styling/) — rows, columns, sizing and `.tw()`.
- [Components](https://velt.edgarkessler.de/docs/guide/components/) — build a responsive component with local state.
- [Widgets catalog](https://velt.edgarkessler.de/docs/guide/widgets-catalog/) — everything you can put on screen.
- [Recipes](https://velt.edgarkessler.de/docs/guide/recipes/) — complete solutions for common app features.
