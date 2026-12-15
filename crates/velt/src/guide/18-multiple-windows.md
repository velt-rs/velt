# Multiple windows

> Settings, inspector and document windows next to the main one: `open_window` gives every window its own view, layout, focus and screen-reader tree, while all windows share signals, theme, language and the GPU — and devtools, scripts and `velt::testing` can drive each of them.

## A second window

`open_window(window, view)` opens another window with its own view function and returns a
`WindowHandle`. The view behaves like the one passed to `App::new`: it runs again when a signal
changes. Signals moved into it are the same signals the main window reads, so typing in the
settings window updates the main window right away.

```rust,no_run
use velt::prelude::*;

fn settings(name: Signal<String>) -> Element {
    col()
        .full()
        .gap(12.0)
        .px(24.0)
        .child(titlebar_spacer()) // macOS draws under the title bar; 0 pt on Windows/Linux
        .child(input(name, "Your name").test_id("name"))
        .child(button_primary("Done").on_click(|_| current_window().close()))
}

fn main() {
    let name = Signal::new(String::from("Ada"));
    App::new(move |_cx| {
        col()
            .p(24.0)
            .gap(12.0)
            .child(text(format!("Hello, {}!", name.get())))
            .child(button("Settings …").on_click(move |_| {
                let window = Window::new("Settings").id("settings").size(480.0, 360.0).resizable(false);
                open_window(window, move |_cx| settings(name));
            }))
    })
    .title("Notes")
    .run();
}
```

The window opens on the next turn of the event loop, never in the middle of a handler. Like the
main window it is drawn once before it becomes visible, so it never flashes white. A call before
`App::run()` opens the window together with the main window.

## `Window` and `WindowHandle`

| `Window` | Meaning |
|---|---|
| `Window::new(title)` | a window with this title, 640 × 480 pt, resizable |
| `.size(w, h)` | inner size in pt |
| `.min_size(w, h)` | smallest inner size in pt |
| `.resizable(false)` | fixed size, without a zoom / maximize button |
| `.id("settings")` | a stable id: at most one window with it (see below), its own remembered window state, `--window settings` in devtools |
| `.monitor(i)` | open on screen `i` of `os::monitors()` (0 = primary); centered there unless `.position` is set |
| `.centered()` | centered in the work area (without taskbar, Dock, menu bar) of that screen or the primary one |
| `.position(x, y)` | top-left corner of the window frame in pt, from the top-left of that screen (or the primary one) |
| `.always_on_top(true)` | stays above all other windows, also those of other apps |
| `.decorations(false)` | no system title bar and frame |
| `.skip_taskbar(true)` | Windows: no taskbar entry |
| `.fullscreen(true)` | borderless fullscreen on that screen |
| `.icon(png)` | window icon (PNG or JPEG bytes); without it the app icon is used |
| `.on_open(\|w\| ..)` | runs once when the window is open: created, first frame drawn, visible |

| `WindowHandle` | Does |
|---|---|
| `close()` | closes the window; on the main window the same as its close button |
| `focus()` | shows the window and brings it to the front, also in front of other apps' windows |
| `set_title(..)` | changes the title |
| `set_always_on_top(bool)`, `is_always_on_top()` | keep it above all other windows at runtime; ask whether it is |
| `raw_window_handle()`, `raw_display_handle()` | the native window (HWND, NSView, X11 window, Wayland surface) for your own system calls |
| `is_open()` | still open? Always `true` for the main window, also while it is hidden |
| `is_main()`, `WindowHandle::MAIN` | the main window, the one from `App::new` |

A handle is a small `Copy` value: keep it in a signal, capture it in handlers. Handles are never
reused, so after `close()` the methods of an old handle do nothing.

`current_window()` returns the window whose view, handler or timer is running — a timer counts
for the window that set it. That is how a button closes its own window
(`current_window().close()`) without knowing the handle.

An id makes a window unique: if a window with that id is open, `open_window` brings it to the
front and returns its handle instead of opening a second one. Use it for settings, about and
inspector windows; leave it out for document windows that may exist many times.

## Placement, always on top, icons

Everything set on a `Window` takes effect before the window is first shown: it does not appear
somewhere and jump, and an always-on-top window is on top from its first frame. A break reminder
that covers every screen needs nothing else:

```rust,no_run
use velt::prelude::*;

fn show_break() {
    for (i, screen) in os::monitors().iter().enumerate() {
        let window = Window::new("Take a break")
            .monitor(i)
            .centered()
            .size(screen.work_area.w.min(640.0), 360.0)
            .resizable(false)
            .always_on_top(true)
            .skip_taskbar(true);
        open_window(window, |_cx| {
            col()
                .p(24.0)
                .gap(12.0)
                .child(titlebar_spacer())
                .child(text("Look away from the screen for 20 seconds."))
                .child(button_primary("Skip").on_click(|_| current_window().close()))
        });
    }
}
# fn main() { show_break(); }
```

- `os::monitors()` lists the screens: the primary one first, then from left to right. Each
  `Monitor` has `bounds` and `work_area` (without taskbar, Dock and menu bar) in pt, its `scale`
  and `primary`. On Windows and macOS it asks the system directly and also works before
  `App::run`; on Linux it needs the main window and the work area is the whole screen.
- `.monitor(i)` picks a screen by that index. An index past the last screen means the last one,
  so an unplugged monitor never puts a window nowhere. Without `.position` the window is
  centered on that screen.
- `.position(x, y)` counts in pt of the chosen screen from its top-left corner. Without
  `.monitor` that is the primary screen, so it is plain desktop coordinates. Wayland does not
  let apps place their windows; there the compositor decides.
- With `App::remember_window_state()` a remembered position wins over `.centered()` and
  `.position(..)`: the code decides where the window opens the first time, the user after that.
- The main window takes the same options on `App`: `App::monitor`, `centered`, `position`,
  `always_on_top`, `decorations`, `skip_taskbar`, `fullscreen`, `icon` and `on_open`.

**Icons.** `App::icon(png)` sets the icon of every window that has no `Window::icon` of its own:
title bar, taskbar and Alt+Tab on Windows, the window list on X11, the Dock icon on macOS (most
useful without an app bundle, e.g. during `cargo run`). Without it, Windows uses the icon that
`velt bundle` / `velt-build` embeds in the `.exe`, so a bundled app never shows the blank
default icon.

**Raw handles.** For system calls Velt does not wrap, `WindowHandle::raw_window_handle()` returns
the native window as a `velt::raw_window_handle::RawWindowHandle` (raw-window-handle 0.6, the
version winit and wgpu use). It is `None` until the window exists, after it closed, headless and
in tests. `Window::on_open` / `App::on_open` is the place for such calls — it runs once the window
is created, drawn and visible:

```rust,no_run
use velt::prelude::*;
use velt::raw_window_handle::RawWindowHandle;

App::new(|_cx| text("Hello"))
    .on_open(|window| {
        if let Some(RawWindowHandle::Win32(h)) = window.raw_window_handle() {
            let _hwnd = h.hwnd.get(); // call into `windows-sys` from here
        }
    })
    .run();
```

`focus()` brings a window in front of other apps' windows, which Windows normally refuses to
background apps; winit gets around that with a synthetic Alt key press, so `os::idle_time()`
starts again from zero right after a `focus()` on Windows.

## What windows share

All windows run on the same UI thread and in the same reactive world:

| Shared by all windows | Own per window |
|---|---|
| signals and everything they hold | the view function and its element tree |
| theme, dark mode and accent (`set_theme_mode` in one window restyles all) | layout, scroll positions, animations |
| language and translations | keyboard focus, hover, pressed state |
| timers, background tasks, the clipboard | hook state: `use_state`, `use_memo`, `use_resource` … |
| GPU device, render pipelines, glyph atlas, fonts | dialogs, menus, popovers and tooltips it opens |
| the app's tray, shortcuts and single-instance lock | its screen-reader tree and the inspector (⌘⇧I / Ctrl+Shift+I / F12) |

With several windows open, Velt tracks signals read by each window. A change to a local
signal can skip unrelated windows. Shared signals refresh their readers. A layout pass
without a build (such as scrolling a virtual list) can reveal new dependencies, so the
next signal write refreshes that window conservatively. For external data that changes
outside signals call `request_rebuild()`. Resizing a window rebuilds only that window.
Opening or closing a window rebuilds all views once too, so a view that reads `is_open()` always
shows the current state. `memo` and `virtual_list` keep big views cheap as before.

The toast queue of the kit is app-wide: toasts appear in every window whose view contains
`toaster()` — usually only the main window.

## Document windows

Many windows of the same kind: keep their handles in a signal, give every window its own state
with `use_state`.

```rust,no_run
use velt::prelude::*;

/// One note per window: `use_state` belongs to this window, focus too.
fn note(n: usize) -> Element {
    let body = use_state(String::new);
    col()
        .full()
        .gap(8.0)
        .px(16.0)
        .pb(16.0)
        .child(titlebar_spacer())
        .child(textarea(body, "Write something …").grow(1.0))
        .child(
            row()
                .gap(8.0)
                .child(button("Use as title").on_click(move |_| {
                    let first = body.get().lines().next().unwrap_or_default().trim().to_string();
                    if !first.is_empty() {
                        current_window().set_title(first);
                    }
                }))
                .child(button_primary("Close").on_click(|_| current_window().close())),
        )
}

fn main() {
    let notes = Signal::new(Vec::<WindowHandle>::new());
    App::new(move |_cx| {
        let open = notes.get().iter().filter(|h| h.is_open()).count();
        row()
            .p(24.0)
            .gap(8.0)
            .child(button_primary("New note").on_click(move |_| {
                let n = notes.get().len() + 1;
                let window = Window::new(format!("Note {n}")).size(380.0, 300.0).min_size(300.0, 220.0);
                let handle = open_window(window, move |_cx| note(n));
                notes.update(|v| v.push(handle));
            }))
            .child(button("Close all").on_click(move |_| notes.get().into_iter().for_each(WindowHandle::close)))
            .child(text(format!("{open} open")))
    })
    .run();
}
```

When a window closes, its element tree, its hook state and its GPU surface are freed; signals
created outside of it (like `notes` above) stay.

## Closing and quitting

- The **main window** works as before: its close button, ⌘W (Ctrl+W) and `WindowAction::Close`
  quit the app, also while other windows are open — or only hide it with
  `App::hide_on_close(true)`.
- **Other windows** never quit the app. The close button, ⌘W (Ctrl+W), `handle.close()` and
  `current_window().close()` close just that window.
- ⌘Q (Ctrl+Q) and `os::quit()` quit with all windows.
- With `hide_on_close(true)` other windows stay open while the main window is hidden; the app
  keeps running even when the last of them closes (tray apps).
- `window_action(..)` (drag, maximize, fullscreen, minimize, close) acts on the window whose
  handler calls it; `window_metrics()` describes the window being built.

## Desktop integration

Everything from [Desktop integration](crate::guide::desktop_integration) keeps working with
several windows:

- **Window state:** with `App::remember_window_state()` every window with a `Window::id`
  remembers its position, and its size when it is resizable, in its own file next to the main
  window's (`window-state-<id>.json`). Windows without an id open where the system puts them.
- **Tray, Dock, a second launch (single instance), deep links and `os::show_window()`** always
  bring back the main window. `WindowHandle::MAIN.focus()` does the same from code.
- **Dialogs** started from a handler in a window belong to that window on Windows and Linux;
  on macOS they are app-modal as before.

## Devtools, scripts and tests

`velt devtools list` shows every window of a running app with its number, title, size and id;
the window marked as the target is the one commands go to without `--window` — the focused
window. A newly opened window comes to the front, so after a click that opens it, the next
command already works on it:

```sh
velt devtools list
velt devtools click "Settings …"                    # opens the window, commands now go there
velt devtools type "Grace" --into '#name' --clear
velt devtools --window main screenshot /tmp/main.png
velt devtools --window settings screenshot /tmp/settings.png
```

`--window` takes `main`, the number (`#1`), the `Window::id` or the title (or a unique part of
it). An action that opens or closes a window adds the open windows to its result, and an
unknown window fails with the list of open ones. The app tools of `velt mcp` (screenshot, tree,
click, type, …) take the same values as an optional `window` parameter.

Scripts switch windows with the `window` step: the following steps go to that window, and a
window that is still opening is waited for up to 5 s. As on screen, a window that opens or is
brought to the front later becomes the target. `--screenshot` and `--dump-tree` show the
window the script ended in:

```text
click-text Settings
window settings
assert-id name
window main
assert-text Hello, Ada!
window settings
click-text Done
# settings is closed: the following steps go to the main window again
```

In `cargo test`, `TestApp` opens windows offscreen like the app would. Actions and queries go
to the window in front; `app.window(target)` picks another one with the same targets as
`--window`, `app.main_window()` goes back:

```rust
# velt::__doc_testing! {
use velt::prelude::*;
use velt::testing::TestApp;

let name = Signal::new(String::from("Ada"));
let mut app = TestApp::new(move |_cx| {
    col()
        .child(text(format!("Hello, {}!", name.get())).test_id("greeting"))
        .child(button_primary("Settings …").on_click(move |_| {
            open_window(Window::new("Settings").id("settings").size(400.0, 240.0), move |_cx| {
                col()
                    .child(input(name, "Your name").test_id("name"))
                    .child(button_primary("Done").on_click(|_| current_window().close()))
            });
        }))
})
.title("Notes");

app.click("Settings …"); // the new window comes to the front
assert_eq!(app.windows(), ["Notes", "Settings"]);
assert_eq!(app.viewport(), (400.0, 240.0));
app.fill("#name", "Grace");
app.main_window().assert_text("#greeting", "Hello, Grace!");
app.window("settings").click("Done");
assert!(!app.has_window("settings"));
# }
```

`app.windows()` lists the titles of all open windows (main window first),
`app.has_window(target)` tells whether one is open, `app.is_always_on_top()` whether the window
in front stays on top (`WindowHandle::is_always_on_top()` works in tests too).

Tests never see the screens of the machine they run on: `os::monitors()` returns one 1920 × 1080
pt screen, or the ones given to `TestApp::monitors` (before `from_main`:
`TestApp::with_monitors`), so "one window per screen" stays testable:

```rust
# velt::__doc_testing! {
use velt::prelude::*;
use velt::testing::TestApp;

let mut app = TestApp::new(|_cx| {
    button_primary("Break").on_click(|_| {
        for i in 0..os::monitors().len() {
            open_window(Window::new(format!("Break {}", i + 1)).monitor(i).always_on_top(true), |_cx| {
                text("Look away")
            });
        }
    })
})
.title("Breather")
.monitors(vec![
    os::Monitor::new(Rect::new(0.0, 0.0, 1920.0, 1080.0), Rect::new(0.0, 0.0, 1920.0, 1040.0), 1.0),
    os::Monitor::new(Rect::new(1920.0, 0.0, 2560.0, 1440.0), Rect::new(1920.0, 0.0, 2560.0, 1440.0), 1.5),
]);
app.click("Break");
assert_eq!(app.windows(), ["Breather", "Break 1", "Break 2"]);
assert!(app.is_always_on_top());
# }
```

Headless runs (`--screenshot`, `--script`, `--headless`) also see one 1920 × 1080 pt screen;
`velt devtools list` shows `"always_on_top": true` for windows that stay on top.

## What a window costs

The GPU device, the render pipelines, the glyph atlas and the fonts exist once and serve all
windows. Each extra window adds its own surface (the swapchain images, which grow with the
window's size in pixels), its element tree and layout, and a copy of the font lookup. On a Mac
with a Retina display a 380 × 300 pt note window adds about 7 MB: about 5 MB are its three
swapchain images (760 × 600 px each), the rest are its GPU buffers, element tree and font
lookup. Closing the window gives it back. Windows that have nothing to redraw cost no CPU time,
and an app that never calls `open_window` starts and runs exactly as before.
