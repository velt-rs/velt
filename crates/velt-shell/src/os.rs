//! Native Betriebssystem-Funktionen (`velt::os`):
//! - Datei- & Ordner-Dialoge (`pick_file`, `pick_folder`, `save_file`)
//! - Taktiles Trackpad-Feedback (`haptic`)
//! - Datei/URL im System öffnen (`open_path`)
//! - Drag & Drop vom Finder (`dropped_files`, `hovered_file`)

use std::cell::RefCell;
use std::path::{Path, PathBuf};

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

/// Nativer macOS-Dateiauswahl-Dialog (`NSOpenPanel`).
pub fn pick_file(title: &str) -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        crate::macos::open_panel(false, Some(title))
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = title;
        None
    }
}

/// Nativer macOS-Ordnerauswahl-Dialog (`NSOpenPanel`).
pub fn pick_folder(title: &str) -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        crate::macos::open_panel(true, Some(title))
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = title;
        None
    }
}

/// Nativer macOS-Speichern-Dialog (`NSSavePanel`).
pub fn save_file(title: &str, default_name: &str) -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        crate::macos::save_panel(Some(title), Some(default_name))
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (title, default_name);
        None
    }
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
    let _ = std::process::Command::new("cmd").args(["/C", "start"]).arg(target.as_ref()).spawn();
}
