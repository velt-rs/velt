# State and data

> Signals hold state; derived values are computed in the view; side effects belong in handlers, timers and background threads that report back through a channel. Plus persistence, secrets, files and the clipboard.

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
assert_eq!(count.to_string(), "2");    // Display if T: Display

let open = Signal::new(false);
open.toggle();                         // Signal<bool>
assert!(open.get());
```

Ready-made handlers (no closure needed): `button("Close").on_click(open.set_to(false))`,
`open.toggler()`, `count.inc()`, `count.dec()`, `count.add(10)` (integer types),
`items.updater(|v: &mut Vec<String>| v.clear())`.

Signals are `Copy` (4 bytes), live on the UI thread and are never dropped automatically:
create app state once in `main()` (or in a `thread_local!`), component state with `use_state`.
A signal you created for a piece of data (say, one per list item) is freed with
`signal.dispose()` when the data goes away; never use it afterwards
([Recipes](crate::guide::recipes), todo list).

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

There are no computed signals: compute derived values directly in the view. They are
recomputed on every rebuild, which is cheap for normal amounts of data.

```rust
use velt::prelude::*;

let items = Signal::new(vec![("Coffee", 3.5_f64), ("Cake", 4.2)]);
let total = items.with(|v| v.iter().map(|(_, price)| price).sum::<f64>());
let summary = text(format!("{} items, {} €", items.with(|v| v.len()), format_number(total, 2)));
# let _ = summary;
```

For expensive derivations, wrap the subtree in `memo(..)` (it re-runs only when signals read
inside change) or compute the value once in the handler that changes the input and store it in
its own signal.

## Side effects

The view function must not have side effects. Put them where the change happens:

| You want | Do it in |
|---|---|
| react to a user action | the event handler (`on_click`, `on_change`, `on_submit`, `on_select`) |
| run something later or repeatedly | `set_timeout(duration, ..)` |
| do blocking work (network, disk, CPU) | a background thread (`cloud::spawn_bg`) + channel |
| run once when a component first appears | the `use_state` initializer: `use_state(\|\| start_loading())` |
| keep two signals in sync | one function that sets both, used by every handler |

## Timers

`set_timeout(after, f)` runs `f` once on the UI thread. It does not rebuild by itself —
change a signal (or call `request_rebuild()`) inside.

```rust
use std::rc::Rc;
use std::time::Duration;
use velt::prelude::*;

let message = Signal::new(String::from("Saved"));
set_timeout(Duration::from_secs(3), move || message.set(String::new())); // hide after 3 s

/// Call `f` every `interval`, forever (re-arms itself).
fn every(interval: Duration, f: Rc<dyn Fn()>) {
    set_timeout(interval, move || {
        f();
        every(interval, f);
    });
}

let seconds = Signal::new(0_u64);
every(Duration::from_secs(1), Rc::new(move || seconds.update(|s| *s += 1)));
```

To stop a repeating timer, check a `Signal<bool>` flag inside `f` and return without
re-arming. Timers can be started in `main()` before `App::run` or from handlers.

For smooth continuous animation don't use timers: springs animate on their own
([Theming and motion](crate::guide::theming_and_motion)), and `canvas` can call
`c.request_frame()`.

## Background work

Signals cannot cross threads. Run blocking work on a background thread and send the result
back through a channel; the view picks it up after `wake_ui()` rebuilt it:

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
                cloud::spawn_bg(move || {
                    std::thread::sleep(Duration::from_millis(500)); // e.g. an HTTP request
                    let _ = tx.send("done".into());
                });
            }))
    })
    .run();
}
```

- `cloud::spawn_bg(f)` is `std::thread::spawn` plus `wake_ui()` at the end; it is always
  available (no feature needed).
- `wake_ui()` can be called from any thread at any time (e.g. for every chunk of a stream).
- Use your own threads or thread pools the same way: send, then `wake_ui()`.
- Async runtimes (Tokio …) work the same: run them on their own threads, send results through
  a channel and call `wake_ui()`.

A complete loading state with a spinner is in [Recipes](crate::guide::recipes).

## HTTP (feature `cloud`)

```rust,no_run
# velt::__doc_cloud! {
use velt::prelude::*;

cloud::spawn_bg(|| {
    match cloud::http_get("https://api.github.com/repos/rust-lang/rust", &[("User-Agent", "velt-app")]) {
        Ok(body) => println!("{} bytes", body.len()),
        Err(e) => eprintln!("request failed: {e}"),
    }
    let _ = cloud::http_post_json("https://example.com/api", r#"{"hello":"world"}"#, &[]);
});
# }
```

Enable with `velt = { version = "0.2", features = ["cloud"] }`. Both functions are blocking
(30 s timeout, rustls with the platform's root certificates) — call them from a background
thread only. Responses are `Result<String, String>`; parse JSON with `serde_json` yourself.

## Settings (feature `cloud`)

```rust,no_run
# velt::__doc_cloud! {
use velt::prelude::*;

const APP_ID: &str = "dev.example.notes";
let theme_name = cloud::pref_get_str(APP_ID, "theme").unwrap_or_else(|| "system".into());
cloud::pref_set_str(APP_ID, "theme", "dark").expect("save prefs");
let mut all = cloud::prefs_load(APP_ID); // serde_json::Map
all.insert("window_width".into(), 1200.into());
cloud::prefs_save(APP_ID, &all).expect("save prefs");
# let _ = theme_name;
# }
```

The file is `prefs.json` in the app's folder under the OS config directory
(`cloud::prefs_path(app_id)`): `~/Library/Application Support/<app_id>/` on macOS,
`%APPDATA%\<app_id>\` on Windows and `$XDG_CONFIG_HOME/<app_id>/` (default `~/.config/<app_id>/`)
on Linux. `prefs_save` writes a temporary file next to it and renames it over the old one, so a
crash never leaves a half-written file.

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
`cloud::spawn_bg` if needed.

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

velt::ui::clipboard::set("copied text");
let pasted: Option<String> = velt::ui::clipboard::get();
# let _ = (open_button, save_button, reveal, pasted);
```

The clipboard holds plain text on macOS, Windows and Linux (Wayland or X11). Without a display
(headless runs, CI, SSH) `clipboard::get()` returns `None` and `clipboard::set` does nothing. On
Linux the app itself serves the copied text, so copy from the UI thread rather than from a
short-lived background thread.

`os::pick_file`, `os::pick_folder` and `os::save_file` show native dialogs on macOS and return
`None` on other platforms for now. `os::open_path` opens files, folders and URLs with the
default app; `os::haptic()` gives trackpad feedback on macOS.

## Errors

A panic in the view or in a handler is caught: the last good UI stays, and a small error
banner appears for a few seconds. Report your own errors the same way and route everything to
your logging:

```rust
use velt::prelude::*;

set_error_hook(|msg| eprintln!("[my-app] {msg}"));
report_error("Could not reach the server");
```
