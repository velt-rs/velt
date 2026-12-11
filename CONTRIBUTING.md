# Contributing to Velt

Thanks for helping! Bug reports, docs fixes, new widgets, plugins and performance work are all
welcome. This page covers the practical parts; the full repository map, "where to change what"
and the conventions live in [AGENTS.md](AGENTS.md) (written for coding agents, equally useful for
humans). Design background is in [ARCHITECTURE.md](ARCHITECTURE.md) (German).

## Questions first?

Ask in [GitHub Discussions](https://github.com/velt-rs/velt/discussions) – usage questions, ideas
and "is this a bug?" all fit there. Issues are for confirmed bugs and concrete feature requests.
Security problems never go into public issues: see [SECURITY.md](SECURITY.md).

## Build and run

You need stable Rust (edition 2024, MSRV 1.89). On Linux also:

```sh
sudo apt install libxkbcommon-dev libwayland-dev libx11-dev libxcursor-dev libxrandr-dev libxi-dev \
  libdbus-1-dev pkg-config
```

```sh
git clone https://github.com/velt-rs/velt
cd velt
cargo run --release -p showcase                    # every component, on several pages
cargo run --release -p showcase -- --page kit      # overview, components, motion, lists, typography, glass, kit
cargo run -p hello                                 # the minimal app
cargo run -p velt-cli -- doctor                    # the `velt` CLI from this checkout
```

No GPU or display (containers, Codespaces, cloud agents)? Run `bash scripts/cloud-setup.sh` or use
the dev container in `.devcontainer/`; Velt then renders with Mesa's software rasterizer
(`VELT_GPU=software`). Details: [docs/ai/cloud-agents.md](docs/ai/cloud-agents.md).

## Before you open a pull request

CI runs on macOS, Windows and Linux with `RUSTFLAGS=-D warnings`. Run the same gates locally:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo clippy -p velt -p velt-shell --no-default-features --locked -- -D warnings
cargo test --workspace --all-features --locked
scripts/build-llms.sh --check
```

While iterating on one crate, `cargo test -p velt-ui` or `cargo test -p velt --doc` (the guide's
code samples) is much faster.

### Visual changes: look at the pixels

Every Velt binary can render without a window. After a change that affects what is drawn, take a
headless screenshot and look at it – don't assume:

```sh
cargo run -p showcase -- --screenshot /tmp/kit.png --page kit --size 1320x900
cargo run -p showcase -- --screenshot /tmp/kit-dark.png --page kit --script "theme dark; wait 30"
cargo run -p hello -- --script "click-text +1; click-text +1; wait 10; assert-text 2"
```

Attach before/after screenshots to the pull request. CI renders the showcase pages and runs click
tests in its `headless` job; keep those scripts passing. Script steps and flags are documented in
guide chapter 10 (`velt docs testing`).

### Docs and changelog

- The guide in `crates/velt/src/guide/` is the single source for app-developer docs. A public API
  change updates it (chapters 05 and 15 list every widget and prelude item). Afterwards run
  `scripts/build-llms.sh` and commit the regenerated files.
- User-visible changes get a line in the topmost section of [CHANGELOG.md](CHANGELOG.md).

## Conventions

- **Formatting:** `rustfmt.toml` sets max width 120 and `use_small_heuristics = "Max"`. Just run
  `cargo fmt --all`.
- **Lints:** no warnings, in all three clippy feature configurations above.
- **Tests:** logic gets unit tests next to the code (`#[cfg(test)] mod tests`); UI behavior gets a
  test through `Ui` or a headless script.
- **API style:** builder methods take `f32` in logical points, two-way bound widgets take a
  `Signal`, handlers are `Fn(..) + 'static`. Prefer extending an existing builder over adding a
  parallel API.
- **Performance:** an idle Velt app renders no frames. Don't add per-frame work to the idle path,
  and keep `velt-core` free of dependencies.
- **Language:** code comments, doc comments in the engine crates and commit messages in this
  repository are German; everything users read (CLI output, runtime messages, test failures, the
  guide and other app-developer docs) is English. You don't need to write German –
  **contributions in English are welcome**, and maintainers will help with translations where it
  matters (for example built-in UI strings, which exist in English and German via `i18n` keys).
- **Commits:** keep each change focused and describe what and why.

## Writing a plugin

Reusable components don't have to live in this repository. A Velt plugin is an ordinary crate
named `velt-<name>` on crates.io:

```sh
velt new kpi --template plugin   # crate velt-kpi in ./kpi: library, demo example, README, test
cd kpi
cargo run --example demo         # see it in a window
cargo run --example demo -- --screenshot screenshot.png --size 720x320
cargo test
```

Keep the keyword `velt-plugin` in `Cargo.toml` – that is how `velt search` finds the package. Fill
in `description` and `repository`, then:

```sh
cargo publish --dry-run
cargo publish
```

From then on anyone can install it with `velt add kpi` (or `cargo add velt-kpi`). Good plugins use
theme tokens instead of fixed colors so light and dark mode work, support keyboard and screen
readers (`.role()`, `.aria_label()`), depend on `velt` with `default-features = false` plus only
the features they need, and show a screenshot in their README. Share yours in Discussions.

## License

Velt is dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE). Unless you state
otherwise, any contribution you submit for inclusion is dual-licensed the same way, without
additional terms or conditions.

## Code of Conduct

Everyone taking part in this project is expected to follow the
[Code of Conduct](CODE_OF_CONDUCT.md).
