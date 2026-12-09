# AGENTS.md — {{name}}

{{name}} is a desktop app built with [Velt](https://docs.rs/velt), a GPU-native UI framework
in pure Rust. This file tells coding agents how to work on it.

## Run, test, look

```sh
velt dev                                             # run; edits to numbers/strings apply live, other edits rebuild
cargo build                                          # fix every warning
cargo run -- --screenshot /tmp/shot.png --size 1280x820
cargo run -- --script "click-id save; wait 10; assert-text Saved" --screenshot /tmp/after.png
cargo run -- --script "theme dark; wait 30" --screenshot /tmp/dark.png
cargo run -- --dump-tree -                           # the UI as JSON: texts, test ids, roles, rectangles
```

Headless exit codes: `0` everything passed, `1` an assertion failed (the screenshot shows the
state at the failure), `2` the script is invalid. After every visual change, take a screenshot
and look at it — in light and dark mode.

## Docs

- `velt docs --search "<terms>"` — the best-matching guide sections with working examples.
  Search before guessing an API: names are close to shadcn/ui and Tailwind, but not identical.
- `velt docs recipes` (app shell, modal form, table, command palette, async loading …),
  `velt docs widgets`, `velt docs layout`, `velt docs testing`, `velt docs troubleshooting`,
  `velt docs api` (every prelude item in one line).
- Online: <https://docs.rs/velt/latest/velt/guide/index.html>; the whole guide as one file:
  `velt docs --llms` or <https://velt.edgarkessler.de/llms-full.txt>.

## Rules and idioms

**Structure**

1. Start every file with `use velt::prelude::*;` — it contains nearly everything (not in it:
   `velt::ui::clipboard`, `velt::secrets`).
2. `main()` creates the app state once, then runs
   `App::new(move |_cx| root_view(state)).title("{{name}}").size(1100.0, 720.0).run()`.
3. Components are plain functions returning `Element`. Pass state as `Signal<T>` (it is
   `Copy`), data as arguments, events as closures.
4. Group app state in a `#[derive(Clone, Copy)] struct AppState { .. }` of signals.
5. Keep view functions pure: no I/O, no `Signal::new`, no unconditional `.set(..)`.

**State**

6. `Signal::new(..)` only in `main()` or in event handlers; component-local state uses
   `use_state(|| initial)`.
7. Call hooks (`use_state`, `use_form`, kit widgets with internal state) unconditionally and
   in the same order; inside loops wrap each item in `with_key(item.id, || ..)`.
8. Put `.key(item.id)` on list rows so focus, scroll and animations follow the item.
9. Read with `.get()` (clones) or `.with(|v| ..)` (borrows); write with `.set(..)` or
   `.update(|v| ..)`. Never read a signal inside its own `update` closure.
10. Derive values in the view; for expensive work use `memo(key, || ..)` or compute it in the
    handler and store it in a signal.
11. Blocking work (network, disk) runs in `cloud::spawn_bg(..)` and sends its result through a
    `std::sync::mpsc` channel; the view drains it with `try_recv()`. Signals are not `Send`.
12. `set_timeout(duration, f)` delays work; it only rebuilds if `f` changes a signal.

**Layout and style**

13. Containers: `row()`, `col()`, `stack()`, `grid(n)`, `scroll()`; lists with hundreds of
    rows use `virtual_list(count, row_height, |i| ..)`.
14. Sizes are `f32` points: `.p(16.0)`, `.gap(8.0)`, `.w(320.0)`, `.grow(1.0)`;
    `.w_pct(0.5)` takes a fraction, not a percentage.
15. Colors come from the theme so dark mode works: `let t = theme();` then `t.primary`,
    `t.card`, `t.muted_foreground`, `t.border`. Don't hard-code colors.
16. `.tw("flex items-center gap-2 p-4 rounded-lg bg-card border")` supports a documented
    subset of Tailwind; unknown classes are silently ignored (`velt docs layout` has the full
    table). Runtime-built classes: `.tw_dyn(&classes)`.
17. Round corners with `.radius(r)`, `.squircle(r)` or `.rounded_full()` — `.rounded()` selects
    the rounded *font*.
18. On macOS the content reaches under the title bar: begin the root (or the sidebar) with
    `titlebar_spacer()`.

**Widgets**

19. Use the built-in widgets before writing your own: `button_primary`, `input`, `select`,
    `switch`, `dialog`, `sheet`, `dropdown_menu`, `combobox`, `date_picker`, `toast_success` …
20. Widget labels take `&str` (`button(&label)`); text helpers take `String`, `&str` or a
    signal (`text(count)`).
21. Mount `toaster()` once at the root, otherwise toasts never show.
22. Dialogs and sheets are driven by an `open: Signal<bool>`; close them by setting it to
    `false`. A modal focuses its first text field when it opens.
23. `.on_submit(..)` and `.on_change(..)` work on `input`/`textarea` elements only, not on
    wrappers like `search_input` or `form.field`.
24. Shortcuts: one `.on_key(|k| ..)` on the root; use `k.modifiers.primary()` (⌘ on macOS,
    Ctrl elsewhere) and return `true` only for keys you handled.

**Quality**

25. Give every interactive element a stable `.test_id("kebab-case")`; scripts and agents
    click and assert by it.
26. Icon-only buttons need `.aria_label("…")`; custom toggles set `.aria_checked(..)`.
27. Keep `panic = "unwind"` in the release profile — Velt then shows an error banner instead
    of crashing.
28. Settings go to `cloud::pref_*` (feature `cloud`), API keys to `velt::secrets` (feature
    `secrets`) — never into plain files or the source.
29. Compiler errors around closures ("use of moved value", E0373, E0525): clone before `move`,
    clone again inside the handler; `velt docs troubleshooting` lists the fixes.
30. Prefer small focused components and keep `src/main.rs` for app state and the root view.

## Project layout

| Path | Content |
|---|---|
| `src/main.rs` | entry point, app state, root view |
| `src/components/` | packages installed with `velt add` — editable source |
| `Cargo.toml` | `velt` dependency and features (`cloud`, `updater`, `secrets`) |
| `keys/` | update signing key from `velt keygen` — never commit it |
