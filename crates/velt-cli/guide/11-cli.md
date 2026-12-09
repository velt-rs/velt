# The `velt` CLI

> One tool for the whole app lifecycle: create projects, run them with live hot-patching, add UI packages, read these docs offline, bundle and sign macOS apps, and publish signed delta updates.

Install it with `cargo install velt-cli` (the binary is called `velt`). `velt --help` lists
every command, `velt --version` (or `-V`) prints the version, and `velt bundle --help` /
`velt install --help` explain the bundling options in detail. Messages are currently in
German; commands and flags are the same everywhere.

| Command | Purpose |
|---|---|
| `velt new <name>` | create a project |
| `velt dev` | build, run and live-patch on save |
| `velt add <package…>` | add UI packages, the kit, plugins or any crate |
| `velt list` | list installable packages and templates |
| `velt search <term>` | find Velt plugins on crates.io |
| `velt docs` | this guide in the terminal |
| `velt bundle` | macOS `.app` (and `.dmg`), signed and notarized |
| `velt install` | bundle and copy into `/Applications` |
| `velt keygen` | create the Ed25519 key for update signatures |
| `velt release` | build a signed delta-update directory |
| `velt doctor` | check the toolchain and the platform tools |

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

Names follow Cargo's rules: lowercase letters, digits, `-` and `_`, starting with a letter.
Names of Velt's own crates and Rust's reserved crate names are rejected. The project gets
`Cargo.toml` (with a fast dev profile and `panic = "unwind"` for release), `src/main.rs`,
`AGENTS.md` and `CLAUDE.md` (instructions for coding agents) and a `.gitignore` that excludes `target/`,
`dist/` and `keys/`. A plugin project is started with `cargo run --example demo`.

## `velt dev`

```sh
velt dev               # in the project folder
velt dev --bin editor  # pick a binary in a multi-binary package
```

Builds the debug binary, starts it and watches `.rs`, `.toml`, `.wgsl` and `.css` files
(ignoring `target/`, `.git/`, `dist/` and `docs/`):

- **Hot patch** — when an edit only changes literal values in Rust code (numbers like
  padding, gaps, sizes and font sizes; strings like labels, texts and `.tw(..)` classes), the
  new values are injected into the running window in milliseconds. No compile, no restart:
  open dialogs, typed text, scroll positions and focus stay.
- **Rebuild** — any other change (new code, new files, `Cargo.toml`) rebuilds and restarts the
  app. If the build fails, the old window keeps running until the next save.

Stop it with Ctrl+C.

## `velt add`

```sh
velt add analytics kanban     # copy UI packages into src/components/
velt add data-table --force   # overwrite your edits (backed up as .bak)
velt add charts-pro           # = cargo add velt-charts-pro (plugin from crates.io)
velt add --crate serde chrono # any crate (cargo add)
velt add kit                  # enable the component kit (already on in new projects)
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

## `velt bundle` and `velt install` (macOS)

```sh
velt bundle                                   # dist/<Name>.app, ad-hoc signed
velt bundle --dmg                             # plus dist/<Name>-<version>.dmg
velt bundle --dmg --id com.example.notes \
  --sign "Developer ID Application: Example Ltd (TEAMID1234)" --notarize my-profile
velt install                                  # bundle and copy to /Applications
```

| Option | Default | Meaning |
|---|---|---|
| `--bin <name>` | package name from `./Cargo.toml` | which binary/package to build |
| `--name <Title>` | from `--bin`, title-cased | app name (`<Title>.app`) |
| `--version <x.y.z>` | package version | `CFBundleShortVersionString` |
| `--id <bundle.id>` | `com.example.<bin>` | bundle identifier; required with `--sign`/`--notarize` |
| `--dmg` | off | also build a styled disk image |
| `--sign <identity>` | ad-hoc | sign with a Developer ID (hardened runtime, timestamp); env `VELT_SIGN_IDENTITY` |
| `--entitlements <file>` | — | entitlements plist for codesign (only with `--sign`); env `VELT_ENTITLEMENTS` |
| `--notarize <profile>` | — | notarize with `xcrun notarytool` and staple the ticket; needs `--sign`; env `VELT_NOTARY_PROFILE` |

`velt install` accepts the same options and copies the app to `/Applications` (or
`~/Applications` when that is not writable). Ad-hoc signed apps run on the machine that built
them; other Macs need `--sign` and `--notarize`. The bundle gets a generated Velt app icon.
Details and the one-time notarization setup are in
[Packaging and updates](https://docs.rs/velt/latest/velt/guide/packaging_and_updates/index.html).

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

Prints the **public key** (base64) to embed in the app with `App::updater(..)`.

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

## `velt doctor`

Checks `rustc` and `cargo` (required) and the macOS tools `codesign`, `iconutil`, `hdiutil` and
`xcrun notarytool` (needed for `bundle`, `--dmg` and `--notarize`), and says which commands
work on this machine.

## Not a CLI command: app flags

Every Velt app binary understands `--screenshot`, `--script`, `--dump-tree`, `--size`,
`--scale`, `--frames`, `--locale`, `--inspector` and `--fullscreen` — see
[Testing and headless](https://docs.rs/velt/latest/velt/guide/testing_and_headless/index.html). Environment variables read by the
app: `VELT_THEME_FILE` (live theme CSS), `VELT_UPDATE_URL` (override the update feed, e.g.
`file:///…/manifest.json` for local tests).
