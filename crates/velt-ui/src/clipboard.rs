//! Zwischenablage (Text) für macOS, Windows und Linux (Wayland data-control, sonst X11) über `arboard`.
//!
//! Je Thread gibt es genau ein Handle: angelegt beim ersten Zugriff, danach wiederverwendet –
//! kein Prozess pro Einfügen. Die Zugriffe selbst laufen prozessweit nacheinander: parallel
//! gelesen/geschrieben stürzt `NSPasteboard` ab, und Windows erlaubt die Zwischenablage ohnehin
//! nur einem Thread zugleich. Ohne Bildschirm (Headless, CI, SSH ohne X11/Wayland) oder wenn das
//! System die Zwischenablage verweigert, liefert [`get`] `None` und [`set`] tut nichts. Beides
//! löst keine Panik aus; ein Leseversuch wartet höchstens so lange wie `arboard` (X11: 4 s).
//!
//! Linux: Den kopierten Text stellt die App selbst bereit, solange eines ihrer Handles lebt.
//! Am besten vom UI-Thread aus kopieren – endet ein Hintergrund-Thread, verschwindet sein Handle.

use std::ffi::OsString;

/// Legt Text in die Zwischenablage. Ohne verfügbare Zwischenablage wirkungslos.
pub fn set(s: &str) {
    #[cfg(test)]
    if test_board::set(s) {
        return;
    }
    imp::set(s);
}

/// Text aus der Zwischenablage – `None`, wenn sie leer ist, keinen Text enthält oder nicht
/// verfügbar ist.
pub fn get() -> Option<String> {
    #[cfg(test)]
    if let Some(v) = test_board::get() {
        return v;
    }
    imp::get()
}

/// Gibt es einen Bildschirm-Server, über den die Zwischenablage läuft? macOS und Windows haben
/// immer einen; Linux/BSD nur mit `WAYLAND_DISPLAY` oder `DISPLAY` (sonst gar nicht erst verbinden).
fn display_available(needs_server: bool, env: &dyn Fn(&str) -> Option<OsString>) -> bool {
    !needs_server || ["WAYLAND_DISPLAY", "DISPLAY"].iter().any(|k| env(k).is_some_and(|v| !v.is_empty()))
}

#[cfg(any(windows, all(unix, not(any(target_os = "android", target_os = "ios", target_os = "emscripten")))))]
mod imp {
    use std::cell::RefCell;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Mutex, PoisonError};

    thread_local! {
        /// `None` = noch nicht geöffnet, `Some(None)` = nicht verfügbar (gemerkt), sonst das Handle.
        static HANDLE: RefCell<Option<Option<arboard::Clipboard>>> = const { RefCell::new(None) };
    }

    /// Ein Zugriff zur Zeit, prozessweit (siehe Modul-Doku).
    static ACCESS: Mutex<()> = Mutex::new(());

    #[cfg(test)]
    thread_local! {
        pub(super) static OPENED: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    }

    /// Führt `f` mit dem Handle dieses Threads aus (öffnet es beim ersten Mal).
    fn with<R>(f: impl FnOnce(&mut arboard::Clipboard) -> Option<R>) -> Option<R> {
        HANDLE.with(|cell| {
            let mut slot = cell.try_borrow_mut().ok()?;
            let _access = ACCESS.lock().unwrap_or_else(PoisonError::into_inner);
            let handle = slot.get_or_insert_with(|| open(&|k| std::env::var_os(k))).as_mut()?;
            catch_unwind(AssertUnwindSafe(|| f(handle))).ok().flatten()
        })
    }

    pub(super) fn open(env: &dyn Fn(&str) -> Option<std::ffi::OsString>) -> Option<arboard::Clipboard> {
        #[cfg(test)]
        OPENED.with(|n| n.set(n.get() + 1));
        let needs_server = cfg!(not(any(windows, target_os = "macos")));
        if !super::display_available(needs_server, env) {
            return None;
        }
        match catch_unwind(arboard::Clipboard::new) {
            Ok(Ok(cb)) => Some(cb),
            Ok(Err(e)) => {
                warn_once(&e.to_string());
                None
            }
            Err(_) => {
                warn_once("Panik beim Öffnen");
                None
            }
        }
    }

    /// Einmal je Prozess melden – Headless ohne Bildschirm bleibt still (dort ist das normal).
    fn warn_once(why: &str) {
        static WARNED: AtomicBool = AtomicBool::new(false);
        if !WARNED.swap(true, Ordering::Relaxed) {
            eprintln!("velt: Zwischenablage nicht verfügbar ({why}) – Kopieren/Einfügen bleibt wirkungslos");
        }
    }

    pub fn set(s: &str) {
        with(|cb| cb.set_text(s).ok());
    }

    pub fn get() -> Option<String> {
        with(|cb| cb.get_text().ok())
    }
}

#[cfg(not(any(windows, all(unix, not(any(target_os = "android", target_os = "ios", target_os = "emscripten"))))))]
mod imp {
    pub fn set(_s: &str) {}

    pub fn get() -> Option<String> {
        None
    }
}

/// Zwischenablage nur im Speicher dieses Threads – Tests teilen sich sonst die echte des Systems.
#[cfg(test)]
pub(crate) mod test_board {
    use std::cell::RefCell;

    thread_local! {
        static BOARD: RefCell<Option<Option<String>>> = const { RefCell::new(None) };
    }

    /// Ab jetzt landen `set`/`get` dieses Threads im Speicher statt im System.
    pub(crate) fn enable() {
        BOARD.with(|b| *b.borrow_mut() = Some(None));
    }

    pub(super) fn set(s: &str) -> bool {
        BOARD.with(|b| match &mut *b.borrow_mut() {
            Some(v) => {
                *v = Some(s.to_string());
                true
            }
            None => false,
        })
    }

    pub(super) fn get() -> Option<Option<String>> {
        BOARD.with(|b| b.borrow().clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_detection_reads_injected_env() {
        let none = |_: &str| None;
        let x11 = |k: &str| (k == "DISPLAY").then(|| OsString::from(":0"));
        let wayland = |k: &str| (k == "WAYLAND_DISPLAY").then(|| OsString::from("wayland-0"));
        let empty = |_: &str| Some(OsString::new());
        assert!(!display_available(true, &none), "SSH/CI ohne X11/Wayland");
        assert!(!display_available(true, &empty), "leere Variable zählt nicht");
        assert!(display_available(true, &x11));
        assert!(display_available(true, &wayland));
        assert!(display_available(false, &none), "macOS/Windows brauchen keinen Server");
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    #[test]
    fn no_display_means_no_handle_and_no_hang() {
        let t = std::time::Instant::now();
        assert!(imp::open(&|_| None).is_none());
        assert!(t.elapsed() < std::time::Duration::from_millis(500));
    }

    #[cfg(any(windows, all(unix, not(any(target_os = "android", target_os = "ios", target_os = "emscripten")))))]
    #[test]
    fn one_handle_per_thread() {
        std::thread::spawn(|| {
            let _ = get();
            let _ = get();
            assert_eq!(imp::OPENED.with(|n| n.get()), 1, "Handle wird je Thread nur einmal geöffnet");
        })
        .join()
        .unwrap();
    }

    /// Mehrere Threads zugleich (läuft parallel zum Rundlauf-Test): kein Absturz, keine Verklemmung.
    #[test]
    fn parallel_reads_from_many_threads() {
        let threads: Vec<_> = (0..4)
            .map(|_| {
                std::thread::spawn(|| {
                    for _ in 0..10 {
                        let _ = get();
                    }
                })
            })
            .collect();
        for t in threads {
            t.join().unwrap();
        }
    }

    #[test]
    fn test_board_is_thread_local() {
        test_board::enable();
        assert_eq!(get(), None);
        set("nur hier");
        assert_eq!(get().as_deref(), Some("nur hier"));
        std::thread::spawn(|| assert!(test_board::get().is_none())).join().unwrap();
    }

    #[test]
    fn clipboard_roundtrip_if_available() {
        let prev = get();
        let probe = "Velt Zwischenablage ✓ 🦀";
        set(probe);
        if let Some(got) = get() {
            assert_eq!(got, probe);
        }
        if let Some(old) = prev {
            set(&old);
        }
    }
}
