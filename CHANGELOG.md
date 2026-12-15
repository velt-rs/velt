# Changelog

All notable changes to Velt are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and Velt adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html) (while below 1.0, a minor bump may break the API).
All crates in this repository (`velt`, `velt-cli`, `velt-core`, `velt-render`, `velt-text`, `velt-ui`,
`velt-kit`, `velt-shell`, `velt-update`, `velt-build`) share one version number.

## [Unreleased]

## [0.3.0] - 2026-12-15

### Performance

- Virtual lists keep their visible rows while scrolling: only rows that enter the viewport are built
  (scrolling a 1,000,000-row list by one point built 28 rows each time, now 0–1). The inspector shows
  the count as "New virtual rows" (`FrameStats::rows_built`).
- Layout reuse follows keys: after a reorder, insert or removal the measurements and ids of moved
  rows with a `.key(..)` carry over (2,000 rows shifted by one: layout from 579 µs back to the
  unchanged case).
- With several windows open, each window tracks the signals its view reads. A change to a signal that
  one window never read no longer rebuilds the others, and idle windows answer in O(1).
  `request_rebuild()` still refreshes every window.
- Collecting signal reads for very large views no longer scans a list per read (it switched from
  quadratic to indexed work above 32 distinct signals).
- `use_resource` runs on at most two threads per hook (a slow run plus the newest one) instead of one
  thread per run. Fast typing replaces the waiting job; outdated results were already dropped.
- Text resolution and layout reuse now run in one pass over a rebuilt tree (instead of a full text
  pass followed by a full layout-reuse pass); rebuilding the 16k-element stress scene uses 11.7 %
  less UI-thread CPU (p50/p95) with keyed/unchanged subtrees still reused (measured with
  `scripts/bench.sh --ab`, details in `docs/perf.md`). Overview rebuild −6.8 % CPU/−5.6 %
  instructions, stress scrolling −7 % p50/−15 % p95 CPU, stress typing p95 −8.5 %.
- `Element` shrank from 408 to 384 bytes (`name` and scroll `content` moved into the rarely allocated
  `extra` box); hover/pointer handling reuses scratch buffers with zero allocations on idle frames,
  signal read-tracking skips its TLS borrow when no `memo`/window tracking is active, and truncation
  reuses its formatting buffer.

### Added
- **Keymaps and actions:** `Keymap::new().bind("mod-s", "file.save").bind_in("editor", "mod-k", "editor.kill")`
  with `set_keymap`/`bind_action`/`bind_action_in`, `.key_context("editor")` and `.on_action("name", |e| ..)`.
  Actions bubble from the focused element to its ancestors; text fields keep typing keys first.
- **Open input/IME protocol:** `InputHandler` trait (`key`, `ime_preedit`, `ime_commit`,
  `ime_cursor_area`) with `shared_input(..)` and `.input_handler(..)`/`.on_input(..)`; custom
  widgets get focus, keys, IME preedit/commit and cursor placement through the same routing as
  text fields.
- **Variable-height virtual list:** `virtual_list_measured(count, estimate, build)` measures
  visible rows, remembers heights in a Fenwick tree, keeps the top visible row anchored when
  heights above change and builds only the visible range; fixed-height `virtual_list` stays the
  O(1) fast path.
- **Exit animations:** `.exit(spring)` and `.exit_to(spring, Enter { .. })` keep removed
  elements as visual-only ghosts that fade/shrink/slide out above the tree (below portals).
- **Automatic paint replay:** unchanged pure-display subtrees (containers, backgrounds, shadows,
  text — no handlers, variants, animations, inputs, scroll, images, canvas or portals) are
  replayed from cached GPU instances instead of being repainted element by element; invalidated
  by geometry/content/color/font/atlas changes. `FrameStats::paint_replays` reports the count.
- **Signed release trust anchor:** `velt sign` writes `<file>.sig` (Ed25519 Base64) and
  `<file>.sig.ssh` (OpenSSH SSHSIG); `install.sh` verifies the signature of `SHA256SUMS` against
  a pinned key before installing, `velt self-update` verifies `install.sh`/`install.ps1` before
  running them, and the release workflow signs `SHA256SUMS`, `install.sh` and `install.ps1`
  (secret `VELT_RELEASE_KEY`; dry runs use a test key).

- Windows: "Animation effects" off now sets `reduce_motion` (before it was always false), and
  `system_accent` is the user's accent colour. Both are read when the window gains focus.
- Keyboard shortcuts show up in the local spelling: `⌘K`, `⇧⌘P` or `kbd_group(&["⌘", "K"])` read
  `Strg+K` / `Strg+Umschalt+P` (`Ctrl`, `Shift`, `Alt` in English) on Windows and Linux. Applies to
  `kbd`, menu and command-palette shortcuts; `shortcut_text` and `set_key_style` expose it.
  Headless runs and `TestApp` keep the Mac spelling so snapshots match everywhere (`VELT_KEYS=pc`
  shows the other one).
- Sliders and range sliders can be used from the keyboard (arrows, Shift ×10, PageUp/PageDown) and
  by screen readers (increment/decrement actions): `Element::on_adjust`, `A11yNode::adjustable`.
- Windows: `velt bundle` signs the `.exe` and the installer when `VELT_WINDOWS_SIGNER` points to a
  signing program (absolute path). ZIP, `install` and Inno Setup receive the same signed bytes.
- `velt new` dashboards are responsive (one to three columns, minimum window size) and mention the
  snapshot workflow (`cargo test` creates `tests/snapshots/`).
- The macOS menu bar (About, Hide, Edit, Window, …) follows the app language and updates when it
  changes (`menu.*` keys).
- `resize_stats()`: the last 256 window resizes with swapchain configure, draw + present, acquire
  and present times and the interval between resizes while dragging. `VELT_BENCH_RESIZE=1` resizes
  the main window 40 times by itself after the first frame, prints each step and exits.
- `WindowMetrics::maximized` (`cx.window().maximized`): the window is maximized (zoomed on macOS);
  changes rebuild the view, e.g. for the restore icon of a custom title bar.

### Security
- Windows: `open_path` runs COM in an apartment-threaded worker (`CoInitializeEx`/
  `CoUninitialize`), rejects NUL in paths and reports `ShellExecuteW` failures; `single_instance`
  releases its mutex when the listener fails, destroys its window via `WM_CLOSE` on the window
  thread and refuses new payloads while closing (no destroy race with a starting second process).
- MCP/cargo/devtools client paths bound captured output and protocol replies
  (`read_line_limited`: 64 KiB per captured line, 1 MiB for cargo JSON lines, 16 MiB per devtools
  reply); devtools `type` rejects more than 65,536 characters.

- Image decoding enforces a pixel budget (36 Mio. pixels) and an encoded-size limit (512 MiB) before
  allocating: tiny GIF/WebP/JPEG/PNG files that declare huge dimensions return an error instead of
  OOM/abort. `image_rgba` checks its arithmetic, and `image_file`/file inputs read at most 512 MiB.
- SVG parsing disables external `<image href="…">` file resolution (both in `svg()` and image/SVG
  decoding): untrusted SVGs can no longer read local files or block on `/dev/zero`.
- Devtools JSON parsing is linear for large objects (`HashMap` index above 32 fields) and rejects
  objects with more than 256 fields. New connections have a 5-second deadline for the first line;
  malformed/unauthenticated requests answer once and close the connection, and the connection slot is
  released by a drop guard even on panic. Default connection handling stays connection-reusable once
  authorized.
- `velt self-update` and `install.sh`/`install.ps1` reject insecure release bases: only `https://`
  (plus `file://` and loopback `http://127.0.0.1`/`localhost`/`[::1]` for local tests) are allowed;
  URL authority parsing rejects userinfo/port tricks.
- `velt keygen` writes the private Ed25519 key atomically with mode 0600 (Unix), refuses symlinks at
  the target and never follows them to overwrite another file.
- Updater manifests reject oversized files (2 GiB), patches (512 MiB), entry counts and total sizes;
  patch headers are validated before qbsdiff parses them, output is capped by the signed size and
  parser panics are contained. Rollback/state paths are validated against the app's own bundle and
  `.velt-old` sibling, and corrupt/oversized state files are ignored.
- MCP tools confine `project`, screenshot paths and `velt_new` directories to the initial project
  root (canonicalized, rejecting symlink escapes); `velt_add` only accepts plain package names (no
  `--crate`/option injection); stdin lines are capped at 4 MiB. `velt dev` keeps its hot-patch file in
  a private 0700 directory; macOS bundle names/AppleScript strings are sanitized/escaped; single
  instance locks use `O_NOFOLLOW`, verify ownership and only remove real sockets, and runtime dirs
  must be private. Temp-file writers use unique `create_new` files. Theme CSS parsing no longer
  panics on truncated UTF-8 and bounds recursive nesting. Icon decoders check DIB/PNG sizes. The macOS
  `NSOperatingSystemVersion` encoding, deep-link NSString conversion, notification callbacks and
  haptic main-thread guard were hardened; cloud legacy prefs paths are sanitized.

### Accessibility

- `TestApp::assert_accessibility()` / `a11y_issues()` / `a11y_tree()` audit the semantic tree for
  unnamed controls/images/dialogs and invalid slider/progress ranges; the showcase runs the audit on
  every page and the command palette. Showcase and kit controls got labels (switches, slider, theme
  action, pagination/icon groups, progress) and decorative demo images are hidden from AT.
  `toggle_group_icons` labels are localized; progress circles have accessible names, colour pickers
  expose ranges, and `modal_without_focusable_content` no longer requests frames forever.
- `KeyStyle`/`key_style`/`set_key_style`/`shortcut_text` are exported from `velt::prelude`, changing
  the key style requests a rebuild, and explicit styles are no longer overwritten by headless/TestApp
  defaults.

### Changed

- `Input::on_change` is called after the signal holds the new text, so the handler can read or
  replace the value.
- Docs: Windows and Linux apps can check for updates but not install them in place; the
  multi-window chapter describes per-window signal tracking.

### Fixed

- Text fields move, select and delete by whole grapheme clusters: emoji with skin tones, flags, ZWJ
  families and combining accents are no longer split. Double-click selects a word using Unicode word
  boundaries.
- A dialog that appears before its first paint gets its initial focus on the first visible frame.
- Scroll bars can be grabbed: the thumb follows the pointer, a click beside it pages, the bar widens
  under the pointer and keeps the arrow cursor. On Windows and Linux it also shows while the pointer
  moves over a scroll area. Before, it was only a thin indicator while scrolling (reported from
  Windows, where dragging the bar is expected).
- Resizing on Windows and Linux draws each size once: the redraw the system requests right after a
  resize no longer presents the same frame a second time (one more swapchain image and possibly a
  vsync wait per step while dragging the window edge).
- A modal with no focusable content no longer triggers a permanent redraw loop (100 % paint) while
  idle; the pending first-focus retry only requests a frame when focus actually changes.
- Self-update release bases with `user:pass@host`/port userinfo can no longer masquerade as loopback.
- Pressing a button no longer blurs or shifts its label and icon: under small scales (press, pop-in,
  hover) text and icons keep their full size on whole pixels and only their center follows. Before,
  glyph bitmaps were stretched onto fractional pixels in every frame of the spring (reported from
  Windows at 100 % scaling). SVG icons no longer re-rasterize in every frame of a press.

## [0.2.0] - 2026-12-10

First public release.

### Added

- **One-command install.** `curl -fsSL https://github.com/velt-rs/velt/releases/latest/download/install.sh | sh`
  (macOS, Linux) and `irm https://github.com/velt-rs/velt/releases/latest/download/install.ps1 | iex`
  (Windows) install a prebuilt `velt` after verifying its SHA-256 checksum, fall back to
  `cargo install velt-cli --locked`, offer to install Rust via rustup and put `velt` on the `PATH`.
  `cargo binstall velt-cli` uses the same archives.
- Prebuilt `velt` binaries on every GitHub Release: macOS (Apple Silicon and Intel), Linux (x86_64 and
  aarch64, statically linked) and Windows (x86_64).
- `velt new` works from any directory: new projects depend on `velt` from crates.io, matching the CLI
  version. `--velt-path`, `--velt-git` (with `--velt-branch`/`--velt-tag`/`--velt-rev`), `--velt-version`
  and `VELT_SOURCE=path:…|git:…|crates:…` select another source. New projects get a `README.md`, a
  `.gitignore`, `rust-version` and a git repository (skipped silently without git).
- Project extras: every file under `crates/velt-cli/templates/project-extras/` (including dot
  directories such as `.github/`) is added to every new project, with `{{name}}`, `{{crate_name}}`,
  `{{velt_version}}` and other placeholders filled in.
- `velt doctor` checks the toolchain per operating system: Rust version, Xcode Command Line Tools, MSVC
  Build Tools, Linux linker and window-system libraries (with the exact `apt`/`dnf`/`pacman` command),
  GPU adapter, `PATH` and disk space. `--json` for scripts; the exit code is non-zero when something
  blocks building.
- `velt self-update` updates `velt` the way it was installed (installer, `cargo install` or checkout);
  `--check` only looks for a newer version.
- `velt docs`: the guide offline and matching the CLI version – chapters, `--search`, `--llms` (the
  whole guide for AI agents, also as `llms.txt`/`llms-full.txt` on the website) and `--quick` cheat
  sheets.
- `velt devtools` and `velt mcp`: look at and drive a running app – in a window or headless
  (`--headless`, `VELT_HEADLESS=1`) – from the terminal or as an AI agent over the Model Context
  Protocol: UI tree, screenshots, click/type/press/scroll, wait, logs that name the element behind an
  error, performance, scripts, tests and a guide search. Devtools are on under `velt dev` and otherwise
  only with `VELT_DEVTOOLS=1` (local socket with a token).
- New projects get `AGENTS.md` and `CLAUDE.md` for coding agents, `.mcp.json`, a CI workflow with
  headless dark/light screenshots on Linux and a dev container.
- Headless rendering without a GPU: Mesa's lavapipe/llvmpipe are picked automatically,
  `VELT_GPU=software` forces them. A dev image (`docker/dev/Dockerfile`) and `scripts/cloud-setup.sh`
  for containers, Codespaces and cloud agents.
- `velt <command> --help` and `velt help <command>` explain every command and option.
- `velt-kit`, the optional component kit, as its own crate (feature `kit` of `velt`): toasts, context and
  dropdown menus, combobox, calendar and date picker, sheet/drawer, hover card, tree view, breadcrumb,
  pagination, stepper, radio and toggle groups, tag input, number field, rating, empty state.
- Router with typed pages and history (⌘[ / ⌘]), forms with validation rules (errors are announced to
  screen readers), i18n catalogs with `t!`, plurals and locale-aware number formatting. Apps start in the
  system language.
- `velt::secrets` (feature `secrets`): API keys and tokens in the system keychain (Keychain, Credential
  Manager, Secret Service).
- Accessibility through AccessKit (VoiceOver, Narrator, Orca): roles, names and states are derived from
  the widgets; custom ones via `.role()`/`.aria_*()`; dialogs are modal with a focus trap.
- Crash resilience: a panic in a handler, timer or view no longer ends the app — Velt shows an error
  notice and keeps running with the last good state (`set_error_hook`, `report_error`).
- Multi-line `textarea` with undo/redo and IME preedit; images (PNG, JPEG) from files or bytes.
- `velt new --template plugin` scaffolds a publishable UI package `velt-<name>`; `velt add <name>`
  installs `velt-<name>` from crates.io; `velt search`.
- `velt bundle --sign/--notarize/--entitlements` for Developer ID signing and notarization on macOS.
- `velt bundle` and `velt install` on Windows and Linux: a portable `.zip` and, with Inno Setup, a
  per-user installer (`-setup.exe`) on Windows; a `.tar.gz` with `install.sh`/`uninstall.sh`, a `.deb`
  built without `dpkg-deb` and, with `appimagetool`, an AppImage on Linux. `velt doctor` lists the
  optional tools.
- `velt bundle --icon <png|icns|ico>` (default: the project's icon, else Velt's), `--update-url` +
  `--update-key` (macOS `Info.plist` and, on every system, built into the binary for
  `velt_update::Config::embedded`) and `--url-scheme` (macOS `CFBundleURLTypes`, Windows installer,
  Linux `.desktop` `MimeType`).
- `velt-build`, a build-script helper that puts the app icon and version info into the Windows `.exe`
  (pure Rust, no `rc.exe`); `velt new` adds it as a build dependency with a `build.rs`.
- Feature flags `a11y` (default), `kit`, `cloud`, `updater`, `secrets` and `full`.
- Multiple windows: `open_window(...)` returns a `WindowHandle`; every window has its own `Ui` and
  view, devtools and `velt mcp` address one with `--window`, and `velt::testing` drives them too.
- `use_timer()` / `Timer`: a component-owned timer (`start` replaces, `cancel`, `is_pending`) that is
  cancelled when its component goes away.
- `velt::gpu_info()` / `GpuInfo`: adapter, backend, device type, driver, the present mode actually in
  use and the surface format. `WGPU_BACKEND=dx12|vulkan|gl|metal` also applies to windows; if the GPU
  prepared in the background cannot present to the window, Velt picks one that can.
- `velt::startup_phases()` / `StartupPhase`: where the start spent its time, phase by phase up to the
  first visible frame, including the font and GPU threads – also in Windows GUI apps, which have no
  console for `VELT_TRACE`. `VELT_BENCH_STARTUP=1` prints the phases as `velt-startup-phase:` lines.
- `examples/velt-check`: a portable test program (one Windows `.exe`, German UI) with guided checks for
  rendering, input, scrolling, window, timers and clipboard, frame-time measurements per graphics
  backend and a copyable text report. Velt Check restarts itself to measure the start (Windows: also with DirectX 12 and with
  Vulkan + DirectX 12 together) and puts every phase in the report.
- Headless runner: scripts are validated before they run, exit codes 0/1/2, right-click, `wait 400ms`.
- Text fields: `submit_on_enter()` – Enter submits, Shift+Enter inserts a line break (chat inputs).
- `examples/harness`: a real chat app for Claude Code, Codex and Antigravity through their CLIs, built
  with Velt (`--demo` shows sample chats without starting an agent).
- The repository is public at github.com/velt-rs/velt with an English README, contribution guide,
  security policy (private vulnerability reporting), code of conduct, issue and pull request templates
  and Dependabot.
- CI on macOS, Windows and Linux; release workflow that builds, checksums, runs both install one-liners
  against the fresh archives on all three systems and publishes everything from a `v*` tag
  (`.github/workflows/release.yml`, `scripts/release.sh`, `scripts/release-rehearsal.sh`).

### Changed

- New projects no longer depend on the checkout `velt` was built from. A local checkout is used only
  when asked for (`--velt-path`, `VELT_SOURCE`), when `velt new` runs inside a checkout, or when `velt`
  itself was built with `./install.sh --from-source`.
- `install.sh` installs into `~/.cargo/bin` (previously `~/.local/bin`) and downloads a release instead of
  always compiling; `./install.sh --from-source` builds the checkout.
- The component kit moved to `velt-kit` and is opt-in. To keep using its widgets in an existing app,
  run `velt add kit` or add `"kit"` to the features of its `velt` dependency. The `full` feature
  includes the kit.
- Release builds use `panic = "unwind"` so that panics in handlers stay recoverable.
- Faster painting: each text layout caches its glyph atlas entries per subpixel position, so scroll
  and animation frames skip glyph key building and atlas lookups (paint −60…80 %, scroll-frame CPU
  −32…52 % in the stress scene; identical pixels). Numbers and method: `docs/perf.md`.
- Images are decoded up to the largest size a frame can draw (at most 2044 px per side and half the
  image atlas; a 4:3 photo becomes about 1665 × 1249 px instead of 1000 × 750), so photos stay sharp on
  2× displays. Opaque images skip alpha weighting when scaled.
- Faster rebuilds: `Element` shrank from 728 to 408 bytes (rare visual, motion and layout parts live
  behind boxes that only the builders that need them allocate). A full rebuild of the 16,000-element
  stress scene needs 19 % fewer instructions and about 30 % fewer cycles. `velt::ui::LayoutStyle` moved
  11 rarely used fields to `LayoutRare` (`LayoutStyle::rare()`/`rare_mut()`) and is no longer `Copy`;
  the builder API is unchanged.
- Faster start: the first frame is built, laid out and painted while the GPU device and pipelines are
  still being created; effect and blur pipelines compile on their own thread; on Windows the start
  loads only the font families Velt picks and the full font database follows in the background. The
  window still appears only with its first real frame.
- Windows: the GPU prepared in the background is picked from Vulkan alone first and from DirectX 12
  only without a usable Vulkan GPU. A shared instance also created a DirectX 12 test device for every
  adapter and loaded both drivers, although Vulkan was chosen anyway. `WGPU_BACKEND` still decides.
- Memory and time since process start are measured on Windows too (`VELT_BENCH_STARTUP`,
  `VELT_BENCH`).
- New projects get a `[profile.dist]` (fat LTO, one codegen unit): 15–18 % smaller binaries and
  8–9 % fewer instructions per frame. `velt bundle` and `velt install` build with it when the project
  defines it; `cargo build --release` stays fast to compile.
- The minimum supported Rust version is 1.89 (required by cosmic-text 0.19); a CI job checks it.
- `velt dev` stops the app and deletes its temporary patch file on Ctrl+C, SIGTERM or a closed
  terminal, ends when the window is closed, and runs `examples/demo.rs` of UI packages without a
  binary.
- `velt bundle` packages for the system it runs on and finds the package and binary through
  `cargo metadata` (workspace members, custom `build-dir`); macOS-only options are rejected elsewhere.
- `velt-update` installs updates only into macOS `.app` bundles in 0.2. On Windows and Linux the
  updater checks the signed feed and reports new versions; `install_update()` fails early with a
  message that says so (design for later: `docs/research/updater-plain-binaries.md`).

### Fixed

- Password fields never reveal their content (copying, tree dumps, screen readers).
- Runtime fixes from the concurrency review (`docs/research/core-review.md`): a failed rebuild no
  longer disposes state the last good tree still uses; state of removed components is freed by the
  build that removes it; a trackpad scroll gesture ends at the region where it started (no stuck
  overscroll); timers no longer stall behind a pending redraw; fallback fonts always arrive; `refetch()`
  drops superseded results; a panicking signal update still marks dependents dirty; preference writes
  no longer lose concurrent edits; the headless server no longer spins during a live command.
- Focus trap in dialogs, one Esc closes a dialog, nested portals (combobox inside a dialog), Enter and
  Space activate focused buttons, `click-id` after scrolling.
- `velt add` never overwrites local changes (lock file; `--force` keeps a `.bak` copy).
- Generated `Cargo.toml` files are valid on Windows (paths), and projects created inside another Cargo
  workspace build on their own.
- `velt-update` swaps the app bundle atomically where the file system can (APFS/HFS+, and
  `renameat2(RENAME_EXCHANGE)` on Linux). Elsewhere (exFAT, some network drives) it renames in three
  journaled steps, undoes them on an error and repairs an interrupted swap at the next start, so the
  installed app is never left missing and the rollback copy is never stranded.

### Security

- `velt-update` verifies the Ed25519 signature before writing anything and rejects path traversal,
  symlink chains, Windows device names and downgrades; the public key can only be overridden from the
  environment in debug builds.
- The installers refuse binaries whose SHA-256 checksum does not match `SHA256SUMS`.
- The devtools token comes from the operating system's random generator on Windows too
  (`RtlGenRandom`), not only on macOS and Linux.

[Unreleased]: https://github.com/velt-rs/velt/compare/v0.3.0...HEAD
[0.2.0]: https://github.com/velt-rs/velt/releases/tag/v0.2.0
[0.3.0]: https://github.com/velt-rs/velt/releases/tag/v0.3.0
