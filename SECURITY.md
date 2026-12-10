# Security Policy

## Supported versions

Velt is young and below 1.0. Security fixes land on the latest release line only; please update to
the newest patch release before reporting.

| Version | Supported |
|---|---|
| 0.1.x | yes |
| older | no |

All crates in this repository (`velt`, `velt-cli`, `velt-update`, …) share one version number.

## Reporting a vulnerability

Please **do not open a public issue** for security problems. Report them privately through GitHub:
open the repository's **Security** tab and click **"Report a vulnerability"**
(<https://github.com/velt-rs/velt/security/advisories/new>).

Helpful to include: the affected crate and version, your OS, what an attacker can achieve, and a
minimal reproduction or proof of concept. You can expect an acknowledgement within a few days. We
will work on a fix with you in the private advisory, agree on a disclosure date, and credit you in
the advisory and the changelog unless you prefer to stay anonymous.

## Security model

What Velt does to protect apps built with it and the people running them:

### Signed updates (`velt-update`, feature `updater`)

- The update manifest (`manifest.json`) is signed with **Ed25519** (`manifest.json.sig`). The
  32-byte public key is built into the app (`velt bundle --update-key`, or the `Info.plist` on
  macOS). The signature is checked over the exact downloaded bytes, strictly (no malleable
  signatures), **before** the manifest is parsed. Unsigned or modified manifests are rejected.
- A manifest must name the app's own ID; manifests for another app are rejected.
- **Downgrade protection:** only strictly newer versions are offered or installed. Older versions
  are refused unless the app explicitly sets `Config::allow_downgrade`.
- Every file of the new version – whether downloaded whole or rebuilt from a bsdiff patch – is
  checked against its **SHA-256** in the signed manifest before the new bundle is used. On macOS
  the new bundle is also checked with `codesign --verify --deep --strict` by default.
- The new bundle is built next to the installed one and swapped in atomically; the previous version
  stays as a backup.
- **Automatic rollback:** a new version is on probation until the app reports itself healthy
  (`mark_healthy`, usually via `App::on_healthy`). If it starts twice without doing so, the backup
  is swapped back.
- Installing updates is implemented for macOS `.app` bundles. On Windows and Linux the updater only
  checks for (signed) updates; installation happens through the regular installer or package.

Keep the signing key (`velt keygen`) out of the repository and out of CI logs. Anyone holding it
can publish updates your app will accept.

### Devtools (`velt devtools`, `velt mcp`)

- Off by default. The endpoint only starts with `VELT_DEVTOOLS=1`, under `velt dev` in debug
  builds, or in the headless server (which in release builds also requires `VELT_DEVTOOLS=1`).
  `VELT_DEVTOOLS=0` forces it off. When off, there is no thread, socket or file.
- **Local only:** a Unix domain socket in a private per-user directory (directory `0700`, socket
  `0600`); on Windows a `127.0.0.1` TCP port chosen at random. Nothing listens on the network.
- Every request must carry a **128-bit random token** from a discovery file readable only by the
  current user (`0600`; on Windows in `%LOCALAPPDATA%`). Tokens are compared in constant time.
- Password fields stay masked in tree dumps and screenshots, and typed text is never echoed back.

### Secrets (feature `secrets`)

`velt::secrets` stores API keys, tokens and passwords in the **OS keychain** – Keychain on macOS,
Credential Manager on Windows, Secret Service (GNOME Keyring / KWallet) on Linux – never in
plain-text files.

## Known limits

We'd rather state these plainly:

- **CLI installer: integrity, not authenticity.** `install.sh` / `install.ps1` (and
  `velt self-update`, which runs them) download the prebuilt `velt` binary and verify its SHA-256
  against `SHA256SUMS` from the **same GitHub release**. This catches corrupted or truncated
  downloads, but someone able to replace release assets could replace the checksums too. The
  binaries are not separately signed. If that matters to you, build from source
  (`cargo install velt-cli --locked`, or `install.sh --from-source` from a checkout).
- **Plugins are third-party code.** `velt add <name>` installs the crate `velt-<name>` from
  crates.io. Like any Cargo dependency it can run a build script (`build.rs`) and procedural macros
  on your machine at build time, and its code ships inside your app. The `velt-plugin` keyword only
  makes a crate discoverable; it is not a review or endorsement. Check who publishes a plugin
  before adding it.
- **Devtools grant full control of the UI.** Anything that can read the discovery file as your
  user can click, type and take screenshots in the running app. Don't set `VELT_DEVTOOLS=1` for
  apps you ship to end users.
- **Update transport.** The updater also accepts `http://` and `file://` manifest URLs (useful for
  testing). Signatures and checksums still protect integrity, but use `https://` in production so
  that update checks aren't observable or blockable in transit.
