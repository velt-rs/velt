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

## Images and icons
- `image_rgba(id, w, h, Arc<Vec<u8>>)` is now `image_rgba(w, h, impl Into<Arc<[u8]>>)`: the content
  is the cache key, no ids. (media)
- `Icon` has a new variant `Icon::Svg`; exhaustive `match`es over `Icon` need a wildcard arm. (media)

## CLI and templates
- `velt docs chart|theme|…` cheat sheets moved to `velt docs --quick`; plain words now search the guide. (docs)
- `velt new` writes one English `AGENTS.md` plus `CLAUDE.md`, `.mcp.json`, a devcontainer, CI and
  `tests/ui.rs` for every template. (integration, testing)
- The `data-table` template uses the new `DataTable` (`data_table(rows, search)`). (components)
- `velt bundle` / `velt install` work on Windows and Linux too (they used to stop with an error):
  Windows `.zip` + Inno Setup installer, Linux `.tar.gz` + `.deb` + AppImage, always for the host
  OS. `--dmg`, `--sign`, `--entitlements` and `--notarize` are rejected off macOS. (packaging)
- `velt bundle` picks up a project icon (`assets/icon.png`, `brand/app-icon-1024.png`, … or
  `--icon`) instead of always using the Velt icon. Migration: none, or `--icon` to choose. (packaging)
- `velt bundle --bin` accepts a package or a binary name and finds the binary through
  `cargo metadata`, so it works from workspace members and with a custom `build-dir`. (packaging)
- `velt new` adds `build.rs` and `[build-dependencies] velt-build` (icon and version info in the
  Windows `.exe`). Migration for existing apps: optional, copy both from a new project. (packaging)

## Packaging and updates
- New crate `velt-build` (build-script helper, no dependencies). (packaging)
- New `velt bundle` flags `--icon`, `--update-url` + `--update-key`, `--url-scheme`. With the update
  flags, an app with the `updater` feature and no `App::updater(..)` configures itself: from
  `Info.plist` on macOS, else from values built into the binary (`velt_update::Config::embedded`,
  new). (packaging)
- In-app installation (download, swap, rollback) stays macOS-only in 0.2; on Windows and Linux the
  updater only reports new versions. `Updater::download` / `install_update()` now fail there with a
  message that says so, and `auto_download_updates(true)` keeps the status at `Available` instead of
  ending in `Error`. The README no longer claims Windows/Linux installs. (packaging)
