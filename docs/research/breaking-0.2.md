# Breaking changes and notable changes from 0.1 to 0.2 (working list)

Internal list the CHANGELOG and the blog post are built from. Every agent that changes public API
appends a bullet under its area: what changed, the migration in one line, and the commit.

## Rust and tooling
- MSRV is now Rust 1.89 (cosmic-text 0.19 needs it). (integration, `c441a6e`)

## State
- `Signal` handles carry a generation: `get`/`with` on a disposed signal now panic with a clear message
  instead of silently reading a reused slot; `set`/`update` on a disposed signal are no-ops. Use
  `try_get`/`try_with` where a signal may already be gone (timers). `size_of::<Signal<T>>()` is 8
  bytes (was 4). (state)
- `Signal::live_count()` is deprecated; use `velt::core::signal_count()`. (state)
- New `resource_cancelled()` (prelude): inside `use_resource` work it turns `true` once the run is
  overtaken (new key, `refetch()`) or its component is gone, so long work can stop early instead
  of running to the end. `refetch()` now also drops a result of the old run that arrives before
  the next build (it used to show up as the previous value). (core-review)
- Hook state (`use_state`, `use_memo`, `use_resource`, …) of a component that disappears is now
  freed by the same rebuild that removes it (it used to live until the next rebuild, which an idle
  app may never do); while a mouse button is held, right after its release. A rebuild whose view
  panics frees nothing: the last good tree keeps its state. Migration: a `set_timeout` callback
  that reads such state with `get()` must use `try_get()`, or start it with `use_timer()`.
  (core-review, `28e6b78`, `398a612`)
- New `use_timer()` and `Timer` (prelude): a timer owned by its component, `start(after, f)`
  replaces the pending call (debounce), `cancel()`, `is_pending()`; it dies with the component.
  `Timer` is a new prelude name: another `Timer` brought in by a second glob import needs a path.
  (core-review, `398a612`)

## Theme
- `App::theme(t)` now really keeps `t` in windowed mode (before, the start-up light/dark sync
  replaced it with the default theme) and pins the mode to `t.dark`, so the OS appearance no longer
  switches it. For a custom theme that follows light/dark use the new
  `App::theme_recipe(|dark| ..)`. (api-1)

## Tailwind classes (`.tw`)
- `.tw(..)` takes any string (`impl AsRef<str>`): `.tw(format!("gap-{n}"))` works. `tw_dyn` is
  deprecated – replace `.tw_dyn(&s)` with `.tw(&s)`. (api-1)
- Classes that were silently ignored now apply: `inline-flex`, `space-x/y-*`, `gap-x-*`,
  `border-N`/`border-x`/`border-y`/`border-t-N`, `rounded-t/b/l/r/tl/tr/br/bl-*`, `dark:`,
  `font-thin/extralight/black`, `text-5xl/6xl`, `leading-loose`, `ring-4`, `max-w-7xl/none`, and
  every theme color token (`sidebar-ring`, `success-foreground`, `shadow`, …). Remove such classes
  if a layout relied on them doing nothing. (api-1)
- `gap-y-N` on a column now spaces the children (it was a no-op there); `border-t border-b` now
  borders both sides (the last one used to win). (api-1)
- Debug builds log a warning (`velt tw: …`) once per unknown class, with the call site and a
  suggestion. (api-1)

## Widgets
- The component kit is opt-in. Add `features = ["kit"]` to the `velt` dependency or run
  `velt add kit` to keep using toasts, dropdown menus, comboboxes, pickers, sheets, tables and
  other kit exports. `full` includes the kit. Core widgets and layout primitives are available
  by default. (api-2)
- `popover` now toggles `open` itself when the trigger is clicked and closes on a click outside
  and on Escape. A trigger that already toggles `open` in its `on_click` keeps working (it
  toggles once); the `.on_click(move |_| open.toggle())` can go. The trigger reports
  `[expanded]`/`[collapsed]` to screen readers (tree snapshots show it). (api-1)
- `Placement` has two new variants `RightEnd` and `LeftEnd`; exhaustive `match`es need them.
  `Right*`/`Left*` placements now flip to the other side when there is no room. (api-1)
- New `scroll_x()`. Shift+mouse wheel now scrolls horizontally on every platform (macOS already
  did); on Windows/Linux it no longer scrolls a vertical `scroll()`. A trackpad gesture stays
  with the scroll area it started in. (api-1)
- `dialog(..)`, `dialog_with_width(..)` and kit `sheet(..)`, `sheet_with_size(..)`, `drawer(..)`
  are deprecated: `Dialog::new(open).title(..).description(..).child(..).footer(..)` (`.width(..)`),
  `Sheet::new(open).side(..).width(..)`/`.height(..)…`, `Sheet::drawer(open)…`; leave out empty
  parts instead of passing `div()`. A builder is not an `Element`: `.child(dialog)` takes it,
  as a return value add `.into()`. (api-1)
- `select(..)` and kit `combobox(..)` take `impl SelectedIndex` (`Signal<usize>` or
  `Signal<Option<usize>>`) instead of one concrete signal type. Only a signal whose type came
  from the call alone (`Signal::new(Default::default())`) needs a type now: `Signal::new(0_usize)`.
  (api-1)
- Toasts appear without `toaster()`; `toaster()` is deprecated and returns an empty element
  (remove `.child(toaster())`). The stack is always the topmost layer. (api-1)
- Event handlers (`on_click`, `on_press`, `on_drag`, `on_hover`, `on_pointer_move`,
  `on_context_menu`, `on_submit`, `on_change`) and the kit callbacks (`on_select`, `action`,
  `on_activate`, `CommandItem::new` …) now accept closures with any return type, so
  `.on_click(|_| toast(..))` compiles. A closure whose return type was only inferred from the
  old `()` (e.g. `|_| Default::default()`) needs an explicit type or a `;`. (api-1)
- `.on_change(..)` also fires on `switch`, `checkbox`, `slider`, `select`, `segmented`/`tabs`
  and kit `radio_group`, `radio_cards`, `toggle_group(_icons)`, `combobox`, `slider_with`
  (value as text); `on_submit`/`on_change`/`secure`/`multiline` on a wrapper such as
  `search_input` or `form.field` now reach the field inside instead of doing nothing. (api-1)

## Layout style (`velt::ui::LayoutStyle`)
- `LayoutStyle` keeps only the common fields inline (`direction`, `width`, `height`, `padding`,
  `gap`, `grow`, `align`, `justify`, `align_self`, `hidden`, `wrap`). `min_w`, `max_w`, `min_h`,
  `max_h`, `margin`, `margin_auto`, `row_gap`, `absolute`, `aspect`, `grid_cols` and `col_span`
  moved into the new `LayoutRare` behind a box, and `LayoutStyle` is no longer `Copy` (still
  `Clone`). This shrinks `Element` from 728 to 408 bytes, and builder chains move it on every call.
  Migration: read `s.min_w` as `s.rare().min_w`, write it with `s.rare_mut().min_w = x`; use
  `.clone()` where a copy was implied. Builders (`.max_w(..)`, `.mt(..)`, `.tw("col-span-2")` …)
  are unchanged. (perf-element, `d2fc43a`, `9454e6f`)

## Images and icons
- `image_rgba(id, w, h, Arc<Vec<u8>>)` is now `image_rgba(w, h, impl Into<Arc<[u8]>>)`: the content
  is the cache key, no ids. (media)
- `Icon` has a new variant `Icon::Svg`; exhaustive `match`es over `Icon` need a wildcard arm. (media)

## Settings (`cloud`)
- New `cloud::prefs_update(app_id, |prefs| ..)`: one locked read-modify-write of `prefs.json`.
  `pref_set_str`, `prefs_update` and `prefs_save` now lock the file (a mutex in the process plus a
  `.prefs.json.lock` file next to it; another process is waited for at most 5 s), so concurrent
  writers no longer lose each other's changes. Saving inside the `prefs_update` closure returns an
  error. Migration: replace `prefs_load` + insert + `prefs_save` with `prefs_update`. (core-review)

## Testing (`velt::testing`)
- A `TestApp` is woken only by work that belongs to its test thread: `wake_ui()` on that thread,
  inside `spawn_bg` work started there, `use_resource`, or a `velt::core::wake::current()` handle
  taken on it. A bare `wake_ui()` from a thread started with `std::thread::spawn` used to rebuild
  every `TestApp` in the process (a global counter) and now reaches none. Migration: start such
  work with `spawn_bg`, or move a `velt::core::wake::current()` handle into it and call `wake()`.
  (core-review, `9aea175`)
- `wait_until`, `wait_for` and `wait_gone` move the virtual clock by at most their frame budget:
  queries inside the condition no longer render frames of their own (each advanced 1/60 s), and
  results that arrive after the budget no longer advance the clock. A wait that only passed
  thanks to those extra frames needs a larger budget. (core-review, `9aea175`)

## CLI and templates
- `velt docs chart|theme|…` cheat sheets moved to `velt docs --quick`; plain words now search the guide. (docs)
- `velt new` writes one English `AGENTS.md` plus `CLAUDE.md`, `.mcp.json`, a devcontainer, CI and
  `tests/ui.rs` for every template. (integration, testing)
- The `data-table` template uses the new `DataTable` (`data_table(rows, search)`). (components)
- `velt bundle` / `velt install` work on Windows and Linux too (they used to stop with an error):
  Windows `.zip` + Inno Setup installer, Linux `.tar.gz` + `.deb` + AppImage, always for the host
  OS. `--dmg`, `--sign`, `--entitlements` and `--notarize` are rejected off macOS. (packaging, `f7663d6`)
- `velt bundle` picks up a project icon (`assets/icon.png`, `brand/app-icon-1024.png`, … or
  `--icon`) instead of always using the Velt icon. Migration: none, or `--icon` to choose. (packaging, `f7663d6`)
- `velt bundle --bin` accepts a package or a binary name and finds the binary through
  `cargo metadata`, so it works from workspace members and with a custom `build-dir`. (packaging, `f7663d6`)
- `velt new` adds `build.rs` and `[build-dependencies] velt-build` (icon and version info in the
  Windows `.exe`). Migration for existing apps: optional, copy both from a new project. (packaging, `f7663d6`)

## Packaging and updates
- New crate `velt-build` (build-script helper, no dependencies). (packaging, `42bcf76`)
- New `velt bundle` flags `--icon`, `--update-url` + `--update-key`, `--url-scheme`. With the update
  flags, an app with the `updater` feature and no `App::updater(..)` configures itself: from
  `Info.plist` on macOS, else from values built into the binary (`velt_update::Config::embedded`,
  new). (packaging, `13d7ce2`, `f7663d6`)
- In-app installation (download, swap, rollback) stays macOS-only in 0.2; on Windows and Linux the
  updater only reports new versions. `Updater::download` / `install_update()` now fail there with a
  message that says so, and `auto_download_updates(true)` keeps the status at `Available` instead of
  ending in `Error`. The README no longer claims Windows/Linux installs. (packaging, `13d7ce2`)
- The bundle swap of `velt-update` is atomic where the file system can do it (macOS
  `renamex_np(RENAME_SWAP)`, Linux `renameat2(RENAME_EXCHANGE)`); elsewhere it uses three renames
  with a journal `<App>.app.velt-swap.json` that `startup_guard` and the next install repair after an
  interruption. Errors other than "not supported" from the atomic call no longer fall back. Migration:
  none. (packaging, `91e599b`, `f4a9b89`)
