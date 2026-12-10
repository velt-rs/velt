# Cloud agents and CI

> Build, test and screenshot Velt apps without GPU or display: what a Linux machine needs, the Velt dev image, Claude Code on the web, Codex cloud, Codespaces, GitHub Actions and known limits.

Source: https://velt.edgarkessler.de/docs/ai/cloud-agents/

Velt draws every pixel itself through wgpu. Cloud machines – Claude Code on the web, Codex cloud,
GitHub Codespaces, GitHub Actions, a plain `docker run` – usually have **neither a GPU nor a
display**. That is fine: Velt's headless mode (`--screenshot`, `--script`, `--dump-tree`) renders
offscreen into a texture and, when there is no GPU, picks a **software adapter** – Mesa
*lavapipe* (Vulkan) or *llvmpipe* (OpenGL ES via EGL "surfaceless"). No X11, Wayland, Xvfb or VNC
is involved.

An agent can therefore build, test, run, click through and *look at* a Velt app on any Linux box:

```bash
cargo build && cargo test
cargo run -- --screenshot /tmp/shot.png                       # render, then open the PNG
cargo run -- --dump-tree /tmp/tree.json                        # UI tree as JSON (ids, roles, text, rects)
cargo run -- --screenshot /tmp/flow.png \
  --script "click-id inc-btn; wait 10; assert-text Klicks: 1"   # exit code 0 = passed
```

| Environment | Recommended setup |
|---|---|
| Plain Docker | the dev image `ghcr.io/velt-rs/velt-dev` ([below](#the-velt-dev-image)) |
| GitHub Codespaces, VS Code Dev Containers | `.devcontainer/devcontainer.json` ([below](#github-codespaces-and-dev-containers)) |
| GitHub Actions | apt packages or the dev image as `container:` ([below](#github-actions)) |
| Claude Code on the web | environment setup script running `scripts/cloud-setup.sh --only packages,rust` ([below](#claude-code-on-the-web)) |
| Codex cloud | setup script `bash scripts/cloud-setup.sh --prebuild` ([below](#codex-cloud)) |

> The GitHub organisation is not final yet: `velt-rs` in image names and URLs is a placeholder
> (the same value as `repository` in the workspace `Cargo.toml`).

## What a Linux machine needs

| Purpose | Ubuntu/Debian packages |
|---|---|
| Building (windowing, keyboard, screen reader, keychain crates) | `build-essential pkg-config libxkbcommon-dev libwayland-dev libx11-dev libxcursor-dev libxrandr-dev libxi-dev libdbus-1-dev` |
| Software rendering | `mesa-vulkan-drivers libvulkan1 libegl1 libegl-mesa0 libgl1-mesa-dri` (+ `vulkan-tools` for `vulkaninfo`) |
| Fonts | `fonts-inter fonts-noto-core fonts-noto-color-emoji fonts-noto-cjk fonts-dejavu-core` |
| Rust | stable ≥ 1.89 with `rustfmt` and `clippy` |

On Linux Velt's text engine uses **Inter** for the sans family (then Noto Sans, then DejaVu Sans),
Noto Serif / DejaVu Serif for serif, DejaVu Sans Mono for monospace, and Noto for symbols, colour
emoji and CJK fallback. Emoji always come from Noto Color Emoji. Without any fonts, Velt falls
back to its built-in Inter (Latin, Greek, Cyrillic only), so other scripts show boxes.

[`scripts/cloud-setup.sh`](https://github.com/velt-rs/velt/blob/main/scripts/cloud-setup.sh) installs all of this. It is idempotent
(a second run takes seconds), prints what it did, and is the single package list used by the dev
image and the Linux CI job:

```bash
bash scripts/cloud-setup.sh                  # packages, Rust, velt CLI, cargo fetch
bash scripts/cloud-setup.sh --prebuild       # … and build the workspace once (warm target/)
bash scripts/cloud-setup.sh --check          # install nothing, just report
bash scripts/cloud-setup.sh --only packages  # only the system packages
```

It runs as root or with password-less `sudo`, uses an existing rustup installation, installs the
`velt` CLI from the checkout (`crates/velt-cli`) or otherwise from crates.io/Git, and ends with a
summary including the detected software Vulkan device and fonts.

## The Velt dev image

`docker/dev/Dockerfile` builds an image in which an agent can build, test, run headless, take
screenshots and drive apps with nothing else to install:

- Ubuntu 24.04, Rust stable with rustfmt, clippy and rust-src
- Mesa 25 software rendering (lavapipe + llvmpipe), `vulkaninfo`
- the fonts and Linux build dependencies listed above, `git`, `jq`; on arm64 `mold` as linker
  (x86_64 already links with Rust's bundled lld)
- the `velt` CLI and the Velt sources in `/opt/velt`: `velt new` inside the image depends on them
  by path – exactly the crates that are pre-compiled. For a project you commit and build
  elsewhere pick a portable source: `velt new app --velt-git <url>` or, once Velt is on crates.io,
  `--velt-version 0.2`
- a pre-warmed cargo registry and **pre-compiled dependencies** (debug profile): the first build of
  a new Velt app compiles only the app itself
- linux/amd64 and linux/arm64; user `root` by default, plus `velt` (uid 1000, password-less sudo)
  for dev containers
- the setup script as `/usr/local/share/velt/cloud-setup.sh` – `--check` reports what the
  container provides

```bash
docker build -f docker/dev/Dockerfile -t velt-dev .          # from the repository root
docker run --rm -it -v "$PWD":/workspace velt-dev            # shell in /workspace

# one-shot: build and screenshot the app in the current directory
docker run --rm -v "$PWD":/workspace velt-dev cargo run -- --screenshot shot.png
```

On a Linux host add `--user "$(id -u):$(id -g)" -e HOME=/tmp`, otherwise files created in the
mounted project belong to root (`HOME` gives Mesa a writable shader cache). A project created with
`velt new` on another machine depends on Velt through a path on that machine; inside the
container point it at `/opt/velt/crates/velt` (or at the crates.io release once Velt is
published).

Published tags (`.github/workflows/docker.yml`, GHCR, built natively per architecture):
`main`, `sha-<commit>`, and for releases `0.2.0`, `0.2` and `latest`.

**Measured** (Apple M1, 8 cores, linux/arm64, OrbStack; machine shared with other jobs, so
treat times as upper bounds):

| | |
|---|---|
| Image size | 1.2 GB download, 5.0 GB unpacked (system packages 0.9 GB, Rust toolchain 0.65 GB, pre-compiled dependencies + registry 2.2 GB) |
| First `cargo build` of a fresh `velt new` app | 16 s – compiles and links only the app (includes resolving against crates.io) |
| Same app without the pre-compiled cache (cold) | 1 min 46 s; 15 min 36 s while the machine was fully loaded |
| Rebuild after editing `src/main.rs` | 2–3 s (with mold; 6–8 s with the default GNU ld) |
| `cargo clippy --all-targets` / `cargo test` of the fresh app | 3 s / 1 s |
| Headless screenshot, debug build | 16 s at the default 2560×1640 and 90 frames; 1 s with `--size 860x580 --scale 1 --frames 30` |
| `cargo test --workspace --all-features` of this repository | 88 s (registry crates pre-compiled, Velt crates built) |

How the cache works: `$CARGO_HOME/config.toml` sets Cargo's
[`build.build-dir`](https://doc.rust-lang.org/cargo/reference/config.html#buildbuild-dir) to
`/var/cache/velt/build`. Intermediate artifacts of *all* projects in the container go there, the
final binaries stay in each project's `target/`. During the image build a `velt new` app was
built and clippy-checked, so its whole dependency graph is already compiled. A project picks up
these artifacts when it resolves the same crate versions – a lockfile created inside the image
does so automatically right after the image was built. If crates.io has moved on since, either
let Cargo rebuild the few changed crates or pin the cached versions with
`cargo generate-lockfile --offline` before the first build. Release builds are not pre-compiled.

`cargo clean` deletes the whole shared directory, i.e. every pre-compiled dependency (a new
container starts with them again). Use `cargo clean -p <your-crate>` to remove only your own
artifacts.

## Claude Code on the web

Cloud sessions run in an Ubuntu 24.04 x86_64 VM (4 vCPUs, 16 GB RAM) that already has `rustc`
and `cargo`. Add the system packages with the cloud environment's **setup script** – it runs as
root before Claude starts, and when it finishes within about five minutes the result is cached
as a snapshot for later sessions:

```bash
#!/bin/bash
# Velt: Mesa software rendering, fonts, Linux build dependencies, rustfmt + clippy
curl -fsSL https://raw.githubusercontent.com/velt-rs/velt/main/scripts/cloud-setup.sh -o /tmp/velt-setup.sh \
  && bash /tmp/velt-setup.sh --only packages,rust
exit 0
```

Pasting the apt line from [What a Linux machine needs](#what-a-linux-machine-needs) works just as
well. Leave the rest to the session: `cargo build` compiles the dependencies on first use, and
`bash scripts/cloud-setup.sh --skip packages` (inside a Velt checkout) adds the `velt` CLI and
fetches all crates. Don't use `--prebuild` here – a full build takes longer than the five minutes
the snapshot allows.

- The default **Limited** network access already allows everything this needs: the Ubuntu archive,
  `static.rust-lang.org`, `index.crates.io`, `static.crates.io`, GitHub and `ghcr.io`.
- To run project setup in every cloud session instead, call the script from a `SessionStart` hook
  in `.claude/settings.json` and guard it with `[ "$CLAUDE_CODE_REMOTE" = true ]`, so it does
  nothing on your own machine.
- Claude reads PNG files directly: ask it to render with `--screenshot /tmp/x.png` and then look
  at the file. `--size 1280x820 --scale 1` keeps images small and fast.

## Codex cloud

Put the script into the environment's **setup / install script** (it runs with internet access):

```bash
bash scripts/cloud-setup.sh --prebuild
```

The agent's own turns often run with restricted or no internet access (environment setting or
organisation policy). The script therefore runs `cargo fetch` – all crates are local afterwards –
and `--prebuild` compiles the workspace once, so the agent's `cargo build`/`cargo test` only
recompile what it changed. Without network, adding new crates fails; allow the package-manager
domains (or full access) in the environment if the agent should be able to add dependencies.

The smallest Codex VMs (2 vCPUs, 8 GiB disk) are tight for a Rust GUI workspace: skip
`--prebuild` there and build only the crates you need.

Agents that can open images look at the PNG directly; independent of that, `--script`
assertions and `--dump-tree` give text results an agent can check without looking at pixels.

## GitHub Codespaces and Dev Containers

- **This repository:** [`.devcontainer/devcontainer.json`](https://github.com/velt-rs/velt/blob/main/.devcontainer/devcontainer.json)
  builds the `base` stage of the dev image (toolchain, Mesa, fonts) and installs the `velt` CLI
  from the checkout on creation. To start faster, replace `build` with
  `"image": "ghcr.io/velt-rs/velt-dev:main"`.
- **Apps:** [`crates/velt-cli/templates/project-extras/`](https://github.com/velt-rs/velt/tree/main/crates/velt-cli/templates/project-extras)
  holds a `.devcontainer/devcontainer.json` for Velt apps: it uses the published image
  `ghcr.io/velt-rs/velt-dev:<velt version>` and runs `cargo build` once on creation. `velt new`
  writes it into every new project, with name and version filled in.

Both set `VELT_GPU=software`, so screenshots look the same on every machine, and use the
non-root user `velt`.

## GitHub Actions

The app template [`project-extras/.github/workflows/ci.yml`](https://github.com/velt-rs/velt/blob/main/crates/velt-cli/templates/project-extras/.github/workflows/ci.yml)
runs format, clippy, tests and dark/light screenshots on `ubuntu-latest` and uploads them as the
`screenshots` artifact; `velt new` writes it into every new project. The essential part:

```yaml
- name: System packages
  run: |
    sudo apt-get update
    sudo apt-get install -y --no-install-recommends \
      pkg-config libxkbcommon-dev libwayland-dev libx11-dev libxcursor-dev libxrandr-dev libxi-dev libdbus-1-dev \
      mesa-vulkan-drivers libvulkan1 libegl1 libegl-mesa0 libgl1-mesa-dri \
      fonts-inter fonts-noto-core fonts-noto-color-emoji fonts-dejavu-core
- name: Headless screenshot
  env:
    VELT_GPU: software
  run: cargo run -- --screenshot shots/app.png --script "theme light; wait 30"
- uses: actions/upload-artifact@v4
  with: { name: screenshots, path: shots/ }
```

Alternatively run the job inside the dev image (no apt step, third-party crates pre-compiled):

```yaml
jobs:
  ui:
    runs-on: ubuntu-latest
    container: ghcr.io/velt-rs/velt-dev:0.2
    steps:
      - uses: actions/checkout@v4
      - run: cargo test
      - run: cargo run -- --screenshot shot.png
```

This repository's own CI renders the showcase on Linux with lavapipe (the Linux leg of the
`headless` job in `.github/workflows/ci.yml`), runs click tests and fails on empty or black
screenshots.

## Environment variables

| Variable | Effect |
|---|---|
| `VELT_GPU=software` | Only software adapters (lavapipe, llvmpipe, WARP): identical screenshots on every machine, also on hosts with a GPU |
| `VELT_GPU=high` | Prefer a discrete GPU (default: integrated first, software last) |
| `WGPU_BACKEND=vulkan` / `gl` | Restrict the wgpu backends – `gl` uses llvmpipe through EGL |
| `WGPU_ADAPTER_NAME=llvmpipe` | Pick the adapter whose name contains the text |
| `VK_DRIVER_FILES=/usr/share/vulkan/icd.d/lvp_icd.json` | Vulkan loader: load only lavapipe (skips probing hardware drivers) |
| `LIBGL_ALWAYS_SOFTWARE=1` | Mesa OpenGL: llvmpipe even when a GPU is present |
| `VELT_TRACE=1` | Timing of the start phases |
| `LANG`, `--locale de-DE` | UI language (headless defaults to the system language; `C.UTF-8` means English) |

When headless mode renders in software it says so on stderr, e.g.
`velt headless: GPU llvmpipe (LLVM 20.1.2, 128 bits) · vulkan · Software-Rendering (CPU)`.
Without any usable adapter it exits with code 1 and lists every adapter it found and why it was
skipped, plus the packages to install.

## Taking and inspecting screenshots

```bash
app --screenshot out.png                    # 1280x820 at scale 2, after 90 frames
app --screenshot out.png --size 900x600 --scale 1 --frames 30   # smaller and faster
app --screenshot out.png --script @ui-test.txt                  # steps from a file
app --dump-tree tree.json                   # no image, just the UI tree
```

- Steps: `click x y`, `click-id ID`, `click-text TEXT`, `right-click…`, `move`, `drag`, `scroll`,
  `wheel`, `type TEXT`, `key NAME [cmd+shift+alt+ctrl]`, `wait N` (frames) / `wait 400ms`,
  `resize W H`, `theme light|dark|system`, `assert-id ID`, `assert-text TEXT`.
- Exit codes: **0** passed, **1** an assertion failed (screenshot and tree are still written),
  **2** script error (nothing ran).
- Look at the image: Claude Code opens PNGs with its file reader; in CI upload them as artifacts.
  Check that text is real glyphs (not boxes), the frame is not black, and shadows/glass are there.
- A cheap automated "not empty" check is in the `headless` job of `.github/workflows/ci.yml`
  (counts distinct pixel rows; a frame that shows only the background fails).
- Compare screenshots only with baselines from the same environment: fonts and rasterisation
  differ between macOS (SF Pro, Metal) and Linux (Inter, lavapipe).

## Known limits

- **No window without a display.** Plain `cargo run` (no headless flags) and `velt dev` (hot
  reload) open a window and stop with "Kein Bildschirm verfügbar" in a container. Use the headless
  flags; the dev image deliberately ships no Xvfb/VNC. To keep an app running and drive it like a
  user, start it headless with devtools – `VELT_HEADLESS=1 cargo run` (or `app --headless`) – and
  use `velt devtools tree|click|type|screenshot …` ([devtools.md](https://velt.edgarkessler.de/docs/ai/devtools/)); `velt mcp` does
  that by itself when there is no display ([mcp.md](https://velt.edgarkessler.de/docs/ai/mcp/)).
- **Software rendering is CPU work.** The cost grows with pixels × frames, not with the app: the
  default (1280×820 at scale 2 = 2560×1640, 90 frames) took 10–25 s per screenshot on the busy
  test machine, the glass page 35 s, while `--size 860x580 --scale 1 --frames 30` took 1 s. Fewer
  frames can catch entrance animations mid-way. `VELT_BENCH` GPU numbers are meaningless here.
- **Fonts differ from macOS.** Inter instead of SF Pro, Noto Serif instead of New York, DejaVu Sans
  Mono instead of SF Mono – text widths and line breaks can differ slightly.
- **No screen reader or keychain service.** AccessKit has no Orca/AT-SPI bus to talk to, and the
  `secrets` feature needs a Secret Service on D-Bus, which containers do not run.
- **Pre-compiled dependencies are tied to the image.** Different crate versions, `RUSTFLAGS`,
  another linker, features or another toolchain recompile the affected crates (correct, just
  slower).
- **Image size.** 1.2 GB to download, 5 GB unpacked (toolchain, Mesa, fonts, compiled
  dependencies); on Apple Silicon use the native arm64 variant – amd64 under emulation is very slow.
