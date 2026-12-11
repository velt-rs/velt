# Templates for `velt new`

## `project-extras/` – files for every new project

Every file under `project-extras/` ends up in **every** project `velt new` creates (all
templates, `plugin` included). The path relative to `project-extras/` is the path in the
project – dot folders such as `.github/workflows/ci.yml` or `.devcontainer/devcontainer.json`
included.

`build.rs` embeds the folder when the CLI is built. Adding a file is enough – no code needed.
`cargo test -p velt-cli` checks that everything is embedded and can be written into a project.

Placeholders (in path and content; binary files stay unchanged):

| Placeholder        | `velt new my-app`    | `velt new kpi --template plugin` |
|--------------------|----------------------|----------------------------------|
| `{{name}}`         | `my-app`             | `kpi`                            |
| `{{package_name}}` | `my-app`             | `velt-kpi`                       |
| `{{crate_name}}`   | `my_app`             | `velt_kpi`                       |
| `{{velt_version}}` | CLI version, e.g. `0.2.0` | same                        |
| `{{template}}`     | `minimal`            | `plugin`                         |
| `{{run}}`          | `cargo run`          | `cargo run --example demo`       |

Any other `{{…}}` stays as it is – so `${{ matrix.os }}` in GitHub workflows works.

The extras are in English (they end up in projects all over the world) and apply to every
template – so start commands are written as `{{run}} -- --screenshot …`, never a fixed `cargo run`.

Rules:

- Extras replace default files of the same name (`README.md`, `AGENTS.md`).
- `.gitignore` is merged; the protective lines (`/keys`, `*.key`) stay.
- `Cargo.toml`, `Cargo.lock` and `src/…` are created by the template – such extras are skipped.
  A `Cargo.toml` anywhere in the folder would also break `cargo package` (the subfolder would
  count as a separate package and be missing from the published CLI) – the test catches that.
- `.gitkeep`, `.DS_Store` and the like are never copied.
- Mind the root `.gitignore`: it excludes `*.png`, so commit images here with `git add -f`,
  otherwise they are missing from the crates.io package (`scripts/release-rehearsal.sh`
  compares the package with this folder).
