## What and why

<!-- What does this change, and why? Link the issue or discussion: "Fixes #123". -->

## Checklist

- [ ] `cargo fmt --all --check`
- [ ] `cargo clippy --workspace --all-targets --locked -- -D warnings` (also with `--all-features`, and `-p velt -p velt-shell --no-default-features`)
- [ ] `cargo test --workspace --all-features --locked`
- [ ] Visual change: headless screenshots attached (before/after), e.g. `cargo run -p showcase -- --screenshot /tmp/kit.png --page kit`
- [ ] Public API change: guide updated (`crates/velt/src/guide/`) and `scripts/build-llms.sh` run; `scripts/build-llms.sh --check` passes
- [ ] User-visible change: entry in `CHANGELOG.md`
