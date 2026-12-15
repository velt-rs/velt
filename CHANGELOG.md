# Changelog

All notable changes to Velt are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and Velt adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html) (while below 1.0, a minor bump may break the API).
All crates in this repository (`velt`, `velt-cli`, `velt-core`, `velt-render`, `velt-text`, `velt-ui`,
`velt-kit`, `velt-shell`, `velt-update`, `velt-build`) share one version number.

## [Unreleased]

## [0.3.0] - 2026-12-15

### Added

- **Toasts at the top right, as frosted glass** (desktop apps such as T3 Code and Linear):
  `set_toaster_style(ToasterStyle::FLOATING)` once at start puts the stack 84 pt down and
  32 pt in from the right. Cards slide in from the right edge without overshoot, older ones
  peek out below, and the surface is the popover color at 84 % over a blur with a two-layer
  shadow. `ToasterStyle { placement, inset, glass }` sets each part on its own. The default
  stays Sonner's solid stack at the bottom right.
- **Updates in three commands, with GitHub Releases as the feed** (like electron-builder's
  `publish` with electron-updater's GitHub provider): `velt updates init --github owner/repo`,
  add the secret `VELT_SIGNING_KEY`, push a tag `v<version>`.
  - `velt updates init` creates the signing key if there is none (and keeps `keys/` out of git),
    writes the app id, the feed, the public key and `auto = true` into
    `[package.metadata.velt]` / `[package.metadata.velt.updates]` of `Cargo.toml`, enables the
    `updater` and `notifications` features (`--ui` adds `updater-ui`) and writes
    `.github/workflows/release.yml`: on every tag `v*` macOS, Windows and Linux build and publish,
    the release stays a draft until all are done. `--url …` sets up your own host instead.
  - `velt publish` bundles, builds the signed update and publishes it: to the GitHub release of
    the tag (created if missing; REST API through `curl`, token from `GITHUB_TOKEN`, `GH_TOKEN` or
    `gh`), with bsdiff patches against the latest published release, whose files it downloads –
    nobody keeps old `.app` copies. Each system adds its part to the same signed manifest (macOS
    files, the Windows installer; Linux uploads packages), after checking the existing signature.
    The `.dmg`, `-setup.exe`, `.zip`, `.deb` and `.tar.gz` land in the release for download. With
    `url = …` it builds the classic release folder, takes the previous version from the live feed
    and runs an optional `upload` command. `--dry-run`, `--draft`, `--app`/`--windows-installer`
    for bundles signed elsewhere, `--mirror <dir>` for a local stand-in of GitHub.
  - On GitHub the manifest is read from `…/releases/latest/download/manifest.json` and points with
    absolute URLs at the files of its own tag, so a newer release cannot mix versions mid-update.
    Updaters from Velt 0.2 read such manifests too.
- **`[package.metadata.velt]` in `Cargo.toml`** (`id`, `name`, `updates`): defaults for
  `velt bundle` and `velt publish`; flags still win.
- **Automatic updates without code.** `auto = true` (built in by `velt bundle`) or
  `App::auto_update()`: check in the background, download, install when the user quits (Windows
  runs the installer after exit, macOS starts the new version next time) and tell the user with a
  system notification ("Update ready", with *Restart now*; needs the `notifications` feature).
  Skipped when the app shows the update state itself (reads `update_status()`). Without it,
  nothing changes.
- **`number_input` you can type into** (kit): a text field between − and +. A valid number in
  range counts while typing; otherwise the border turns red and the value stays. Enter or leaving
  the field commits: parsed (`1.5` and `1,5`), clamped to `min..=max`, rounded to the decimals of
  `step`; anything else goes back to the current value. ↑/↓ step once, PageUp/PageDown ten steps.
  The field has the role `spinbutton` with value, minimum and maximum, the buttons are named
  "Decrease"/"Increase" (i18n `kit.decrease`/`kit.increase`), and `.on_change(|v| ..)` reports
  every change. Works in `velt::testing`: `app.fill("#minutes", "45")`, `app.click("Increase")`.
- **Cancellable timers.** `set_timeout` returns a `TimerHandle` (`cancel()`, `is_pending()`, `Copy`),
  and the new `set_interval(every, f)` repeats until cancelled – also from inside its own callback.
  Both follow the virtual clock in tests (`TestApp::wait_ms`). Dropping the handle does not cancel.
- Text fields: `.on_blur(|text| ..)` when the field loses the focus, and `.pass_arrow_keys()` to
  hand ↑/↓ and PageUp/PageDown to `.on_key(..)` (spin buttons, suggestion lists).
- `theme_switcher().on_change(|mode| ..)` reports `"system"`, `"light"` or `"dark"`.
- An app warns on stderr when a command-line option looks like a misspelt Velt option
  (`--screenshoot`, `-size`, `--size=900x600`) and names the right one. Options of the app itself
  stay silent.
- Guide: recipes "Settings that save" and "Timer and virtual time", `velt::core::clock::now()` for
  your own time logic, one consistent rule for side effects (in handlers and `.on_change`, never in
  the view), and that queries only see painted elements.
- **Find in scroll areas**, like ⌘F in a browser: `scroll().find(use_find())` marks every match
  in the text of the area and brings the current one into view. The `FindHandle` sets the query
  and steps through the matches (`set_query`, `next`, `prev`, `count`, `current`, `reveal`,
  `clear`).
- **Own link handling**: `set_link_handler(f)` gets every link target first (for example file paths
  in chat text). Everything it leaves goes to `open_link`, which opens only `http(s)://` and
  `mailto:` in the system (`is_web_link`).
- **Copied files and images**: `clipboard::files`/`set_files` for files copied in Finder or
  Explorer, `clipboard::image`/`set_image` with `ClipImage` (RGBA8, `to_png`, `is_opaque`; feature
  `clipboard-image`). `Element::on_paste` runs before ⌘V/Ctrl+V inserts text, so an app can attach
  the files or the image instead.
- **Motion building blocks**: `use_spring(target, spring)` for values that change the layout or
  show up as text, `widgets::collapse` (folds open and closed with a spring), `tick_text` (a value
  that rolls in when it changes), `Element::shimmer()` (a gloss band over text for "running"),
  `Element::rotate(deg)` for icons (springs with `.transition`), `Element::enter_delay(d)` for
  staggered lists, `Element::hover_group(key)` (siblings hover together) and `image_frames(..)`
  for animations from self-computed frames.
- **Events and focus**: `Element::on_raw_key` (every key first, for own editors and terminals),
  `on_focus(bool)`, `on_wheel`, `held_modifiers()` (reactive, for hints while ⌘ is held),
  `focus_end(test_id)` (focus and caret at the end) and `ScrollHandle::scroll_to_id`.
- **`os::on_exit(f)`**: cleanup when the app ends – also on ⌘Q through the app menu and before the
  updater restarts – for example to stop child processes.
- **Own title bar on Windows**: `App::custom_titlebar(true)` (or `Window::custom_titlebar`) drops
  the system title bar. The window keeps its shadow, the rounded corners of Windows 11 and resizing
  at its edges – Windows still does the cursor, snapping and double-clicking an edge, because the
  outer 6 pt of the content report themselves as border (`WM_NCHITTEST`). The app draws the bar:
  `drag_window()` areas to move the window (double-click maximizes), `window_action(Minimize |
  ToggleMaximize | Close)` for its buttons, `WindowMetrics::maximized` for the restore glyph. macOS
  and Linux are unchanged.

- **`stick_to_end()`** on `scroll()` and `virtual_list`: the area starts at the end and stays there
  while content grows – chats, logs, terminals. It follows inside the layout itself, so there is no
  frame of lag, and a running rubber band, bounce or wheel spring keeps going. Scrolling back even a
  point detaches it; scrolling to the end (or `ScrollHandle::scroll_to_bottom`) attaches it again.
  `ScrollHandle::stuck_to_end()` reads the state.
- **`ScrollHandle::on_scroll(f)`**: called once per frame, before the build, whenever the position,
  the content height or the end state changes – for a "jump to the end" button or reading progress
  that appear the moment you scroll, not at the next rebuild.
- **`ScrollHandle::smooth_scroll_to(offset)` / `smooth_scroll_to_bottom()`**: glide with the wheel
  spring instead of jumping; content that arrives on the way extends the glide to the new end.
- **Marks and chips in text fields**: `.marks([..])` highlights ranges of a field's value (a tinted
  pill behind the text) – placeholders for attachments or mentions. A `Mark` can also be bold,
  show an icon in place of its first character and hide its last one:
  `Mark::new(range, fill).bold().icon(icon).hide_end()` turns `[shot.png]` into a chip with an
  image icon while the value keeps the plain text. `.on_mark_click(f)` reports clicks on a mark
  (the pointer shows a hand over it); `paste_instead(text)` inside `on_paste` inserts `text` at the
  caret instead of the clipboard, with undo.
- **`TextSystem::layout_spans`**: lay out text with ranges in another weight, with extra advance
  (room for an icon) or not drawn at all (`TextSpan { weight, spacing, hidden }`).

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

### Changed

- **Loading placeholders and reveals feel calm (values from T3 Code).** `skeleton()` uses the muted
  text color at 15 % (fits any surface), pulses as a soft 2.4 s wave between 100 % and 55 % instead
  of a hectic ~1 s bounce with a kink, stands still with reduced motion, and only fades in after
  `SKELETON_DELAY` (150 ms) – fast loads show no placeholder at all. New: `skeleton_text(max_w,
  size)` for a line of text, `skeleton_base()` for own shapes, `Enter::RISE` (fade in, 4 pt up) and
  `Spring::REVEAL` (~180 ms, no overshoot) for content that just loaded and pages that open.

- **Softer rubber band, like macOS**: dragging past an edge follows the curve
  `b = (1 − 1 / (x·0.55/d + 1))·d` with `d` the visible length (100 pt of finger travel stretch a
  700 pt view by ~50 pt instead of ~15 pt), and pulling back retraces the same curve – the content
  only moves again once the band is back at the edge. The stretch scales with the area instead of
  stopping at 44 pt.
- **`ScrollHandle` values are live**: `offset()`, `stuck_to_end()` follow every scroll event and
  every frame of momentum or bounce instead of the last layout.
- **Sharp icons on screens without Retina** (Windows at 100 %, 1x monitors): below a display scale of
  1.75, stroked SVG icons snap their points to pixel centres and draw their strokes exactly 1 px
  wide, like icon fonts do. A Lucide stroke at 16 px used to straddle two pixels and read as two
  grey half-lines; now it is one crisp line. Curves move with their anchors, so circles stay round;
  filled icons and logos, dashed, rotated or thicker strokes and every Retina screen render exactly
  as before (resvg).
- **Hidden apps release the GPU on Windows.** Once every window has been hidden for 5 s (a tray app
  after "close", `start_hidden`, `os::hide_window()`), Velt drops swapchains, renderer, device and
  instance; UI state stays. Measured with a tray app on a Ryzen iGPU (Vulkan): private working set
  35.8 → 5.4 MB, private bytes 59 → 8 MB, GPU memory 20 + 20 → 0 MB. `os::show_window()` (tray,
  second launch, notification), `open_window`, `WindowHandle::focus` and devtools screenshots
  recreate it first and draw the first frame before the window appears (~90 ms). No growth over 30
  hide/show cycles. `VELT_GPU_SLEEP=0` turns it off, `VELT_GPU_SLEEP=<seconds>` sets the delay.
- `App::auto_check_updates(..)` and `App::auto_download_updates(..)` now also apply to the
  configuration `velt bundle` builds into the app; before they only worked together with
  `App::updater(..)`.
- The updater rejects manifest URLs with schemes it cannot load (anything but `https://`,
  `http://`, `file://` or a relative path) when it reads the manifest instead of when it downloads.
- **Everything a user reads is English**: `velt` CLI output (including `velt doctor` and
  `velt devtools`), the `velt new` starter (UI text, generated tests, README, AGENTS.md), runtime
  warnings and errors of `velt-shell`, `velt-ui`, `velt-update`, `velt-core` and `velt-build`,
  panic messages, `velt::testing` failures and devtools/MCP responses. Tests that compare
  against these messages need the new texts, e.g. `click("+2") failed: no visible element with
  text '+2'` and `Similar: "+1"`. A password field in a tree now shows `value=<hidden>`.
  Built-in UI strings keep their English and German i18n entries; `ThemeMode::label()` is English.
- `set_timeout` returns a `TimerHandle` instead of `()`; a closure that ends in
  `set_timeout(..)` without a semicolon must add one.
- `number_input` is a text field with the role `spinbutton` instead of a label between two
  buttons; the buttons are "Decrease"/"Increase" instead of "Less"/"More", and Home/End and
  ←/→ no longer change the value (the cursor moves in the field instead).
- **Layout reuse follows moved children.** After a rebuild, children are matched by `key` (without
  keys: by equal ends), like React. Inserting a row at the top or filtering a long list no longer
  re-measures every row behind it (stress test: layout time −41 % / −43 %). Text styles are
  resolved in the same pass instead of a separate walk over the whole tree.
- **Fewer draw calls for effects.** Short runs of surfaces, glyphs and lines between two shadows (or
  other effects) are drawn by the effects pipeline in the same draw call, in the same order (Velt
  Check `effects`: 91 → 11 draw calls, renderer CPU time −17 %).
- **Dependencies updated.** `velt-shell` uses `objc2` 0.6 with `objc2-foundation`, `objc2-app-kit`
  and `objc2-user-notifications` 0.3 and `block2` 0.6 – the same generation as wgpu, arboard and
  tray-icon. `velt-update` uses `ed25519-dalek` 3, `sha2` 0.11 and `getrandom` 0.4; keys,
  signatures and checksums stay byte-identical to 0.2 (checked against a fixed test vector).
  `velt-ui` decodes JPEG with `zune-jpeg` 0.5, which fixes the chroma upsampling at the right
  edge (the second-to-last column was off by up to 11 levels). The workflows that `velt new` and
  `velt updates init` write use `actions/checkout@v7` and `actions/upload-artifact@v7`.

- `Input::on_change` is called after the signal holds the new text, so the handler can read or
  replace the value.
- Docs: Windows and Linux apps can check for updates but not install them in place; the
  multi-window chapter describes per-window signal tracking.

### Deprecated

- `month_name()` and `weekday_short()` (kit) return German only – use `month_label()` and
  `weekday_label()`, which follow the UI language.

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

### Fixed

- **macOS: rubber band like `NSScrollView` instead of loose iOS bounce.** Dragging past the edge
  now follows ~7.5 % of the travel at first (measured on `NSScrollView`/GPUI), eases into a
  maximum of ~36 pt instead of hundreds, and returns critically damped at 12.5/s from full speed.
  Momentum hitting the edge also peaks at that limit instead of overshooting far past it.
- **macOS: instant, crisp zoom instead of stretched text.** Double-clicking the title bar or the
  green button animated the old window snapshot for ~0.35 s (stretched fonts and UI). Velt now
  registers a tiny `NSWindowResizeTime` default so the window jumps to its new size in one step
  and redraws sharply, like maximizing in a browser; an explicit user preference still wins.
  Top-left gravity is applied to every layer (including the Metal sublayer) against stretched
  frames during live resize.
- **macOS: content follows live window resizing immediately.** During edge drags the Metal layers
  had `presentsWithTransaction` enabled; wgpu then waits in `present()` for the Core Animation
  transaction commit, which AppKit only performs when the mouse is released. The old frame stayed
  pinned while the window grew and jumped to the new size only at the end. The layers now stay
  without the transaction (top-left gravity only), so every `Resized` renders and presents at once.
- **Wheel and trackpad scroll over fixed areas scrolls the page.** When the pointer sits over a
  sidebar, title bar or other fixed surface without its own scroll area, the largest visible
  vertical scroll area of the page takes the gesture – like a browser. Dialogs and opaque surfaces
  keep blocking the page behind them.
- **Conditional children keep their siblings' state.** `child_if` and `child_opt` leave a hidden
  placeholder in the child list, so path IDs of the following siblings stay the same when a
  sidebar or a conditional card appears or disappears. Scroll positions, focus and text input
  survive folding the sidebar or resizing across the breakpoint.
- **macOS: no stretched window content after zooming or tiling.** Double-clicking the title bar,
  the green button or dragging a window to a screen edge animates with a scaled snapshot; when
  macOS reported the window as covered in between, the frame was only redrawn after the 250 ms
  settle time, or not at all if no frame had failed – the stretched snapshot stayed visible.
  Missed frames during a resize are now retried every 16 ms, the resize counts as over after
  40 ms without a step, and its end always presents a fresh frame without the transaction.
  A maximized window state is applied before the first show, without a startup zoom animation.

- **A layout no longer cuts a bounce past the end.** Any rebuild while the content sprang back from
  beyond its end (a streaming chat rebuilds many times a second) snapped it to the end; now the
  distance to the end is kept and the spring finishes, also when the content shrinks meanwhile.
  `scroll_to_bottom()` during that bounce lets it finish too.
- **macOS: zooming the window** (double-click on the title bar, green button) presents every frame
  with the window transaction, like a live resize: frame and content no longer jitter against each
  other.
- **Trackpad momentum** after the fingers leave (`ScrollPhase::Momentum`) moves within the limits
  and stops at the edge instead of stretching the rubber band again.
- `separator()` and other lines thinner than a pixel no longer vanish at 100 % scaling: every
  painted box that is wider or taller than zero covers at least one device pixel.
- `velt devtools` no longer reports "the UI is still animating" when the target window is hidden
  or minimized (for example after a click closed the window it was sent to).
- **`velt doctor` on Windows reports the graphics API apps really use.** It said "DirectX 12" while
  apps draw with Vulkan (Velt tries Vulkan first on Windows and DirectX 12 only without a usable
  Vulkan driver). Doctor now asks the Vulkan driver in a child process (a crashing or hanging driver
  becomes a warning with the `WGPU_BACKEND=dx12` way out) and mirrors the app's choice: adapter,
  Vulkan version and why – e.g. `AMD Radeon(TM) Graphics – Vulkan 1.3 (Velt prefers Vulkan on
  Windows)`, `… – DirectX 12 (no Vulkan driver)` or `… (WGPU_BACKEND=dx12)`; it honours
  `WGPU_BACKEND` and `VELT_GPU=high` and names an idle discrete GPU.
- **Quitting on Windows.** `velt devtools quit`, `os::quit()` (e.g. from a tray menu), closing the last
  window from a handler and the end of a `VELT_BENCH` run no longer leave the process waiting for the
  next window message: winit 0.30 checks `exit()` from `about_to_wait` only after its next wait, so
  the app hung for minutes (measured: never within 30 s with a hidden or idle window; 78 s once).
  The process is now gone ~0.1 s after `velt devtools quit`.
- `velt devtools` on Windows no longer spends ~2 s per orphaned discovery file (an app that crashed
  or was killed): it asks whether the process still exists instead of connecting to its closed
  port, which Windows retries for about 2 s.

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

## [0.2.1] - 2026-12-10

### Added

- `install.sh --uninstall` and `install.ps1 -Uninstall` remove `velt` and, if the folder is then
  empty, the `PATH` entry the installer added. `VELT_NO_RUSTUP=1` for `irm | iex`.
- **Window placement.** `os::monitors()` lists the screens (primary first, then left to right) with
  `bounds`, `work_area` (without taskbar, Dock and menu bar), `scale` and `primary`; on Windows and
  macOS also before `App::run`. `Window::monitor(i)`, `centered()` and `position(x, y)` – and the same
  on `App` for the main window – place a window before it is first shown, centered with its real
  frame size. An index past the last screen means the last one. A remembered window state still wins.
- **Always on top.** `Window::always_on_top(true)`, `App::always_on_top(true)` and
  `WindowHandle::set_always_on_top(..)` / `is_always_on_top()` keep a window above other apps'
  windows. `WindowHandle::focus()` is documented to bring a window in front of other apps.
- **Icons.** `App::icon(png)` and `Window::icon(png)` set the window icon (title bar, taskbar,
  Alt+Tab, X11 window list); on macOS `App::icon` sets the Dock icon. On Windows, windows without one
  now show the icon embedded in the `.exe` by `velt bundle` / `velt-build` instead of the blank
  default icon.
- **Native handles.** `WindowHandle::raw_window_handle()` and `raw_display_handle()` (raw-window-handle
  0.6, re-exported as `velt::raw_window_handle`) for system calls Velt does not wrap.
- `Window::on_open(f)` / `App::on_open(f)`: runs once when the window is created, drawn and visible.
- `Window::decorations(false)`, `skip_taskbar(true)` (Windows) and `fullscreen(true)` (borderless, on
  the chosen screen), also on `App`.
- `os::idle_time()`: time since the last user input, system-wide (Windows, macOS; `None` on Linux).
- Testing: `os::monitors()` returns a virtual 1920 × 1080 pt screen headless and in `velt::testing`;
  `TestApp::monitors(..)` / `TestApp::with_monitors(..)` set others, `TestApp::is_always_on_top()`
  asks the window in front, and `velt devtools list` shows `always_on_top`.
- `App::name(..)`: the app's display name, separate from the window title. It is the sender of
  notifications (on Windows registered for the app id), the default tray tooltip, the name in the
  autostart and URL-scheme entries and, on macOS, the app menu. Without it Velt uses `App::title`
  as before. `os::app_name()` returns it.
- Tray icons from an `.ico` with several sizes, from SVG (feature `svg`) and from several images
  via `os::Tray::icons([..])`; `os::set_tray_icon` accepts the same formats.
- `velt::ui::decode_image_fit(bytes, edge)` rasterizes an SVG at an exact size; `velt::ui::is_svg`.
- **Updates on Windows.** The updater now installs updates in Windows apps installed with the
  `-setup.exe` from `velt bundle`: `install_update()` downloads the new version's installer,
  verifies its size and SHA-256 against the signed manifest (older or equal versions are refused)
  and ends in `ReadyToRestart`; `relaunch_app()` quits, runs the installer silently per user (no
  admin prompt) and starts the new version, and quitting the app installs without the restart.
  `auto_download_updates(true)` works on Windows too. A failed installer run shows up as
  `UpdateStatus::Error` at the next start. Portable copies from the `.zip` and Linux still only
  report new versions. New in `velt-update`: `Updater::download_installer`, `StagedInstaller`,
  `Updater::can_install`, `take_installer_outcome`, `install_mode`.
- The signed manifest lists per-platform installers (`"installers": { "windows-x86_64": { "kind":
  "inno-setup", "url", "sha256", "size" } }`). Apps built with Velt 0.2 ignore the field and see the
  same update as before.
- `velt release --windows-installer <setup.exe>` adds the Windows installer to a release, works
  without `--app` for Windows-only apps, and `velt release --add-to <dir>` adds it to a release built
  on the Mac (after checking the existing signature with the same key) and signs again.

### Changed

- **Installer: new look, in English.** `install.ps1` and `install.sh` show a short header with the
  version, one line per step (✓ / ! / ✗, ASCII where the console cannot show them, colors only on a
  terminal, `NO_COLOR` respected), download size and time, a one-line `velt doctor` summary that
  lists every open problem with its fix, and a finish block with the next steps. Errors are one line
  of what went wrong plus one line of what to do – no PowerShell stack traces; a failed install still
  fails scripts and CI (exit code 1).
- Windows installer: when the MSVC Build Tools are missing it offers to install them with `winget`
  (`-InstallBuildTools` / `VELT_INSTALL_BUILD_TOOLS=1` for unattended installs).
- Windows tray: the icon is rendered at exactly the size the notification area uses at the
  current scale (`SM_CXSMICON`: 16, 20, 24 or 32 px), from the best source size with an
  area-averaging filter, and rendered again when the scale or the monitor setup changes. Before,
  Windows shrank the PNG itself by dropping pixels, which broke thin lines apart.
- Windows tray: without an icon, the tray shows the icon embedded in the `.exe` instead of a grey
  dot.
- Windows and Linux: the tray icon appears as soon as the event loop is built, not only after the
  first frame (which can take over a second on a slow GPU while a tray app shows nothing).
- Windows tray: `Tray::template(true)` now works on Windows too: the glyph is white on a dark
  taskbar and near-black on a light one, and follows a change of the taskbar color.
- Windows tray: the context menu follows the app's light or dark mode (`ThemeMode`, and with
  `ThemeMode::System` the Windows setting), also when it changes while the app runs.
- Windows: with `ThemeMode::System`, apps start in the mode Windows is set to (before: always
  dark) and follow a change while running.
- `velt_update::Manifest` has a new field `installers`; `bundle` and `files` may be empty (a release
  without a macOS build). macOS apps treat a release without macOS files as "no update".

### Fixed

- Windows (and Linux) on integrated graphics: an idle Velt window used about 240 MB of RAM, almost all of
  it GPU memory that wgpu reserves up front in 128 MB and 64 MB blocks (`MemoryHints::Performance`); on
  an iGPU that memory is system RAM. Velt now asks for `MemoryHints::MemoryUsage`: measured on a Ryzen 5
  4600G (Radeon Vega, Vulkan) 244 → 52 MB private working set. `VELT_GPU_MEMORY=performance` restores the
  old behaviour for comparison.
- The 16 MB RGBA color atlas (emoji, images, colored SVGs, gradients) is now created on first use instead
  of at startup. Apps without color glyphs save that memory: the `velt new` template went from 52 to
  36 MB private working set on the same machine.
- `velt self-update` on Windows: the installer now accepts the `\\?\C:\…` folder that `self-update`
  passes in `VELT_INSTALL_DIR` (failed before with a `Join-Path` error).
- `os::set_tray` before `App::run` was overwritten by the tray from `App::tray`, so the icon
  started with the placeholder menu until the app set the tray again. Now the `os::set_tray` call
  wins, whichever came first, and broken icon bytes are reported right away.
- `velt bundle` on Windows: the installer no longer creates an empty `<Name>\<Name>` folder inside the
  install directory.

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

- `WindowMetrics::maximized` (`cx.window().maximized`): the window is maximized (zoomed on macOS);
  changes rebuild the view, e.g. for the restore icon of a custom title bar.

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

- Scroll bars can be grabbed: the thumb follows the pointer, a click beside it pages, the bar widens
  under the pointer and keeps the arrow cursor. On Windows and Linux it also shows while the pointer
  moves over a scroll area. Before, it was only a thin indicator while scrolling (reported from
  Windows, where dragging the bar is expected).

### Security

- `velt-update` verifies the Ed25519 signature before writing anything and rejects path traversal,
  symlink chains, Windows device names and downgrades; the public key can only be overridden from the
  environment in debug builds.
- The installers refuse binaries whose SHA-256 checksum does not match `SHA256SUMS`.
- The devtools token comes from the operating system's random generator on Windows too
  (`RtlGenRandom`), not only on macOS and Linux.

[Unreleased]: https://github.com/velt-rs/velt/compare/v0.3.0...HEAD
[0.3.0]: https://github.com/velt-rs/velt/releases/tag/v0.3.0
[0.2.1]: https://github.com/velt-rs/velt/releases/tag/v0.2.1
[0.2.0]: https://github.com/velt-rs/velt/releases/tag/v0.2.0
