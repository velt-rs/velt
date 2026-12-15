# Installation

> Install the `velt` CLI and a Rust toolchain with one command on macOS, Linux or Windows, other ways to install, prerequisites per system, updating and troubleshooting.

Source: https://velt.edgarkessler.de/docs/start/installation/

Velt apps are Rust programs. Installing Velt means installing the `velt` command-line tool
(`velt new`, `velt dev`, `velt add`, `velt bundle`, `velt doctor`) and a Rust toolchain to build
your apps. The installer takes care of both.

## One command

**macOS and Linux**

```sh
curl -fsSL https://github.com/velt-rs/velt/releases/latest/download/install.sh | sh
```

**Windows** (PowerShell)

```powershell
irm https://github.com/velt-rs/velt/releases/latest/download/install.ps1 | iex
```

Then create and run your first app:

```sh
velt new my-app
cd my-app
cargo run        # the first build downloads and compiles 150-250 crates: a few minutes
```

`velt dev` runs the app with live updates for spacing, colors and texts while you edit.

### What the installer does

1. Detects your platform and downloads the matching `velt` archive from the latest
   [GitHub Release](https://github.com/velt-rs/velt/releases), together with `SHA256SUMS` and its
   Ed25519 signature (`SHA256SUMS.sig.ssh`, or `SHA256SUMS.sig`). It verifies the signature against
   the release public key pinned in `install.sh` (with `ssh-keygen -Y verify` or OpenSSL) before
   trusting any checksum, then refuses to install if the archive checksum does not match.
2. If there is no prebuilt binary for your platform (or it does not start), it builds `velt` with
   `cargo install velt-cli --locked` instead.
3. If Rust is missing, it asks whether to install it with [rustup](https://rustup.rs). Rust is needed
   to build Velt apps. With `-y` it installs Rust without asking.
4. Puts `velt` into `~/.cargo/bin` (Windows: `%USERPROFILE%\.cargo\bin`), next to `cargo`, and makes
   sure that folder is on your `PATH`: on macOS and Linux it adds one line to your shell profile
   (`~/.profile`, `~/.zshrc`, `~/.bashrc`, or fish's `conf.d`) if needed; on Windows it adds the
   folder to your user `PATH`. Open a new terminal afterwards.
5. Runs `velt doctor`, which tells you if anything else is missing.

Running the installer again is safe: it replaces `velt` and never adds a `PATH` line twice.

### Options

| `install.sh` | `install.ps1` | Environment | Meaning |
|---|---|---|---|
| `-y`, `--yes` | `-Yes` | `VELT_YES=1` | Never ask; install Rust if it is missing |
| `--version 0.3.0` | `-Version 0.3.0` | `VELT_VERSION` | Install this version instead of the latest |
| `--dir <folder>` | `-Dir <folder>` | `VELT_INSTALL_DIR` | Install `velt` into another folder |
| `--no-modify-path` | `-NoModifyPath` | `VELT_NO_MODIFY_PATH=1` | Do not touch shell profiles or the user `PATH` |
| `--no-rustup` | `-NoRustup` | | Never install Rust |
| `--from-source [<dir>]` | `-FromSource [-SourceDir <dir>]` | | Build from a Velt checkout instead of downloading |
| | | `VELT_REPO=owner/name` | Download from another GitHub repository (forks) |
| | | `VELT_INSTALL_BASE=<url>` | Download all files from this URL instead of GitHub (mirrors, tests; must be `https://`, or `http://127.0.0.1`/`file://` for local rehearsals) |
| | | `VELT_NO_DOCTOR=1` | Skip `velt doctor` at the end |

Options through a pipe:

```sh
curl -fsSL https://github.com/velt-rs/velt/releases/latest/download/install.sh | sh -s -- -y --version 0.3.0
```

```powershell
$env:VELT_YES = '1'; $env:VELT_VERSION = '0.3.0'
irm https://github.com/velt-rs/velt/releases/latest/download/install.ps1 | iex
```

For CI: `curl … | sh -s -- -y` with `VELT_NO_MODIFY_PATH=1 VELT_NO_DOCTOR=1`.

## Other ways to install

**With cargo-binstall** (prebuilt, uses the same release archives):

```sh
cargo binstall velt-cli
```

**With cargo** (compiles `velt`, 1–3 minutes):

```sh
cargo install velt-cli --locked
```

**By hand.** Download the archive for your platform and `SHA256SUMS` from the
[latest release](https://github.com/velt-rs/velt/releases/latest):

| Platform | Archive |
|---|---|
| macOS, Apple Silicon | `velt-aarch64-apple-darwin.tar.gz` |
| macOS, Intel | `velt-x86_64-apple-darwin.tar.gz` |
| Linux x86_64 (any distribution, statically linked) | `velt-x86_64-unknown-linux-musl.tar.gz` |
| Linux aarch64 (any distribution, statically linked) | `velt-aarch64-unknown-linux-musl.tar.gz` |
| Windows x86_64 (also runs on Windows 11 ARM) | `velt-x86_64-pc-windows-msvc.zip` |

Verify and unpack (signatures `SHA256SUMS.sig.ssh` / `SHA256SUMS.sig` are signed with the same
Ed25519 release key that `install.sh` pins):

```sh
shasum -a 256 -c SHA256SUMS --ignore-missing      # Linux: sha256sum -c SHA256SUMS --ignore-missing
tar -xzf velt-aarch64-apple-darwin.tar.gz
mv velt ~/.cargo/bin/                              # or any folder on your PATH
```

```powershell
(Get-FileHash velt-x86_64-pc-windows-msvc.zip -Algorithm SHA256).Hash   # compare with SHA256SUMS
Expand-Archive velt-x86_64-pc-windows-msvc.zip -DestinationPath velt
Move-Item velt\velt.exe $env:USERPROFILE\.cargo\bin\
```

**From a checkout** (contributors, or before a release exists):

```sh
git clone https://github.com/velt-rs/velt && cd velt
./install.sh --from-source          # Windows: .\install.ps1 -FromSource
```

A `velt` built this way uses that checkout for new projects (`velt = { path = "…" }`), so changes to
the framework show up in your apps immediately. Run `./install.sh` without `--from-source` inside a
checkout and it installs the latest release, or builds the checkout if there is no release yet.

## Prerequisites

`velt doctor` checks all of this for you and prints the exact command for anything that is missing.

### macOS

- macOS 11 or newer, Apple Silicon or Intel.
- A current stable Rust (`rustup update stable`; `velt doctor` checks the minimum version).
- Xcode Command Line Tools: `xcode-select --install`.
- `velt bundle` builds `.app` and `.dmg` bundles with the tools that come with them; signing and
  notarization need an Apple Developer ID.

### Windows

- Windows 10 or 11, x86_64. On Windows 11 ARM, `velt` runs through x64 emulation and Rust builds your
  apps natively.
- A current stable Rust: `winget install Rustlang.Rustup` (or the installer above).
- Microsoft C++ Build Tools, which Rust needs for linking:

  ```powershell
  winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
  ```

- A GPU with Direct3D 12 or Vulkan drivers.
- `velt bundle` builds a portable `.zip` with nothing extra. For the installer (`-setup.exe`,
  per user, no admin rights) it also needs Inno Setup 6.3 or newer:
  `winget install JRSoftware.InnoSetup`. Without it, `velt bundle` skips the installer and says so.

### Linux

- x86_64 or aarch64, any distribution (the `velt` binary is statically linked).
- A current stable Rust and a C linker.
- The libraries Velt apps load at run time: xkbcommon, Wayland and/or X11, Vulkan or EGL, plus a GPU
  driver (Mesa is fine). D-Bus is used for screen readers and the keychain.

  Debian, Ubuntu:

  ```sh
  sudo apt install build-essential libxkbcommon0 libwayland-client0 libx11-6 libx11-xcb1 libxcursor1 libxrandr2 libxi6 libxkbcommon-x11-0 libvulkan1 mesa-vulkan-drivers libegl1
  ```

  Fedora:

  ```sh
  sudo dnf install gcc libxkbcommon libwayland-client libX11 libX11-xcb libXcursor libXrandr libXi libxkbcommon-x11 vulkan-loader mesa-vulkan-drivers libglvnd-egl
  ```

  Arch:

  ```sh
  sudo pacman -S --needed base-devel libxkbcommon wayland libx11 libxcursor libxrandr libxi libxkbcommon-x11 vulkan-icd-loader libglvnd
  ```

  Plus a Vulkan driver for your GPU on Arch: `vulkan-radeon`, `vulkan-intel` or `nvidia-utils`.
- `velt bundle` builds a `.tar.gz` and a `.deb` with nothing extra (no `dpkg-deb` needed). For an
  AppImage it also needs [`appimagetool`](https://github.com/AppImage/appimagetool/releases) on the
  `PATH`; without it, `velt bundle` skips the AppImage and says so.

## Checking your setup

```sh
velt doctor          # human-readable, with a fix for every problem
velt doctor --json   # for scripts
```

The exit code is non-zero if something would stop you from building an app (for example no Rust, no
linker or missing build tools). Warnings, such as a missing GPU driver, do not change the exit code.

## Updating and uninstalling

```sh
velt self-update           # the same way it was installed: installer, cargo install or checkout
velt self-update --check   # only check for a newer version
```

To uninstall, delete `~/.cargo/bin/velt` (Windows: `%USERPROFILE%\.cargo\bin\velt.exe`) and, if the
installer added it, the line below `# velt (Installer)` in your shell profile.

## Troubleshooting

**`velt: command not found` right after installing.** Open a new terminal. Or, in the current one:
`export PATH="$HOME/.cargo/bin:$PATH"` (if the installer also installed Rust: `. "$HOME/.cargo/env"`).

**An old `velt` runs** (`velt --version` shows an old version). Another `velt` comes earlier in your
`PATH`, for example `~/.local/bin/velt` from an earlier installer. `which -a velt` (Windows:
`where.exe velt`) lists them; delete the old one. The installer warns about this.

**"SHA-256 does not match".** The download was damaged or altered on the way (proxy, captive portal).
Try again on another network. Do not work around the check.

**No prebuilt binary for your system** (other architectures or BSDs). The installer compiles `velt`
with cargo instead; that needs Rust and takes a few minutes.

**Corporate proxy.** `curl`, `cargo` and `rustup` honor `HTTPS_PROXY`; PowerShell uses the system proxy.

**The first `cargo run` takes long.** It compiles the whole framework and its dependencies once
(about 140 crates on macOS and Windows, 230 on Linux). Later builds only recompile your code.
`velt dev` avoids most rebuilds.

**Linux: `linker 'cc' not found`.** Install the build tools: `build-essential` (Debian/Ubuntu), `gcc`
(Fedora) or `base-devel` (Arch).

**Linux: the window does not open.** Usually a missing library or GPU driver; `velt doctor` names it.
Over SSH or without a desktop session there is no display to open a window on.

**Windows: `link.exe` not found.** The C++ Build Tools are missing; see [Windows](#windows).

**Windows: running a downloaded `install.ps1` is blocked.** `irm … | iex` is not affected by the
execution policy. For the file: `powershell -ExecutionPolicy Bypass -File .\install.ps1`.

**macOS: `xcrun: error: invalid active developer path`.** Install the Command Line Tools:
`xcode-select --install`. If Xcode asks you to accept its license: `sudo xcodebuild -license accept`.

**A new project uses the wrong Velt.** `velt new` prints where `velt` comes from (crates.io, a path
or git). Choose explicitly with `--velt-version 0.2`, `--velt-path ~/src/velt`,
`--velt-git https://github.com/velt-rs/velt` (plus `--velt-branch`/`--velt-tag`/`--velt-rev`) or the
`VELT_SOURCE` environment variable (`crates`, `path:<dir>`, `git:<url>#branch=<name>`).
