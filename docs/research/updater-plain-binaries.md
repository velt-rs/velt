# In-place updates on Windows and Linux (design note)

> **Update (after 0.2):** Windows now updates through the installer instead of the per-file swap
> proposed below — `installers` in the one signed manifest, `velt release --windows-installer`,
> `velt_update::StagedInstaller` (see the guide, *Delta updates*). The portable `.zip` and Linux
> still only report. The rest of this note stays as the plan for those cases.

Status: **not in 0.2.** `velt-update` installs only into macOS `.app` bundles. On Windows and Linux
the updater checks the signed feed and reports `UpdateStatus::Available`; `Updater::download` and
`install_update()` fail early with a message that says installation is macOS-only. This note
describes what supporting plain binaries would take, so that the next round starts from a plan
rather than from scratch. Worklist item #53 (`api-merkliste.md`).

## Why it is not in 0.2

- **The install model is a bundle.** `download` clones unchanged files of the installed `.app`,
  rebuilds changed ones from bsdiff patches into `<App>.app.velt-new`, and `Staged::install` swaps
  the two directories in one step (`renamex_np(RENAME_SWAP)`), keeping the old one as backup.
  `startup_guard` / `mark_healthy` roll back when the new version fails to start twice. Several
  hundred security-relevant lines (`bundle.rs`, `health.rs`, the install half of `lib.rs`), all
  written against one directory with one owner.
- **Windows cannot do that swap.** A running `.exe` cannot be overwritten or deleted, only
  renamed on the same volume. Its folder usually cannot be renamed either while the app runs (the
  process' current directory and loaded DLLs keep handles open). So Windows needs a per-file swap
  with a journal, not a directory swap.
- **Linux has three install kinds with different owners.** The `.deb` puts files under `/usr`,
  owned by dpkg: replacing them in place needs root and leaves dpkg's database wrong. An AppImage
  is one file (`$APPIMAGE`). The `.tar.gz` installs into `~/.local/lib/<app-id>/`, writable by the
  user. Each needs its own strategy, and the package case should not be updated in place at all.
- **The feed has no platform.** `velt release` scans a `.app`; the manifest lists bundle files
  and patches against the previous bundle. A Windows or Linux install needs a manifest for its own
  files (and its own patches), and a client must never apply another platform's manifest.
- **It could not be tested here.** No Windows machine and no Windows CI run without pushing.
  A self-replacing updater that has never run on the target system is worse than none.

What 0.2 does instead: the same signed manifest (from the macOS release) tells Windows and Linux
builds with the same app id that there is a new version and shows its notes; users install the
new `-setup.exe`, `.deb` or archive from `velt bundle`.

## Proposed design

### Feed and release tool

- Manifest gets a `platform` field: `macos-aarch64`, `macos-x86_64`, `windows-x86_64`,
  `windows-aarch64`, `linux-x86_64`, `linux-aarch64` (plus the install kind where it matters,
  e.g. `linux-x86_64-appimage`). `check_manifest_for_us` rejects a mismatch for installing; a
  missing field means "macOS bundle" (today's manifests).
- One manifest per platform next to each other: `manifest-<platform>.json` + `.sig`, and the
  plain `manifest.json` stays the macOS one for compatibility. The app derives its file name from
  its compile target and install kind; `Config` gets the base URL instead of a full file URL (or
  both, for old configs).
- `velt release --dir <program folder>` (Windows portable/installer layout, Linux tarball layout)
  and `velt release --file <AppImage>` next to `--app`; `--prev` works the same. The scanner
  (`scan_bundle`) is already directory based; a single file is a tree with one entry.

### Install target detection (`Config::install_target()` instead of `Config::bundle()`)

| Situation | Target | Strategy |
|---|---|---|
| macOS `.app` | bundle | today's directory swap |
| Windows, program folder writable (per-user installer in `%LOCALAPPDATA%\Programs`, portable `.zip`) | folder | per-file swap with journal (below) |
| Windows, folder not writable (all-users install in `Program Files`) | — | check only; later: download the new installer and run it elevated |
| Linux, `$APPIMAGE` set | file | single-file replace |
| Linux, binary under `~/.local/lib/<app-id>/` or another user-writable folder | folder | directory exchange (below) |
| Linux, binary under `/usr` or `/opt` (package) | — | check only; point to the package |

### Windows: per-file swap with journal

1. Stage every changed file as `<name>.velt-new` in the program folder (same volume, so the later
   moves are renames), verify SHA-256, `FlushFileBuffers`.
2. Write a journal `.velt-update.json` (list of `(file, new, old)` renames, target version), flush.
3. For each file: rename `<name>` → `<name>.velt-old` (allowed for the running `.exe`), then
   `MoveFileExW(<name>.velt-new, <name>, MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH)`.
4. Mark the journal complete; `relaunch_app()` starts the new `.exe` and exits.
5. On the next start `startup_guard` finishes or reverts an incomplete journal, deletes
   `*.velt-old` once the new version called `mark_healthy` (files still locked: retry next start,
   or `MOVEFILE_DELAY_UNTIL_REBOOT`), and rolls back from `*.velt-old` after two failed starts —
   the same health logic as on macOS, generalized from "backup bundle" to "journal".
6. Installer installs: update `DisplayVersion` under
   `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\<AppId>_is1`, so Settings → Apps shows
   the new version.
7. Signed apps: the new `.exe` is a new file for SmartScreen; `velt release` should warn when the
   new `.exe` is unsigned but the old one was signed.

### Linux

- **AppImage:** reconstruct the new file (patch or full download) as `$APPIMAGE.velt-new`,
  `fsync`, `chmod +x`, hard-link the old file to `$APPIMAGE.velt-old`, then `rename()` over
  `$APPIMAGE` — atomic, and the running process keeps the old inode. Rollback renames back.
- **Folder install:** stage `<folder>.velt-new` like the macOS bundle, then
  `renameat2(RENAME_EXCHANGE)` (Linux 3.15+, ext4/btrfs/xfs/tmpfs) — the same one-step swap as
  `renamex_np(RENAME_SWAP)`; fall back to two renames with a journal where the filesystem does not
  support it. Afterwards refresh the `.desktop` `Exec` line only if the path changed (it does not).
- **Packages:** check only. A later option is an APT repository feed in the manifest.

### App side (`velt-shell`)

- `relaunch_app()` on Windows/Linux: spawn the new binary with the original arguments after
  `desktop::exiting()` released the single-instance lock (already done for macOS), then exit.
- `UpdateStatus` stays as it is; `install_update()` simply starts working on the new targets.
  `auto_download_updates(true)` works wherever `install_target()` is `Some`.

## Test plan

- Unit tests per strategy in temp folders, including an interrupted swap at every step (journal
  replay forward and backward). Windows-only code under `cfg(windows)`, run on the Windows CI
  runner.
- CI integration test per runner: build v1 and v2 of a tiny app, `velt release` into a `file://`
  feed, start v1 with a test hook that installs and relaunches, assert v2 runs and `.velt-old`
  files disappear after `mark_healthy`; a v2 that panics before the first frame must roll back.
- Manual before release: Windows 11 per-user installer and portable `.zip` (x64 and ARM64),
  AppImage on Ubuntu and Fedora, tarball install in `~/.local`, all with Defender/SmartScreen on.

## Open questions

- Per-machine installs (Program Files, `/usr`): elevate and run the new installer/package
  silently, or stay check-only?
- Should the feed carry a download URL per platform, so check-only clients can link to the right
  file? (Today the app has to know its download page.)
- Memory: `qbsdiff` needs roughly twice the file size; fine for 10–30 MB binaries, but measure on
  ARM64 laptops.
