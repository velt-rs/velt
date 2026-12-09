# FFI and unsafe review (2026-12-09)

Independent read-only review of every `unsafe` block and FFI call (Codex, against main `8d70bad`).
Locked bindings at that time: `objc2` 0.5.3, `objc2-foundation`/`objc2-app-kit`/`objc2-user-notifications`
0.2.2, `block2` 0.5.1, `windows-sys` 0.52.0, `libc` 0.2.191. Fix these together with the objc2 0.6
upgrade (dependency hygiene); tick each item with the commit.

## Findings (most severe first)

- [ ] 1. **Crash/UB** – `crates/velt-shell/src/macos.rs:45`: the handwritten encoding names
  `NSOperatingSystemVersion`, but the runtime reports `{?=qqq}`. objc2's debug signature check panics
  when window measurement reaches the version fallback. Use Foundation's generated type or change the
  encoding tag to `?`.
- [ ] 2. **Crash/UB** – `crates/velt-shell/src/deep_link.rs:169`: `stringValue` is checked for nil, but
  its UTF-8 conversion is not; if the NSString cannot be converted, objc2 0.5.3 builds a slice from the
  nullable `UTF8String` pointer. Copy UTF-16 code units and decode fallibly before posting the URL.
- [ ] 3. **Crash/UB** – `crates/velt-shell/src/notify.rs:329`: both notification completion blocks use
  `eprintln!`; a failed stderr write (broken pipe) panics inside block2's non-unwinding C trampoline and
  aborts the process. Use fallible writes and contain panics inside each block.
- [ ] 4. **Race** – `crates/velt-shell/src/single_instance.rs:241`: an environment-selected shared
  directory passes validation; a pre-existing symlink can redirect the lock open (line 143) and an
  untrusted socket can acknowledge forwarded launch arguments; `chmod` after `bind` leaves a window.
  Require a verified, user-owned private directory before opening either endpoint, open the lock with
  `O_NOFOLLOW` and validate the descriptor.
- [ ] 5. **Race** – `single_instance.rs:213`, `:441`: Unix removes the socket path while accepted
  connections can still be acknowledged; a Windows worker calling `relaunch_app()` cannot destroy the
  UI-owned window yet releases the mutex, so a concurrent launch can be acknowledged by the exiting
  instance and lose its arguments. Stop acknowledging before releasing ownership; destroy the Windows
  window on its creating thread.
- [ ] 6. **Race** – `single_instance.rs:164` (Unix) and `:380` (Windows): a bind or thread-creation
  failure keeps the lock/mutex held by a process that cannot receive launches. Release the claim on setup
  failure and remove partially created endpoints.
- [ ] 7. **Leak** – `notify.rs:310`, `locale.rs:22`, `desktop.rs:491`, `deep_link.rs:288`: worker-thread
  calls create autoreleased temporaries without a pool (locale lookup normally runs on a spawned thread).
  Wrap these Foundation entry points and notification callbacks in autorelease pools.
- [ ] 8. **Robustness** – `single_instance.rs:196`: the single Unix reader only has a per-read timeout; a
  slow peer can monopolize it until later launches time out and open on their own. Enforce an absolute
  per-connection deadline.
- [x] 9. **Robustness** – `crates/velt-update/src/bundle.rs:309`: the rename fallback can leave the
  installed path missing after an interruption, or strand the rollback bundle after a failed final rename.
  Use an atomic exchange where supported and a recoverable, journaled fallback elsewhere.
  — done (`91e599b`, `f4a9b89`): atomic `renamex_np(RENAME_SWAP)` on macOS and
  `renameat2(RENAME_EXCHANGE)` on Linux; only `EINVAL`/`ENOSYS`/`ENOTSUP` fall back. The fallback writes
  a synced journal `<App>.app.velt-swap.json` before its three renames, undoes finished steps on any
  error, and `recover_swap` repairs an interrupted swap at the next swap, in `startup_guard` and before
  the next `Staged::install`. `install` moves the new version to `.velt-old` first and then swaps, so
  the backup needs no extra step. Tests for every failed and every interrupted step.
- [ ] 10. **Robustness** – `macos.rs:525`: public `os::haptic()` can call AppKit's drawing-synchronized
  performer from a worker. Require a `MainThreadMarker` or dispatch to the UI thread.
- [ ] 11. **Robustness** – `crates/velt-shell/src/os.rs:141`: `ShellExecuteW` runs on a fresh worker
  without COM initialization and discards failures. Initialize STA COM (balanced), reject embedded NULs,
  report return values `<= 32`.
- [ ] 12. **Robustness** – `crates/velt-cli/src/dev.rs:389`, `:411`: signal-handler registration failures
  are ignored. Use `sigaction` and check both results.

## Checked and found fine

`macos.rs` (thread-guarded raw handles, view/panel/menu ownership), `single_instance.rs` (`flock`
release, `confstr` bounds, mutex null checks, `GetLastError` timing, `WM_COPYDATA` borrow scope),
`deep_link.rs` (descriptor nil checks, handler lifetime, `LSRegisterURL` ABI), `notify.rs` (weak delegate
lifetime, block captures), `desktop.rs` (registry handles, buffer lengths), `perf.rs` (rusage, clocks,
timebase), `dialogs.rs` (main-thread checks, retained panels), `locale.rs` (Windows buffer and
terminator), `os.rs` (UTF-16 buffer lifetimes), `a11y.rs` (AccessKit view retention),
`velt-update/src/bundle.rs` and `lib.rs` (C string and pointer lifetimes), `velt-cli/src/dev.rs` (handler
only stores to an atomic), `velt-ui/tests/idle_frames.rs` (allocator forwarding).
