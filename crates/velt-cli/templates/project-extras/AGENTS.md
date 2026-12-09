# AGENTS.md — {{name}}

{{name}} is built with [Velt](https://docs.rs/velt), a GPU-native desktop UI framework in pure
Rust. This file tells coding agents how to work on it.

## Run, test, look

```sh
velt dev                       # run; edits to numbers/strings apply live, other edits rebuild
cargo build                    # fix every warning
cargo test
{{run}} -- --screenshot /tmp/shot.png --size 1280x820
{{run}} -- --script "click-id save; wait 10; assert-text Saved" --screenshot /tmp/after.png
{{run}} -- --script "theme dark; wait 30" --screenshot /tmp/dark.png
{{run}} -- --dump-tree -       # the UI as JSON: texts, test ids, roles, rectangles
```

Headless exit codes: `0` everything passed, `1` an assertion failed (the screenshot shows the
state at the failure), `2` the script is invalid. After every visual change, take a screenshot
and look at it — in light and dark mode. No GPU (CI, containers): set `VELT_GPU=software`.

## Drive the running app

`velt dev` starts the app with devtools, so you can see and use it while it runs:

```sh
velt devtools tree                     # what is on screen: roles, names, #test_ids, bounds in pt
velt devtools click '#save'            # target: '#test_id', "visible text", x,y, node:42, role:button
velt devtools type "Ada" --into '#name'
velt devtools screenshot /tmp/now.png
velt devtools logs --follow            # errors with the element path and a fix hint
```

MCP clients get the same as tools: `.mcp.json` starts `velt mcp` (`velt_build`, `velt_run`,
`velt_tree`, `velt_click`, `velt_type`, `velt_screenshot`, `velt_logs`, `velt_docs` …).

## Docs

- `velt docs --search "<terms>"` — the best-matching guide sections with working examples
  (MCP: `velt_docs`). Search before guessing an API: names are close to shadcn/ui and Tailwind,
  but not identical.
- `velt docs recipes` (app shell, modal form, table, command palette, async loading …),
  `velt docs components` (build your own components with layout and local state), `velt docs
  widgets`, `velt docs layout`, `velt docs testing`, `velt docs troubleshooting`, `velt docs api`
  (every prelude item in one line).
- Online: <https://docs.rs/velt/latest/velt/guide/index.html>; the whole guide as one file:
  `velt docs --llms` or <https://velt.edgarkessler.de/llms-full.txt>.

## Rules and idioms

**Structure**

1. Import the builders, widgets and signals with `use velt::prelude::*;`.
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
10. Use `use_memo(deps, || ..)` for expensive derived values and `memo(key, || ..)` for
    expensive subtrees.
11. Load data from the view with `use_resource(key, work)`. The worker runs in the background,
    and the view reads `resource.get()` or `resource.with(..)` for loading, success and error.
    Pass owned data to the worker. Signals live on the UI thread.
12. `set_timeout(duration, f)` schedules work on the UI thread. Keep state a timer must access
    after unmounting in a parent component or in `main()`.

**Layout and style**

13. Containers: `row()`, `col()`, `stack()`, `grid(n)`, `scroll()`; lists with hundreds of
    rows use `virtual_list(count, row_height, |i| ..)`.
14. Sizes are `f32` points: `.p(16.0)`, `.gap(8.0)`, `.w(320.0)`, `.grow(1.0)`;
    `.w_pct(0.5)` takes a fraction, not a percentage.
15. Colors come from the theme so dark mode works: `let t = theme();` then `t.primary`,
    `t.card`, `t.muted_foreground`, `t.border`. Don't hard-code colors.
16. `.tw("flex items-center gap-2 p-4 rounded-lg bg-card border")` supports a documented
    subset of Tailwind (`velt docs layout` has the full table); unknown classes are ignored and
    debug builds log `velt tw: …` with a suggestion. It takes any string: `.tw(format!("gap-{n}"))`.
17. Round corners with `.radius(r)`, `.squircle(r)` or `.rounded_full()` — `.rounded()` selects
    the rounded *font*.
18. On macOS the content reaches under the title bar: begin the root (or the sidebar) with
    `titlebar_spacer()`.

**Widgets**

19. Core widgets (`button_primary`, `input`, `select`, `switch`, `Dialog`) are available by
    default. Compose them with layout primitives to build your own components. For `Sheet`,
    `dropdown_menu`, `combobox`, `date_picker` or `toast_success`, enable the optional kit with
    `velt add kit`. Use `velt list` for installable components.
20. Widget labels take `&str` (`button(&label)`); text helpers take `String`, `&str` or a
    signal (`text(count)`).
21. Toasts (`toast_success(..)` …) show up on their own; there is no `toaster()` to mount.
22. Dialogs and sheets are driven by an `open: Signal<bool>`; close them by setting it to
    `false`. A modal focuses its first text field when it opens.
23. `.on_submit(..)`, `.on_change(..)`, `.secure()` and `.multiline(..)` work on text fields
    and on wrappers that contain one (`search_input`, `form.field`); elsewhere they do nothing
    (debug builds log a warning). `.on_change(|value| ..)` also works on `switch`, `checkbox`,
    `slider`, `select`, `tabs`, `segmented`, `radio_group`, `toggle_group` and `combobox`:
    `value` is text (label, `"true"`/`"false"`, number); the signal already holds the new value.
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
30. Prefer small focused components; keep the file with `main()` for app state and the root view.

## Project layout

| Path | Content |
|---|---|
| `src/` | the code: `main()` with app state and root view, components as functions |
| `src/components/` | packages installed with `velt add` — editable source |
| `Cargo.toml` | `velt` dependency and features (`kit`, `cloud`, `updater`, `secrets`) |
| `.github/workflows/ci.yml` | CI: format, clippy, tests and headless screenshots on Linux |
| `.mcp.json`, `.devcontainer/` | `velt mcp` for MCP clients; dev container with software rendering |
| `keys/` | update signing key from `velt keygen` — never commit it |
