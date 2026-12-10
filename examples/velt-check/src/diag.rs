//! Fehler, Warnungen und Abstürze einsammeln – für den Bericht und für Startfehler ohne Fenster.
//!
//! Quellen:
//! - Velts Log-Ringpuffer (abgefangene Panics, gemeldete Fehler, Warnungen von Velt selbst),
//! - `log`-Meldungen ab Warnung (wgpu, naga, winit, arboard), hier gezählt statt wiederholt,
//! - Panics außerhalb des UI-Threads (Messung) und der letzte Panic des UI-Threads.

use std::sync::{Mutex, PoisonError};
use velt::ui::devtools::{Level, LogEntry, log as vlog};

/// Höchstens so viele verschiedene `log`-Meldungen behalten.
const MAX_DISTINCT: usize = 40;
/// Länge einer Meldung im Bericht.
const MAX_LEN: usize = 400;

/// Eine (zusammengefasste) Meldung für den Bericht.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub level: &'static str,
    pub source: String,
    pub text: String,
    pub count: u32,
}

static LOGGED: Mutex<Vec<Entry>> = Mutex::new(Vec::new());
static LOGGED_DROPPED: Mutex<u32> = Mutex::new(0);
/// Letzter Panic des UI-Threads (Text mit Ort). Fängt Velt ihn ab, steht er zusätzlich im Ringpuffer;
/// gebraucht wird er, wenn `App::run` mit einem Panic endet.
static MAIN_PANIC: Mutex<Option<String>> = Mutex::new(None);

struct Capture;

static CAPTURE: Capture = Capture;

impl log::Log for Capture {
    fn enabled(&self, meta: &log::Metadata) -> bool {
        meta.level() <= log::Level::Warn
    }

    fn log(&self, record: &log::Record) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let level = if record.level() == log::Level::Error { "error" } else { "warn" };
        remember(level, record.target(), &record.args().to_string());
    }

    fn flush(&self) {}
}

fn remember(level: &'static str, source: &str, text: &str) {
    let text = shorten(text.trim());
    let mut logged = LOGGED.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(e) = logged.iter_mut().find(|e| e.level == level && e.source == source && e.text == text) {
        e.count = e.count.saturating_add(1);
    } else if logged.len() < MAX_DISTINCT {
        logged.push(Entry { level, source: source.to_owned(), text, count: 1 });
    } else {
        drop(logged);
        let mut dropped = LOGGED_DROPPED.lock().unwrap_or_else(PoisonError::into_inner);
        *dropped = dropped.saturating_add(1);
    }
}

fn shorten(text: &str) -> String {
    match text.char_indices().nth(MAX_LEN) {
        Some((cut, _)) => format!("{} …", &text[..cut]),
        None => text.to_owned(),
    }
}

/// Logger und Panic-Hook einrichten (vor `App::run`, damit auch Startfehler ankommen).
pub fn install() {
    if log::set_logger(&CAPTURE).is_ok() {
        log::set_max_level(log::LevelFilter::Warn);
    }
    let main = std::thread::current().id();
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let thread = std::thread::current();
        let mut text = panic_message(info.payload());
        if let Some(at) = info.location() {
            text = format!("{text} ({}:{})", at.file(), at.line());
        }
        if thread.id() == main {
            *MAIN_PANIC.lock().unwrap_or_else(PoisonError::into_inner) = Some(text);
        } else {
            let name = thread.name().unwrap_or("Thread");
            remember("panic", name, &text);
        }
        previous(info);
    }));
}

/// Text einer Panic-Nutzlast (`&str` oder `String`).
pub fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|s| (*s).to_owned())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "unbekannter Fehler".into())
}

/// Letzter Panic des UI-Threads (falls einer war).
pub fn main_panic() -> Option<String> {
    MAIN_PANIC.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

/// Alle Meldungen für den Bericht: Velts Ringpuffer (ab Warnung) und die `log`-Meldungen,
/// gleiche Texte zusammengefasst. Zweiter Wert: wie viele nicht mehr aufgenommen wurden.
pub fn entries() -> (Vec<Entry>, u64) {
    let (ring, _, ring_dropped) = vlog::entries_since(0, 200, Level::Warn);
    let mut out = group(&ring);
    out.extend(LOGGED.lock().unwrap_or_else(PoisonError::into_inner).iter().cloned());
    let dropped = ring_dropped + u64::from(*LOGGED_DROPPED.lock().unwrap_or_else(PoisonError::into_inner));
    (out, dropped)
}

/// Einträge des Ringpuffers nach Level, Ziel und Text zusammenfassen (Reihenfolge des ersten Auftretens).
fn group(ring: &[LogEntry]) -> Vec<Entry> {
    let mut out: Vec<Entry> = Vec::new();
    for e in ring {
        let level = match e.level {
            Level::Error if e.target == "panic" => "panic",
            Level::Error => "error",
            _ => "warn",
        };
        let text = shorten(e.msg.trim());
        match out.iter_mut().find(|o| o.level == level && o.source == e.target && o.text == text) {
            Some(o) => o.count = o.count.saturating_add(1),
            None => out.push(Entry { level, source: e.target.clone(), text, count: 1 }),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(seq: u64, level: Level, target: &str, msg: &str) -> LogEntry {
        LogEntry { seq, ts_ms: 0, level, target: target.into(), msg: msg.into(), fields: Vec::new() }
    }

    #[test]
    fn gleiche_meldungen_werden_gezaehlt() {
        let ring = [
            entry(1, Level::Warn, "state", "Signal::new im View"),
            entry(2, Level::Error, "panic", "View: boom"),
            entry(3, Level::Warn, "state", "Signal::new im View"),
            entry(4, Level::Error, "error", "Datei fehlt"),
        ];
        let g = group(&ring);
        assert_eq!(g.len(), 3);
        assert_eq!((g[0].level, g[0].count), ("warn", 2));
        assert_eq!((g[1].level, g[1].source.as_str()), ("panic", "panic"));
        assert_eq!(g[2].level, "error");
    }

    #[test]
    fn lange_meldungen_werden_gekuerzt() {
        let long = "ä".repeat(MAX_LEN + 10);
        let short = shorten(&long);
        assert_eq!(short.chars().count(), MAX_LEN + 2);
        assert!(short.ends_with(" …"));
        assert_eq!(shorten("kurz"), "kurz");
    }
}
