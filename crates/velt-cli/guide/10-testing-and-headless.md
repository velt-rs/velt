# Testing and headless

> Every Velt app binary can run without a window: render a screenshot, click through a script with assertions, and dump the UI tree as JSON. Exit codes make it a UI test runner for CI and for coding agents.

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

Apps that need these flag names themselves can opt out with `App::new(..).cli_flags(false)`.

`--headless` (or the environment variable `VELT_HEADLESS=1`, which also works with
`cli_flags(false)`) is the long-running variant: the app stays offscreen and serves its devtools
until it is told to `quit`, so `velt devtools` or `velt mcp` can drive it step by step – see
[The `velt` CLI](https://docs.rs/velt/latest/velt/guide/cli/index.html).

Headless runs on the same GPU code path as the window and needs a GPU adapter – a software one
is enough. On machines without a GPU (CI runners, containers, cloud agents) Velt picks Mesa's
lavapipe or llvmpipe by itself (Debian/Ubuntu: `mesa-vulkan-drivers`, plus fonts such as
`fonts-inter` and `fonts-noto-core`); `VELT_GPU=software` forces software rendering so
screenshots look the same on every machine. Velt's own CI renders its screenshots on macOS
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

## In CI

```yaml
# .github/workflows/ui.yml (excerpt)
- run: cargo build --release
- name: UI smoke test
  run: |
    mkdir -p shots
    ./target/release/my-app --script @tests/smoke.txt --screenshot shots/smoke.png --size 1280x820
- uses: actions/upload-artifact@v4
  if: always()
  with:
    name: screenshots
    path: shots/
```

The step fails with exit code 1 when an assertion fails, and the uploaded screenshot shows
the state at the failure. Projects from `velt new` already contain such a workflow
(`.github/workflows/ci.yml`): format, clippy, tests and dark/light screenshots on Linux without
a GPU.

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
