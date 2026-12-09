//! Devtools für Menschen und KI-Agents: semantischer Baum, Element-Suche, Zustandsabbild,
//! strukturierte Logs und Diagnose-Hinweise.
//!
//! Die laufende App stellt das über einen lokalen Endpunkt bereit (`velt-shell`, Befehle `tree`,
//! `click`, `screenshot` …); `velt devtools` und `velt mcp` sprechen ihn an. Dieses Modul enthält
//! den UI-seitigen Teil, der ohne Fenster und GPU auskommt:
//!
//! - [`Ui::devtools_tree`](crate::Ui::devtools_tree) – Rollen, Namen, `#test_id`, Rechtecke, Zustände
//! - [`Ui::devtools_find`](crate::Ui::devtools_find) – Element über [`Selector`] finden (mit Vorschlägen)
//! - [`expose`] – eigene Signals benannt sichtbar machen (`state`)
//! - [`log`] – Meldungen in den Ringpuffer und auf stderr (`VELT_LOG=json` für JSON-Zeilen)
//!
//! Solange die Devtools aus sind, kostet nichts davon etwas: kein Thread, kein Socket, keine Mitschrift.

pub mod json;
pub mod log;
pub(crate) mod state;
mod tree;
// `ui_impl.rs` gehört als Kind-Modul zu `ui` (private Felder) und wird dort per `#[path]` eingebunden.

use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

pub use json::Json;
pub use log::{Level, LogEntry};
pub use state::{describe_value, expose, secret_name};
pub use tree::{DevNode, DevTree, Found, NotFound, Selector, closest, edit_distance, short_id, similar};

static ENABLED: AtomicBool = AtomicBool::new(false);

/// Läuft der Devtools-Endpunkt in diesem Prozess?
pub fn enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

/// Von der Shell gesetzt, sobald der Endpunkt lauscht.
#[doc(hidden)]
pub fn set_enabled(on: bool) {
    ENABLED.store(on, Ordering::Relaxed);
}

thread_local! {
    /// Alle Element-Rechtecke mitschreiben (wie bei aktivem Screenreader) – Grundlage für `tree`.
    static CAPTURE: Cell<bool> = const { Cell::new(false) };
    /// Element, dessen Handler gerade läuft (für Fehlermeldungen mit Element-Pfad).
    static TARGET: Cell<Option<u64>> = const { Cell::new(None) };
    static COUNTERS: Cell<Counters> = Cell::new(Counters::new());
    static PENDING: RefCell<Vec<Caught>> = const { RefCell::new(Vec::new()) };
    /// > 0, solange `guard` App-Code ausführt (Panic-Hook weiß dann: wird abgefangen).
    static IN_GUARD: Cell<u32> = const { Cell::new(0) };
}

/// Rechtecke aller gezeichneten Elemente aufzeichnen (unabhängig vom Screenreader).
/// Die Shell schaltet das mit den Devtools ein; Headless-Scripts nutzen es immer.
pub fn set_capture(on: bool) {
    CAPTURE.with(|c| c.set(on));
}

pub(crate) fn capture() -> bool {
    CAPTURE.with(|c| c.get())
}

/// Zähler seit Start bzw. letztem [`reset_counters`].
#[derive(Clone, Copy, Debug)]
pub struct Counters {
    pub frames: u64,
    /// Frames, in denen die View-Funktion lief.
    pub rebuilds: u64,
    /// Frames mit Layout-Durchlauf.
    pub relayouts: u64,
    pub since: Instant,
}

impl Counters {
    fn new() -> Counters {
        Counters { frames: 0, rebuilds: 0, relayouts: 0, since: Instant::now() }
    }
}

pub fn counters() -> Counters {
    COUNTERS.with(|c| c.get())
}

pub fn reset_counters() {
    COUNTERS.with(|c| c.set(Counters::new()));
}

pub(crate) fn count_frame(rebuild: bool, relayout: bool) {
    COUNTERS.with(|c| {
        let mut v = c.get();
        v.frames += 1;
        v.rebuilds += u64::from(rebuild);
        v.relayouts += u64::from(relayout);
        c.set(v);
    });
}

/// Vor jedem Element-Handler gerufen (Klick, Drag, Kontextmenü …).
#[inline]
pub(crate) fn note_target(id: u64) {
    TARGET.with(|t| t.set(Some(id)));
}

/// Element des laufenden Handlers – nur bei Handlern, die zu einem Element gehören.
/// Leert die Markierung immer (kein veralteter Wert für spätere Timer/Views).
pub(crate) fn take_target(what: &str) -> Option<u64> {
    let t = TARGET.with(|t| t.take());
    const ELEMENT_HANDLERS: [&str; 5] =
        ["Klick-Handler", "Press-Handler", "Drag-Handler", "Pointer-Handler", "Kontextmenü-Handler"];
    t.filter(|_| ELEMENT_HANDLERS.contains(&what))
}

pub(crate) fn enter_guard() {
    IN_GUARD.with(|g| g.set(g.get() + 1));
}

pub(crate) fn leave_guard() {
    IN_GUARD.with(|g| g.set(g.get().saturating_sub(1)));
}

/// Läuft gerade App-Code unter `guard` (Panic wird abgefangen)?
pub(crate) fn in_guard() -> bool {
    IN_GUARD.with(|g| g.get() > 0)
}

/// Abgefangener Panic, der noch mit Element-Pfad gemeldet werden muss (im nächsten Frame).
pub(crate) struct Caught {
    pub what: String,
    pub msg: String,
    pub at: Option<String>,
    /// Element des Handlers; `None` bei Eingabe-Callbacks (dann gilt das fokussierte Feld).
    pub element: Option<u64>,
    /// Kurztext wie im Fehlerhinweis (`Klick-Handler: boom (src/main.rs:12)`).
    pub text: String,
}

pub(crate) fn defer(c: Caught) {
    PENDING.with(|p| p.borrow_mut().push(c));
}

pub(crate) fn take_pending() -> Vec<Caught> {
    PENDING.with(|p| std::mem::take(&mut *p.borrow_mut()))
}

pub(crate) fn has_pending() -> bool {
    PENDING.with(|p| !p.borrow().is_empty())
}

/// Hinweis zu einem abgefangenen Panic: was passiert ist und was meist hilft.
pub fn hint_for(what: &str, msg: &str, at: Option<&str>) -> String {
    let wo = at.map(|a| format!(" Ursache: {a}.")).unwrap_or_default();
    let cause = if msg.contains("Hinweis:") {
        // Velt hat die Ursache schon erklärt (z. B. Signal freigegeben).
        String::new()
    } else if msg.contains("already borrowed") || msg.contains("already mutably borrowed") {
        " Ein RefCell/Signal wurde gelesen, während es geändert wird – Wert erst lesen, dann ändern.".into()
    } else if msg.contains("index out of bounds") {
        " Index außerhalb der Liste – mit .get(i) prüfen statt [i].".into()
    } else if msg.contains("on a `None` value") {
        " unwrap() auf None – mit if let / unwrap_or / ? behandeln.".into()
    } else if msg.contains("on an `Err` value") {
        " unwrap()/expect() auf Err – Fehler behandeln oder mit report_error(..) melden.".into()
    } else if msg.contains("attempt to") && msg.contains("overflow") {
        " Zahlenüberlauf – saturating_*/checked_* verwenden.".into()
    } else if msg.contains("divide by zero") {
        " Division durch null – Nenner vorher prüfen.".into()
    } else {
        String::new()
    };
    let base = match what {
        "View" => "Die View-Funktion ist abgestürzt; angezeigt wird weiter der letzte gute Baum.",
        "Timer" => "Ein set_timeout-Callback ist abgestürzt; die App läuft weiter.",
        "Tasten-Handler" => "Ein Tasten-Handler ist abgestürzt; die App läuft weiter.",
        "on_change" | "on_submit" => "Ein Eingabe-Callback ist abgestürzt; der Feldinhalt blieb unverändert.",
        _ => "Ein Event-Handler ist abgestürzt; die App läuft mit dem letzten guten Zustand weiter.",
    };
    format!("{base}{wo}{cause} Mit RUST_BACKTRACE=1 gibt es den ganzen Backtrace.")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_only_for_element_handlers() {
        note_target(7);
        assert_eq!(take_target("Klick-Handler"), Some(7));
        assert_eq!(take_target("Klick-Handler"), None, "nach dem Lesen geleert");
        note_target(8);
        assert_eq!(take_target("Timer"), None, "Timer gehören zu keinem Element");
        assert_eq!(take_target("Klick-Handler"), None, "auch bei Nicht-Element-Handlern geleert");
    }

    #[test]
    fn hints_are_actionable() {
        let h = hint_for("Klick-Handler", "called `Option::unwrap()` on a `None` value", Some("src/main.rs:3"));
        assert!(h.contains("Ursache: src/main.rs:3") && h.contains("unwrap() auf None"), "{h}");
        assert!(hint_for("View", "boom", None).starts_with("Die View-Funktion"));
        assert!(hint_for("Timer", "already mutably borrowed: BorrowError", None).contains("erst lesen"));
    }

    #[test]
    fn counters_count() {
        reset_counters();
        count_frame(true, true);
        count_frame(false, true);
        count_frame(false, false);
        let c = counters();
        assert_eq!((c.frames, c.rebuilds, c.relayouts), (3, 1, 2));
    }
}
