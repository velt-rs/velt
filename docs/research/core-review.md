# Concurrency and state review (2026-12-09)

Independent read-only review (Codex, against main `e37239d`) of the signal arena, wake bridge,
`use_resource`/`use_memo`, timers, the windowed and headless event loops and the test harness.
Line numbers refer to that commit; the multi-window work moves code in `velt-shell/src/lib.rs`.
No lost wakeup on the ordinary check-to-park path and no double delivery of sent tickets were found;
signal handles are `!Send` and slots retire before generation wrap.

## Findings (most severe first)

- [x] 1. **Bug – timers can stall behind a redraw** (`crates/velt-shell/src/lib.rs:1297`, `about_to_wait`):
  indefinite `Wait` is chosen whenever a frame is needed, even with a timer pending; a hidden/occluded
  window that receives no `RedrawRequested` misses timer deadlines. Same when a deadline passes after
  `run_pending` but before the scheduling decision. Keep timer deadlines armed independently of redraw
  requests and re-pump if one is already due.
  **Done** in `a9bb960` (merged with `4583263`): `plan_wait` keeps timer and devtools deadlines armed while a window
  wants to draw, and timers due after `run_pending` run at once (test `window_loop_keeps_timer_deadline_while_a_redraw_is_pending`).
- [x] 2. **Bug – fallback fonts can wait forever** (`lib.rs:864`): the worker sends the font database on a
  channel, but `about_to_wait` may already have polled and gone to sleep. Wake the event loop after the
  send; drop the receiver on disconnect.
  **Done** in `a9bb960` (merged with `4583263`): the loader sends `UserEvent::Fonts` after the result, `take_loaded`
  drops a disconnected channel (tests `background_load_wakes_after_the_result_is_ready`, `background_load_drops_the_channel_when_the_worker_is_gone`).
- [x] 3. **Race – `refetch()` can accept a superseded result** (`crates/velt-ui/src/resource.rs:212`):
  `refetch` bumps `wanted`, but delivery before the next build compares against `started`; an old success
  in that gap becomes the new request's `Loading(Some(old))` and can persist after the new request fails.
  Compare the ticket with the current `wanted` at delivery.
  **Done** in `afb3487`: delivery compares with the current `wanted` (test `crates/velt-ui/tests/resource.rs`).
- [x] 4. **Bug – a failed rebuild can invalidate the retained tree** (`crates/velt-ui/src/component.rs:344`,
  `crates/velt-ui/src/ui.rs:504`): two builds that panic before a mounted hook can dispose its signal
  while the last good tree still holds handlers reading it. Sweep hooks against the last committed build
  and defer disposal until a replacement tree commits.
  **Done** in `28e6b78`: hooks are swept against the last committed build; a failed view rolls back the slots it
  replaced and frees the ones it created; a `memo` cache miss builds a new cell instead of mutating the painted one
  (tests in `crates/velt-ui/tests/lifecycle.rs`).
- [x] 5. **Bug – an unwinding signal update leaves memos stale** (`crates/velt-core/src/signal.rs:471`,
  `:495`): if the `update` closure mutates and then panics, the UI catches the panic but the version bump
  and dirty mark are skipped. Use an unwind guard armed after the mutable borrow; in `set`, drop the old
  value after releasing the borrow so its destructor may read the signal.
  **Done** in `a1fc0d4`: a guard armed after the borrow bumps the version and marks dirty even on unwind; `set` drops the old value after the borrow (two regression tests in `signal.rs`).
- [x] 6. **Race – concurrent preference edits lose updates** (`crates/velt-shell/src/cloud.rs:133`): two
  `pref_set_str` calls can read the same JSON snapshot and each replace it. Lock the whole
  read-modify-write per preference file (inter-process lock if processes share it).
  **Done** in `74e0e76`: new `cloud::prefs_update` holds an in-process mutex plus a `.prefs.json.lock` file lock (other instances of the app share the file) from read to write; `pref_set_str` uses it, `prefs_save` locks too.
- [x] 7. **Leak – dropped tickets leave continuations queued** (`crates/velt-core/src/wake.rs:66`):
  `Deliver::drop` posts a cancellation without waking the consumer, so captures stay alive until unrelated
  activity. Notify on cancellation without setting the rebuild bit; drain mail on notify-only wakes in
  headless mode too.
  **Done** in `b4d07b6`: a cancellation notifies without the rebuild bit; `park_until` drops expired continuations on wake, so the headless loop needs no change (test `dropped_ticket_wakes_the_sleeping_ui_thread_and_frees_the_continuation`).
- [x] 8. **Leak – unmounted state can survive indefinitely** (`component.rs:350`, `ui.rs:129`): cleanup
  needs another rebuild after removal; if the app goes idle the removed hook stays live and a late timer
  can still mutate it. Sweep after the removal build; offer cancellable component-owned timers.
  **Done** in `398a612`: `Ui::frame` sweeps right after a committed build (after layout and portals, whose virtual
  rows take their hooks there; while a mouse button is held, after its release); new `use_timer()`/`Timer` dies with
  its component (tests in `crates/velt-ui/tests/lifecycle.rs`).
- [x] 9. **Robustness – signal destructors can panic at thread exit** (`signal.rs:393`, `:423`): a value
  whose `Drop` calls another signal's `dispose`/`try_get` can touch `ARENA` during TLS teardown. Use
  `LocalKey::try_with` on fallible and cleanup paths; same for the wake TLS cleanup.
  **Done** in `1eea8b8`: every arena and wake path that can run during TLS teardown uses `try_with` (reads give `None`, writes and `dispose` do nothing, `deferred` drops the continuation); tests run in a child process.
- [x] 10. **Bug – a scroll gesture can stay active** (`ui.rs:1159`, `crates/velt-ui/src/state.rs:231`):
  moving the pointer off an overscrolled container before the gesture end routes the end event elsewhere,
  leaving `gesture` true (no snap-back, scrollbar never hides). Latch the gesture target through end/cancel.
  **Done** in `3bd8738`: the latch keeps id, axis and list kind and gets `Moved`/`Ended` without pointer or region; a
  motionless `Started` latches provisionally; `Ui::end_scroll_gesture` on focus loss (tests `precise_scroll_*` in `ui.rs`).
- [x] 11. **Perf – headless can spin during a live command** (`crates/velt-shell/src/headless.rs:449`): with
  a pending command and an overdue frame, `serve` skips drawing and repeatedly parks against the expired
  frame deadline. Service the due frame or exclude its deadline while the command owns frame pacing.
  **Done** in `19dcc7b`: `serve_step` ignores the idle-frame deadline while a command runs and keeps timer deadlines;
  `run_pending` runs every round (test `pending_command_takes_precedence_over_idle_paint_but_keeps_timers`).
- [x] 12. **Bug – the harness can hide wake and timing failures** (`crates/velt-shell/src/test_support.rs:66`,
  `crates/velt-testing/src/app.rs:575`, `ui.rs:433`): the global wake counter lets another test trigger this
  harness's rebuild and bypasses the production wake routing; `try_wait_until` advances virtual time through
  uncounted `fresh()` frames even past its frame budget. Route wakes to the owning harness, account for
  every virtual advance, and let `run_pending` use `clock::now()` like `frame`.
  **Done** in `9aea175`: no global counter; `spawn_bg` carries the starting thread's waker and a `TestApp` routes
  `wake_ui()` to its own thread; `try_wait_until` renders at most `frames` frames, queries in the condition render
  none, later wakes keep the clock; `run_pending` uses `clock::now()` (tests in `crates/velt-testing/tests/harness.rs`,
  `wake.rs`, `ui.rs`).

## Checked and found fine

`crates/velt-core/src/clock.rs` (thread-local clock), `crates/velt-core/src/lib.rs` (module layout and
re-exports); ordinary check-to-park wake path; ticket delivery.

## Follow-ups

- [x] **Cancelling overtaken `use_resource` work** (related to 3): an overtaken run (new key, `refetch()`, unmount)
  kept its thread busy to the end. **Done** in `decdc45`: `resource_cancelled()` (prelude) lets `work` poll and stop early.
- [ ] **Scroll latch without an end event** (related to 10): the latch only applies to precise
  (pixel-delta) gestures, which come from macOS and Wayland. Both normally send an end phase, and
  focus loss ends the gesture (`Ui::end_scroll_gesture`). A Wayland source that never sends
  `axis_stop` (the protocol only guarantees it for finger sources) could keep later precise scrolls
  on the old region until the next `Started`. A timeout would cost macOS a spring-back while a
  finger rests mid-gesture, so none was added. Revisit with real Wayland hardware.
