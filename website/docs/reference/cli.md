# The velt CLI

> One tool for the whole app lifecycle: create projects, run them with live hot-patching, add UI packages, read these docs offline, let you and AI agents drive the running app, package it for macOS, Windows and Linux, and publish signed delta updates.

Source: https://velt.edgarkessler.de/docs/reference/cli/

Install it with the one-line installer from the GitHub release or `cargo install velt-cli` (the
binary is called `velt`). `velt --help` lists every command with its options,
`velt <command> --help` (or `velt help <command>`) explains one in detail, and `velt --version`
(or `-V`) prints the version. Commands and flags are the same on every system.

| Command | Purpose |
|---|---|
| `velt new <name>` | create a project |
| `velt dev` | build, run and live-patch on save |
| `velt add <package…>` | add UI packages, the kit, plugins or any crate |
| `velt list` | list installable packages and templates |
| `velt search <term>` | find Velt plugins on crates.io |
| `velt docs` | this guide in the terminal |
| `velt devtools <command>` | see and drive a running app: tree, screenshot, click, type, logs … |
| `velt mcp` | MCP server for AI agents (build, run, look, click, read the docs) |
| `velt doctor` | check Rust, the C toolchain, libraries, GPU and the environment |
| `velt bundle` | package for this system: macOS `.app`/`.dmg` (signed, notarized), Windows `.zip` and installer, Linux `.tar.gz`, `.deb` and AppImage |
| `velt install` | bundle and install on this machine |
| `velt updates init` | set up updates: signing key, `[package.metadata.velt]`, the `updater` feature and a GitHub release workflow |
| `velt publish` | bundle, build the signed update and publish it to GitHub Releases or your own host |
| `velt keygen` | create the Ed25519 key for update signatures |
| `velt release` | build a signed delta-update directory |
| `velt self-update` | update `velt` the same way it was installed |

## `velt new`

```sh
velt new my-app                       # template "minimal"
velt new my-dash --template dashboard
velt new chat --template ai-chat
velt new charts-pro --template plugin # a reusable UI package (crate velt-charts-pro)
```

| Option | Values |
|---|---|
| `--template <t>` | `minimal` (default: counter with theme switcher), `dashboard` (charts, KPIs), `ai-chat` (chat workspace with markdown and composer), `plugin` (a publishable component crate `velt-<name>` with an example) |
| `--velt-version <req>` | take `velt` from crates.io with this version requirement |
| `--velt-git <url>` | take `velt` from Git, optionally with `--velt-branch`, `--velt-tag` or `--velt-rev` |
| `--velt-path <dir>` | take `velt` from a local checkout (repository root or `crates/velt`) |
| `--no-git` | do not run `git init` |

Without an option, `velt` comes from the environment variable `VELT_SOURCE`
(`path:<dir>`, `git:<url>[#tag=v0.3.0]`, `crates[:<req>]`), else from a Velt checkout around the
current directory, else from the checkout the CLI was built from (`install.sh --from-source`),
else from crates.io.

Names follow Cargo's rules: lowercase letters, digits, `-` and `_`, starting with a letter.
Names of Velt's own crates and Rust's reserved crate names are rejected. The project gets:

| File | Purpose |
|---|---|
| `Cargo.toml` | the `velt` dependency, a fast dev profile, `panic = "unwind"` for release and a fat-LTO `dist` profile for `velt bundle` |
| `src/main.rs` | the app (plugin: `src/lib.rs` plus `examples/demo.rs`, started with `cargo run --example demo`) |
| `build.rs` | puts the icon and version info into the Windows `.exe` (`velt-build`, a build dependency); does nothing on macOS and Linux |
| `README.md`, `.gitignore` | how to run it; ignores `target/`, `dist/`, `keys/` and `*.key` |
| `AGENTS.md`, `CLAUDE.md` | instructions for coding agents: commands, the rules for Velt code, how to verify UI changes |
| `.mcp.json` | registers `velt mcp` for agents that read it (Claude Code, Cursor, …) |
| `.github/workflows/ci.yml` | format, clippy, tests and dark/light screenshots on Linux without a GPU |
| `.devcontainer/devcontainer.json` | GitHub Codespaces / Dev Containers with the Velt dev image |

## `velt dev`

```sh
velt dev               # in the project folder
velt dev --bin editor  # pick a binary in a multi-binary package
```

Builds the debug binary, starts it and watches `.rs`, `.toml`, `.wgsl` and `.css` files
(ignoring `target/`, `.git/`, `dist/` and `docs/`). A UI package without a binary (template
`plugin`) runs its `examples/demo.rs`.

- **Hot patch** — when an edit only changes literal values in Rust code (numbers like
  padding, gaps, sizes and font sizes; strings like labels, texts and `.tw(..)` classes), the
  new values are injected into the running window in milliseconds. No compile, no restart:
  open dialogs, typed text, scroll positions and focus stay.
- **Rebuild** — any other change (new code, new files, `Cargo.toml`) rebuilds and restarts the
  app. If the build fails, the old window keeps running until the next save.

The app runs with devtools, so `velt devtools …` and `velt mcp` can look at and drive the same
window. Ctrl+C stops `velt dev` together with the app; closing the window ends `velt dev` too.
If the app crashes, `velt dev` keeps watching and starts it again after the next change.

## `velt add`

```sh
velt add analytics kanban     # copy UI packages into src/components/
velt add data-table --force   # overwrite your edits (backed up as .bak)
velt add charts-pro           # = cargo add velt-charts-pro (plugin from crates.io)
velt add --crate serde chrono # any crate (cargo add)
velt add kit                  # enable the optional component kit
```

Built-in packages (`velt list` shows them with a description):

| Package | Gives you | Enables feature |
|---|---|---|
| `analytics` | KPI grid, area chart, donut and gauge: `components::analytics::analytics_overview()` | |
| `command-palette` | ⌘K palette with live filter: `components::command_palette::command_palette_modal(open, query, &items)` | |
| `data-table` | virtualized, sortable, filterable table (kit `DataTable`) with search, resizable columns, multi-select and badges: `components::data_table::data_table(rows, search)` | `kit` |
| `kanban` | three-column board: `components::kanban::kanban_board(tasks)` | |
| `settings-panel` | settings panel with theme switcher and base color | |
| `ai-chat` | chat bubbles, markdown, streaming HTTP worker | `cloud` |
| `cloud-sync` | background HTTP and `prefs.json` persistence | `cloud` |
| `updater-ui` | update dialog and status banner for `update_status()` | `updater` |
| `auth-modal` | sign-in / API key dialog, key stored in the keychain | `secrets` |

How it works: the source is copied to `src/components/<name>.rs` (it is yours to edit), and
`mod components;` is added to `src/main.rs`. `velt-components.lock` remembers what was
installed, so running `velt add` again updates untouched files but never overwrites your
changes (unless `--force`, which keeps a `.bak`). Names that look like typos of a built-in
package are rejected instead of installing an unrelated crate; other names resolve to the
plugin `velt-<name>` on crates.io.

`velt add kit` enables the `kit` feature in `Cargo.toml`, making those components available in
`velt::prelude` and `velt::kit`. Packages such as `data-table` enable the features they need.

## `velt list` and `velt search`

`velt list` prints the built-in packages, the templates and how plugins work.
`velt search <term>` searches crates.io for `velt-*` plugins (needs network).

## `velt docs`

The guide you are reading, offline and version-matched to the CLI:

```sh
velt docs                        # list the chapters
velt docs 13                     # one chapter by number …
velt docs recipes                # … or by name
velt docs --search "modal form"  # best-matching sections across the guide
velt docs --llms                 # the whole guide as one Markdown file (same as llms-full.txt)
velt docs --quick [topic]        # short cheat sheets: layout, theme, chart, modal, updater, cloud, ai
```

Words that are not a chapter (`velt docs toast`) run a search. For coding agents,
`velt docs --search` is the fastest way to find the right API and a working example.

## `velt bundle` and `velt install`

```sh
velt bundle                                   # package for this system into dist/
velt bundle --id com.example.notes --icon assets/icon.png --url-scheme notes
velt bundle --update-url https://updates.example.com/notes/manifest.json --update-key <public key>
velt bundle --dmg --id com.example.notes \
  --sign "Developer ID Application: Example Ltd (TEAMID1234)" --notarize my-profile   # macOS
velt install                                  # bundle and install on this machine
```

What lands in `dist/`:

| System | Files |
|---|---|
| macOS | `<Name>.app`; with `--dmg` also `<Name>-<version>.dmg` |
| Windows | `<Name>-<version>-windows-<arch>.zip` (portable); `<Name>-<version>-windows-<arch>-setup.exe` (per-user installer) when Inno Setup 6.3+ is installed, otherwise only its script `dist\windows\<Name>.iss` |
| Linux | `<Name>-<version>-linux-<arch>.tar.gz` (with `install.sh`/`uninstall.sh`), `<package>_<version>_<arch>.deb`; `<Name>-<version>-<arch>.AppImage` when `appimagetool` is on the `PATH` |

| Option | Default | Meaning |
|---|---|---|
| `--bin <name>` | package name from `./Cargo.toml` | which binary/package to build |
| `--name <Title>` | `name` from `[package.metadata.velt]`, else from `--bin`, title-cased | app name (`<Title>.app`, Start menu, `.desktop` entry) |
| `--version <x.y.z>` | package version | version in the bundle, installer and package |
| `--id <app.id>` | `id` from `[package.metadata.velt]`, else `com.example.<bin>` | app id (bundle identifier, installer `AppId`, `.desktop` name); required with `--sign`/`--notarize` |
| `--icon <png\|icns\|ico>` | project icon (`assets/icon.png`, `brand/app-icon-1024.png` …), else the Velt icon | app icon; a 1024 × 1024 PNG gives every size |
| `--update-url <url>` | feed from `[package.metadata.velt.updates]` | feed for the built-in updater, with `--update-key`: macOS `Info.plist` (`VeltUpdateURL`) and, on every system, built into the binary |
| `--update-key <base64>` | `public-key` from `[package.metadata.velt.updates]` | public key from `velt keygen` (`VeltUpdatePublicKey`) |
| `--url-scheme <scheme>` | — | deep links: macOS `CFBundleURLTypes`, Windows installer registry keys, Linux `MimeType` in the `.desktop` entry |
| `--dmg` | off | macOS only: also build a styled disk image |
| `--sign <identity>` | ad-hoc | macOS only: sign with a Developer ID (hardened runtime, timestamp); env `VELT_SIGN_IDENTITY` |
| `--entitlements <file>` | — | macOS only: entitlements plist for codesign (only with `--sign`); env `VELT_ENTITLEMENTS` |
| `--notarize <profile>` | — | macOS only: notarize with `xcrun notarytool` and staple the ticket; needs `--sign`; env `VELT_NOTARY_PROFILE` |

There is no cross-bundling: each system packages its own build. `velt install` accepts the same
options. macOS: copies the app to `/Applications` (or `~/Applications` when that is not
writable). Windows: runs the installer silently, without Inno Setup copies the program folder to
`%LOCALAPPDATA%\Programs\<Name>`. Linux: runs `install.sh` (into `~/.local`). Ad-hoc signed Mac
apps run on the machine that built them; other Macs need `--sign` and `--notarize`. Details for
every system are in [Packaging and updates](https://velt.edgarkessler.de/docs/guide/packaging-and-updates/).

## `velt updates init`

```sh
velt updates init --github example/notes   # GitHub Releases (default: the `origin` remote)
velt updates init --url https://updates.example.com/notes/manifest.json
```

Creates `keys/velt-signing.key` if missing, writes the app id, the feed, the public key and
`auto = true` into `[package.metadata.velt]` of `Cargo.toml`, enables the `updater` and
`notifications` features and, for GitHub, writes `.github/workflows/release.yml` (macOS, Windows
and Linux on every tag `v*`). It prints the next steps: add the secret `VELT_SIGNING_KEY`, push a
tag. Running it again keeps what is there.

| Option | Default | Meaning |
|---|---|---|
| `--github <owner/repo>` | from `git remote get-url origin` | GitHub Releases as the feed |
| `--url <url>` | — | your own host: URL of `manifest.json` (no workflow) |
| `--id <app.id>` | existing id, else `io.github.<owner>.<repo>` | app id |
| `--name <Title>` | — | display name |
| `--bin <package>` | the package in the current folder | package in a workspace |
| `--key <file>` | `keys/velt-signing.key` in the workspace | signing key (created if missing) |
| `--no-auto` | off | `auto = false`: the app only checks; your UI does the rest |
| `--ui` | off | also `velt add updater-ui` |
| `--platforms <list>` | `macos,windows,linux` | jobs in the workflow |
| `--no-workflow` | off | write no workflow |
| `--set-secret` | off | store the key as the secret with `gh secret set` |
| `--force` | off | rewrite a workflow an earlier `velt updates init` wrote |

## `velt publish`

```sh
velt publish --dmg          # macOS: bundle, upload to the release v<version>, publish it
velt publish --dry-run      # build everything into dist/publish-<version>/, upload nothing
velt publish --draft        # CI: keep the release a draft until the last system is done
```

Reads `[package.metadata.velt.updates]`. With `github = …` it creates the release `v<version>`
(as a draft) if needed, uploads the update files, patches against the latest published release,
the installer and the packages, adds this system's part to the signed manifest (checking the
existing signature first) and publishes the release unless `--draft` is given. With `url = …` it
builds the release folder (previous version from the live feed) and runs `upload = "…"` or tells
you what to upload. The signing key comes from `--key`, the environment variable
`VELT_SIGNING_KEY` (the key file's contents) or `keys/velt-signing.key`; it must match
`public-key`. On GitHub it needs `GITHUB_TOKEN` or `GH_TOKEN` (or a logged-in `gh`).

| Option | Meaning |
|---|---|
| `--notes <text>` | release notes (default: the text of an existing release) |
| `--draft` | leave the release a draft |
| `--dry-run` | write `dist/publish-<version>/`, upload nothing |
| `--key <file>` | secret key |
| `--app <App.app>`, `--windows-installer <setup.exe>` | publish these instead of bundling |
| `--out <dir>` | working folder (default `dist/publish-<version>`) |
| `--mirror <dir>` | publish into a local folder laid out like GitHub Releases (tests) |

All other options go to `velt bundle`. Details: [Packaging and updates](https://velt.edgarkessler.de/docs/guide/packaging-and-updates/).

## `velt keygen`

```sh
velt keygen                                  # keys/velt-signing.key
velt keygen --out ~/secure/notes.key --id com.example.notes
```

| Option | Default | Meaning |
|---|---|---|
| `--out <path>` | `keys/velt-signing.key` | where to write the secret key (mode 600) |
| `--id <bundle.id>` | `com.example.<package>` | app id stored in the key file |
| `--force` | off | replace an existing key — shipped apps then never accept updates again |

Prints the **public key** (base64) to embed in the app with `App::updater(..)` or
`velt bundle --update-key`.

## `velt release`

```sh
velt release --app dist/Notes.app --version 1.1.0 --key keys/velt-signing.key \
  --prev old/Notes.app --notes "Faster search" --out dist/release-1.1.0
```

| Option | Required | Meaning |
|---|---|---|
| `--app <New.app>` | yes | the new bundle |
| `--version <v>` | yes | version of the new bundle |
| `--key <file>` | yes | secret key from `velt keygen` |
| `--out <dir>` | no (`dist/release-<version>`) | output directory |
| `--prev <Old.app>` | no | previous version: changed files get bsdiff patches against it |
| `--notes <text>` | no | release notes shown in the app |
| `--id <bundle.id>` | no (from `Info.plist`) | app id |

The output (`manifest.json`, `manifest.json.sig`, `files/`, `patches/`) is uploaded as-is to
any static host.

## `velt sign`

```sh
velt sign --key keys/velt-release.key dist/SHA256SUMS dist/install.sh dist/install.ps1
```

Signs release files with the same Ed25519 key format. For each file it writes two detached
signatures: `<file>.sig` (Base64 Ed25519, checked by `velt self-update` before it runs
`install.sh`/`install.ps1`) and `<file>.sig.ssh` (OpenSSH SSHSIG in namespace `velt`, checked by
`install.sh` with the system `ssh-keygen`). The public release key is pinned in `install.sh` and
`velt self-update`; CI signs with the `VELT_RELEASE_KEY` secret (see `docs/release.md`).

## `velt devtools`

Sees and drives a running app – in a window or headless – from the terminal or a script. The
app needs devtools: they are on under `velt dev`; otherwise start it with `VELT_DEVTOOLS=1 cargo
run`, or without a window with `VELT_HEADLESS=1 cargo run`.

```sh
velt devtools tree                        # visible UI: roles, names, #test_ids, coordinates in pt
velt devtools click '#save'               # by test id; "Save" by visible text; 120,300 by point
velt devtools type "Ada" --into '#name'
velt devtools press cmd+s
velt devtools wait "Saved" --timeout 3000
velt devtools screenshot /tmp/now.png
velt devtools logs --follow               # log entries; handler errors name the element
```

Targets: `#id` (test id, the most stable), `"text"`, `x,y` (point), `node:42` (from `tree`),
`role:button` or `role:button:OK`. Every action waits until the UI has settled, so the next
`tree` or `screenshot` sees the result. With several apps running, pick one with `--pid` or
`--app`; `velt devtools list` shows them with their windows. Commands go to the focused window;
`--window settings` picks another one (`main`, `#1`, the `Window::id` or the title, see
[Multiple windows](https://velt.edgarkessler.de/docs/guide/multiple-windows/)). `--json` prints raw results. Exit codes: `0` done, `1` the command failed (not found,
timeout, assertion), `2` usage or connection error. `velt devtools --help` lists all commands
(`hover`, `scroll`, `drag`, `assert`, `inspect`, `state`, `perf`, `theme`, `locale`, `script`, …).

## `velt mcp`

A [Model Context Protocol](https://modelcontextprotocol.io) server over stdio that gives an AI
agent the developer's loop: build with compact compiler errors, run the app, take screenshots,
read the UI tree, click, type, scroll, wait, read logs, measure, run scripts and tests, create
projects, add packages and search this guide (`velt_docs`). Projects from `velt new` contain a
`.mcp.json` that Claude Code, Cursor and others pick up; otherwise register it by hand, e.g.
`claude mcp add velt -- velt mcp`.

When a `velt dev` window of the project is running, the tools attach to it; otherwise they build
and start the app – headless when there is no display. Options: `--project <dir>` (default: the
current directory) and `--headless` (never open a window).

## `velt doctor`

Checks what building and running Velt apps needs and prints a fix for every problem: Rust (at
least the minimum supported version) and cargo, the C toolchain and linker (Xcode Command Line
Tools, MSVC Build Tools, `cc` on Linux), the Linux window libraries, a GPU or software
rendering, git, free disk space, whether `velt` is on `PATH`, which `velt` source `velt new`
will use, and the tools for `velt bundle` on this system (macOS: `codesign`, `iconutil`,
`hdiutil`, `xcrun notarytool`; Windows: Inno Setup for the installer; Linux: `appimagetool` for
the AppImage). `velt doctor --json` prints the report as JSON. The exit code is `1` when
something blocks building or running; warnings keep it at `0`.

## `velt self-update`

```sh
velt self-update            # update to the newest release
velt self-update --check    # only report whether there is a newer version
velt self-update --version 0.3.0 --force
velt self-update --dry-run  # show what it would run
```

Updates the same way `velt` was installed: the installer again (into the same folder),
`cargo install velt-cli` for cargo installs, and for a build from a checkout it prints the
command to rebuild. The installer script is downloaded together with its Ed25519 signature and
verified against the pinned release key before it is started; release archives are checked
against the signed `SHA256SUMS`.

## Not a CLI command: app flags

Every Velt app binary understands `--screenshot`, `--script`, `--dump-tree`, `--headless`,
`--size`, `--scale`, `--frames`, `--locale`, `--inspector` and `--fullscreen` — see
[Testing and headless](https://velt.edgarkessler.de/docs/guide/testing-and-headless/). Environment variables read by the
app: `VELT_THEME_FILE` (live theme CSS), `VELT_UPDATE_URL` (override the update feed, e.g.
`file:///…/manifest.json` for local tests).
