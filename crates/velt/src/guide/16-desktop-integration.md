# Desktop integration

> Tray icons, native notifications, single instance, deep links, global shortcuts, launch at login, remembered window state and native dialogs on macOS, Windows and Linux — each an optional feature with a small API on `App` and in `velt::os`.

## Features and defaults

Every piece is a Cargo feature of `velt`. Two are on by default because nearly every app needs
them and they cost almost nothing; the rest change how your app behaves (a second launch exits,
a tray icon keeps the app alive, an entry starts it at login) or pull in platform crates, so you
opt in:

| Feature | Default | What you get | Adds |
|---|---|---|---|
| `dialogs` | yes | file, folder and message dialogs | `rfd` on Windows and Linux (macOS uses AppKit directly) |
| `window-state` | yes | `App::remember_window_state()` | nothing |
| `tray` | no | `App::tray(os::Tray)` | `tray-icon` (macOS, Windows), `ksni` (Linux, pure Rust) |
| `notifications` | no | `os::notify`, `os::Notification` | `objc2-user-notifications` (macOS), `windows` (Windows), `zbus` (Linux) |
| `single-instance` | no | `App::single_instance(f)` | `libc` (macOS, Linux) |
| `deep-link` | no | `App::on_open_url(f)`, `os::register_url_scheme` | turns on `single-instance` |
| `global-shortcut` | no | `App::global_shortcut(accel, f)` | `global-hotkey` |
| `autostart` | no | `os::set_autostart`, `os::autostarted` | nothing |
| `desktop` | no | all of the above | |

```toml
[dependencies]
velt = { version = "0.2", features = ["tray", "notifications", "single-instance"] }
# or everything at once:
# velt = { version = "0.2", features = ["desktop"] }
```

None of them pulls in GTK or a WebView. `full` includes `desktop`.

## One app with everything

```rust,no_run
# velt::__doc_desktop! {
use velt::prelude::*;

App::new(|_cx| text("Notes"))
    .title("Notes")
    .app_id("com.example.notes")
    .name("Notes")
    .remember_window_state()
    .hide_on_close(true)
    .start_hidden(os::autostarted())
    .tray(os::Tray::new().tooltip("Notes").menu(
        os::TrayMenu::new().item("Show Notes", os::show_window).separator().item("Quit Notes", os::quit),
    ))
    .single_instance(|args| println!("started again with {args:?}"))
    .on_open_url(|url| println!("opened {url}"))
    .global_shortcut("CmdOrCtrl+Shift+N", os::show_window)
    .run();
# }
```

All handlers run on the UI thread, so they can set signals directly. A panic inside one shows
the error banner instead of ending the app. The full program is `examples/desktop` in the
repository (`cargo run -p desktop`).

## App id

`App::app_id("com.example.notes")` names everything the app leaves on the system: the folder for
the window state, the single-instance lock, the autostart entry, the Windows notification sender
and the Linux `.desktop` files. Use the same reverse-DNS id as `velt bundle --id`. Without it,
Velt takes the updater's app id, then the bundle id of a macOS `.app`, then the executable name.
`os::app_id()` returns the id in use.

The id applies as soon as `App::app_id` runs, not only from `run()` on. Set it right after
`App::new` and call `os::set_autostart`, `os::register_url_scheme` and friends after that — the
examples below keep the `App` in a variable for this. Calls made before it use the fallback id;
if that differs from the id set later, Velt says so once in the log.

## App name

`App::name("Notes")` is the name people see: the sender of notifications (on Windows it is
registered for the app id), the default tray tooltip, the autostart and URL-scheme entries and,
on macOS, the app menu ("Quit Notes"). It is separate from the window title, so the main window
can be called "Notes — Settings" while notifications still come from "Notes". Without it Velt uses
`App::title`. Like the app id it applies at once; `os::app_name()` returns the name in use.

## Window: hide, show, quit

```rust,no_run
use velt::prelude::*;

App::new(|_cx| button("Hide").on_click(|_| os::hide_window()))
    .app_id("com.example.notes")
    .remember_window_state() // size, position and maximized state, restored on the next start
    .hide_on_close(true)     // the close button only hides the window; the app keeps running
    .run();
```

- `os::show_window()` makes the window visible, restores it from the Dock or taskbar and focuses
  it. `os::hide_window()` hides it. Both work from any thread.
- `hide_on_close(true)`: the close button, ⌘W (Ctrl+W) and `WindowAction::Close` hide the window
  instead of quitting. On macOS a click on the Dock icon brings it back; elsewhere use a tray
  menu entry, a global shortcut or a second launch (single instance).
- `start_hidden(true)` opens no window at start — for tray apps and launch at login:
  `.start_hidden(os::autostarted())`.
- On Windows, once every window has been hidden for 5 s, Velt releases the GPU (device, swapchains,
  glyph atlas): a hidden tray app drops from about 76 MB (RAM plus GPU memory) to about 5 MB.
  `os::show_window()` recreates it and draws the first frame before the window appears, which adds
  about 90 ms to that one show. `VELT_GPU_SLEEP=0` keeps the GPU, `VELT_GPU_SLEEP=<seconds>`
  changes the delay.
- `os::quit()` ends the app cleanly from any thread: the window state is saved, the tray icon is
  removed. ⌘Q (Ctrl+Q) always quits.
- Wayland does not let apps hide or raise their own windows. Velt minimizes instead of hiding,
  and `os::show_window()` asks the compositor for attention; the user brings the window back from
  the dock or taskbar.
- With [several windows](crate::guide::multiple_windows), all of this is about the main window:
  `os::show_window()`, the tray, the Dock and a second launch bring back the main window, and
  `hide_on_close(true)` hides only the main window. Windows from `open_window` stay open and
  close on their own; they never quit the app.

The window state lives in `window-state.json` in the app's config folder:
`~/Library/Application Support/<app-id>/` (macOS), `%APPDATA%\<app-id>\` (Windows) and
`~/.config/<app-id>/` (Linux). Velt writes it half a second after the window was moved or
resized, when the window is hidden and when the app quits — so a tray app that only ever ends
with a logout keeps its state too. A saved position that is on no connected screen any more is
dropped and the system places the window. Fullscreen and minimized are never restored; under
Wayland apps cannot know their position, so only size and maximized state come back.

Other windows remember their state too when they have a stable id
(`open_window(Window::new("Settings").id("settings"), ..)`): each in its own
`window-state-<id>.json` next to the main window's, written also when the window closes. A
window with a fixed size (`resizable(false)`) keeps the size from the code and only remembers
its position.

## App icon, screens and idle time

```rust,no_run
use velt::prelude::*;
# let icon_png: &[u8] = &[]; // include_bytes!("../assets/icon.png")

App::new(|_cx| {
    let idle = os::idle_time().unwrap_or_default();
    text(format!("{} screen(s), idle for {} s", os::monitors().len(), idle.as_secs()))
})
.icon(icon_png) // title bar, taskbar, Dock
.monitor(1)     // the second screen, if there is one; otherwise the last
.centered()
.run();
```

- `App::icon(png)` sets the app's icon from PNG or JPEG bytes (256 × 256 px works everywhere):
  title bar, taskbar and Alt+Tab on Windows, the window list on X11, the Dock icon on macOS. A
  bundled macOS app already has its icon; there it mostly matters during `cargo run`. Windows
  without `App::icon` use the icon `velt bundle` / `velt-build` embeds in the `.exe` (resource
  1), so a bundled app never shows the blank default icon in its title bar.
- `os::monitors()` lists the screens with their bounds, work area (without taskbar, Dock and menu
  bar) and scale, primary first. `App::monitor(i)`, `centered()` and `position(x, y)` place the
  main window before it is first shown; [Multiple windows](crate::guide::multiple_windows)
  describes them and the same options on `Window`.
- `os::idle_time()` tells how long the user has not touched mouse, keyboard or touch screen —
  system-wide, not only in this app. Break reminders and "away" status use it. It is
  `GetLastInputInfo` on Windows and `CGEventSourceSecondsSinceLastEventType` on macOS; Linux
  returns `None`. Poll it from a timer (`set_timeout`) every few seconds; it costs a system call.
- `App::always_on_top(true)` keeps the main window above other apps' windows;
  `WindowHandle::MAIN.set_always_on_top(..)` switches it at runtime.

## Dialogs

On by default (`dialogs`). All dialogs are modal and block until the user answers — call them
from a click handler. In headless runs (`--screenshot`, `--script`) nothing opens and the result
is "cancelled", so tests never hang. On Windows and Linux a dialog belongs to the window whose
handler opens it; on macOS dialogs are app-modal.

```rust,no_run
use velt::prelude::*;

let add = button("Add images …").on_click(|_| {
    let images = os::FileDialog::new()
        .title("Add images")
        .filter("Images", &["png", "jpg", "webp"])
        .pick_files(); // empty when cancelled
    println!("{} images", images.len());
});
let export = button("Export …").on_click(|_| {
    let target = os::FileDialog::new()
        .file_name("notes.csv")
        .filter("CSV", &["csv"])
        .directory(std::env::temp_dir())
        .save_file(); // asks before overwriting
    if let Some(path) = target {
        let _ = std::fs::write(path, "title,body\n");
    }
});
let delete = button("Delete").on_click(|_| {
    let sure = os::MessageDialog::new("Delete this note?", "You can't undo this.")
        .kind(os::MessageKind::Warning)
        .confirm(); // OK / Cancel
    if sure {
        println!("deleted");
    }
});
let library = button("Library …").on_click(|_| {
    if let Some(folder) = os::pick_folder("Choose a library folder") {
        println!("library: {}", folder.display());
    }
});
let replace = button("Import").on_click(|_| {
    if os::ask("Replace notes?", "Your current notes will be replaced.") {
        os::message("Imported", "Your notes were replaced.");
    }
});
# let _ = (add, export, delete, library, replace);
```

The one-call helpers are `os::pick_file(title)`, `os::pick_files(title)`,
`os::pick_folder(title)`, `os::save_file(title, default_name)`, `os::message(title, text)`,
`os::confirm(title, text)` (OK / Cancel) and `os::ask(title, text)` (Yes / No).
`os::FileDialog` adds filters (`.filter(name, extensions)`, the first one is preselected), a
start folder and a file name; `os::MessageDialog` adds the icon (`MessageKind::Info`, `Warning`,
`Error`).

| | Files | Messages |
|---|---|---|
| macOS | `NSOpenPanel`, `NSSavePanel` | `NSAlert` |
| Windows | Common Item Dialog | message box |
| Linux | XDG desktop portal (works in Flatpak), zenity as fallback | zenity or kdialog |

## Tray icon

```rust,no_run
# velt::__doc_desktop! {
use velt::prelude::*;

// `tray_png` holds the icon as PNG bytes, usually `include_bytes!("../assets/tray.png")`.
# let tray_png: &[u8] = &[];
let app = App::new(|_cx| text("Notes")).app_id("com.example.notes");
let menu = os::TrayMenu::new()
    .label("Notes 1.4") // greyed out, no action
    .item("Show Notes", os::show_window)
    .check("Start at login", os::autostart_enabled(), |on| {
        if let Err(e) = os::set_autostart(on) {
            report_error(&e);
        }
    })
    .submenu("Recent", os::TrayMenu::new().item("Groceries", || println!("open groceries")))
    .separator()
    .item("Quit Notes", os::quit);

app.hide_on_close(true)
    .tray(os::Tray::new().icon(tray_png).template(true).tooltip("Notes").menu(menu))
    .run();
# }
```

- `icon` takes PNG or JPEG bytes (64 × 64 pixels look sharp everywhere), an `.ico` with several
  sizes, or an SVG (feature `svg`, sharp at every size). `icons([..])` takes the same icon in
  several sizes, for example hand-tuned 16, 20, 24 and 32 pixel versions.
- On Windows Velt renders the icon at exactly the size the notification area shows at the current
  scale (16 px at 100 %, 20 at 125 %, 24 at 150 %, 32 at 200 %): it picks the smallest source that
  is large enough, scales it down by area averaging (crisp, no halo), rasterizes an SVG directly at that size,
  and renders it again when the scale changes. Without an icon Velt uses the icon of the `.exe`
  (the one `velt_build::windows_resources()` embeds), otherwise a neutral dot.
- `template(true)`: only the alpha channel counts. On macOS the menu bar tints the icon for light
  and dark mode; on Windows Velt paints it white on a dark taskbar and near-black on a light one
  and follows a change. Linux ignores it.
- `title("3")` shows text next to the icon on macOS (Linux: the item's name; Windows has none).
- Clicks: on macOS a click opens the menu. With `.on_click(f)` a left click calls `f` and the
  right click opens the menu — the Windows and Linux behavior, where a left click without
  `on_click` brings the window to the front.
- `tooltip` defaults to the app name (`App::name`).
- The menu is the native menu. On Windows it follows the app's light or dark mode (`ThemeMode`,
  and with `ThemeMode::System` the Windows setting), also when that changes while the app runs; in
  high-contrast mode Windows decides.
- Change it at runtime, from any thread: `os::set_tray_icon(image)`, `os::set_tray_tooltip(text)`,
  `os::set_tray_title(text)`, `os::remove_tray()`. To change the menu, call `os::set_tray(tray)`
  with a new `os::Tray` (UI thread). Check items flip their mark by themselves.
- `os::set_tray(tray)` also works before `App::run`, for example from code that builds the real
  menu while setting up the app. It replaces the tray from `App::tray`, whichever came first, and
  the icon appears with that menu from the start.

On Linux the icon is a StatusNotifierItem over D-Bus: KDE Plasma, XFCE, Cinnamon, Budgie and
LXQt show it; GNOME needs the AppIndicator extension (Ubuntu ships it). Without a tray host the
app keeps running, says so once in the log and shows the icon as soon as a host starts (for
example when the panel comes up after the app at login).

## Notifications

```rust,no_run
# velt::__doc_desktop! {
use velt::prelude::*;

// Simple, from any thread:
let _ = os::notify("Backup finished", "42 notes saved");

// With a button and a click handler (UI thread, e.g. inside a click handler):
let shown = os::Notification::new("Export finished")
    .body("notes.pdf is in your Downloads folder")
    .action("Show", || os::open_path(std::env::temp_dir()))
    .on_click(|| println!("notification clicked"))
    .show();
if let Err(e) = shown {
    report_error(&e);
}
# }
```

A click on the notification or its button brings the window to the front, then calls your
handler — as long as the app is running.

- macOS uses the Notification Center (`UNUserNotificationCenter`). That needs an app bundle with
  a bundle id (`velt bundle`, `velt install`); the first notification asks the user for
  permission, and a refusal is logged. Started without a bundle (`cargo run`, `velt dev`), Velt
  shows the text through `osascript` and logs once that clicks and buttons are unavailable.
- Windows shows a toast. The sender is the app id; Velt writes its display name — `App::name`,
  or `App::title` without it — to `HKCU\Software\Classes\AppUserModelId\<app-id>` (no admin
  rights needed). Windows caches the name per app id: an app that has already shown
  notifications under an old name may keep it until Windows refreshes the cache (typically at the
  next sign-in).
- Linux talks to `org.freedesktop.Notifications` (GNOME, KDE, XFCE, mako, dunst …).

## Single instance

```rust,no_run
# velt::__doc_desktop! {
use velt::prelude::*;

App::new(|_cx| text("Notes"))
    .app_id("com.example.notes")
    .single_instance(|args| {
        // `notes --new` while Notes is running
        if args.iter().any(|a| a == "--new") {
            println!("create a new note");
        }
    })
    .run();
# }
```

A second launch hands its command-line arguments (without the program name) to the running app,
brings that window to the front and exits with code 0 before opening a window. The lock is per
user session and keyed by the app id: on macOS and Linux a file lock plus a Unix socket in the
user's private runtime folder, on Windows a named mutex plus `WM_COPYDATA`. A crashed app never
leaves a stale lock. If the running app is just quitting, the new launch retries for up to three
seconds and then becomes the running app itself; `relaunch_app()` (updater) frees the lock before
it restarts. Headless runs (`--screenshot`, `--script`) skip the check, so tests can run next to
the real app.

## Deep links

```rust,no_run
# velt::__doc_desktop! {
use velt::prelude::*;

let app = App::new(|_cx| text("Notes")).app_id("com.example.notes");

// Windows and Linux: register (again) on every start, so the entry follows the app when it
// moves or updates. macOS: checks the bundle's Info.plist and tells Launch Services about it.
if let Err(e) = os::register_url_scheme("notes") {
    eprintln!("notes:// links unavailable: {e}");
}

app.on_open_url(|url| {
    if let Some(id) = url.strip_prefix("notes://open/") {
        println!("open note {id}");
    }
})
.run();
# }
```

`on_open_url` receives every URL the app is opened with — at launch and while it runs — on the UI
thread, with the window already in front. On Windows and Linux the system starts a new process
with the URL as argument; `deep-link` turns on single instance, so that process forwards the URL
to the running app and exits. On macOS the URL arrives as an Apple Event in the running app.
`os::unregister_url_scheme(scheme)` removes the Windows/Linux registration again (only if it
points to this app). `http`, `https` and `file` are refused.

What each system needs — the same entries an installer or package should write:

**macOS** — the scheme must be in the bundle's `Info.plist`; without an `.app` bundle there are
no deep links (`register_url_scheme` returns an error that says so):

```xml
<key>CFBundleURLTypes</key>
<array>
    <dict>
        <key>CFBundleURLName</key>
        <string>com.example.notes</string>
        <key>CFBundleURLSchemes</key>
        <array>
            <string>notes</string>
        </array>
    </dict>
</array>
```

`velt bundle --url-scheme notes` writes exactly this before it signs the app; `CFBundleURLName`
is the app id from `--id`.

Launch Services ignores apps in temporary folders; install the app (`velt install`) or start it
once from its final place.

**Windows** — per user, no admin rights. `register_url_scheme` writes exactly this, and so does
the installer from `velt bundle --url-scheme notes` (under `HKEY_LOCAL_MACHINE\Software\Classes`
when someone installs it for all users). The portable `.zip` has no installer: there the app's
own `register_url_scheme` call at startup registers the scheme.

```text
HKEY_CURRENT_USER\Software\Classes\notes
    (Default)     = "URL:Notes"
    URL Protocol  = ""
HKEY_CURRENT_USER\Software\Classes\notes\DefaultIcon
    (Default)     = "C:\Program Files\Notes\notes.exe",0
HKEY_CURRENT_USER\Software\Classes\notes\shell\open\command
    (Default)     = "C:\Program Files\Notes\notes.exe" "%1"
```

**Linux** — a `.desktop` file with `MimeType=x-scheme-handler/<scheme>;` and `%u` in `Exec`.
`register_url_scheme` writes `~/.local/share/applications/<app-id>-url-<scheme>.desktop`:

```ini
[Desktop Entry]
Type=Application
Name=Notes
Exec=/opt/notes/notes %u
Terminal=false
NoDisplay=true
MimeType=x-scheme-handler/notes;
```

and makes it the default with `xdg-mime default <app-id>-url-notes.desktop x-scheme-handler/notes`
(or, without xdg-utils, the line `x-scheme-handler/notes=<app-id>-url-notes.desktop;` under
`[Default Applications]` in `~/.config/mimeapps.list`), then runs `update-desktop-database`.
Packages (deb, rpm, AppImage) put `MimeType` and `%u` into the app's own `.desktop` file instead;
`velt bundle --url-scheme notes` does that in its `.deb`, `.tar.gz` and AppImage. In Flatpak and
Snap the scheme belongs in the manifest and `register_url_scheme` returns an error.

## Global shortcuts

```rust,no_run
# velt::__doc_desktop! {
use velt::prelude::*;

App::new(|_cx| {
    button("Enable quick capture").on_click(|_| {
        if let Err(e) = os::global_shortcut("CmdOrCtrl+Alt+Space", || println!("quick capture")) {
            report_error(&e); // unknown key, taken by another app, or Wayland
        }
    })
})
.global_shortcut("CmdOrCtrl+Shift+N", os::show_window)
.run();
# }
```

Global shortcuts fire while another app is in front or the window is hidden; the handler runs on
the UI thread. The syntax follows Tauri and Electron: modifiers `CmdOrCtrl`, `Cmd`/`Super`,
`Ctrl`, `Alt`/`Option`, `Shift`, then exactly one key (`A`–`Z`, `0`–`9`, `F1`–`F24`, `Space`,
`Enter`, `Up` …), joined with `+`. `App::global_shortcut` logs problems at start;
`os::global_shortcut` returns them, registering the same shortcut again replaces its handler, and
`os::remove_global_shortcut` releases it.

macOS needs no accessibility permission (Carbon hot keys), Windows uses `RegisterHotKey`, Linux
grabs the key on X11. Wayland does not allow global shortcuts past the compositor; there you get
an error (the XDG GlobalShortcuts portal is not supported yet).

## Launch at login

```rust,no_run
# velt::__doc_desktop! {
use velt::prelude::*;

let app = App::new(|_cx| {
    button("Start at login").on_click(|_| {
        if let Err(e) = os::set_autostart(!os::autostart_enabled()) {
            report_error(&e);
        }
    })
})
.app_id("com.example.notes"); // names the entry, so it comes first

// Keep an existing entry pointing at the current executable (after an update or a move).
if os::autostart_enabled() {
    let _ = os::set_autostart(true);
}

app.hide_on_close(true)
    .start_hidden(os::autostarted()) // started at login: tray only
    .run();
# }
```

The entry starts the app with the argument `--autostart`; `os::autostarted()` tells you whether
this launch came from it.

| | Entry | Notes |
|---|---|---|
| macOS | `~/Library/LaunchAgents/<app-id>.plist` (`RunAtLoad`) | works with and without a bundle; listed under System Settings → General → Login Items, macOS may announce it once |
| Windows | value `<app-id>` in `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` | an entry disabled in Task Manager counts as off |
| Linux | `~/.config/autostart/<app-id>.desktop` | Flatpak and Snap: an error (use the Background portal or the manifest) |

## Platform support

| Feature | macOS | Windows | Linux |
|---|---|---|---|
| Dialogs | yes | yes | yes (portal; zenity/kdialog for messages) |
| Window state | yes | yes | yes; position only on X11 |
| Hide on close, start hidden | yes, Dock click shows the window | yes | X11 yes; Wayland minimizes |
| Tray | menu bar | notification area | StatusNotifierItem; GNOME needs the AppIndicator extension |
| Notifications | needs an app bundle (fallback without) | yes | yes |
| Single instance | yes | yes | yes |
| Deep links | needs an app bundle with `CFBundleURLTypes` (`velt bundle --url-scheme`) | yes | yes; Flatpak/Snap via manifest |
| Global shortcuts | yes | yes | X11 only |
| Launch at login | yes | yes | yes; not in Flatpak/Snap |
| App icon (`App::icon`) | Dock icon | title bar, taskbar, Alt+Tab; default: the `.exe` icon | X11 window list; Wayland uses the `.desktop` file |
| Screens, placement | yes, with work area | yes, with work area | X11 (work area = whole screen); Wayland cannot place windows |
| Always on top | yes | yes | X11; Wayland depends on the compositor |
| Idle time | yes | yes | no (`None`) |

Things that cannot work fail loudly: the runtime functions return `Err` with a readable reason,
and builder options that cannot be honored write one line to the log instead of panicking.
