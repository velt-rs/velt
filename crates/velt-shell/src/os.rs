//! Native Betriebssystem-Funktionen (`velt::os`):
//! - Datei- & Ordner-Dialoge (`pick_file`, `pick_files`, `pick_folder`, `save_file`, `FileDialog`)
//!   und Meldungen (`message`, `confirm`, `ask`, `MessageDialog`) – Feature `dialogs`
//! - Fenster: `show_window`, `hide_window`, `quit`, `app_id`
//! - Je nach Feature: Tray (`Tray`, `set_tray_*`), Benachrichtigungen (`notify`, `Notification`),
//!   globale Tastenkürzel (`global_shortcut`), Autostart (`set_autostart`), URL-Schemata
//!   (`register_url_scheme`)
//! - Taktiles Trackpad-Feedback (`haptic`)
//! - Datei/URL im System öffnen (`open_path`)
//! - Drag & Drop vom Finder (`dropped_files`, `hovered_file`)

use std::cell::RefCell;
use std::path::{Path, PathBuf};

#[cfg(feature = "autostart")]
pub use crate::autostart::{autostart_enabled, autostarted, set_autostart};
#[cfg(feature = "deep-link")]
pub use crate::deep_link::{register_url_scheme, unregister_url_scheme};
pub use crate::desktop::{app_id, hide_window, quit, show_window};
#[cfg(feature = "dialogs")]
pub use crate::dialogs::{FileDialog, MessageDialog, MessageKind, ask, confirm, message};
#[cfg(feature = "notifications")]
pub use crate::notify::{Notification, notify};
#[cfg(feature = "global-shortcut")]
pub use crate::shortcut::{global_shortcut, remove_global_shortcut};
#[cfg(feature = "tray")]
pub use crate::tray::{Tray, TrayMenu, remove_tray, set_tray, set_tray_icon, set_tray_title, set_tray_tooltip};

thread_local! {
    static DROPPED: RefCell<Vec<PathBuf>> = const { RefCell::new(Vec::new()) };
    static HOVERED_FILE: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
}

pub(crate) fn push_dropped_file(p: PathBuf) {
    DROPPED.with(|d| d.borrow_mut().push(p));
    velt_core::mark_dirty();
}

pub(crate) fn set_hovered_file(p: Option<PathBuf>) {
    HOVERED_FILE.with(|h| *h.borrow_mut() = p);
    velt_core::mark_dirty();
}

/// Alle seit dem letzten Abruf ins Fenster gezogenen Dateien (Drag & Drop vom Finder).
pub fn take_dropped_files() -> Vec<PathBuf> {
    DROPPED.with(|d| std::mem::take(&mut *d.borrow_mut()))
}

/// Wird gerade eine Datei über dem Fenster gehalten?
pub fn hovered_file() -> Option<PathBuf> {
    HOVERED_FILE.with(|h| h.borrow().clone())
}

/// Nativer Dateiauswahl-Dialog; `None` bei Abbruch. Mehr Optionen: [`FileDialog`] (Feature `dialogs`).
pub fn pick_file(title: &str) -> Option<PathBuf> {
    #[cfg(feature = "dialogs")]
    {
        FileDialog::new().title(title).pick_file()
    }
    #[cfg(all(not(feature = "dialogs"), target_os = "macos"))]
    {
        crate::macos::open_panel(false, Some(title))
    }
    #[cfg(all(not(feature = "dialogs"), not(target_os = "macos")))]
    {
        dialogs_missing(title)
    }
}

/// Mehrere Dateien wählen; leer bei Abbruch.
#[cfg(feature = "dialogs")]
pub fn pick_files(title: &str) -> Vec<PathBuf> {
    FileDialog::new().title(title).pick_files()
}

/// Nativer Ordnerauswahl-Dialog; `None` bei Abbruch.
pub fn pick_folder(title: &str) -> Option<PathBuf> {
    #[cfg(feature = "dialogs")]
    {
        FileDialog::new().title(title).pick_folder()
    }
    #[cfg(all(not(feature = "dialogs"), target_os = "macos"))]
    {
        crate::macos::open_panel(true, Some(title))
    }
    #[cfg(all(not(feature = "dialogs"), not(target_os = "macos")))]
    {
        dialogs_missing(title)
    }
}

/// Nativer Speichern-Dialog mit vorgeschlagenem Dateinamen; `None` bei Abbruch.
pub fn save_file(title: &str, default_name: &str) -> Option<PathBuf> {
    #[cfg(feature = "dialogs")]
    {
        FileDialog::new().title(title).file_name(default_name).save_file()
    }
    #[cfg(all(not(feature = "dialogs"), target_os = "macos"))]
    {
        crate::macos::save_panel(Some(title), Some(default_name))
    }
    #[cfg(all(not(feature = "dialogs"), not(target_os = "macos")))]
    {
        let _ = default_name;
        dialogs_missing(title)
    }
}

/// Ohne Feature `dialogs` gibt es auf Windows/Linux keine Dialoge – laut sagen statt still `None`.
#[cfg(all(not(feature = "dialogs"), not(target_os = "macos")))]
fn dialogs_missing(title: &str) -> Option<PathBuf> {
    eprintln!("velt: Dateidialog „{title}“ braucht unter Windows/Linux das Feature `dialogs` (Standard in `velt`)");
    None
}

/// Subtiles taktiles Trackpad-Feedback (MacBook Force-Touch).
pub fn haptic() {
    #[cfg(target_os = "macos")]
    crate::macos::haptic_tap();
}

/// Öffnet eine Datei, einen Ordner oder eine URL im Standardprogramm (Finder/Browser).
pub fn open_path(target: impl AsRef<Path>) {
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(target.as_ref()).spawn();
    #[cfg(target_os = "linux")]
    let _ = std::process::Command::new("xdg-open").arg(target.as_ref()).spawn();
    #[cfg(target_os = "windows")]
    {
        // ShellExecuteW statt `cmd /C start`: keine Shell dazwischen, also werden `&`, `|`, `^`
        // in URLs/Pfaden nie als Befehle ausgeführt. Eigener Thread, weil der Aufruf kurz blockieren kann.
        use std::io::Write;
        use std::os::windows::ffi::OsStrExt;
        let raw = target.as_ref().as_os_str();
        if raw.encode_wide().any(|c| c == 0) {
            let _ = writeln!(std::io::stderr(), "velt: open_path: Pfad enthält ein NUL-Zeichen – ignoriert");
            return;
        }
        let wide = |s: &std::ffi::OsStr| s.encode_wide().chain(std::iter::once(0)).collect::<Vec<u16>>();
        let file = wide(raw);
        std::thread::spawn(move || {
            use windows_sys::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
            use windows_sys::Win32::UI::Shell::ShellExecuteW;
            use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
            let verb = wide(std::ffi::OsStr::new("open"));
            // SAFETY: COM wird auf diesem Worker als STA initialisiert und bei Erfolg wieder freigegeben;
            // beide UTF-16-Strings sind nullterminiert und leben bis zum Ende des Aufrufs.
            let hr = unsafe { CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32) };
            let com_ok = hr >= 0;
            let result = unsafe {
                ShellExecuteW(0, verb.as_ptr(), file.as_ptr(), std::ptr::null(), std::ptr::null(), SW_SHOWNORMAL)
            };
            if com_ok {
                // SAFETY: gleicher Thread, paart mit erfolgreichem CoInitializeEx.
                unsafe { CoUninitialize() };
            }
            if (result as isize) <= 32 {
                let _ = writeln!(std::io::stderr(), "velt: open_path: ShellExecuteW fehlgeschlagen ({result:#x})");
            }
        });
    }
}
