# State and data

> Signals hold state; derived values are computed in the view (cached with `use_memo` when expensive); data is loaded in the background with `use_resource`; side effects belong in handlers, timers and threads that report back. Plus persistence, secrets, files and the clipboard.

## `Signal<T>` reference

```rust
use velt::prelude::*;

let count = Signal::new(0);
count.set(1);                          // replace
count.update(|n| *n += 1);             // modify in place
count.set_if_changed(2);               // no rebuild: the value is already 2
assert_eq!(count.get(), 2);            // read a clone (T: Clone)
let doubled = count.with(|n| n * 2);   // read by reference, no clone
assert_eq!(doubled, 4);
assert_eq!(count.try_get(), Some(2));  // `None` once the signal is disposed (`try_with` likewise)
assert_eq!(count.to_string(), "2");    // Display if T: Display

let open = Signal::new(false);
open.toggle();                         // Signal<bool>
assert!(open.get());
```

Ready-made handlers (no closure needed): `button("Close").on_click(open.set_to(false))`,
`open.toggler()`, `count.inc()`, `count.dec()`, `count.add(10)` (integer types),
`items.updater(|v: &mut Vec<String>| v.clear())`.

Signals are `Copy` (8 bytes), live on the UI thread and are never dropped automatically:
create app state once in `main()` (or in a `thread_local!`), component state with `use_state`.
Don't call `Signal::new` in the view: every rebuild would create a fresh signal that starts
from its initial value again (debug builds log a warning with the call site). A signal you
created for a piece of data (say, one per list item) is freed with `signal.dispose()` when the
data goes away ([Recipes](crate::guide::recipes), todo list). `velt::core::signal_count()`
returns the number of live signals — handy in tests to catch leaks.

Do not read a signal inside its own `update` closure — the value is mutably borrowed and the
read panics. Read first, then write:

```rust
use velt::prelude::*;

let a = Signal::new(vec![1, 2, 3]);
let b = Signal::new(0);
let total: i32 = a.with(|v| v.iter().sum()); // read …
b.set(total);                                 // … then write another signal
a.update(|v| v.push(4));                      // only touch `v` inside update
assert_eq!(b.get(), 6);
```

### Disposed signals

A component's `use_state` signals are disposed by the first successful rebuild that no longer
calls the component (while a mouse button is held down, right after it is released, so drag
handlers of the old tree can still read them). If the view panics during a rebuild, the last
successful tree stays on screen and keeps its state. `dispose()` frees a manually created
signal. A handle that is still around afterwards is *stale*:

- `set` and `update` do nothing (debug builds log it once),
- `get` and `with` panic with a message that names the cause and the fix,
- `try_get()` and `try_with(..)` return `None` — use them wherever a handle may outlive its state.

The freed slot is reused for the next signal, but an old handle never reaches it: every handle
carries a generation that has to match.

```rust,should_panic
use velt::prelude::*;

let draft = Signal::new(String::from("Hello"));
draft.dispose();
draft.set("ignored".into());       // no-op: the signal is gone
assert_eq!(draft.try_get(), None); // the safe way to read a handle that may be stale
let _ = draft.get();               // panics: read after `dispose`
```

## Structuring app state

Group related state in a `Copy` struct of signals and pass it around:

```rust
use velt::prelude::*;

#[derive(Clone, Copy)]
struct AppState {
    user: Signal<String>,
    unread: Signal<u32>,
    sidebar_open: Signal<bool>,
}

impl AppState {
    fn new() -> Self {
        Self { user: Signal::new("Ada".into()), unread: Signal::new(3), sidebar_open: Signal::new(true) }
    }
    fn mark_all_read(&self) {
        self.unread.set(0);
    }
}

fn header(s: AppState) -> Element {
    row()
        .gap(8.0)
        .child(text(s.user))
        .child(badge_secondary(&format!("{} unread", s.unread.get())))
        .child(button("Mark all read").on_click(move |_| s.mark_all_read()))
}

let state = AppState::new();
let ui = header(state);
# let _ = ui;
```

`Signal<Vec<T>>` for collections is fine: `update` mutates in place, and lists are rebuilt
anyway. Use finer-grained signals only when a `memo` should skip work.

## Derived values

There are no computed signals. A derived value is a plain expression in the view; it is
recomputed on every rebuild, which is cheap for normal amounts of data:

```rust
use velt::prelude::*;

let items = Signal::new(vec![("Coffee", 3.5_f64), ("Cake", 4.2)]);
let total = items.with(|v| v.iter().map(|(_, price)| price).sum::<f64>());
let summary = text(format!("{} items, {} €", items.with(|v| v.len()), format_number(total, 2)));
# let _ = summary;
```

When a derivation is expensive — filtering, sorting or aggregating thousands of rows — cache it
with `use_memo(deps, || ..)`. The closure runs again only when a signal read inside it or the
`deps` value changed; otherwise you get a clone of the cached result:

```rust
use velt::prelude::*;

#[derive(Clone)]
struct Order {
    customer: String,
    total: f64,
}

#[track_caller]
fn top_customers(orders: Signal<Vec<Order>>, limit: usize) -> Element {
    // Recomputed when `orders` (read inside) or `limit` (the deps) change — not on other rebuilds.
    let top = use_memo(limit, || {
        let mut v = orders.get();
        v.sort_by(|a, b| b.total.total_cmp(&a.total));
        v.truncate(limit);
        v
    });
    col().children(top.iter().map(|o| text(format!("{}: {} €", o.customer, format_number(o.total, 2)))))
}

let orders = Signal::new(vec![
    Order { customer: "Ada".into(), total: 120.0 },
    Order { customer: "Linus".into(), total: 80.0 },
]);
let ui = top_customers(orders, 10);
# let _ = ui;
```

- Signals read inside the closure are tracked automatically (as in `memo`). Plain values from
  outside — parameters, captured locals — belong in `deps` (anything `Hash`, a tuple for
  several, `()` for none).
- The result is cloned on every call; return an `Rc<..>` for big values.
- `use_memo` is a hook: identity and rules are those of `use_state` (call site, call order,
  `with_key`). Don't call hooks inside the closure.

Why a hook and not computed signals? The view is rebuilt as a whole anyway, so a derived value
is just a function of state — a cache only pays off where computing is expensive, and then it
belongs to the place that uses it. `use_memo` lives and dies with its component (nothing to
dispose), runs only while something needs the value, and uses the same dependency tracking as
`memo` — no subscription graph, no update order, no second handle type. To skip rebuilding a
whole subtree, use `memo(key, || ..)` ([Components](crate::guide::components)); to derive once
per change instead of per rebuild, compute in the handler that changes the input and store the
result in its own signal.

## Side effects

The view function must not have side effects: no saving, no I/O, no "if the value changed, do
X" comparisons. Put them where the change happens:

| You want | Do it in |
|---|---|
| react to a user action | the event handler (`on_click`, `on_change`, `on_submit`, `on_blur`, `on_select`) |
| save a setting when the user changes it | `.on_change(\|value\| ..)` on the control — text fields and every selection widget have it ([Widgets catalog](crate::guide::widgets_catalog)) |
| run something later or repeatedly | `use_timer()` for a component, `set_timeout` / `set_interval` for the whole app |
| load data for the view (network, disk, CPU) | `use_resource(key, ..)`: loading, error and result as state |
| other blocking work, progress, streams | a background thread (`spawn_bg`) + channel |
| run once when a component first appears | the `use_state` initializer: `use_state(\|\| start_loading())` |
| keep two signals in sync | one function that sets both, used by every handler |
| react to a value that changes in several places | one function that changes it and does the work (save, notify); every handler calls it |

## Timers

`set_timeout(after, f)` runs `f` once on the UI thread; `set_interval(every, f)` runs `f` every
`every` until you cancel it. If `f` changes a signal, the view is rebuilt right away — the app
wakes up at the deadline even when it is idle, in windowed apps as in headless runs.

Both return a `TimerHandle`: `cancel()` stops the timer (an interval also from inside its own
callback), `is_pending()` tells whether it will still run. The handle is `Copy`, so it fits in a
`Signal<Option<TimerHandle>>`. **Dropping the handle does not cancel the timer** — ignore it for
fire-and-forget timers.

```rust
use std::time::Duration;
use velt::prelude::*;

let message = Signal::new(String::from("Saved"));
set_timeout(Duration::from_secs(3), move || message.set(String::new())); // hide after 3 s

let seconds = Signal::new(0_u64);
let clock = set_interval(Duration::from_secs(1), move || seconds.update(|s| *s += 1));
let stop = button("Stop").on_click(move |_| clock.cancel());
# let _ = stop;
```

An interval runs at most once per frame and does not catch up after the app was blocked (for
example while the computer slept): it goes on from the current time. Start app-wide timers in
`main()` or in a handler. Timers follow the virtual clock in tests, so `TestApp::wait_ms(60_000)`
fires a one-minute interval without waiting (recipe "Timer and virtual time" in
[Recipes](crate::guide::recipes)).

For your own time-based logic (a scheduler, "last saved 5 s ago"), read the time from
`velt::core::clock::now()` instead of `Instant::now()`: it is monotonic, real time in the app and
the virtual test clock under `velt::testing`. `velt::core::clock::system_now()` is the same for
the calendar time (`SystemTime`).

Use `use_timer()` for a callback tied to a component. Each `start` replaces its previous
pending callback, so it also works for debouncing. `cancel()` clears a pending callback,
`is_pending()` reports whether one is scheduled, and removing the component cancels it
automatically.

```rust
use std::time::Duration;
use velt::prelude::*;

#[track_caller]
fn saved_hint() -> Element {
    let visible = use_state(|| false);
    let hide = use_timer();
    col()
        .child(button("Save").on_click(move |_| {
            visible.set(true);
            hide.start(Duration::from_secs(3), move || visible.set(false));
        }))
        .child(text(if visible.get() { "Saved" } else { "" }))
}
# let _ = saved_hint();
```

App-wide `set_timeout` and `set_interval` callbacks still run after their originating
component is removed. For these callbacks, use `try_get()` to read a signal whose component
might be gone, or keep the `TimerHandle` and cancel it when you remove the component.

For smooth continuous animation don't use timers: springs animate on their own
([Theming and motion](crate::guide::theming_and_motion)), and `canvas` can call
`c.request_frame()`.

## Loading data: `use_resource`

`use_resource(key, work)` runs the blocking closure `work` on a background thread and returns a
`Resource` right away. Its state is `Loading` until the result arrives; then the UI wakes up
and rebuilds with `Ready(value)` or `Error(error)` — no channel, no `wake_ui()`, no async
runtime:

```rust
use velt::prelude::*;

#[derive(Clone)]
struct User {
    name: String,
}

fn load_user(id: u64) -> Result<User, String> {
    // Blocking work: an HTTP request, a file, a database query …
    Ok(User { name: format!("User {id}") })
}

#[track_caller]
fn profile(user_id: Signal<u64>) -> Element {
    let id = user_id.get();
    // Runs `load_user` in the background — again whenever `id` (the key) changes.
    let user = use_resource(id, move || load_user(id));
    match user.get() {
        ResourceState::Loading(None) => row().gap(8.0).items_center().child(spinner(16.0)).child(muted("Loading …")),
        // While reloading, the previous value stays on screen.
        ResourceState::Loading(Some(u)) | ResourceState::Ready(u) => row()
            .gap(8.0)
            .items_center()
            .child(text(u.name))
            .child(button("Reload").disabled(user.is_loading()).on_click(move |_| user.refetch())),
        ResourceState::Error(e) => alert_destructive("Could not load the user", &e),
    }
}

let user_id = Signal::new(7);
let ui = profile(user_id);
# let _ = ui;
```

| `Resource` method | Returns / does |
|---|---|
| `get()`, `with(\|state\| ..)` | `ResourceState`: `Loading(previous value)`, `Ready(value)`, `Error(error)` |
| `value()` | the last good value — also while reloading and after an error |
| `is_loading()` | a run is in flight (first load or reload) |
| `refetch()` | load again, with the closure of the next build (a "Retry" or "Refresh" button) |

- Each resource runs at most two jobs at a time. When both are busy, a new key replaces
  the pending job. Give blocking I/O a timeout and check `resource_cancelled()` in long loops.
  A new key requests a new run. Results of runs that were overtaken — by a newer key or
  `refetch()` — are dropped, so a slow old response never overwrites a newer one. The old
  thread keeps running until `work` returns; long work can stop early (see below).
- `Resource` is `Copy` like a signal: move it into handlers. It is a hook — same identity
  rules as `use_state` — and goes away with its component; a result that arrives afterwards
  is ignored.
- `work` must be `Send + 'static`: capture owned data (ids, strings, `Arc`s), never a `Signal`.
  A panic inside `work` is reported like any other error and leaves the resource loading.

Async libraries: run the future to completion inside the closure. A small executor such as
`pollster` does that for futures that don't need a particular runtime:

```rust
use velt::prelude::*;

async fn fetch_greeting(name: String) -> Result<String, String> {
    Ok(format!("Hello, {name}!")) // e.g. an async HTTP client
}

#[track_caller]
fn greeting(name: Signal<String>) -> Element {
    let n = name.get();
    let message = use_resource(n.clone(), move || pollster::block_on(fetch_greeting(n)));
    text(message.value().unwrap_or_default())
}
# let _ = greeting(Signal::new("Ada".into()));
```

Libraries that need a Tokio runtime: keep one runtime for the app (for example in a
`static OnceLock<tokio::runtime::Runtime>`) and call `runtime.block_on(..)` in the closure, or
use the library's blocking API (`reqwest::blocking`, …).

### Stopping overtaken work early

Inside `work`, `resource_cancelled()` turns `true` as soon as the run is overtaken (new key,
`refetch()`) or its component goes away. The result would be dropped anyway, so long work checks
it now and then and returns whatever is cheapest:

```rust
use velt::prelude::*;

fn count_matches(files: &[String], query: &str) -> Result<usize, String> {
    let mut hits = 0;
    for file in files {
        if resource_cancelled() {
            return Err("cancelled".into()); // nobody sees this: the result is dropped
        }
        hits += std::fs::read_to_string(file).map_or(0, |content| content.matches(query).count());
    }
    Ok(hits)
}

#[track_caller]
fn match_count(query: Signal<String>, files: Vec<String>) -> Element {
    let q = query.get();
    // Every keystroke starts a new run and cancels the one before.
    let hits = use_resource(q.clone(), move || count_matches(&files, &q));
    text(match hits.get() {
        ResourceState::Ready(n) => format!("{n} matches"),
        ResourceState::Loading(_) => "Searching …".to_string(),
        ResourceState::Error(e) => e,
    })
}
# let _ = match_count(Signal::new("velt".into()), Vec::new());
```

The check is one atomic load, cheap enough for tight loops. It answers on the thread that runs
`work`; anywhere else (the UI thread, threads you spawn yourself) it is `false`. Work that can't
stop halfway, such as one slow request, is better started less often: debounce the key (recipe
"Search as you type").

## Background threads and channels

For everything that is not "load a value for the view" — fire-and-forget work, progress
updates, streams — use a thread and send the results back through a channel. Signals cannot
cross threads; the view picks the messages up after `wake_ui()` rebuilt it:

```rust,no_run
use std::sync::mpsc;
use std::time::Duration;
use velt::prelude::*;

fn main() {
    let status = Signal::new(String::from("idle"));
    let (tx, rx) = mpsc::channel::<String>();

    App::new(move |_cx| {
        // 1. Collect results from background threads.
        while let Ok(msg) = rx.try_recv() {
            status.set(msg);
        }
        let tx = tx.clone();
        col()
            .p(24.0)
            .gap(8.0)
            .child(text(format!("Status: {}", status.get())))
            .child(button_primary("Load").on_click(move |_| {
                status.set("loading …".into());
                let tx = tx.clone();
                // 2. Blocking work off the UI thread; spawn_bg calls wake_ui() when it returns.
                spawn_bg(move || {
                    std::thread::sleep(Duration::from_millis(500)); // e.g. an HTTP request
                    let _ = tx.send("done".into());
                });
            }))
    })
    .run();
}
```

- `spawn_bg(f)` runs `f` on a background thread and calls `wake_ui()` when it returns; a
  `wake_ui()` inside `f` reaches the UI thread that called `spawn_bg`. It needs no feature
  (`cloud::spawn_bg` is the same function).
- `wake_ui()` can be called from any thread at any time (e.g. for every chunk of a stream). It
  works in windowed apps and in headless runs (scripts, `--headless` devtools sessions).
- Use your own threads or thread pools the same way: send, then `wake_ui()`. In tests
  (`velt::testing`) such a thread cannot tell which test app it belongs to; take
  `velt::core::wake::current()` on the UI thread, move the handle into the work and call its
  `wake()` instead (works in the app as well).
- Async runtimes (Tokio …) work the same: run them on their own threads, send results through
  a channel and call `wake_ui()`.

A complete loading state with a spinner is in [Recipes](crate::guide::recipes).

## HTTP (feature `cloud`)

```rust,no_run
# velt::__doc_cloud! {
use velt::prelude::*;

spawn_bg(|| {
    match cloud::http_get("https://api.github.com/repos/rust-lang/rust", &[("User-Agent", "velt-app")]) {
        Ok(body) => println!("{} bytes", body.len()),
        Err(e) => eprintln!("request failed: {e}"),
    }
    let _ = cloud::http_post_json("https://example.com/api", r#"{"hello":"world"}"#, &[]);
});
# }
```

Enable with `velt = { version = "0.3", features = ["cloud"] }`. Both functions are blocking
(30 s timeout, rustls with the platform's root certificates) — call them from a background
thread only. Responses are `Result<String, String>`; parse JSON with `serde_json` yourself.

## Settings (feature `cloud`)

```rust,no_run
# velt::__doc_cloud! {
use velt::prelude::*;

const APP_ID: &str = "dev.example.notes";
let theme_name = cloud::pref_get_str(APP_ID, "theme").unwrap_or_else(|| "system".into());
cloud::pref_set_str(APP_ID, "theme", "dark").expect("save prefs");
// Several values, or values that are not strings: one locked read-modify-write.
cloud::prefs_update(APP_ID, |prefs| {
    // `prefs` is the whole file as a serde_json::Map.
    prefs.insert("window_width".into(), 1200.into());
    prefs.insert("sidebar_open".into(), true.into());
})
.expect("save prefs");
let all = cloud::prefs_load(APP_ID); // read everything
# let _ = (theme_name, all);
# }
```

The file is `prefs.json` in the app's folder under the OS config directory
(`cloud::prefs_path(app_id)`): `~/Library/Application Support/<app_id>/` on macOS,
`%APPDATA%\<app_id>\` on Windows and `$XDG_CONFIG_HOME/<app_id>/` (default `~/.config/<app_id>/`)
on Linux. Saving writes a temporary file next to it and renames it over the old one, so a crash
never leaves a half-written file.

`pref_set_str` and `prefs_update` hold a lock from reading the file to writing it back, against
other threads and against other running instances of the app (through a `.prefs.json.lock` file
next to it), so two changes at the same time never overwrite each other. Don't save prefs inside
the `prefs_update` closure — that returns an error. `prefs_save(app_id, &map)` replaces the whole
file: use it for a map you built completely, and `prefs_update` to change values.

For your own files use `velt::paths`: `app_config_dir`, `app_data_dir`, `app_state_dir` and
`app_cache_dir` return the per-OS folder for an app id (`~/Library/Caches`, `%LOCALAPPDATA%`,
`$XDG_DATA_HOME` and so on), and `paths::write_atomic(path, bytes)` saves the same crash-safe way:

```rust,no_run
let dir = velt::paths::app_data_dir("dev.example.notes").expect("home folder");
velt::paths::write_atomic(&dir.join("notes.json"), b"[]").expect("save notes");
```

## Secrets (feature `secrets`)

API keys and tokens belong in the OS keychain (macOS Keychain, Windows Credential Manager,
Linux Secret Service), never in files:

```rust,no_run
# velt::__doc_secrets! {
use velt::secrets;

secrets::set("dev.example.notes", "openai", "sk-…").expect("keychain");
let key: Option<String> = secrets::get("dev.example.notes", "openai").expect("keychain");
secrets::delete("dev.example.notes", "openai").expect("keychain");
# let _ = key;
# }
```

Calls can block briefly or show a system prompt the first time — move them to
`spawn_bg` if needed.

## Files, drag and drop, clipboard

```rust,no_run
use velt::prelude::*;

let path = Signal::new(None::<std::path::PathBuf>);
let open_button = button("Open …").on_click(move |_| path.set(os::pick_file("Choose a file")));
let save_button = button("Export …").on_click(|_| {
    if let Some(target) = os::save_file("Export", "report.csv") {
        let _ = std::fs::write(target, "a,b\n1,2\n");
    }
});
let reveal = button("Show in Finder").on_click(|_| os::open_path("/tmp"));

// Drag and drop: files dropped since the last call; `hovered_file()` while dragging over the window.
for dropped in os::take_dropped_files() {
    println!("dropped {}", dropped.display());
}

clipboard::set("copied text");
let pasted: Option<String> = clipboard::get();
// Files copied in Finder / Explorer, as paths (empty if there are none).
let copied: Vec<std::path::PathBuf> = clipboard::files();
# let _ = (open_button, save_button, reveal, pasted, copied);
```

The clipboard works on macOS, Windows and Linux (Wayland or X11) and holds one thing at a
time: text (`get`/`set`), files (`files`/`set_files`) or, with the feature `clipboard-image`, an
image (`image`/`set_image`). `clipboard::image()` returns a `ClipImage { w, h, rgba }` (RGBA8,
fits `image_rgba`); `ClipImage::to_png()` encodes it, e.g. to store a pasted screenshot as a
file. It decodes the whole image, so call it when the user pastes, not in the view. Without a
display (headless runs, CI, SSH) the getters return nothing and the setters do nothing. On
Linux the app itself serves the copied content, so copy from the UI thread rather than from a
short-lived background thread.

To paste files or images into a text field instead of their names, give the field an
`on_paste` handler — it runs on ⌘V / Ctrl+V before the text is inserted and returns `true` when
it handled the paste:

```rust
use velt::prelude::*;

let draft = Signal::new(String::new());
let attached = Signal::new(Vec::<std::path::PathBuf>::new());
let composer = textarea(draft, "Message …").on_paste(move || {
    let files = clipboard::files();
    if files.is_empty() {
        return false; // paste the text as usual
    }
    attached.update(|a| a.extend(files));
    true
});
# let _ = composer;
```

`os::pick_file`, `os::pick_files`, `os::pick_folder` and `os::save_file` show native dialogs on
macOS, Windows and Linux (default feature `dialogs`); `os::FileDialog` adds filters and a start
folder, `os::message`, `os::confirm` and `os::ask` show message boxes — see
[Desktop integration](crate::guide::desktop_integration). `os::open_path` opens files, folders
and URLs with the default app; `os::haptic()` gives trackpad feedback on macOS.

## Errors

A panic in the view or in a handler is caught: the last good UI stays, and a small error
banner appears for a few seconds. Report your own errors the same way and route everything to
your logging. The hook also receives fatal startup errors (such as GPU initialization failures)
before Velt exits, even when it could not open a window.

```rust
use velt::prelude::*;

set_error_hook(|msg| eprintln!("[my-app] {msg}"));
report_error("Could not reach the server");
```
