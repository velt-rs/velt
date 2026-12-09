# Velt vs. Tauri 2, Electron, egui, Iced, Slint: one app, one machine, documented method

The same small app is built in every framework and measured with the same tools on the same
machine. Everything here can be re-run with `scripts/compare.sh` (timing) and `tools/build.sh <fw>`
(sizes, build times, dependency counts).

**Read the caveats at the bottom before quoting any number.** The measurement session ran on a
heavily loaded machine (load average 15-100, other builds running); sizes and dependency counts are
final, timing numbers are indicative and must be re-run on a quiet machine
(`scripts/compare.sh --fresh`).

## The app

Window 960x640, title "Compare": a 220 px sidebar list with 50 items (scrollable), a 52 px header
("Compare App", counter on the right), a text input and an "Increment" button above a grid of 24
cards (4 columns, title + two lines of text, scrollable). The button increments the counter shown in
the header. Idiomatic code per framework, default widgets/themes, no tuning.

| Folder | Stack | Notes |
|---|---|---|
| `velt/` | Velt (path dependency `../../../crates/velt`) | `card()`, `input()`, `button_primary()`, `grid(4)` |
| `egui/` | eframe/egui 0.38 | default wgpu/glow backend of eframe |
| `iced/` | Iced 0.14 | default renderer (wgpu) |
| `slint/` | Slint 1.19 | `.slint` DSL, default backend (winit) + default renderer |
| `tauri/` | Tauri 2.13, system WKWebView | plain HTML/CSS/JS in `dist/index.html`, no bundler, no framework |
| `electron/` | Electron 45 | the **same** `index.html` (byte-identical to the Tauri one), 12-line `main.js` |

Every Rust project has its own empty `[workspace]` table (does not attach to the repo workspace) and a
committed `Cargo.lock`. Versions are in `results/RESULTS.md`. Two eframe/Slint dependencies
(`parlance`) had to be pinned one patch down (`cargo update parlance --precise 0.1.1`) because the
newest patch needs rustc 1.96 and the machine has 1.95.

**GPUI: skipped.** `gpui-kit`/`gpui-component` 0.13 (the only maintained crates.io route with a text
input; core GPUI has none) fails to compile on rustc 1.95 (`DropGuard` is unstable, needs 1.96).
Installing a second toolchain or the Metal toolchain (`xcodebuild -downloadComponent`) was out of
scope for this run. Add it when the machine has rustc >= 1.96.

## Release settings ("recommended production settings")

| Framework | Profile / command |
|---|---|
| Velt | repo profile: `lto = "thin"`, `codegen-units = 4`, `strip = true`, `panic = "unwind"` (Velt needs unwind to survive panics in handlers). Bundle: `velt bundle` |
| egui, Iced, Slint | **the same profile as Velt** (they publish no stronger recommendation; this keeps the Rust compile settings identical) |
| Tauri | the profile from Tauri's "App Size" guide: `lto = true`, `codegen-units = 1`, `opt-level = "s"`, `panic = "abort"`, `strip = true`; bundle: `tauri build --bundles app` |
| Electron | `@electron/packager --platform=darwin --arch=arm64 --asar` (no code signing beyond ad-hoc) |

So Tauri's executable is size-optimized (`opt-level s`, abort-on-panic) while the others are
speed-oriented with unwind. That favours Tauri in the size column and costs it nothing in the others.
A Velt build with Tauri's size profile was *not* measured (it would shrink Velt too; do not compare
Tauri's size profile against Velt's default).

## Method

All timing tools are in `tools/` (Swift helper + stdlib Python, no dependencies):

* **Start time** (`winwatch`): spawns the binary directly (the executable inside the `.app` for Tauri
  and Electron), polls `CGWindowListCopyWindowInfo` every ~2 ms and reports the time until an on-screen
  window of at least 800x500 px owned by the process tree appears. One method for all frameworks.
  Runs are *interleaved* (Velt, egui, Iced, Slint, Tauri, Electron, Velt, ...), 1 discarded warm-up
  round (flagged as "first launch of the session"), then 20 rounds; 1 s pause between launches. The
  load average (1 min) is stored with every sample (`results/launch.jsonl`).
* **Memory** (`measure.py idle`): at 5 s and at 60 s after the window appeared, sum over the *process
  tree*: RSS from `ps`, and `footprint` (macOS physical footprint, the number Activity Monitor calls
  "Memory"; it does not double-count shared pages). Electron: main + GPU + renderer + network helper
  (children). Tauri: the app plus WebKit's `com.apple.WebKit.{WebContent,GPU,Networking}` XPC services.
  Those are launched by launchd, not by the app, so they are attributed as "WebKit XPC processes that
  appeared after the launch" (see caveats).
* **Idle CPU**: CPU seconds (`ps time`) of the whole tree between 5 s and 35 s after the window
  appeared, divided by wall time. Resolution about 0.03 %.
* **Build time** (`tools/build.sh`): `/usr/bin/time -l`, wall and user+sys CPU, clean (`rm -rf
  target`) and incremental (one string literal changed in the source: `src/main.rs`, `app.slint`,
  `index.html`). CPU time is the more reliable column on a shared machine.
* **Dependencies**: `cargo tree --prefix none -e normal,build --target aarch64-apple-darwin`, unique
  crates minus the app itself (Velt's own 6 crates are included in its 136). npm: entries in
  `package-lock.json`.
* **Sizes**: raw executable, `.app` bundle (sum of file sizes), zip (`ditto -c -k --keepParent` for apps,
  `zip -9` for executables).
* CPU while scrolling/typing: `tools/scrollsim` posts scroll-wheel events, but macOS ignores them
  unless the terminal has Accessibility permission, which it did not have. Not measured.

## Results

Machine: MacBook Air M1 (8 cores, 16 GB), macOS 27.3, rustc 1.95.0, node 25.9.0, npm 11.12.1.
Velt at git revision `046f409` (exported with `git archive`, because the working tree was mid-merge
while measuring). `results/RESULTS.md` is the always-current generated version of these tables.

### Size and dependencies (final)

| Framework | Raw exe (MB) | Exe zipped (MB) | .app (MB) | .app zipped (MB) | Dependencies |
|---|---:|---:|---:|---:|---|
| Velt | 8.5 | 3.7 | 8.5 | 3.7 | 136 crates |
| egui (eframe) | 11.3 | 4.9 | - | - | 179 crates |
| Iced | 8.1 | 3.3 | - | - | 152 crates |
| Slint | 13.3 | 6.7 | - | - | 262 crates |
| Tauri 2 | 3.2 | 1.4 | 3.2 | 1.4 | 215 crates (+ 12 npm entries for the CLI, build time only) |
| Electron | 0.03 (stub) | - | 263.5 | 119.2 | 0 runtime npm; 52 npm packages for electron + packager |

(The Velt `.app` contains an 8.46 MB executable built by `velt bundle` plus icon and plist; the plain
`cargo build` executable is 8.51 MB.)

### Time to window on screen (ms, 20 interleaved warm runs, loaded machine)

| Framework | median | min | p90 | max | first launch of session | median load1 |
|---|---:|---:|---:|---:|---:|---:|
| Velt | **291** | 146 | 425 | 894 | 447 | 33 |
| egui | **316** | 174 | 654 | 812 | 287 | 33 |
| Iced | **316** | 164 | 440 | 1285 | 252 | 34 |
| Slint | **633** | 353 | 791 | 922 | 944 | 35 |
| Tauri 2 | **400** | 221 | 522 | 545 | 487 | 34 |
| Electron | **463** | 291 | 610 | 744 | 527 | 33 |

### Memory and idle CPU (3 runs each, whole process tree)

| Framework | processes | RSS @5 s (MB) | RSS @60 s (MB) | footprint @60 s (MB) | idle CPU % |
|---|---:|---:|---:|---:|---:|
| Velt | 1 | 94 (87-94) | 86 | 53 (50-53) | 0.03 |
| egui | 1 | 107 (103-107) | 91 | 58 (36-59) | 0.00 |
| Iced | 1 | 91 (87-91) | 82 | 46 (44-46) | 0.00 |
| Slint | 1 | 98 (94-99) | 81 | 81 (79-82) | 0.03 |
| Tauri 2 | 4 | 161 (157-162) | 68 | 83 (82-83) | 0.10 |
| Electron | 4 | 328 (324-351) | 317 | 104 (103-110) | 0.03 |

Ranges are min-max over the 3 runs. (One Velt run measured 0.47 % idle CPU at load 15 while the
other two measured 0.03 % and 0.00 %; the median is shown, the sample is in `results/idle.jsonl`.)

### Build time (loaded machine, load1 25-150: indicative only)

| Framework | Clean wall (s) | Clean CPU (s) | Incremental wall (s) | Incremental CPU (s) |
|---|---:|---:|---:|---:|
| Velt | 140 | 454 | 48 | 180 |
| egui | 169 | 627 | 50 | 201 |
| Iced | 122 | 477 | 40 | 208 |
| Slint | 160 | 774 | 49 | 200 |
| Tauri 2 | 118 | 370 | 51 | 49 |
| Electron | 6 (packaging) | 4 | 3 | 3 |

Tauri's incremental CPU time is low because its release profile uses `codegen-units = 1` (single
thread; the wall time is the same as the multi-threaded builds). npm install was ~1 s with a warm
cache and is excluded.

## Caveats (important)

1. **Load.** Other agents were compiling during all measurements (load average 15-150 on 8 cores).
   Absolute start times are inflated, and differences below ~100 ms between Velt, egui and Iced are
   inside the noise (their ranges overlap almost completely). Build wall times are dominated by the
   load; compare the CPU columns.
2. **"Window on screen" is not "first frame".** Velt shows its window only after rendering the first
   frame (its own trace: window visible about 177 ms after launch, first frame included). Tauri and
   Electron (and probably the other toolkits) show an empty window first and paint later, so their
   numbers are a *lower bound* of time-to-content. The comparison is therefore conservative for Velt,
   but it is not a time-to-first-meaningful-paint measurement. Pixel content could not be checked
   (no Screen Recording permission).
3. **Cold start.** The binaries had been launched a few times before the session, so "first launch
   of the session" is not a true cold start (no Gatekeeper/XProtect first-run scan). A cold-start
   number needs a freshly built binary and is not reported.
4. **Memory attribution on macOS.** RSS counts shared system frameworks (Metal, WebKit) per process
   and therefore overstates every framework; `footprint` is the better comparison. WebKit's helper
   processes of Tauri are launchd children, so they were attributed by "appeared after launch": other
   WebKit users starting a web view during the 60 s window would be counted (not observed).
5. **One scenario, one OS.** 50 + 24 simple widgets, macOS arm64 only, default themes, idle app. No
   statement about Windows/Linux, large lists, text-heavy UIs, animations or sustained load.
   Scrolling/typing CPU and frame times were not measured.
6. **Not identical pixels.** Each framework renders its own default look and font; layout (card
   widths, spacing) is equivalent but not pixel-identical.
7. **Electron is unsigned/unpacked-in-asar default packaging.** No electron-builder, no ASAR
   integrity, no V8 snapshot, no Chromium flag tuning. Tauri uses the system WebView, so its numbers
   depend on the macOS version (WKWebView ships with the OS and is not counted in its size).
8. **Dependency counts** are not comparable one-to-one (npm vs crates, Tauri's 215 crates include
   its platform glue and the WebView bindings; Electron's 0 runtime npm dependencies exclude
   Chromium itself).
9. Dependency versions are those of the day (Cargo.lock/package-lock.json committed); `parlance` was
   pinned for rustc 1.95.

## Re-running

```sh
scripts/compare.sh --fresh                      # timing only, on a quiet machine (~30 min)
scripts/compare.sh --fresh --build velt --build egui --build iced --build slint --build tauri --build electron
                                                # rebuild everything (one at a time, deletes target/ and node_modules/ after each)
```

Artifacts live in `.artifacts/` (git-ignored), samples in `results/*.jsonl`, the generated tables in
`results/RESULTS.md`. `tools/build.sh` refuses to run with less than 8 GB free disk. Set
`VELT_SNAPSHOT=<git rev>` to pin the Velt revision (default for `--build velt`: HEAD).
