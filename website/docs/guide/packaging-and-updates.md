# Packaging and updates

> Release builds, `velt bundle` for every system — macOS `.app`/`.dmg` with Developer ID signing and notarization, a portable `.zip` and a per-user installer on Windows, `.tar.gz`, `.deb` and AppImage on Linux — and the built-in updater: Ed25519-signed delta updates with automatic rollback, set up in three commands with GitHub Releases (`velt updates init`, `velt publish`) or any static host.

Source: https://velt.edgarkessler.de/docs/guide/packaging-and-updates/

## Release builds

A Velt app is one self-contained binary — shaders, fonts and icons are compiled in. `velt new`
writes two profiles: `release` for quick optimized builds, `dist` for what you ship:

```toml
[profile.release]
lto = "thin"
codegen-units = 4
strip = true
panic = "unwind"   # Velt catches panics in handlers and keeps the app running

[profile.dist]     # used by `velt bundle` / `velt install`
inherits = "release"
lto = "fat"
codegen-units = 1
```

`velt bundle` builds with `--profile dist` when the workspace root's `Cargo.toml` defines it,
otherwise with `--release` — add the `[profile.dist]` block to older projects. Measured on the
Velt examples (Apple Silicon): `dist` makes the binary 15–18 % smaller and a frame 8–9 % cheaper
in instructions; startup time stays the same. The price is build time — fat LTO optimizes the
whole program as one unit, about three times as long after a change (138 instead of 46 seconds
for the hello example), which is why plain `--release` keeps the thin profile. Adding `opt-level = "s"` to `dist` shrinks the binary by another 18–20 % but
costs 11–16 % more instructions per frame than `release`; only worth it when download size
matters more than speed. In CI smoke
tests that only need a working package, `CARGO_PROFILE_DIST_LTO=false` keeps the build short.

Keep `panic = "unwind"`: with `"abort"` a bug in one click handler ends the whole app instead
of showing an error banner.

Set the window basics on `App`:

```rust
use velt::prelude::*;

App::new(|_cx| text("Notes"))
    .title("Notes")          // window title
    .size(1100.0, 720.0)     // initial size in pt
    .min_size(640.0, 420.0)  // default 480 × 360
    .locale("en")            // optional: fixed UI language instead of the system language
    .run();
```

## `velt bundle`

`velt bundle` builds the release binary and packages it for the system it runs on. There is no
cross-bundling: build the Windows packages on Windows, the Linux packages on Linux — for example
with a CI matrix (below). Everything lands in `dist/`:

| System | File | What it is |
|---|---|---|
| macOS | `<Name>.app` | the app bundle, ad-hoc signed (runs on this Mac) or with your Developer ID (`--sign`) |
| | `<Name>-<version>.dmg` | with `--dmg`: a styled disk image |
| Windows | `<Name>-<version>-windows-<arch>.zip` | portable: `<Name>\<bin>.exe` plus `LICENSE`/`README` from the project |
| | `<Name>-<version>-windows-<arch>-setup.exe` | installer, per user and without admin rights — only if Inno Setup is installed |
| Linux | `<Name>-<version>-linux-<arch>.tar.gz` | binary, `.desktop` entry, icons, `install.sh` and `uninstall.sh` |
| | `<package>_<version>_<arch>.deb` | Debian/Ubuntu package |
| | `<Name>-<version>-<arch>.AppImage` | only if `appimagetool` is on the `PATH` |

Defaults can live in the `Cargo.toml` of the app, so that a plain `velt bundle` builds the right
thing (flags still win; `velt updates init` writes this for you):

```toml
[package.metadata.velt]
id = "com.example.notes"
name = "Notes"

[package.metadata.velt.updates]
github = "example/notes"   # or: url = "https://updates.example.com/notes/manifest.json"
public-key = "Ho95jP4WO3YN88AO1hAa6ENVYFjtNdbZKJYDPn86svA="
auto = true                # the app downloads, installs on quit and tells the user
```

When an optional tool is missing, `velt bundle` skips that file and says how to get the tool;
`velt doctor` lists them too. `velt install` takes the same options, bundles and then installs on
this machine: macOS into `/Applications` (or `~/Applications`), Windows with the installer (without
Inno Setup a copy into `%LOCALAPPDATA%\Programs\<Name>`), Linux with `install.sh` into `~/.local`.

Options for every system:

| Option | Default | Meaning |
|---|---|---|
| `--bin <name>` | the package in the current folder | which package or binary to build |
| `--name <Title>` | `name` from `[package.metadata.velt]`, else from the binary name (`notes` → `Notes`) | the name users see |
| `--version <1.2.0>` | `version` from `Cargo.toml` | the version written everywhere |
| `--id <com.example.notes>` | `id` from `[package.metadata.velt]`, else `com.example.<bin>` | reverse-DNS app id: `CFBundleIdentifier`, `.desktop` file name, installer `AppId`. Use the same id as `App::app_id` |
| `--icon <file>` | see below | app icon: PNG (best 1024 × 1024), `.icns` or `.ico` |
| `--update-url <url>` | the feed from `[package.metadata.velt.updates]` | update feed (`manifest.json`) for the built-in updater; needs `--update-key` |
| `--update-key <base64>` | `public-key` from `[package.metadata.velt.updates]` | public key from `velt keygen` |
| `--url-scheme <scheme>` | — | deep links `<scheme>://…` ([Desktop integration](https://velt.edgarkessler.de/docs/guide/desktop-integration/)) |

Without `--icon`, `velt bundle` takes the first of `assets/icon.png`, `assets/app-icon.png`,
`icon.png`, `brand/app-icon-1024.png`, `brand/app-icon.png`, `assets/icon.icns`,
`brand/app-icon.icns`, `brand/AppIcon.icns`, `assets/icon.ico` and `brand/app-icon.ico` — first
in the package folder, then in the workspace root — else the Velt icon. One square PNG is
enough: every size and format is made from it.

`--url-scheme` is checked like `os::register_url_scheme` (a letter first, then `a-z 0-9 + - .`;
not `http`, `https` or `file`) and lands where each system looks for it: `CFBundleURLTypes` in the
macOS `Info.plist` (written before signing), the per-user registry keys in the Windows installer,
and `MimeType=x-scheme-handler/<scheme>` with `%u` in the Linux `.desktop` entry. The portable
Windows `.zip` has no installer, so call `os::register_url_scheme` at startup as well.

## macOS: `.app`, `.dmg`, signing, notarization

```sh
velt bundle                       # dist/Notes.app (ad-hoc signed: runs on this Mac)
velt bundle --dmg                 # + dist/Notes-1.0.0.dmg
velt install                      # bundle and copy to /Applications
```

For distribution to other Macs you need an Apple Developer ID:

1. One-time: store notarization credentials in the keychain:
   `xcrun notarytool store-credentials notes-notary --apple-id you@example.com --team-id TEAMID1234`
2. Every release:
   ```sh
   velt bundle --dmg --id com.example.notes --version 1.1.0 \
     --sign "Developer ID Application: Example Ltd (TEAMID1234)" --notarize notes-notary
   ```
   This signs with the hardened runtime and a timestamp, notarizes the app and the disk image
   with Apple (waiting for the result) and staples the tickets.
3. Check: `spctl -a -vv dist/Notes.app` should say "accepted, source=Notarized Developer ID".

The identity and profile can also come from `VELT_SIGN_IDENTITY`, `VELT_NOTARY_PROFILE` and
`VELT_ENTITLEMENTS` (handy in CI). `--dmg`, `--sign`, `--entitlements` and `--notarize` exist only
on macOS. The icon is a classic `.icns`; macOS 26 and newer may draw such icons inside a gray
rounded square. The native look needs an Icon Composer icon, which `velt bundle` does not make yet.

## Windows: `.zip`, installer, icon in the `.exe`

```sh
velt bundle --id com.example.notes   # dist\Notes-1.0.0-windows-x64.zip (+ ...-setup.exe)
```

- **Portable `.zip`** — unpack anywhere and start `Notes\notes.exe`. Nothing is installed.
- **Installer** — built with [Inno Setup](https://jrsoftware.org/isinfo.php) 6.3 or newer
  (`winget install JRSoftware.InnoSetup`). It installs for the current user into
  `%LOCALAPPDATA%\Programs\Notes` without admin rights (users can choose "all users" in the
  dialog), adds a Start menu entry, an optional desktop icon, the URL scheme and an uninstaller
  under Settings → Apps; English, German, French, Spanish and Italian. Without Inno Setup
  `velt bundle` still writes the script, `dist\windows\Notes.iss`, and prints the `iscc` command.
- **Icon and version info in the `.exe`** (Explorer, taskbar, Properties → Details) come from
  `velt-build`, a helper for `build.rs`. `velt new` sets it up; for an existing project add:

  ```toml
  [build-dependencies]
  velt-build = "0.3"
  ```

  ```rust
  // build.rs
  fn main() {
      velt_build::windows_resources().compile();
  }
  ```

  `velt bundle` passes the name, version and icon through. A plain `cargo build` takes the
  version from `Cargo.toml` and `assets/icon.ico` if there is one. On macOS and Linux it does
  nothing. It needs an MSVC target (the default on Windows); with `*-windows-gnu` it prints a
  warning and leaves the `.exe` as it is.
- **Signing** is optional. Set `VELT_WINDOWS_SIGNER` to the absolute path of an executable
  that accepts a single file path, signs the file in place, verifies the result and exits
  with a nonzero status on failure. Velt passes a copy of the app before packing the ZIP
  and building the installer, then the installer itself when Inno Setup produced one.
  A signer failure stops the bundle command. The original Cargo output stays untouched.
  Without the variable the Windows outputs remain unsigned.

## Linux: `.tar.gz`, `.deb`, AppImage

```sh
velt bundle --id com.example.notes   # dist/Notes-1.0.0-linux-x86_64.tar.gz, dist/notes_1.0.0_amd64.deb
```

- **`.tar.gz`** — for any distribution. `./install.sh` installs for the current user without
  root: the program into `~/.local/lib/<app-id>/`, a link in `~/.local/bin`, the menu entry and
  the icons into `~/.local/share`. `sudo PREFIX=/usr/local ./install.sh` installs for everyone.
  `uninstall.sh` (also copied to `~/.local/lib/<app-id>/`) removes everything again.
- **`.deb`** — for Debian, Ubuntu and derivatives: `sudo apt install ./notes_1.0.0_amd64.deb`.
  It installs `/usr/bin/<bin>`, `/usr/share/applications/<app-id>.desktop` and the hicolor icons,
  and needs no `dpkg-deb` to build. `Depends` comes from the binary itself (the glibc version
  it needs and the libraries it links) plus what Velt loads at run time (`libxkbcommon0`,
  `libvulkan1 | libegl1`); X11 and Wayland libraries and a Vulkan driver are `Recommends`. A
  version like `1.0.0-beta.1` becomes `1.0.0~beta.1`, so that it sorts before `1.0.0`. The
  maintainer is the first `authors` entry in `Cargo.toml` — write it as `"Name <mail>"`.
- **AppImage** — one file that runs on most distributions. It needs
  [`appimagetool`](https://github.com/AppImage/appimagetool/releases) on the `PATH`, which may
  download the AppImage runtime on first use. Without it, `velt bundle` skips the AppImage.

The `.desktop` entry has `StartupWMClass=<bin>`, so X11 docks group the window under the app's
icon. Build on the oldest distribution you want to support: the binary needs at least the
glibc version it was built against.

## Building for all three systems in CI

For releases with updates, `velt updates init` writes a complete workflow (see
[the easy path](#the-easy-path-github-releases) below). Just the packages, as build artifacts:

```yaml
jobs:
  bundle:
    strategy:
      matrix:
        os: [macos-latest, windows-latest, ubuntu-latest]
    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/checkout@v7
      - if: runner.os == 'Linux'
        run: |
          sudo apt-get update
          sudo apt-get install -y libxkbcommon-dev libwayland-dev libx11-dev libxcursor-dev \
            libxrandr-dev libxi-dev libdbus-1-dev pkg-config
      - if: runner.os == 'Windows'
        run: choco install innosetup -y --no-progress   # for the installer; skip for .zip only
      - run: cargo install velt-cli --locked
      - run: velt bundle --id com.example.notes ${{ runner.os == 'macOS' && '--dmg' || '' }}
      - uses: actions/upload-artifact@v7
        with:
          name: notes-${{ runner.os }}
          path: |
            dist/*.dmg
            dist/*.zip
            dist/*-setup.exe
            dist/*.tar.gz
            dist/*.deb
```

## Delta updates (feature `updater`)

The updater checks a static **feed** (any HTTPS host, or `file://` for tests). In a macOS `.app`
it also downloads only what changed (bsdiff patches against the installed version), verifies
everything and swaps the app atomically. On Windows it downloads the new version's installer from
`velt bundle`, verifies it and runs it silently when the app quits or restarts. Enable it with
`velt = { version = "0.3", features = ["updater"] }`.

| | macOS (`.app` bundle) | Windows (installed with the `-setup.exe`) | Linux, portable Windows `.zip` |
|---|---|---|---|
| check: signed feed, new version, release notes (`UpdateStatus::Available`) | yes | yes | yes |
| download and verify (`install_update()`) | bsdiff deltas | the whole installer | no |
| install | atomic swap, new version at next start | installer runs silently after the app exits | no |
| restart (`relaunch_app()`) | yes | yes, after the installer | — |
| rollback if the new version does not start | yes | no | — |

**Windows.** The release lists the installer (`velt release --windows-installer`, below).
`install_update()` downloads it (`UpdateStatus::Downloading`), checks its size and SHA-256 against
the signed manifest and ends in `ReadyToRestart`. Nothing runs yet. `relaunch_app()` then quits the
app; a small hidden helper (Windows PowerShell) waits until the process has exited, checks the
hash again, runs the installer with `/VERYSILENT /CURRENTUSER` and starts the new version. If the
user quits the app instead, the installer runs the same way without the restart. The installer
from `velt bundle` installs per user (`%LOCALAPPDATA%\Programs\<App>`), so there is no admin
prompt; an app installed "for all users" gets one UAC prompt. If the installer fails, the old
version keeps running and the next start shows `UpdateStatus::Error` with the installer's exit
code (log: `%LOCALAPPDATA%\<app id>\update\installer.log`). There is no automatic rollback on
Windows: the installer replaces the files in place.

The updater installs only where the installer is in charge: an app unpacked from the portable
`.zip` (no `unins000.exe` next to the `.exe`) still sees `Available`, but `install_update()` ends
in `UpdateStatus::Error` saying that this copy is portable. With `auto_download_updates(true)`
Windows downloads in the background like macOS; portable copies stay at `Available`.

**Linux** only reports new versions: `install_update()` ends in `UpdateStatus::Error`, and
auto-download keeps the status at `Available`. Show a hint where to get the new `.deb`,
AppImage or archive instead of an "Update" button (example below).

### The easy path: GitHub Releases

Three commands, like `electron-builder --publish` with `electron-updater`'s GitHub provider:

```sh
velt updates init --github example/notes                 # once, in the project folder
gh secret set VELT_SIGNING_KEY < keys/velt-signing.key   # once (or: repository settings → Secrets → Actions)
git tag v1.1.0 && git push origin v1.1.0                 # every release – the version in Cargo.toml
```

`velt updates init` (without `--github` it takes the repository from the `origin` remote):

- creates the signing key `keys/velt-signing.key` if there is none and makes sure `.gitignore`
  covers it. **Back it up** (a password manager is fine): losing it means shipped apps never
  accept updates again. Run again, it keeps the key and refuses one that does not match the
  `public-key` already in `Cargo.toml`;
- writes `[package.metadata.velt]` and `[package.metadata.velt.updates]` (shown above) into
  `Cargo.toml` — the id defaults to `io.github.<owner>.<repo>`, change it with `--id` before the
  first release;
- turns on the `updater` and `notifications` features of `velt` (`--ui` also adds the
  `updater-ui` package);
- writes `.github/workflows/release.yml`. An existing `release.yml` of your own is left alone
  (then it writes `velt-release.yml`).

On every tag `v*` the workflow builds on three runners and runs `velt publish` on each:

| Job | Builds | Adds to the release |
|---|---|---|
| macOS (first) | `.app` and `.dmg` | the update files (`update-<sha256>`), bsdiff patches against the previous release (`patch-…bsdiff`), the `.dmg`, the signed `manifest.json` |
| Windows (after macOS) | `.zip` and installer | the `-setup.exe`, listed in the same manifest (signature checked, entry added, signed again) |
| Linux (after macOS) | `.tar.gz`, `.deb` (+ AppImage) | the packages for download; the manifest stays as it is |
| release (after all) | — | makes the draft release public |

The release is a draft until the last job is done, so apps never see half a release. The
release page doubles as the download page: the `.dmg`, the `-setup.exe` and the `.deb` are
there. Apps read `https://github.com/<owner>/<repo>/releases/latest/download/manifest.json`;
the manifest points with absolute URLs at the files of *its own* tag
(`…/releases/download/v1.1.0/<file>`), so a newer release published during a download cannot
mix versions. The previous version for the patches comes from the latest published release —
nobody keeps old `.app` copies. The tag must match `version` in `Cargo.toml`; a version with a
pre-release part (`1.2.0-beta.1`) becomes a GitHub pre-release, which `latest` (and so the apps)
skips.

**The app needs no code.** `auto = true` (the default of `velt updates init`, built in by
`velt bundle`) means: check in the background shortly after start, download the update, install
it when the user quits — Windows runs the installer after the app exits, macOS has already
swapped the bundle and starts the new version next time — and say so with a system notification
("Update ready – Version 1.1.0 installs when you quit Notes", with a *Restart now* button).
Where the updater cannot install (Linux, a portable Windows copy) the notification says that the
version is available. The notification needs the `notifications` feature (without it the
updater only logs) and is skipped when the app shows the update state itself, i.e. reads
`update_status()` — as `updater-ui` and the banner below do. Apps that configure the updater in
code get the same with `App::auto_update()`; `auto = false` (`velt updates init --no-auto`)
keeps the old behaviour: check, report `Available`, and let your own UI do the rest.

`velt publish` works without CI too — on your machine with a token (`GITHUB_TOKEN`, `GH_TOKEN`
or a logged-in `gh`): `velt publish --dmg` on the Mac, then `velt publish` on Windows. Each run
adds its part to the release of the tag and publishes it unless `--draft` is given.
`velt publish --dry-run` writes everything into `dist/publish-<version>/` and uploads nothing.
`--app` and `--windows-installer` publish a bundle you signed yourself instead of building one.

Limitations of the GitHub feed: the repository must be public (apps download without a token);
the macOS job builds for the runner's architecture (Apple Silicon on `macos-latest`) and
`velt bundle` does not build universal binaries yet; the workflow signs macOS apps only ad hoc
unless you add a Developer ID (`VELT_SIGN_IDENTITY`, see above) and does not sign Windows
installers; the app fetches `manifest.json` and `manifest.json.sig` in two requests, so a release
published exactly in between fails one check (with a signature error) and the next check
succeeds; the previous version is looked up among the newest 100 releases. Apps built with
Velt 0.2 read these manifests (they resolve absolute URLs the same way), but they only know the
feed they were built with — when you move an existing app to GitHub Releases, ship one last
update on the old feed that contains the new configuration.

### Your own server

`velt updates init --url https://updates.example.com/notes/manifest.json` sets up the same
configuration for any static host (no workflow). `velt publish` then builds
`dist/publish-<version>/` with the usual layout (`manifest.json`, `manifest.json.sig`, `files/`,
`patches/`, `installers/`, relative URLs), takes the previous version for the patches from the
live feed and either runs your upload command — `upload = "rsync -a {dir}/ me@host:/srv/notes/"`
under `[package.metadata.velt.updates]`, `{dir}` is the folder — or says what to upload. Upload
without deleting what is there: the Windows run adds only `installers/` and the new manifest.

### The manual path

Everything above is built from the pieces below, which still work on their own.

#### 1. Create a signing key (once)

```sh
velt keygen    # writes keys/velt-signing.key and prints the public key (base64)
```

The secret key signs every release: back it up and never commit it (`velt new` already
ignores `keys/` and `*.key`). Losing or replacing it means shipped apps never accept updates
again.

#### 2. Configure the app

```rust
use velt::prelude::*;

fn update_banner() -> Element {
    match update_status() {
        // Linux cannot install in place – point to the new download.
        UpdateStatus::Available { version, .. } if cfg!(target_os = "linux") => {
            text(format!("Version {version} is available on example.com/notes"))
        }
        UpdateStatus::Available { version, .. } => row()
            .gap(8.0)
            .child(text(format!("Version {version} is available")))
            .child(button_primary("Update").on_click(|_| install_update())),
        UpdateStatus::Downloading { percent, .. } => progress(percent as f32 / 100.0).w(160.0),
        UpdateStatus::ReadyToRestart { version, .. } => row()
            .gap(8.0)
            .child(text(format!("Version {version} is ready")))
            .child(button_primary("Restart").on_click(|_| relaunch_app())),
        UpdateStatus::Error(message) => text(message).color(theme().destructive),
        _ => div(),
    }
}

App::new(|_cx| col().full().child(update_banner()))
    .title("Notes")
    .updater(
        "com.example.notes",                                // bundle id
        env!("CARGO_PKG_VERSION"),                          // the running version
        "https://updates.example.com/notes/manifest.json",  // the feed
        "PUBLIC-KEY-FROM-VELT-KEYGEN",                      // base64 public key
    )
    .auto_check_updates(true)     // default: check in the background after the first frame
    .auto_download_updates(false) // default: ask before downloading
    .run();
```

| Function | Does |
|---|---|
| `update_status()` | current `UpdateStatus`: `Idle`, `Checking`, `UpToDate { checked_at }`, `Available { version, current, notes, pub_date, bundle_bytes, delta_bytes }`, `Downloading { version, percent, done_bytes, total_bytes }`, `Verifying { version }`, `ReadyToRestart { version, saved_pct, transferred_bytes }`, `Error(String)` |
| `check_for_updates()` | check now (background thread); with auto-download it also downloads (macOS `.app`, Windows installed with the setup) |
| `install_update()` | download and verify the available version; macOS installs it right away, Windows when the app quits or restarts (not on Linux or portable Windows copies) |
| `relaunch_app()` | restart into the new version (Windows: run the downloaded installer first) |
| `dismiss_update()` | back to `Idle` (hide your banner) |
| `set_auto_download(bool)` / `auto_download_enabled()` | download updates without asking |
| `update_configured()` / `update_current_version()` | for an "About" screen |

Status changes wake the UI, so a view that reads `update_status()` stays current. The kit
package `velt add updater-ui` gives you a finished update dialog and banner.

Instead of `App::updater(..)` you can leave the configuration to `velt bundle` — with the
`[package.metadata.velt.updates]` table in `Cargo.toml` (above) or with flags:

```sh
velt bundle --id com.example.notes \
  --update-url https://updates.example.com/notes/manifest.json --update-key <public key>
```

This writes `VeltUpdateURL` and `VeltUpdatePublicKey` into the macOS `Info.plist`, and on every
system it builds the id, version, URL and key into the binary (`velt_update::Config::embedded`).
An app with the `updater` feature and without `App::updater(..)` finds them on its own — the
`Info.plist` first, then the built-in values — and checks in the background after the first
frame. A plain `cargo build` or `cargo run` has no such configuration. If the binary does not
contain the URL afterwards (the app is built without the `updater` feature), `velt bundle` warns.
`auto = true` in the table also builds in the automatic mode described above.
`App::auto_check_updates`, `App::auto_download_updates` and `App::auto_update` apply to this
built-in configuration as well.

#### 3. Publish a release

```sh
velt bundle --version 1.1.0 --id com.example.notes           # the new dist/Notes.app
velt release --app dist/Notes.app --prev releases/1.0.0/Notes.app \
  --version 1.1.0 --key keys/velt-signing.key --notes "Faster search"
# upload dist/release-1.1.0/* so that manifest.json is at the feed URL
```

Keep a copy of every shipped `.app` — `--prev` needs it to compute the patches. The
directory contains `manifest.json`, its signature `manifest.json.sig`, `files/` and
`patches/`; paths in the manifest are relative, so any static host or CDN works.

Windows builds read the same signed manifest. Add the installer that `velt bundle` made on
Windows — in the same run, or later to the directory built on the Mac (this checks the existing
signature with your key, adds the installer and signs again):

```sh
# on Windows
velt bundle --version 1.1.0 --id com.example.notes --update-url … --update-key …
# dist/Notes-1.1.0-windows-x64-setup.exe → copy next to the release directory, then (any system)
velt release --add-to dist/release-1.1.0 --key keys/velt-signing.key \
  --windows-installer Notes-1.1.0-windows-x64-setup.exe
```

This copies it to `installers/` and lists it under `installers["windows-x86_64"]` in the manifest
(size, SHA-256, `"kind": "inno-setup"`). The version must appear in the file name, so an older
installer cannot be published as an update by mistake. A Windows-only app leaves out `--app`:
`velt release --windows-installer … --version 1.1.0 --id com.example.notes --key …`.

Linux builds with the same app id and feed learn about the new version (and its notes) as soon
as it is published — upload their new packages before the manifest.

The manifest stays readable for apps built with Velt 0.2: they ignore `installers` and see the
same update as before. A release without `--app` has an empty macOS file list; macOS apps from
newer Velt versions ignore it, while a 0.2 macOS app would try it and stop at the code signature
check — so do not publish Windows-only releases to a feed that 0.2 macOS apps read.

### What the updater guarantees

- **Signed** — the manifest is checked against the embedded public key *before* it is parsed;
  unsigned or modified feeds are rejected (on every system).
- **Verified** — every reconstructed file (macOS) and the installer (Windows) is checked against
  its size and SHA-256 from the manifest; older or equal versions are never installed.
- **Small** — unchanged files are cloned locally; changed files come as bsdiff patches when
  that is much smaller than the full file.
- **Atomic** — the new bundle is assembled next to the old one and swapped in one step; the
  old version stays as a backup. On a file system that cannot swap atomically (exFAT, some
  network drives) the swap takes three renames with a journal: a failed step is undone, and an
  interrupted swap is repaired at the next start.
- **Rollback** — a new version is on probation until its first frame renders. If it fails to
  start twice, the backup is restored automatically.

Swap and rollback need a macOS `.app` bundle; Windows runs the installer instead. For local testing point the
app at a release directory with `VELT_UPDATE_URL=file:///path/to/release/manifest.json`; the
public key can only be overridden (`VELT_UPDATE_PUBKEY`) in debug builds.
