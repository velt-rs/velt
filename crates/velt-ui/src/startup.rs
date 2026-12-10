//! Wofür braucht der Start seine Zeit? Die Shell trägt jede Phase bis zum ersten sichtbaren Frame
//! ein – auch die der Hintergrund-Threads (Schriften, GPU), die parallel zum Fenster laufen.
//!
//! Immer an und billig: ein paar Dutzend Einträge, einmal je Start.

use std::sync::{Mutex, PoisonError};

/// Eine Phase des App-Starts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StartupPhase {
    /// Was passiert ist, z. B. `wgpu::Instance`, `Fenster anlegen` oder `erster Frame (GPU)`.
    pub name: &'static str,
    /// `true`: lief in einem Hintergrund-Thread parallel zum UI-Thread (kostet nur, wenn der
    /// UI-Thread darauf wartet – das zeigen die Phasen `… abwarten`).
    pub background: bool,
    /// Dauer in Millisekunden.
    pub ms: f32,
    /// Ende der Phase in Millisekunden seit `App::run`. Die Phase `vor App::run` (Laden des
    /// Programms bis `main` und `App::run`) endet bei 0.
    pub end_ms: f32,
}

/// Mehr Phasen hat kein Start; schützt vor Wachstum, falls die Shell später weiter einträgt.
const MAX_PHASES: usize = 64;

static PHASES: Mutex<Vec<StartupPhase>> = Mutex::new(Vec::new());

/// Die Phasen des App-Starts in der Reihenfolge, in der sie fertig wurden – leer, solange noch
/// keine gemessen ist (headless gibt es keine).
///
/// ```ignore
/// for p in startup_phases() {
///     println!("{:<28} {:>6.1} ms{}", p.name, p.ms, if p.background { "  (Hintergrund)" } else { "" });
/// }
/// ```
pub fn startup_phases() -> Vec<StartupPhase> {
    PHASES.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

/// Shell: eine Startphase eintragen.
#[doc(hidden)]
pub fn record_startup_phase(phase: StartupPhase) {
    let mut phases = PHASES.lock().unwrap_or_else(PoisonError::into_inner);
    if phases.len() < MAX_PHASES {
        phases.push(phase);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phasen_werden_begrenzt_gesammelt() {
        for i in 0..(MAX_PHASES + 10) {
            record_startup_phase(StartupPhase { name: "x", background: i % 2 == 0, ms: 1.0, end_ms: i as f32 });
        }
        let phases = startup_phases();
        assert_eq!(phases.len(), MAX_PHASES);
        assert_eq!(phases[3].end_ms, 3.0);
    }
}
