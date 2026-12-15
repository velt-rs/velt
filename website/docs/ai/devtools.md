# DevTools

> See and drive a running Velt app: turning the devtools endpoint on, discovery, the protocol, selectors, commands, the UI tree, logs, headless scripts and the `velt devtools` command.

Source: https://velt.edgarkessler.de/docs/ai/devtools/

A Velt app can expose a small, local **devtools endpoint**. Through it a person, a script or an
AI agent can read the visible UI as a semantic tree, take screenshots, click, type, scroll, wait
for things to appear, inspect elements, read logs and errors, and measure performance – in a real
window or headless (offscreen, identical rendering).

The same command set powers three front ends:

| Front end | For | Docs |
| --- | --- | --- |
| `velt devtools <command>` | humans, shell scripts | [below](#velt-devtools) |
| `velt mcp` | AI agents (Model Context Protocol) | [mcp.md](https://velt.edgarkessler.de/docs/ai/mcp/) |
| `my-app --script "…"` | CI, one-shot headless checks | [Headless scripts](#headless-scripts) |

Scripts and live commands run on **one shared executor** (`velt-shell/src/devtools_exec.rs`), so a
step behaves the same in a CI script, in `velt devtools` and in an MCP tool call.

## Turning it on

| How | Effect |
| --- | --- |
| `velt dev` | on automatically (debug build with live patching) |
| `VELT_DEVTOOLS=1 cargo run` | on, in any build – also release |
| `VELT_HEADLESS=1 cargo run` or `my-app --headless` | no window: renders offscreen and serves the endpoint until `quit` or until the parent process exits |
| `VELT_DEVTOOLS=0` | forced off, also under `velt dev`; `--headless` then refuses to start |

Release builds never open the endpoint unless `VELT_DEVTOOLS=1` is set explicitly (this also
applies to `--headless`). When it is off nothing runs: no thread, no socket, no file; the hooks in
the UI runtime are a flag check.

The first request on a new connection must arrive within 5 seconds; malformed or unauthenticated
requests are answered once and close the connection. JSON objects are limited to 256 fields.

Headless mode uses the app's window size (`App::new(…).size(w, h)`) unless `--size 1280x820` is
given; `--scale`, `--locale` and `--fullscreen` work as for screenshots. `--screenshot`,
`--dump-tree` and `--script` keep their one-shot meaning and take precedence over serving.

```sh
VELT_HEADLESS=1 cargo run &           # app without a window
velt devtools tree                    # what is on screen?
velt devtools click "Dialog testen"   # click by visible text
velt devtools screenshot shot.png     # look at it
velt devtools quit
```

## Discovery

On start the app writes a discovery file into a private per-user directory:

| OS | Directory |
| --- | --- |
| macOS | `$TMPDIR/velt-devtools` (the per-user temp dir) |
| Linux | `$XDG_RUNTIME_DIR/velt-devtools`, else `/tmp/velt-devtools-<uid>` |
| Windows | `%LOCALAPPDATA%\velt\devtools` |
| any | `$VELT_DEVTOOLS_DIR` overrides (tests, several profiles) |

`<pid>.json` contains `v` (protocol version, currently `1`), `pid`, `app` (window title), `exe`,
`cwd`, `endpoint`, `token`, `dev` (started by `velt dev`), `headless`, `started` (ms since epoch)
and `velt` (framework version). The endpoint is `unix:<dir>/<pid>.sock` on macOS and Linux and
`tcp:127.0.0.1:<port>` on Windows (and as a fallback when a Unix socket cannot be created, e.g. a
path that is too long). Both files are removed when the app exits; clients delete leftovers of
crashed apps (their socket no longer accepts connections).

## Protocol

One JSON object per line in each direction (UTF-8, `\n`-terminated, at most 4 MiB per request).
Requests on a connection are answered in order; up to 16 connections may be open at once.

```text
→ {"cmd": "click", "text": "+1", "token": "…", "req": 1}
← {"req": 1, "ok": true, "cmd": "click", "result": {"target": {"x": 479, "y": 379.3, "bounds": [458, 362.3, 42, 34], "node": 1095929618550, "role": "button", "name": "+1"}}}
```

Errors carry a machine-readable `code`, a `hint` for the next attempt and, where useful,
`suggestions`:

```text
→ {"cmd": "click", "text": "Zurücksetzn", "token": "…", "req": 2}
← {"req": 2, "ok": false, "cmd": "click", "error": "kein sichtbares Element mit Text 'Zurücksetzn'", "code": "not_found", "hint": "Ähnlich: \"Zurücksetzen\". `tree` zeigt alle sichtbaren Elemente mit Rolle, Name und #test_id; …", "suggestions": ["\"Zurücksetzen\""]}
```

| Code | Meaning |
| --- | --- |
| `bad_request` | unknown command, missing or invalid field (the hint shows a valid request) |
| `not_found` | no visible element matches the selector |
| `occluded` | the element is covered by something else (toast, overlay) – the error names it |
| `timeout` | `wait` ran out, or the UI thread did not answer in time (hang) |
| `failed` | the action could not be performed (e.g. element not focusable, screenshot not writable) |
| `unauthorized` | token missing or wrong |

`req` is an optional request id that is echoed back (a numeric `id` is accepted as well – a
*string* `id` is a selector, see below). Messages and hints are German, like the rest of Velt's
diagnostics; field names and codes are stable English identifiers.

Commands run on the UI thread between frames (a channel plus an event-loop wake-up), so they see a
consistent state and never race with rendering. `ping` and `logs` are answered on the connection
thread and work even while the UI thread hangs.

**Settling.** After an action the endpoint keeps rendering until the UI is idle again (animations,
momentum scrolling; at most 2.5 s / 600 frames) and only then answers, so the next `tree` or
`screenshot` sees the result. If something animates forever the result says `"settled": false`.
Send `"settle": false` to skip this. If an event handler panicked or reported an error during the
action, the result contains `"errors": [{"msg", "element", "hint", "location"}]`.

### Selectors

Every command that targets an element accepts these fields (combine them to narrow down):

| Field | Matches |
| --- | --- |
| `id` | `test_id` set in code: `button("Speichern").test_id("save")` – the most robust choice |
| `text` | visible text or accessible name: exact match wins, then case-insensitive, then substring |
| `role` | `button`, `textbox`, `checkbox`, `switch`, `tab`, `menuitem`, `dialog`, … |
| `node` | node id printed by `tree` (stable while the element exists) |
| `x`, `y` | a point in logical points (pt), the coordinate system of `tree` |
| `exact` | `true` = only exact text matches |

When several elements match equally well, the topmost (last painted) wins and the result reports
`"ambiguous": n`. For actions, interactive elements (clickable, focusable) beat plain text with the
same name. While a **modal dialog** is open, clicks, typing, hovering and focus only reach the
dialog (the error says so); `assert`, `wait`, `inspect`, screenshot crops and scroll/drop targets
also see what is visible behind it.

### Windows

An app can have several windows (`velt::open_window`). Every command works on one of them:

| Field | Matches |
| --- | --- |
| `window` | `"main"`, the number (`1` or `"#1"`, as listed by `info`), the `Window::id` (`"settings"`) or the title (exact, else a unique part; case-insensitive) |

Without `window` a command goes to the **focused** window: the one brought to the front last –
a newly opened window counts, so after a click that opens a window, the next command already
works on it. Windows are numbered in the order they opened (`0` = main window); numbers are never
reused. An unknown window fails with `not_found` and lists the open windows in `suggestions`; an
ambiguous title fails with `bad_request`. When an action opens or closes a window, its result
contains `"windows"` (same objects as in `info`). Inside a `script`, the step `window <name>`
switches for the following steps and waits up to 5 s for a window that is still opening.

### Commands

| Command | Fields | Result |
| --- | --- | --- |
| `ping` | – | `{"pong": true}` |
| `info` | – | `app` (title of the main window), `window` (number of the target window), `windows` (`handle`, `title`, `id`, `main`, `focused`, `visible`, `selected`, `size`), `pid`, `velt`, `protocol`, `headless`, `viewport`, `scale`, `dark`, `locale`, `frame`, `commands` – `viewport`, `scale` and `frame` are those of the target window |
| `tree` | `format`: `text` (default) or `json`; `max_nodes` (400) | `{"text", "count"}` or the JSON tree |
| `screenshot` | `path`, `max_width`, `max_height`, selector (crop), `pad` (8 pt) | `width`, `height`, `px_per_pt`, `bytes`, `origin` (crop), `path` or `png_base64` |
| `click`, `double_click`, `right_click` | selector, `button` (`left`/`right`/`middle`), `count` (1–3) | `{"target"}` |
| `hover` | selector | `{"target"}` |
| `type` | `text`; field via `target` (selector object or text) or `id`/`node`; `clear`, `submit` | `typed` (count), `field`, `value` (`filled` for password fields), `warning` if no field was focused |
| `press` (alias `key`) | `key` (`enter`, `escape`, `cmd+s`, `primary+z`, single character …), `mods`, `repeat` | `{"key", "handled"}` |
| `scroll` (alias `wheel`) | selector or point (default: window center), `dx`, `dy` (pt, positive = down/right) | `{"at", "dx", "dy"}` |
| `drag` | `from`, `to` (selector objects or text) or `x1`,`y1`,`x2`,`y2`; `steps` (10) | `{"from", "to"}` |
| `focus` | selector | `{"target"}` |
| `wait` | `ms`, or `frames`, or selector + `gone` + `timeout_ms` (5000) | `waited_ms`, `found` / `gone` |
| `assert` | selector, `gone` | `{"found"}` or `{"gone": true}` – else `not_found` (missing) or `failed` (with `gone`: still visible) |
| `resize` | `w`, `h` (pt) | `{"viewport"}` |
| `theme` | `mode`: `light`, `dark`, `system` | `{"theme"}` |
| `locale` | `locale`, e.g. `en-US` | `{"locale"}` |
| `logs` | `since` (sequence number, exclusive; 0 = the newest `limit` entries), `limit` (100), `level` | `{"entries", "last", "dropped"}` – `last` is the newest sequence number; to continue, pass the highest `seq` you received (`last` unless `limit` cut the list) |
| `perf` | `reset`, `ms` (keep rendering this long first) | CPU frame times p50/p95/max, fps, rebuilds, relayouts, elements, GPU instances, `debug_build`, `hints` |
| `inspect` | selector | layout rect, padding/gap/alignment, colors, radius, handlers, role, states, `path` |
| `state` | `limit` (100) | `exposed` signals, `hooks` (`use_state` with call site), other `signals` |
| `reload` | – | rebuilds the view and re-reads `velt dev` live values: `{"hot_patch", "note"}` |
| `quit` | – | ends the app after the answer was sent |
| `script` | `script` (alias `src`) | `{"ok", "done", "total", "checks", "summary", "failure"}` – see [below](#headless-scripts) |

Keys for `press`: `enter`, `escape`/`esc`, `backspace`, `delete`, `tab`, `left`, `right`, `up`,
`down`, `home`, `end`, `pageup`, `pagedown`, `space`, `f1`–`f12` or any single character.
Modifiers: `shift`, `ctrl`, `alt`, `cmd`, and `primary`/`mod` (⌘ on macOS, Ctrl elsewhere – use it
for app shortcuts so the same command works on every platform).

### The tree

`hello` with its dialog open, after typing "Ada" into the name field:

```text
window "Hallo Velt" 620x480 @2x [modal: nur der offene Dialog ist bedienbar]
  group node=149910311654 @0,0 620x480
    dialog "Live-Patch Testdialog" [modal] @80,91 460x298
      label "Live-Patch Testdialog" @102,113 376x21
      label "Ändere Abstände oder Button-Texte im Code – Dialog, Fokus & Eingaben bleiben erhalten." @102,137 376x36
      button "Schließen" node=539326721237 @490,113 28x28
      label "Name" @102,189 416x18
      textbox "z. B. Ada Lovelace" node=182521852594 value="Ada" [focused] @102,215 416x34
      label "E-Mail" @102,257 416x18
      textbox "ada@velt.rs" node=747539550916 value="" @102,283 416x34
      button "Abbrechen" node=911784872490 @335,333 90x34
      button "Speichern" node=792337502828 @433,333 85x34
```

One line per element: role, name, `#test_id` (or `node=` for interactive elements without one),
value, range (`range=v/lo–hi`), state flags (`focused`, `disabled`, `checked`/`unchecked`,
`selected`, `expanded`/`collapsed`, `modal`) and bounds `@x,y wxh` in pt. A filled password field
shows `value=<verborgen>`. Only what is visible is listed – scroll to reveal more. Errors shown in
the window's error banner appear as `! Fehler: …` lines under the header. `format: "json"` returns
the same data as nested objects.

### Expose your own state

```rust
let filter = Signal::new(String::new());
velt::ui::devtools::expose("filter", filter); // listed under "exposed" by `state`
```

`use_state` hooks are listed automatically, with their call site, while devtools are on. Values
print with `Debug` (types without it are counted as `opaque`); names that sound like secrets
(`password`, `secret`, `token`, `api_key`, `credential`, `private`, …) and signals bound to password
fields are masked.

## Logs and errors

`VELT_LOG` controls what goes to stderr; the in-memory ring buffer read by `logs` (the last 500
entries) keeps every level.

| Value | Effect |
| --- | --- |
| *(unset)* | text lines, level `info` and up |
| `debug`, `info`, `warn`, `error`, `off` | minimum level |
| `json` | one JSON object per line (combine: `VELT_LOG=json,debug`) |

```rust
use velt::ui::devtools::log;
log::info("sync finished");
log::warn(format!("{n} entries skipped"));
```

A panic inside an event handler, a timer or the view function does not crash the app: Velt catches
it, keeps the last good state, shows an error banner and reports it with the **element path** and
a **hint**:

```text
velt panic: Klick-Handler: index out of bounds: the len is 0 but the index is 3 (src/main.rs:42)
  Element: group › dialog "Einstellungen" › button "Kaputt" #boom
  Hinweis: Ein Event-Handler ist abgestürzt; die App läuft mit dem letzten guten Zustand weiter. Ursache: src/main.rs:42. Index außerhalb der Liste – mit .get(i) prüfen statt [i]. Mit RUST_BACKTRACE=1 gibt es den ganzen Backtrace.
```

In text mode Rust's own `thread '…' panicked at …` line comes first. The log entry carries the same
data as fields (`handler`, `panic`, `location`, `element`, `hint`); it appears in the `errors` array
of the action that triggered it and – with `VELT_LOG=json` – as the only stderr output, one JSON
line. Hints exist for the common causes (index out of bounds, `unwrap` on
`None`/`Err`, `RefCell` borrowed twice, overflow, division by zero). A custom hook installed with
`velt::ui::set_error_hook` receives the text including the `Element:` and `Hinweis:` lines;
`velt::ui::report_error(msg)` puts your own errors into the same banner, log and hook.

## Headless scripts

`--script` runs steps once and exits – ideal for CI. The format is unchanged since v0.1:

```sh
my-app --screenshot out.png --size 900x600 \
  --script "click-text +1; wait 10; assert-text 1; click-text Dialog testen; wait-text Speichern"
my-app --dump-tree tree.json --script @ui-test.txt   # steps from a file, one per line, # = comment
```

Steps: `move x y`, `click x y`, `click-id`, `click-text`, `double-click[-id|-text]`,
`right-click[-id|-text]`, `hover[-id|-text]`, `focus-id`, `assert-id`, `assert-text`, `wait-id`,
`wait-text`, `wait-gone-id`, `wait-gone-text` (each up to 5 s), `resize w h`,
`theme light|dark|system`, `locale <tag>`, `drag x1 y1 x2 y2`, `scroll x y dy`, `wheel x y dy`,
`key <key> [mods]`, `type <text>`, `wait <frames>|<n>ms|<n>s`, `screenshot <file>`,
`window main|<number>|<id>|<title>` (following steps go to that window; waits up to 5 s for it).
With several windows, `--screenshot` and `--dump-tree` show the window the script ended in.

The whole script is validated before the first frame. Exit codes: `0` passed, `1` a check failed
(`assert-*`, `click-*`/`wait-*` without a match), `2` invalid script or arguments (nothing ran).
The same steps can be sent to a running app as `{"cmd": "script", "script": "…"}`: they run exactly
as in CI (one frame per step), and the answer comes once the UI has settled afterwards.

## `velt devtools`

```text
velt devtools [--pid <pid> | --app <name>] [--window <window>] [--json] [--no-settle] <command> …

list                                running apps with devtools and their windows
info | ping
tree [--json] [--max <n>]
screenshot [file.png] [--max-width <px>] [--of <target>]
click <target> [--right | --double]       hover | focus | inspect <target>
type <text> [--into <target>] [--clear] [--submit]
press <key> [mods]                  scroll [<target>] <dy> [--dx <n>]      drag <from> <to>
wait <ms> | wait <target> [--gone] [--timeout <ms>]      assert <target> [--gone]
logs [--since <n>] [--level <l>] [--follow]      perf [--reset] [--ms <n>]      state [--limit <n>]
resize <w> <h> | theme light|dark|system | locale <tag> | reload | quit
script <steps | @file>              raw '<json>'
```

Targets: `#save` (test_id), `Speichern` (text), `120,300` (point in pt), `node:42`,
`role:button`, `role:button:OK`, `text:#1` (literal text that would otherwise look like a target).
Without `--pid`/`--app` an app started from the current directory is preferred, else the newest
one. `--window settings` sends the command to another window of the app (see
[Windows](#windows)); `list` prints each app's windows below it:

```text
  41207  Velt Desktop             Fenster              /Users/ada/desktop
         #0 „Velt Desktop“ 720×640 pt · Hauptfenster
         #1 „Einstellungen“ 440×330 pt · Kennung settings · fokussiert · Ziel ohne --window
```

Exit codes: `0` done, `1` the command failed (not found, timeout, assertion), `2` usage or
connection error.

## Security

- **Off by default** outside `velt dev`; release builds need an explicit `VELT_DEVTOOLS=1`.
- **Local only.** Unix sockets live in a private directory: created with `0700`; refused if it is
  a symlink or owned by another user; group/world permissions are removed. The socket and the
  discovery file are `0600`. On Windows the endpoint binds `127.0.0.1` only, and clients refuse
  non-loopback endpoints.
- **Token.** Every request must carry the 128-bit random token from the discovery file (compared
  in constant time). Only the user who started the app can read it.
- **Secrets stay hidden.** Password fields (`.secure()`) never show their value in the tree, in
  `inspect` or in `type` results (only whether they are filled); `state` masks signals bound to
  them and names that sound like secrets.
- **What a token holder can do:** everything a user at the keyboard can do in this app, plus
  writing screenshot PNGs to a `path` of their choice (with the app user's rights). Requests cannot
  run code or shell commands and cannot read files. Treat the token like the session itself.
