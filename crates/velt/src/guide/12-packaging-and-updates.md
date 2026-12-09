# Packaging and updates

> Release builds, macOS `.app` bundles and disk images with Developer ID signing and notarization, and the built-in updater: Ed25519-signed delta updates with automatic rollback.

## Release builds

A Velt app is one self-contained binary — shaders, fonts and icons are compiled in. The
profile that `velt new` writes is a good default:

```toml
[profile.release]
lto = "thin"
codegen-units = 4
strip = true
panic = "unwind"   # Velt catches panics in handlers and keeps the app running
```

Keep `panic = "unwind"`: with `"abort"` a bug in one click handler ends the whole app instead
of showing an error banner.

Set the window basics on `App`:

```rust,no_run
use velt::prelude::*;

App::new(|_cx| text("Notes"))
    .title("Notes")          // window title
    .size(1100.0, 720.0)     // initial size in pt
    .min_size(640.0, 420.0)  // default 480 × 360
    .locale("en")            // optional: fixed UI language instead of the system language
    .run();
```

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
`VELT_ENTITLEMENTS` (handy in CI). `velt doctor` tells you which tools are missing.

## Windows and Linux

There is no installer tooling yet: ship the release binary (`target/release/<name>` or
`<name>.exe`). Windows renders with DirectX 12, Linux with Vulkan; both build warning-free in
CI but are less tested on real hardware than macOS. Linux builds need the development
packages that CI installs:

```sh
sudo apt-get install -y libxkbcommon-dev libwayland-dev libx11-dev libxcursor-dev \
  libxrandr-dev libxi-dev libdbus-1-dev pkg-config
```

## Delta updates (feature `updater`)

The updater checks a static **feed** (any HTTPS host, or `file://` for tests), downloads only
what changed (bsdiff patches against the installed version), verifies everything and swaps the
app atomically. Enable it with `velt = { version = "0.2", features = ["updater"] }`.

### 1. Create a signing key (once)

```sh
velt keygen    # writes keys/velt-signing.key and prints the public key (base64)
```

The secret key signs every release: back it up and never commit it (`velt new` already
ignores `keys/` and `*.key`). Losing or replacing it means shipped apps never accept updates
again.

### 2. Configure the app

```rust,no_run
# velt::__doc_updater! {
use velt::prelude::*;

fn update_banner() -> Element {
    match update_status() {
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
# }
```

| Function | Does |
|---|---|
| `update_status()` | current `UpdateStatus`: `Idle`, `Checking`, `UpToDate { checked_at }`, `Available { version, current, notes, pub_date, bundle_bytes, delta_bytes }`, `Downloading { version, percent, done_bytes, total_bytes }`, `Verifying { version }`, `ReadyToRestart { version, saved_pct, transferred_bytes }`, `Error(String)` |
| `check_for_updates()` | check now (background thread); with auto-download it also downloads |
| `install_update()` | download, verify and install the available version |
| `relaunch_app()` | restart into the new version |
| `dismiss_update()` | back to `Idle` (hide your banner) |
| `set_auto_download(bool)` / `auto_download_enabled()` | download updates without asking |
| `update_configured()` / `update_current_version()` | for an "About" screen |

Status changes wake the UI, so a view that reads `update_status()` stays current. The kit
package `velt add updater-ui` gives you a finished update dialog and banner.

Instead of `App::updater(..)`, a bundled app can carry the configuration in its `Info.plist`
(`CFBundleIdentifier`, `CFBundleShortVersionString`, `VeltUpdateURL`, `VeltUpdatePublicKey`);
`velt bundle` does not write the two `VeltUpdate*` keys yet.

### 3. Publish a release

```sh
velt bundle --version 1.1.0 --id com.example.notes           # the new dist/Notes.app
velt release --app dist/Notes.app --prev releases/1.0.0/Notes.app \
  --version 1.1.0 --key keys/velt-signing.key --notes "Faster search"
# upload dist/release-1.1.0/* so that manifest.json is at the feed URL
```

Keep a copy of every shipped `.app` — `--prev` needs it to compute the patches. The
directory contains `manifest.json`, its signature `manifest.json.sig`, `files/` and
`patches/`; paths in the manifest are relative, so any static host or CDN works.

### What the updater guarantees

- **Signed** — the manifest is checked against the embedded public key *before* it is parsed;
  unsigned or modified feeds are rejected.
- **Verified** — every reconstructed file is checked against its SHA-256 from the manifest.
- **Small** — unchanged files are cloned locally; changed files come as bsdiff patches when
  that is much smaller than the full file.
- **Atomic** — the new bundle is assembled next to the old one and swapped in one step; the
  old version stays as a backup.
- **Rollback** — a new version is on probation until its first frame renders. If it fails to
  start twice, the backup is restored automatically.

In-app installation currently needs a macOS `.app` bundle. For local testing point the app at
a release directory with `VELT_UPDATE_URL=file:///path/to/release/manifest.json`; the public
key can only be overridden (`VELT_UPDATE_PUBKEY`) in debug builds.
