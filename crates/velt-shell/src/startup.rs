//! Startphasen messen: jede Phase landet in [`velt_ui::startup_phases`] (immer, billig) und mit
//! `VELT_TRACE=1` zusätzlich auf stderr. Unter Windows hat eine GUI-App keine Konsole – dort ist
//! `startup_phases()` der einzige Weg, den Start zu verstehen (Velt Check schreibt ihn in den Bericht).

use std::time::Instant;
use velt_ui::{StartupPhase, record_startup_phase};

/// Uhr des App-Starts (`Copy`: geht in die Hintergrund-Threads mit).
#[derive(Clone, Copy)]
pub(crate) struct StartClock {
    /// `App::run` – Nullpunkt aller Phasen.
    pub start: Instant,
    /// `VELT_TRACE` gesetzt: jede Phase auch auf stderr.
    pub trace: bool,
    /// Phasen in [`velt_ui::startup_phases`] eintragen (nicht beim Wecken der GPU nach dem Start).
    pub record: bool,
}

impl StartClock {
    pub fn new(start: Instant) -> Self {
        Self { start, trace: std::env::var_os("VELT_TRACE").is_some(), record: true }
    }

    /// Millisekunden seit `App::run`.
    pub fn elapsed_ms(&self) -> f32 {
        self.start.elapsed().as_secs_f32() * 1000.0
    }

    /// Phase `name` von `from` bis jetzt eintragen; gibt „jetzt“ zurück (Beginn der nächsten Phase).
    pub fn phase(&self, name: &'static str, background: bool, from: Instant) -> Instant {
        let now = Instant::now();
        let ms = now.duration_since(from).as_secs_f32() * 1000.0;
        let end_ms = now.duration_since(self.start).as_secs_f32() * 1000.0;
        self.record(StartupPhase { name, background, ms, end_ms });
        now
    }

    /// Fertig gemessene Phase eintragen (z. B. die Zeit vor `App::run`).
    pub fn record(&self, phase: StartupPhase) {
        if self.trace {
            eprintln!(
                "velt trace: {}{:<28} {:>7.1} ms   (total {:>6.1} ms)",
                if phase.background { "[bg] " } else { "" },
                phase.name,
                phase.ms,
                phase.end_ms
            );
        }
        if self.record {
            record_startup_phase(phase);
        }
    }
}

/// Maschinenlesbar für `VELT_BENCH_STARTUP` (Velt Check und `scripts/bench.sh` lesen stderr).
pub(crate) fn print_phases() {
    for p in velt_ui::startup_phases() {
        eprintln!(
            "velt-startup-phase: bg={} ms={:.1} end_ms={:.1} name={}",
            u8::from(p.background),
            p.ms,
            p.end_ms,
            p.name
        );
    }
}
