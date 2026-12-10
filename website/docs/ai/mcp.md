# MCP server

> `velt mcp` is a Model Context Protocol server over stdio: setup, the app session, every `velt_*` tool with example arguments, results, recipes, protocol, troubleshooting and security.

Source: https://velt.edgarkessler.de/docs/ai/mcp/

`velt mcp` is a [Model Context Protocol](https://modelcontextprotocol.io) server over stdio. It
gives an AI agent the loop a developer has: build the app and read compiler errors, start it,
look at it (screenshots and a semantic UI tree), click, type and scroll like a user, wait for
results, read errors with the element that caused them, measure performance and run tests.

It is a thin layer over two things: **cargo** for building and testing, and the app's
**devtools endpoint** ([devtools.md](https://velt.edgarkessler.de/docs/ai/devtools/)) for everything that happens inside the running
app.

```text
agent ⇄ stdio (JSON-RPC 2.0) ⇄ velt mcp ─┬─ cargo build / test (compact diagnostics)
                                          └─ devtools socket ⇄ the app (window or headless)
```

## Setup

`velt new` puts this `.mcp.json` next to the project's `Cargo.toml` (template:
`crates/velt-cli/templates/project-extras/.mcp.json`); add it by hand to older projects:

```json
{
  "mcpServers": {
    "velt": {
      "type": "stdio",
      "command": "velt",
      "args": ["mcp"],
      "env": {}
    }
  }
}
```

Clients that read a project `.mcp.json` (Claude Code, Cursor, …) pick it up automatically; for
other clients register a stdio server with the command `velt` and the argument `mcp` (Claude Code
without the file: `claude mcp add velt -- velt mcp`). The server works in the directory it is
started in.

```text
velt mcp [--project <dir>] [--headless]

--project <dir>   project directory (default: current directory)
--headless        always start apps without a window (default: a window if a display is available)
```

Requirements: `velt` on `PATH`, and cargo – found via `$CARGO`, `PATH` or `~/.cargo/bin`
(set `"env": {"CARGO": "/path/to/cargo"}` if the client starts servers with a minimal `PATH`).

## The app session

Every app tool works on one app session:

1. **Attach.** If an app of this project already runs with devtools – typically the developer's
   `velt dev` window – the server attaches to it (`velt dev` windows first, then the newest app).
   The agent then sees and drives the same window the developer sees, and `velt dev`'s hot
   patching keeps working.
2. **Start.** Otherwise the server builds the app and starts it with `VELT_DEVTOOLS=1`: in a window
   when a display is available (macOS, Windows, Linux with X11/Wayland), else **headless**
   (offscreen, identical rendering). `velt_run` chooses explicitly: `{"headless": true}`,
   `{"size": "1280x800"}`, `{"bin": "showcase"}`, `{"args": ["--page", "kit"]}`.
3. **Auto-start.** Any app tool (`velt_tree`, `velt_click`, …) attaches or starts the app if no
   session exists, so `velt_run` is only needed to pick options. In a workspace with several apps
   the error lists them – then call `velt_run {"bin": "…"}`. A UI package without a binary
   (`velt new --template plugin`) runs its demo, `examples/demo.rs`.

An app started by the server has its stdout/stderr captured (last 2000 lines); `velt_logs` shows
new lines together with the app's log, and a crash report includes the last lines of output. After
a code change `velt_run {"restart": true}` rebuilds and restarts it; an attached `velt dev` window
is reloaded instead (it restarts on its own after Rust changes).

`velt_stop` ends an app the server started and only **detaches** from an attached one (the
developer's window keeps running) unless `{"quit": true}`. When the client closes stdin the server
quits the apps it started; a headless app also exits by itself when `velt mcp` disappears.

`project` (on `velt_build`, `velt_run`, `velt_test`, `velt_add`) switches the server to another
directory, e.g. after `velt_new`; the current session is closed first.

## Tools

Selectors are the same for all element tools: `id` (test_id – most robust), `text` (visible text
or accessible name), `role`, `node` (from `velt_tree`) or `x`+`y` in logical points.
Action tools (`velt_click`, `velt_type`, `velt_press`, `velt_scroll`) wait until the UI settled,
report handler errors in their result, and accept `"screenshot": true` to return an image of the
result in the same call.

**Several windows.** An app may open more windows (`velt::open_window`). The app tools
(`velt_screenshot`, `velt_tree`, `velt_click`, `velt_type`, `velt_press`, `velt_scroll`,
`velt_wait`, `velt_inspect`, `velt_perf`, `velt_run_script`, `velt_command`) take an optional
`window`: `"main"`, the `Window::id` (`"settings"`), the title or the number (`"#1"`). Without it
they work on the focused window – a newly opened window comes to the front, so after a click that
opens one, the next tool already sees it. An action that opens or closes a window lists the open
windows in its result; `velt_command {"cmd": "info"}` lists them at any time.

| Tool | Does | Example arguments |
| --- | --- | --- |
| `velt_build` | `cargo build`, compact errors/warnings (`file:line:col` + snippet), executable paths | `{}` · `{"bin": "showcase"}` · `{"release": true}` |
| `velt_run` | attach or build + start; returns app info and the UI tree | `{}` · `{"headless": true, "size": "1280x800"}` · `{"restart": true}` |
| `velt_stop` | stop (own app) or detach (attached app) | `{}` · `{"quit": true}` |
| `velt_screenshot` | PNG image (default max. 1280 px wide), optionally cropped to an element and saved | `{}` · `{"id": "settings-dialog", "pad": 16}` · `{"path": "shots/home.png"}` |
| `velt_tree` | the visible UI as text: role, name, `#test_id`, value, states, bounds | `{}` · `{"format": "json"}` · `{"max_nodes": 1000}` |
| `velt_click` | click; `button` left/right/middle, `count` 2 = double click | `{"id": "save"}` · `{"text": "New chat"}` · `{"x": 120, "y": 340, "button": "right"}` |
| `velt_type` | type into the focused field or `id`/`node`/`into`; `clear`, `submit` | `{"text": "Ada", "id": "name"}` · `{"text": "velt", "into": {"text": "Search"}, "submit": true}` |
| `velt_press` | key or shortcut; `primary` = ⌘ on macOS, Ctrl elsewhere | `{"key": "escape"}` · `{"key": "primary+s"}` · `{"key": "tab", "repeat": 3}` |
| `velt_scroll` | scroll over an element/point (positive `dy` = down) | `{"id": "message-list", "dy": 600}` |
| `velt_wait` | wait for an element to appear/disappear (`timeout_ms`, default 5000), or a fixed time (`ms`) or number of frames (`frames`) | `{"text": "Saved"}` · `{"id": "spinner", "gone": true, "timeout_ms": 15000}` · `{"frames": 30}` |
| `velt_inspect` | layout rect, padding/gap, colors, handlers, role, states, path of one element | `{"id": "save"}` |
| `velt_logs` | log entries (errors with element path + hint) and new process output; incremental via `since` | `{}` · `{"level": "error"}` · `{"since": 42}` |
| `velt_perf` | CPU frame times p50/p95/max, fps, rebuilds vs. relayouts, element/GPU counts, hints | `{"reset": true}` → act → `{}` |
| `velt_run_script` | many steps in one call; `mode: "fresh"` runs a clean headless instance like CI and returns its final screenshot | `{"script": "click-text +1; click-text +1; assert-text 2"}` |
| `velt_test` | `cargo test` summary: counts, failing tests with their panic messages, or compile errors | `{}` · `{"filter": "login"}` · `{"package": "my-app"}` |
| `velt_new` | new project (`minimal`, `dashboard`, `ai-chat`, `plugin`) incl. AGENTS.md, CLAUDE.md, `.mcp.json`, CI workflow and dev container | `{"name": "notes"}` · `{"name": "crm", "template": "dashboard"}` |
| `velt_add` | `velt add` packages (`kit`, components, plugins) | `{"packages": ["kit"]}` · `{"packages": ["data-table", "command-palette"]}` |
| `velt_doctor` | `velt doctor`: Rust vs. minimum version, C toolchain, system libraries, GPU, PATH | `{}` |
| `velt_docs` | search the Velt guide (same search as `velt docs --search`), read a chapter, or list the chapters | `{"query": "modal form"}` · `{"chapter": "recipes"}` · `{}` |
| `velt_command` | any other devtools command: `hover`, `focus`, `drag`, `assert`, `resize`, `theme`, `locale`, `state`, `reload`, `info`, … | `{"cmd": "theme", "args": {"mode": "dark"}}` · `{"cmd": "state"}` |

Each tool description in `tools/list` repeats this with examples, so the model learns the usage
from the server itself; `initialize`/`server/discover` also return short workflow instructions.

### Results

- **Text** results are compact JSON (`{"target": {"x": 479, "y": 379.3, "bounds": […], "role": "button", "name": "+1", …}}`)
  or, for `velt_tree`, the tree text.
- **Images** are MCP image content (`{"type": "image", "mimeType": "image/png", "data": "…"}`)
  followed by a caption such as `1320×900 px, px_per_pt 1 – point = pixel / 1`. Clicks use points:
  `x_pt = origin_x + x_px / px_per_pt` (`origin` is set for cropped screenshots).
- **Failures** are tool results with `isError: true` and an explanation the agent can act on:
  what was not found, similar names (`Ähnlich: "Speichern"`), that a modal dialog is open, the
  compiler errors of a failed build, or the exit status and last output of a crashed app. Runtime
  messages from the app are German (Velt's diagnostic language); tool descriptions and the
  server's own messages are English.

## Recipes

**Fix a UI bug.**

```text
velt_build                          → compiler errors with file:line:col, or "Build OK"
velt_run                            → app info + UI tree
velt_click {"text": "Speichern"}    → result, or "errors": [{"element": "… › button \"Speichern\"", "hint": …}]
velt_logs {"level": "error"}        → the panic with element path and hint
(edit the code)
velt_build → velt_run {"restart": true} → velt_click … → velt_screenshot
```

**Check visuals.** Navigate with `velt_tree` (cheap, exact), judge with `velt_screenshot`; crop
to one element (`{"id": "card-3", "pad": 16}`) to see details at full resolution; switch theme or
language with `velt_command {"cmd": "theme", "args": {"mode": "light"}}` /
`{"cmd": "locale", "args": {"locale": "en-US"}}`.

**Regression flow.** `velt_run_script` with `"mode": "fresh"` builds the app, runs the steps in a
new headless instance exactly like CI (`--script`) and returns pass/fail plus the final
screenshot. The same script can go into CI unchanged.

**Pair with a developer.** The developer runs `velt dev`; the agent attaches to that window,
drives it and sees the same state. Code edits hot-patch (or restart) the window by themselves;
`velt_run {"restart": true}` reloads it.

**Performance.** `velt_perf {"reset": true}`, perform the interaction, `velt_perf {}`. Debug builds
are 5–20× slower (`debug_build: true`); measure with `velt_run {"release": true}`.

**A second window.** `velt_click {"text": "Settings …"}` → the result lists `"windows"`;
`velt_tree {}` now shows the settings window; `velt_screenshot {"window": "main"}` looks at the
main window in between; `velt_click {"text": "Done", "window": "settings"}` closes it again.

## Protocol

| Generation | How | Versions |
| --- | --- | --- |
| handshake | `initialize` → `notifications/initialized`; the requested version is echoed if supported, else `2025-11-25` | `2025-11-25`, `2025-06-18`, `2025-03-26`, `2024-11-05` |
| per request | `_meta["io.modelcontextprotocol/protocolVersion"]` and `…/clientCapabilities` on every request; `server/discover` lists versions and capabilities; results carry `resultType: "complete"` and `_meta["io.modelcontextprotocol/serverInfo"]` | `2026-07-28` |

Methods: `initialize`, `ping`, `server/discover`, `tools/list`, `tools/call`. Capabilities:
`tools` only (no resources, prompts or sampling). Notifications are accepted and never answered;
batches (older revisions) are answered as batches. Requests are handled one at a time – a build
blocks the next call until it is done.

| JSON-RPC error | When |
| --- | --- |
| `-32700` | the line is not JSON |
| `-32600` | not a JSON-RPC request object |
| `-32601` | unknown method |
| `-32602` | unknown tool, `arguments` not an object, or per-request `_meta` without client capabilities |
| `-32022` | unsupported per-request protocol version (`data.supported` lists the versions) |

Invalid tool *arguments* (e.g. `velt_type` without `text`) are tool results with `isError: true`,
so the model sees and fixes them.

## Troubleshooting

| Symptom | Cause and fix |
| --- | --- |
| `cargo not found` | the client started `velt mcp` with a minimal `PATH` – set `CARGO` in the server's `env` |
| `several apps in … – choose one with "bin"` | workspace with several binaries – `velt_run {"bin": "…"}` |
| `the app exited during startup` | the message contains the exit status and the last output lines; headless rendering needs a working GPU adapter (wgpu) |
| `kein sichtbares Element …` (`not_found`) | the element is not visible: check `velt_tree`, follow the suggestions, scroll it into view, or `velt_wait` for it |
| clicks on visible elements fail | a modal dialog is open (the tree header says so) – close it (`velt_press {"key": "escape"}`) or act inside it; or something covers the element (`occluded` names it) |
| `"settled": false` | something animates continuously (spinner); the result is valid, the screen may still move |
| the app does not show the code change | an app started by the server keeps its build: `velt_run {"restart": true}` |
| several MCP clients on one project | each attaches to the same `velt dev` window or starts its own app; apps started by one server are attached to by others like any running app |

## Security

- `velt mcp` talks only over stdio; it opens no network port. It reaches apps through their
  devtools endpoints (local socket or loopback TCP with a per-app token, see
  [devtools.md](https://velt.edgarkessler.de/docs/ai/devtools/#security)); the token is never shown to the agent.
- The tools act with the rights of the user who started the client: `velt_build`/`velt_test`/
  `velt_run` run cargo, which executes the project's build scripts, tests and app; `velt_new` and
  `velt_add` write files (`velt_add` installs plugins and crates from crates.io); `velt_screenshot`
  with `path` writes a PNG relative to the project. Give the agent the same trust you would give
  it for `cargo run`, and use the client's approval settings for these tools. Read-only tools are
  marked with `readOnlyHint` (`velt_screenshot`, `velt_tree`, `velt_wait`, `velt_inspect`,
  `velt_logs`, `velt_perf`, `velt_doctor`, `velt_docs`).
- Password fields are masked in trees, inspections, typing results and state; the agent cannot
  read a secret that is already in the UI.
