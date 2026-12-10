//! Start fehlgeschlagen oder abgestürzt: Bericht trotzdem sichern, in die Zwischenablage legen und
//! in einer Meldung zeigen – nie still beenden.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::Duration;
use velt::prelude::*;

use crate::platform;
use crate::report::{self, Facts, Outcome};

/// Nur eine Absturzmeldung je Lauf.
static REPORTED: AtomicBool = AtomicBool::new(false);

/// Für Läufe mit Fenster (nicht headless).
pub fn install() {
    // Fatale Startfehler (keine GPU, kein Bildschirm) meldet Velt über den Fehler-Hook und beendet
    // dann das Programm – das passiert immer, bevor die App eine GPU hat. Spätere Meldungen
    // (abgefangene Panics, report_error) zeigt Velt im Fenster; sie stehen im Bericht.
    set_error_hook(|message| {
        if gpu_info().is_none() {
            startup_failed(message);
        }
    });
    platform::install_crash_filter();
}

pub fn startup_failed(error: &str) {
    deliver("Velt Check konnte nicht starten.", error, Outcome::StartupFailed(error.to_owned()));
}

pub fn run_panicked(error: &str) {
    deliver("Velt Check wurde wegen eines Fehlers beendet.", error, Outcome::Crashed(error.to_owned()));
}

/// Windows: unbehandelte Ausnahme (z. B. Zugriffsverletzung im Grafiktreiber), aus beliebigem Thread.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn hard_crash(code: u32, address: usize) {
    if REPORTED.swap(true, Ordering::SeqCst) {
        return;
    }
    let error = format!("{} (Ausnahme 0x{code:08X} an 0x{address:X})", exception_name(code));
    // Der abgestürzte Thread kann Sperren halten: den Bericht in einem frischen Thread bauen und
    // nicht ewig darauf warten.
    let (tx, rx) = mpsc::channel();
    let job = error.clone();
    let spawned = std::thread::Builder::new().name("velt-check-absturz".into()).spawn(move || {
        let _ = tx.send(save_and_copy(&report::render(&Facts::base(Outcome::Crashed(job)))));
    });
    let stored = spawned.ok().and_then(|_| rx.recv_timeout(Duration::from_secs(4)).ok());
    show("Velt Check ist abgestürzt.", &error, stored);
}

fn exception_name(code: u32) -> &'static str {
    match code {
        0xC000_0005 => "Zugriffsverletzung",
        0xC000_001D => "Unbekannter Prozessorbefehl",
        0xC000_00FD => "Stapelüberlauf",
        0xC000_0094 => "Division durch null",
        0xC000_0409 => "Sicherheitsprüfung fehlgeschlagen",
        0xC000_0374 => "Speicher beschädigt",
        _ => "Unbehandelte Ausnahme",
    }
}

/// (gespeichert unter, in der Zwischenablage)
type Stored = (Result<String, String>, bool);

fn save_and_copy(text: &str) -> Stored {
    let saved = report::save(text).map(|p| p.display().to_string());
    (saved, report::copy(text))
}

fn deliver(headline: &str, error: &str, outcome: Outcome) {
    if REPORTED.swap(true, Ordering::SeqCst) {
        return;
    }
    let text = report::render(&Facts::base(outcome));
    eprintln!("{text}");
    let stored = save_and_copy(&text);
    show(headline, error, Some(stored));
}

fn show(headline: &str, error: &str, stored: Option<Stored>) {
    let mut msg = format!("{headline}\n\nFehler: {}\n\n", shorten(error, 700));
    match stored {
        Some((saved, copied)) => {
            if copied {
                msg.push_str(
                    "Der Bericht liegt in der Zwischenablage: Füge ihn mit Strg+V in deine Nachricht ein.\n\n",
                );
            }
            match saved {
                Ok(path) => msg.push_str(&format!("Er wurde außerdem gespeichert unter:\n{path}")),
                Err(e) => msg.push_str(&format!("Speichern ging nicht ({e}). Kopiere diese Meldung mit Strg+C.")),
            }
        }
        None => msg.push_str("Der Bericht konnte nicht erstellt werden. Kopiere diese Meldung mit Strg+C."),
    }
    platform::message_box("Velt Check", &msg);
}

fn shorten(text: &str, max: usize) -> String {
    match text.char_indices().nth(max) {
        Some((cut, _)) => format!("{} …", &text[..cut]),
        None => text.to_owned(),
    }
}
