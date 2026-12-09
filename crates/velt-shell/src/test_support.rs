//! Brücke für `velt-testing` (`velt::testing`) – **kein stabiles API**, nur für Velts eigenes
//! Test-Werkzeug: der Befehls-Ausführer der Devtools, eine App einsammeln statt ein Fenster zu
//! öffnen, und ein Zähler für `wake_ui()`.

use std::cell::RefCell;
use std::sync::atomic::{AtomicU64, Ordering};

use velt_ui::{Cx, Element, Theme};

use crate::App;
pub use crate::devtools_exec::{
    CmdError, Command, Exec, Host, Outcome, Poll, ScriptError, ScriptRun, Step, WindowInfo, parse_script, pick_window,
};

/// Was `App::new(..)` und die Builder-Methoden festgelegt haben.
pub struct AppParts {
    pub title: String,
    pub size: (f32, f32),
    pub min_size: (f32, f32),
    pub theme: Option<Theme>,
    pub locale: Option<String>,
    pub view: Box<dyn FnMut(&mut Cx) -> Element>,
}

/// Zerlegt eine App in ihre Teile (Updater-Einstellungen fallen weg – Tests prüfen keine Updates).
pub fn into_parts(app: App) -> AppParts {
    let App { title, size, min_size, theme, locale, view, .. } = app;
    AppParts { title, size, min_size, theme, locale, view }
}

thread_local! {
    /// `Some(None)`: es wird eingesammelt, noch keine App; `Some(Some(app))`: eingesammelt.
    static CAPTURE: RefCell<Option<Option<App>>> = const { RefCell::new(None) };
}

/// Führt `f` aus (z. B. das `main()` einer App) und sammelt die App ein, die darin `App::run()`
/// aufruft – ohne Fenster, Event-Loop, GPU und ohne die Kommandozeile zu lesen. `None`, wenn `f`
/// keine App gestartet hat. Gilt nur für den aufrufenden Thread.
pub fn capture(f: impl FnOnce()) -> Option<App> {
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            CAPTURE.with(|c| c.borrow_mut().take());
        }
    }
    CAPTURE.with(|c| *c.borrow_mut() = Some(None));
    let _reset = Reset;
    f();
    CAPTURE.with(|c| c.borrow_mut().take().flatten())
}

/// Läuft gerade [`capture`] auf diesem Thread? (Abfrage am Anfang von `App::run`.)
pub(crate) fn capturing() -> bool {
    CAPTURE.with(|c| c.borrow().is_some())
}

/// Von `App::run` im Einsammel-Modus: App ablegen statt starten.
pub(crate) fn store(app: App) {
    CAPTURE.with(|c| {
        if let Some(slot) = c.borrow_mut().as_mut() {
            *slot = Some(app);
        }
    });
}

static WAKES: AtomicU64 = AtomicU64::new(0);

/// Von `wake_ui()` (beliebiger Thread).
pub(crate) fn note_wake() {
    WAKES.fetch_add(1, Ordering::Relaxed);
}

/// Wie oft `wake_ui()` bisher gerufen wurde (alle Threads) – Tests bauen die View neu, sobald
/// sich der Wert ändert, so wie die Event-Loop es nach einem Wecken tut.
pub fn wakes() -> u64 {
    WAKES.load(Ordering::Relaxed)
}
