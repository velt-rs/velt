# Testing and headless

> UI tests with plain `cargo test` (`velt::testing`: clicks, typing, assertions, tree and image snapshots, no window), and every app binary runs headless too: screenshots, scripts with assertions and the UI tree as JSON, with exit codes for CI and coding agents.

## UI tests with `cargo test`

`velt::testing` starts your UI inside an ordinary Rust test — no window, no event loop, no GPU
unless you take a picture — and drives it like a user: click, type, press shortcuts, scroll,
drag, wait, then check what is on screen. Think Flutter's widget and golden tests or
Playwright, in-process and in Rust. Targets and commands are the ones of `velt devtools` and
`--script`; it is the same executor.

Turn it on for tests only:

```toml
[dev-dependencies]
velt = { version = "0.3", features = ["testing"] }
```

`velt new` writes this line and a `tests/ui.rs` that clicks the counter of the starter app.
The feature only adds the small `velt-testing` crate, so `cargo test` after `cargo build`
does not rebuild the rest of Velt.

```rust
# velt::__doc_testing! {
use velt::prelude::*;
use velt::testing::TestApp;

// The body of a `#[test] fn counter() { … }` in tests/ui.rs:
let count = Signal::new(0);
let mut app = TestApp::new(move |_cx| {
    col()
        .child(text(format!("Clicks: {}", count.get())).test_id("count"))
        .child(button_primary("+1").test_id("inc").on_click(move |_| count.update(|n| *n += 1)))
});
app.click("#inc").click("+1");
app.assert_text("#count", "Clicks: 2");
assert_eq!(count.get(), 2);
# }
```

Every action waits until animations have settled, so the next line sees the finished state.
Velt's state (signals, theme, language) lives per thread and the test runner gives every test
its own thread: tests run in parallel without seeing each other. Use one `TestApp` per test.

### Testing the real app

`TestApp::from_main(main)` calls your `main()` and takes over the `App` it would `.run()` —
without a window and without reading the command line. Whatever `main` sets up before (signals,
translations, timers) is there as in a real start. The generated `tests/ui.rs` works like this:

```rust,ignore
// tests/ui.rs
include!("../src/main.rs"); // main() and its modules (`mod …;` and crate paths keep working)

use velt::testing::{TestApp, assert_tree_snapshot};

#[test]
fn counter_counts() {
    let mut app = TestApp::from_main(main);
    app.click("#inc-btn").click("+1");
    app.assert_text("Clicks:", "Clicks: 2");
    assert_tree_snapshot!(app, "two-clicks");
}
```

`include!` cannot take a file that starts with `//!` docs or `#![…]` attributes. Then make it
`pub fn main()`, write `#[path = "../src/main.rs"] mod app;` in the test and call
`TestApp::from_main(app::main)`. Bigger apps can move the UI into `src/lib.rs`
(`pub fn app() -> App`) and test `TestApp::from_app(my_app::app())`.

Everything that could differ between machines is fixed. Builders pick other values:

| Builder | Default |
|---|---|
| `.size(w, h)` | the app's size, else 800 × 600 pt |
| `.scale(s)` | `1.0` pixel per pt (`2.0` = Retina; matters for pictures only) |
| `.light()` / `.dark()` | the app's theme; "follow the system" is light in tests |
| `.locale("de-DE")` | the app's locale, else `en-US` — never the machine's |
| `.title("…")` | the app's title, else `Velt` |
| `.font_dir("tests/fonts")` | system fonts; with a folder only its fonts (see image snapshots) |

### Targets

Targets are strings, written as for `velt devtools`:

| Target | Finds |
|---|---|
| `"#save"` | the element with `.test_id("save")` |
| `"Save"`, `"text:Save"` | visible text, accessible name, value or placeholder: exact match first, then ignoring case, then "contains" |
| `"role:button"`, `"role:button:Save"` | by accessibility role (and name) |
| `"120,48"` | the topmost element at a point in pt |
| `"node:42"` | an element id from `tree()` |

Only painted elements count. An element outside the test window (below its bottom edge,
scrolled away, clipped by a parent) does not exist for `click`, `find` or the assertions: make
the window taller with `TestApp::new(..).size(w, h)` or scroll the element into view first
(`app.scroll(..)`). A text target then matches the next best painted element, so prefer
`#test_id` targets for anything that may be off screen — their failure says "not painted".
`find` and the assertions also see elements behind an open dialog.

### Actions

| Method | Does |
|---|---|
| `click(t)`, `double_click(t)`, `right_click(t)` | press and release at the center of the target's visible part |
| `hover(t)` | move the pointer there (hover styles; tooltips after `wait_ms`) |
| `focus(t)` | give the target keyboard focus |
| `type_text("…")` | type into the focused field; fails when no field has focus |
| `type_into(t, "…")`, `fill(t, "…")` | focus a field, then append / replace its content |
| `press("CmdOrCtrl+S")` | a key with modifiers |
| `scroll(t, dy)`, `scroll_by(dx, dy)` | trackpad scroll over the target / the window center; positive = down |
| `drag(from, to)` | press, move in 10 steps, release (targets may be points: `"400,300"`) |
| `resize(w, h)`, `set_dark(bool)`, `set_locale("de-DE")` | change window size, theme or language |
| `run_script("click-id inc; wait 10; assert-text 2")` | run steps of the [script language](#script-language) |

Keys: `Enter`, `Escape`, `Tab`, `Backspace`, `Delete`, `Space`, `Left`, `Right`, `Up`, `Down`,
`Home`, `End`, `PageUp`, `PageDown`, `F1`–`F12` or one character. Modifiers: `Shift`, `Ctrl`,
`Alt`, `Cmd` and `CmdOrCtrl` — ⌘ on macOS, Ctrl elsewhere, so shortcut tests pass on every
system. Actions return `&mut TestApp` and chain: `app.fill("#email", "ada@example.org").press("Tab")`.

### Time and waiting

A virtual clock drives the app: it moves only with the frames the test renders, exactly 1/60 s
per frame, so springs, transitions, timers, tooltips, toasts and the double-click window behave
the same on a fast laptop and on a busy CI runner. The wall clock is frozen too: `velt::core::clock::system_now()`
(and with it "today" in date pickers) is 2026-01-15, 12:00 UTC.

Your own code sees the same clocks: read `velt::core::clock::now()` (a monotonic `Instant`)
instead of `Instant::now()` for anything time-based — a break scheduler, "saved 5 s ago", a
countdown. In the app it is the real clock; in a test it moves only with `wait_ms` and the
frames, so a 20-minute schedule is tested in milliseconds. `set_timeout` and `set_interval`
use it too (recipe "Timer and virtual time" in [Recipes](crate::guide::recipes)).

| Method | Does |
|---|---|
| `wait_ms(ms)` | let virtual time pass — a 10 s `set_timeout` fires without the test waiting 10 s |
| `wait_frames(n)` | render `n` frames |
| `settle()` | render until nothing animates (actions do this by themselves) |
| `wait_for(t)`, `wait_gone(t)` | until the target appears / disappears (at most 5 s) |
| `wait_until(\|app\| …, frames)` | until a condition holds (60 frames = 1 s) |

`wait_until(cond, frames)` moves the clock by at most `frames` frames: queries inside `cond`
read the current frame and render nothing themselves. Background work (`spawn_bg`,
`use_resource`, `wake_ui()`) needs real time, so once the frames are used up the wait goes on in
real time for the same span and picks up background results without moving the clock.

Wakes reach the test app whose thread started the work: `spawn_bg`, `use_resource` and a
`velt::core::wake::current()` handle taken on the test thread do that. A bare `wake_ui()` from a
thread you spawned yourself does not — tests running in parallel never wake each other.

### Queries and assertions

```rust
# velt::__doc_testing! {
use velt::prelude::*;
use velt::testing::TestApp;

let email = Signal::new(String::new());
let mut app = TestApp::new(move |_cx| {
    col()
        .child(input(email, "Email").test_id("email"))
        .child(button_primary("Save").test_id("save"))
});
let save = app.find("#save"); // role, name, text, test_id, value, bounds, focused, disabled …
assert_eq!(save.role, "button");
app.fill("#email", "ada@example.org");
app.assert_focused("#email").assert_text("#email", "ada@example.org");
assert_eq!(app.find_all("role:button").len(), 1);
# }
```

| Assertion | Fails unless |
|---|---|
| `assert_text(t, "…")` | the target shows exactly this text (trimmed) |
| `assert_text_contains(t, "…")` | the target's text contains it |
| `assert_visible(t)`, `assert_gone(t)` | the target is painted / not painted |
| `assert_focused(t)` | the target has keyboard focus |
| `assert_no_errors()` | no panic was caught and no error reported since the start |
| `assert_accessibility()` | the semantic tree has no unnamed controls, unnamed images/dialogs or invalid slider/progress ranges |

Accessibility: `a11y_tree()` returns the semantic tree (roles, names, values, states, bounds) and
`a11y_issues()` lists the problems `assert_accessibility()` checks, so a test can inspect exactly
what screen readers see. Images that are purely decorative should be marked `.aria_hidden()`.

More queries: `text(t)`, `exists(t)`, `try_find(t)`, `focused()`, `tree()` (the `velt devtools`
tree), `tree_text()`, `state()` (as `velt devtools state`), `inspect(t)` (layout, colors,
handlers), `errors()` and `screenshot()`.

Windows the app opens with `open_window` open offscreen too. Actions and queries go to the
window in front — a newly opened one comes to the front, as on screen; `app.window("settings")`
picks another (`main`, `Window::id`, title or `#1`), `app.main_window()` goes back, and
`app.windows()` / `app.has_window(t)` tell what is open. See
[Multiple windows](crate::guide::multiple_windows).

A failure names the line of your test and says what was looked for, what is similar and what
is visible:

```text
click("+2") failed: no visible element with text '+2'
  Similar: "+1"
  Tip: app.tree_text() lists everything visible with role, name and #test_id. …
  Visible (app.tree_text()):
    window "demo" 860x580
      heading "demo"
      label "Clicks: 0"
      button "Reset" #reset-btn
      button "+1" #inc-btn
```

### Tree snapshots

`assert_tree_snapshot!(app, "name")` compares the semantic tree with
`tests/snapshots/<name>.tree.txt` next to the test file: roles, names, test ids, values and
states, no coordinates. It needs no GPU, and fonts or pixels do not show up in it, so one file
serves every system. Like all queries it lists only what is painted — make the window large
enough for what the snapshot should cover. The starter app after two clicks:

```text
window "demo" 860x580
  heading "demo"
  button "Auto"
  button "Light"
  button "Dark"
  label "Built with Velt – GPU-native desktop UI in Rust."
  label "Clicks: 2"
  button "Reset" #reset-btn
  button "+1" #inc-btn
```

On a mismatch the test fails with a line diff and writes `<name>.tree.actual.txt`.

### Image snapshots

```rust,no_run
# velt::__doc_testing! {
# use velt::prelude::*;
use velt::testing::{TestApp, assert_snapshot};

# let mut app = TestApp::new(|_cx| text("Hello"));
assert_snapshot!(app, "start"); // tests/snapshots/start.macos.png (.linux, .windows)
assert_snapshot!(app, "dialog", threshold = 0.2, max_diff_ratio = 0.0002);
# }
```

`assert_snapshot!` lets the app settle, renders it and compares the picture with the golden
the way pixelmatch does: color distance in YIQ space, anti-aliased edge pixels are detected
and ignored. On a mismatch the test fails and leaves `<name>.<os>.actual.png` and
`<name>.<os>.diff.png` next to the golden (red = different, yellow = anti-aliasing only), with
a `.gitignore` that keeps them out of the repository. Options are written as `name = value`:

| Option | Default | Meaning |
|---|---|---|
| `threshold` | `0.1` | color distance (0–1) from which a pixel counts as different |
| `max_diff_ratio` | `0.0` | share of pixels that may differ |
| `count_antialiasing` | `false` | also count pixels that differ only in edge smoothing |
| `per_os` | `true` | one golden per operating system (`name.macos.png`, `name.linux.png` …) |
| `skip_without_gpu` | `false` | skip instead of failing when there is no GPU and no software renderer |
| `same_renderer_only` | `false` | compare only with a golden made by the same GPU, driver and OS version, otherwise skip |

What to expect from goldens:

- **Same machine:** renders are bit-identical run after run (checked on Apple M1 with Metal
  and on Mesa's llvmpipe), so `max_diff_ratio` can stay at 0.
- **Other systems:** system fonts differ between macOS, Windows and Linux, hence one golden per
  OS by default.
- **One golden everywhere:** put the fonts next to the tests and use
  `.font_dir("tests/fonts")` with `per_os = false`. With the same fonts, a golden rendered on
  macOS (Metal) matched Mesa's software renderer on Linux without a single pixel over the
  default threshold.
- **Tolerances:** a changed digit in 64 pt text is about 280 pixels, 0.06 % of an
  800 × 600 window at scale 1. `max_diff_ratio = 0.001` would let it through, `0.0002` would
  not — stay below the smallest change you want to catch.

Snapshots of both kinds follow `VELT_UPDATE_SNAPSHOTS`:

| `VELT_UPDATE_SNAPSHOTS` | Missing golden | Mismatch |
|---|---|---|
| not set | written, the test passes | the test fails, `.actual` files next to the golden |
| `1` | written | the golden is overwritten, the test passes |
| `no` | the test fails | the test fails |

Commit `tests/snapshots/`. In CI set `VELT_UPDATE_SNAPSHOTS=no`, so a forgotten golden fails
instead of being created on the runner. When a change is intended, run
`VELT_UPDATE_SNAPSHOTS=1 cargo test` and review the new files in the diff.

### GPU and CI

Clicks, text and trees run on the CPU. Only `screenshot()` and `assert_snapshot!` open a GPU
device: a real GPU or a software renderer (Mesa's lavapipe on Linux, package
`mesa-vulkan-drivers`; `VELT_GPU=software` forces it). One device serves all tests of a
process. `velt::testing::gpu_available()` tells whether pictures are possible, and
`skip_without_gpu = true` turns a missing GPU into a skipped check.

## The command-line flags

Any of `--screenshot`, `--script` or `--dump-tree` switches the app into headless mode: no
window, fixed 120 Hz time steps, deterministic output.

| Flag | Default | Meaning |
|---|---|---|
| `--screenshot <file.png>` | — | write a PNG after the script and the settle frames |
| `--script "<steps>"` / `--script @file.txt` | — | run steps (see below) before the screenshot |
| `--dump-tree [file.json]` | stdout | write the UI tree as JSON (`-` or no value = stdout) |
| `--size <w>x<h>` | `1280x820` | logical window size in pt |
| `--scale <n>` | `2` | pixels per pt (greater than 0, at most 8; at most 8192 px per side) |
| `--frames <n>` | `90` with a screenshot, else `4` | frames rendered after the script so animations settle |
| `--locale <tag>` | system language | fix the UI language, e.g. `--locale en` |
| `--inspector` | off | draw the inspector overlay into the screenshot |
| `--fullscreen` | off | simulate a fullscreen window (no title bar, no traffic lights) |

```sh
cargo run -- --screenshot shot.png --size 900x600
cargo run --release -- --script @tests/smoke.txt --screenshot shots/smoke.png
cargo run -- --dump-tree - | jq '.root'
```

An app with several windows renders all of them offscreen; `--screenshot` and `--dump-tree`
show the window the script ended in (see the `window` step below).

Velt reads only these flags (and `--headless`, `--autostart`) and leaves every other argument
to your app, so `my-app --open settings --screenshot shot.png` works when your `main()` reads
`--open` from `std::env::args()`. An argument that looks like a misspelt Velt flag
(`--screenshots`, `--dump_tree`, `-size`) gets a warning on stderr that names the right one;
so does `--size=900x600` — Velt flags take their value after a space. Apps that
need these flag names themselves can opt out with `App::new(..).cli_flags(false)`.

`--headless` (or the environment variable `VELT_HEADLESS=1`, which also works with
`cli_flags(false)`) is the long-running variant: the app stays offscreen and serves its devtools
until it is told to `quit`, so `velt devtools` or `velt mcp` can drive it step by step – see
[The `velt` CLI](crate::guide::cli).

Headless runs on the same GPU code path as the window and needs a GPU adapter – a software one
is enough. On machines without a GPU (CI runners, containers, cloud agents) Velt picks Mesa's
lavapipe or llvmpipe by itself (Debian/Ubuntu: `mesa-vulkan-drivers`, plus fonts such as
`fonts-inter` and `fonts-noto-core`); `VELT_GPU=software` forces software rendering so
screenshots look the same on every machine. Headless runs and `TestApp` show keyboard shortcuts in
the Mac spelling (`⌘K`) on every system, so snapshots match everywhere; set `VELT_KEYS=pc` to see
the Windows spelling (`Ctrl+K`). Velt's own CI renders its screenshots on macOS
(Metal) and on Linux without a GPU this way.

## Make your UI scriptable

Give every element a script or an agent should find a stable test id:

```rust
use velt::prelude::*;

let email = Signal::new(String::new());
let login = col()
    .gap(8.0)
    .child(input(email, "Email").test_id("login-email"))
    .child(button_primary("Sign in").test_id("login-submit"));
# let _ = login;
```

Test ids are plain strings and never shown. Use kebab-case names that describe the purpose
(`save-button`, `sidebar-projects`, `row-42-delete`).

## Script language

Steps are separated by `;` or new lines; lines starting with `#` are comments. The whole
script is checked **before** the first frame: unknown steps, wrong arguments and typos are
reported all at once (with "did you mean …?") and nothing runs.

| Step | Arguments | Does |
|---|---|---|
| `click-id <id>` | test id | click the center of the element (fails if not visible) |
| `click-text <text>` | text | click the topmost element whose text or placeholder contains `<text>` |
| `click <x> <y>` | pt | click at a position |
| `right-click-id <id>` / `right-click-text <text>` / `right-click <x> <y>` | | right click (context menus) |
| `move <x> <y>` | pt | move the pointer (hover) |
| `drag <x1> <y1> <x2> <y2>` | pt | press, move in 10 steps, release |
| `scroll <x> <y> <dy>` | pt | trackpad scroll at a position; positive `dy` scrolls down |
| `wheel <x> <y> <dy>` | pt | mouse-wheel scroll (no momentum) |
| `type <text>` | rest of the step | type into the focused field (click it first) |
| `key <name> [mods]` | key, modifiers | press a key: `enter`, `escape`/`esc`, `backspace`, `delete`, `tab`, `left`, `right`, `up`, `down`, `home`, `end`, `pageup`, `pagedown`, `space`, `f1`–`f12` or one character; modifiers `shift`, `ctrl`, `alt`, `cmd` joined with `+` |
| `assert-id <id>` | test id | fail unless the element is visible |
| `assert-text <text>` | text | fail unless some text or placeholder contains `<text>` |
| `wait <n>` | frames | advance n frames (1/120 s each) — for springs and transitions |
| `wait <n>ms` / `wait <n>s` | duration | real time, frames keep running — for timers, tooltips, hover delays |
| `resize <w> <h>` | pt | resize the window |
| `theme light\|dark\|system` | | switch the theme mode |
| `window <name>` | `main`, `#1`, `Window::id` or title | the following steps go to this window; waits up to 5 s for one that is still opening |

Matching is case-sensitive and by substring (`assert-text Saved` also matches "Saved 3 files").
`click-id` and `assert-id` only see elements that are actually painted — scroll an element
into view (or use a taller `--size`) before asserting it. One frame runs after every step;
a click is move, frame, press, frame, release.

```text
# tests/smoke.txt — sign-in flow
assert-id login-email
click-id login-email
type ada@example.com
key tab
type secret
click-id login-submit
wait 300ms
assert-text Welcome, Ada
theme dark
wait 30
```

Keyboard shortcuts use the platform's modifier: `key k cmd` on macOS, `key k ctrl` on Windows
and Linux.

## Exit codes and output

| Code | Meaning |
|---|---|
| `0` | all steps ran and every check passed |
| `1` | a check failed (`assert-*`, or `click-id`/`click-text` found nothing) — or writing an output file failed |
| `2` | invalid script or flags — nothing was executed |

On failure the run stops at the failing step, but the tree dump and the screenshot are still
written — exactly when you need them. A summary line goes to stderr, for example
`velt headless: FEHLGESCHLAGEN – Schritt 6/9 (Zeile 7, `click-id login-submit`): …` (the
messages are currently German).

## The UI tree (`--dump-tree`)

```text
{"viewport":[1280.0,820.0],"focused":null,"root":{"id":81723,"kind":"container",
 "rect":[0.0,0.0,1280.0,820.0],"clickable":false,"focused":false,"children":[
  {"id":9921,"kind":"input","rect":[24.0,60.0,320.0,34.0],"clickable":false,"focused":false,
   "test_id":"login-email","text":"Email","placeholder":"Email"},
  {"id":9922,"kind":"container","rect":[24.0,102.0,88.0,34.0],"clickable":true,"focused":false,
   "test_id":"login-submit","role":"button","children":[{"id":5,"kind":"text","rect":[…],
   "clickable":false,"focused":false,"text":"Sign in"}]}]}}
```

| Field | Meaning |
|---|---|
| `viewport` | window size in pt |
| `focused` (top level) | id of the focused element or `null` |
| `id` | element id (stable across rebuilds while position/key stay the same) |
| `kind` | `container`, `text`, `input`, `scroll`, `virtual_list`, `icon`, `image`, `canvas`, `portal` |
| `rect` | `[x, y, w, h]` on screen in pt (as painted: scroll offsets and transforms applied) |
| `clickable` | has a click or drag handler |
| `focused` | has keyboard focus |
| `test_id`, `name` | from `.test_id(..)` / `.name(..)` (some kit widgets name themselves, e.g. `"Combobox"`, `"Chip"`) |
| `role`, `aria_label`, `checked`, `selected` | accessibility info set explicitly by widgets (buttons: `"button"`) or by `.role(..)`/`.aria_*(..)` |
| `text` | text content; for inputs the value (or the placeholder when empty) |
| `placeholder` | inputs only |
| `secure`, `filled` | password fields: never the value, only whether it is filled |
| `children` | visible children; open dialogs and menus appear under `portal` nodes |

Use the rectangles to compute `click <x> <y>` targets for elements without a test id.

## A workflow for coding agents

1. Make the change, then `cargo build` (warnings are errors in CI).
2. Render the affected screen: `cargo run -- --screenshot /tmp/after.png --size 1280x820`
   (navigate there with `--script` first, e.g. `click-text Settings; wait 20`).
3. Look at the PNG. Check light and dark: add `theme dark; wait 30` for a second shot.
4. Assert what matters with `assert-text` / `assert-id`, so the check can run again in CI.
5. When something is not where you expect it, read `--dump-tree` instead of guessing
   coordinates.
6. To work with a running app instead of one-shot runs, keep `velt dev` open (or start the app
   with `--headless`) and use `velt devtools tree`, `velt devtools click '#id'`,
   `velt devtools screenshot /tmp/now.png` – or the same as tools through `velt mcp`.
7. Keep the check: write it as a `cargo test` in `tests/ui.rs` with `velt::testing`, so it
   runs again on every change.

## In CI

```yaml
# .github/workflows/ui.yml (excerpt)
- name: UI tests (velt::testing)
  run: cargo test
  env:
    VELT_UPDATE_SNAPSHOTS: "no"
- run: cargo build --release
- name: UI smoke test
  run: |
    mkdir -p shots
    ./target/release/my-app --script @tests/smoke.txt --screenshot shots/smoke.png --size 1280x820
- uses: actions/upload-artifact@v7
  if: always()
  with:
    name: screenshots
    path: shots/
```

The step fails with exit code 1 when an assertion fails, and the uploaded screenshot shows
the state at the failure. Projects from `velt new` already contain such a workflow
(`.github/workflows/ci.yml`): format, clippy, tests and dark/light screenshots on Linux without
a GPU.
On Linux runners without a GPU, install Mesa (`mesa-vulkan-drivers`) for image snapshots and
screenshots; tree snapshots and all other checks need no GPU.

## Testing logic without rendering

Element builders, hooks and signals work outside a running app, so normal `#[test]`
functions can call your components and state logic:

```rust
use velt::prelude::*;

fn total(items: &[(String, f64)]) -> f64 {
    items.iter().map(|(_, p)| p).sum()
}

fn cart_footer(items: Signal<Vec<(String, f64)>>) -> Element {
    row().child(text(format!("Total: {}", format_number(items.with(|v| total(v)), 2))))
}

let items = Signal::new(vec![("Coffee".to_string(), 3.5), ("Cake".to_string(), 4.25)]);
assert_eq!(items.with(|v| total(v)), 7.75);
let _el = cart_footer(items); // builds without a window
```

As soon as layout, focus or clicks matter, put the component into a `TestApp` (see
[UI tests with `cargo test`](#ui-tests-with-cargo-test)).
