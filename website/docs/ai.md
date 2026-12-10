# AI agents and MCP

> Give your coding agent eyes and hands. With `velt mcp`, Claude Code, Codex and Cursor build your app, run it, take screenshots, click, type and read the UI tree, then prove the fix with a script.

Source: https://velt.edgarkessler.de/docs/ai/

Coding agents write Rust well, but they can't see a window. With Velt they build your app, run
it, take screenshots, click, type and read the UI tree, then prove the fix with a script before
they hand it back.

## The loop

Every step returns text or an image a model can read, so the agent checks its own work.

1. **Write.** The agent looks the API up with `velt docs --search` instead of guessing, then
   edits plain Rust.
2. **Build.** Compiler errors come back compact: file, line, column and the code around it.
3. **Look.** A screenshot of the window or of one element, and the UI tree with roles, names,
   test ids and positions.
4. **Prove.** Clicks, typing and assertions in the running app. The same steps become a script
   your CI runs.

With `velt dev` running, edits to numbers, strings and `.tw()` classes land in the open window
without a restart.

## Set up MCP

The MCP server ships inside the `velt` CLI ([install it](https://velt.edgarkessler.de/docs/start/installation/) first). It
talks to your agent over stdio and treats the folder it starts in as the project.

### Claude Code

```sh
claude mcp add velt -- velt mcp
```

Run it in your project folder. Projects made with `velt new` don't need it: they contain a
`.mcp.json`, and Claude Code asks once whether to use the server.

### Codex

```sh
codex mcp add velt -- velt mcp
```

Or add it to `~/.codex/config.toml` yourself:

```toml
[mcp_servers.velt]
command = "velt"
args = ["mcp"]
```

### Cursor

`.cursor/mcp.json` in the project folder, or `~/.cursor/mcp.json` for all projects:

```json
{
  "mcpServers": {
    "velt": { "command": "velt", "args": ["mcp"] }
  }
}
```

### Any MCP client

Any client that speaks MCP over stdio works. This is the `.mcp.json` that `velt new` writes:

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

Options: `--project <dir>` for another folder, `--headless` to never open a window. If your
client starts servers with a minimal `PATH`, set `CARGO` to the path of `cargo` in `env`.

### How it behaves

- **Drives the window you already have.** If `velt dev` is running, the agent attaches to that
  window and sees what you see. Otherwise it starts the app itself, with a window or headless.
- **Local.** The server opens no network port. It reaches the app through a local,
  token-protected endpoint, and the agent never sees the token.
- **Same trust as `cargo run`.** Building runs your build scripts and tests. Read-only tools such
  as screenshot, tree and logs are marked as read-only, so your client can allow them without
  asking.

## The tools

| Tool | What the agent gets |
|---|---|
| `velt_build` | Errors and warnings as `file:line:col` with the code around them; on success, the path of the binary |
| `velt_run`, `velt_stop` | Attaches to the window `velt dev` has open, or builds and starts the app, with a window or headless. Stopping only detaches from your window |
| `velt_screenshot` | A PNG of the window, 1280 px wide at most by default, or cropped to one element at full resolution |
| `velt_tree` | The visible UI as text, one line per element: role, name, test id, value, states and position |
| `velt_click`, `velt_type`, `velt_press`, `velt_scroll` | Input like a person, by test id, text, role or point. Each call waits until the UI has settled, reports errors from event handlers and can return a screenshot |
| `velt_wait` | Waits until an element appears or disappears, or for a fixed time |
| `velt_inspect` | One element in detail: layout rectangle, padding and gap, colors, event handlers, role and states |
| `velt_logs` | The app's log and output. A panic in a click handler arrives with the element that caused it and a hint |
| `velt_perf` | CPU time per frame (p50, p95, max), fps, rebuilds and relayouts, element and GPU instance counts |
| `velt_run_script` | Many steps in one call. In fresh mode it runs a clean headless instance like CI does and returns the final screenshot |
| `velt_test` | `cargo test`, summarised: counts, failing tests with their panic messages, or the compile errors |
| `velt_new`, `velt_add`, `velt_doctor` | Create a project (`minimal`, `dashboard`, `ai-chat` or `plugin`), add packages, check the toolchain |
| `velt_docs` | Search the Velt guide (same search as `velt docs --search`), read a chapter, or list the chapters |
| `velt_command` | Every other DevTools command: hover, focus, drag, theme, locale, state, reload and more |

Arguments, results and recipes for each tool are in the [MCP server reference](https://velt.edgarkessler.de/docs/ai/mcp/).

## DevTools from the terminal

While `velt dev` runs, the app listens on a local, token-protected endpoint. `velt devtools`
talks to it: the same tree, clicks, screenshots and logs the MCP tools use, for agents that prefer
a shell, and for you.

```sh
velt devtools tree
velt devtools click "#save"
velt devtools type 'Ada' --into '#name' --submit
velt devtools wait Saved --timeout 3000
velt devtools screenshot after.png
velt devtools logs --level error --follow
```

Elements are found by test id (`#save`), visible text (`Save`), role (`role:button:OK`), node id
from the tree (`node:42`) or a point (`120,300`).

| Turn it on | |
|---|---|
| `velt dev` | on automatically |
| `VELT_DEVTOOLS=1 cargo run` | on in any build, release included |
| `VELT_HEADLESS=1 cargo run` | no window: renders offscreen and keeps serving |

The endpoint protocol and every command are in the [DevTools reference](https://velt.edgarkessler.de/docs/ai/devtools/).

## Without MCP: headless flags

Every Velt app understands `--script`, `--screenshot` and `--dump-tree`. Any agent that can run a
command and open a PNG can work this way, and so can your CI.

```sh
cargo run -- --screenshot /tmp/after.png --size 1280x820
cargo run -- --script "click-id save; wait 10; assert-text Saved" --screenshot /tmp/after.png
cargo run -- --script "theme dark; wait 30" --screenshot /tmp/dark.png
cargo run -- --script @tests/smoke.txt --screenshot shots/smoke.png
cargo run -- --dump-tree tree.json
```

| Exit code | Meaning |
|---|---|
| `0` | All steps ran and every check passed |
| `1` | A check failed, or a click or wait found nothing. The screenshot and tree are still written |
| `2` | The script or the flags are invalid. Nothing ran |

The whole script is checked before the first frame. The script language, all flags and the tree
schema are in [Testing and headless](https://velt.edgarkessler.de/docs/guide/testing-and-headless/).

## Cloud agents and CI

Cloud machines usually have neither GPU nor display. Velt's headless mode renders offscreen and
falls back to software rendering with Mesa's lavapipe or llvmpipe — no X11, no Wayland, no Xvfb.
`VELT_GPU=software` uses only software adapters, so screenshots come out the same on every
machine. The Velt dev image (`ghcr.io/velt-rs/velt-dev`) has Rust, Mesa, fonts, the `velt` CLI
and pre-compiled dependencies:

```sh
docker run --rm -v "$PWD":/workspace ghcr.io/velt-rs/velt-dev:0.2 \
  cargo run -- --screenshot shot.png
```

Setups for Codespaces, GitHub Actions, Claude Code on the web and Codex cloud are in
[Cloud agents and CI](https://velt.edgarkessler.de/docs/ai/cloud-agents/).

## Docs for models

- [`/docs/llms.txt`](https://velt.edgarkessler.de/docs/llms.txt), [`/docs/llms-full.txt`](https://velt.edgarkessler.de/docs/llms-full.txt) and every page
  as Markdown — see [Docs for LLMs](https://velt.edgarkessler.de/docs/reference/llms/).
- `velt docs --search "<terms>"`: the best-matching sections with working examples, offline and
  for the installed version.
- Every project from `velt new` starts with `AGENTS.md`, `CLAUDE.md` and `.mcp.json`: how to run,
  look and test, and the rules for Velt code.

## The setup prompt

Paste this into Claude Code, Codex or Cursor and replace the placeholder with your idea. The agent
installs Velt, connects its tools, builds the app and shows you proof that it works.

```text
Set up Velt (a GPU-native Rust desktop UI framework) and build an app with it.
What I want to build: [describe your app here]

1. Install. If `velt --version` fails, install the CLI:
   macOS / Linux: curl -fsSL https://raw.githubusercontent.com/velt-rs/velt/main/install.sh | sh
   Windows: irm https://raw.githubusercontent.com/velt-rs/velt/main/install.ps1 | iex
   Then run `velt doctor` and fix everything it reports.
2. Learn the API. Read https://velt.edgarkessler.de/llms.txt. Before you use a
   component or a Tailwind class, look it up with `velt docs --search "<terms>"`.
   Velt is close to shadcn/ui and Tailwind, but not identical. Don't guess.
3. Connect the tools. Register the Velt MCP server for this project:
   Claude Code: claude mcp add velt -- velt mcp
   Codex: codex mcp add velt -- velt mcp
   Cursor: add { "velt": { "command": "velt", "args": ["mcp"] } } to .cursor/mcp.json
   If the velt_* tools are not loaded yet, keep going with the CLI. Every app binary
   supports --screenshot, --script and --dump-tree.
4. Create the project. If this folder has no Cargo project yet, run
   `velt new my-app` (or `--template dashboard`) and work inside it.
5. Build it. Give every control a test id.
6. Prove it before you say you're done:
   - `cargo build` with no warnings and `cargo test` green
   - a screenshot in light and in dark theme; look at both and fix what looks off
   - a script in tests/ that clicks through the main flow and passes
   Then show me the screenshots and tell me how to run the app (`velt dev`).
```

## Prompts that work

Good prompts name the check: a screenshot in both themes, a script that passes, a frame time.

- *"Build a settings screen with a sidebar, a profile form and a theme switch. Give every control
  a test id. Then take screenshots in light and dark and fix anything that looks off."* Test ids
  make every later step precise, and two themes catch most visual bugs.
- *"Saving a project sometimes does nothing. Reproduce it in the running app, read the logs, fix
  it, and add a script in tests/ that fails before your fix and passes after."*
- *"Here is a screenshot of the design. Build it, screenshot your version at the same size, and
  list the differences before you say it's done."*
- *"Scroll the orders table for a few seconds in a release build, check the frame times, and tell
  me what is slow before you change anything."* Debug builds are several times slower.

Tips: `.test_id("save-button")` on every interactive element; prefer `assert-text` and
`assert-id` over judging pixels; keep screenshots small (`--size 1280x820 --scale 1`); tell the
agent to run `velt docs --search` when an API doesn't compile.
