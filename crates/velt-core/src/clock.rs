//! Uhr für alles, was in der UI von der Zeit abhängt: Timer (`set_timeout`), Tooltips, Doppelklick,
//! Cursor-Blinken, Scroll-Schwung, Fehlerhinweise, `Cx::time`.
//!
//! Normalerweise ist das die echte Uhr. `velt::testing` schaltet je Thread auf eine **virtuelle**
//! Uhr um, die nur weiterläuft, wenn der Test es sagt (ein fester Schritt je Frame). Damit sehen
//! UI-Tests auf jeder Maschine dieselben Zeitpunkte: eine Animation ist nach 30 Frames genau
//! dort, wo sie nach 30 Frames sein soll – egal, wie schnell der Rechner ist.
//!
//! Zeitmessung für Statistiken (Frame-Zeiten, Ladezeiten) gehört ebenfalls hierher, sobald die
//! Werte in der UI sichtbar werden können (`Cx::stats`) – virtuell vergeht beim Rechnen keine Zeit.

use std::cell::Cell;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Kalenderzeit der virtuellen Uhr beim Einschalten: 15. Januar 2026, 12:00 UTC.
const VIRTUAL_EPOCH_SECS: u64 = 1_768_478_400;

thread_local! {
    /// (virtuelles Jetzt, virtuelle Kalenderzeit) – `None` = echte Uhr.
    static VIRTUAL: Cell<Option<(Instant, SystemTime)>> = const { Cell::new(None) };
}

/// Jetzt – echt oder (in Tests mit virtueller Uhr) virtuell.
#[inline]
pub fn now() -> Instant {
    match VIRTUAL.with(Cell::get) {
        Some((t, _)) => t,
        None => Instant::now(),
    }
}

/// Kalenderzeit – echt oder virtuell (fest: 15.01.2026 12:00 UTC plus die virtuell vergangene Zeit).
/// Für „heute“ im Kalender, Zeitstempel in der UI usw.
pub fn system_now() -> SystemTime {
    match VIRTUAL.with(Cell::get) {
        Some((_, s)) => s,
        None => SystemTime::now(),
    }
}

/// Virtuelle Uhr für diesen Thread einschalten. Sie beginnt bei der echten Zeit von jetzt und
/// steht danach still, bis [`advance`] sie weiterstellt. Ist sie schon an, passiert nichts.
pub fn freeze() {
    VIRTUAL.with(|v| {
        if v.get().is_none() {
            v.set(Some((Instant::now(), UNIX_EPOCH + Duration::from_secs(VIRTUAL_EPOCH_SECS))));
        }
    });
}

/// Virtuelle Uhr um `d` weiterstellen (ohne Wirkung bei echter Uhr).
pub fn advance(d: Duration) {
    VIRTUAL.with(|v| {
        if let Some((t, s)) = v.get() {
            v.set(Some((t + d, s + d)));
        }
    });
}

/// Kalenderzeit der virtuellen Uhr festlegen, z. B. für Tests rund um „heute“ (ohne Wirkung bei
/// echter Uhr).
pub fn set_system_now(at: SystemTime) {
    VIRTUAL.with(|v| {
        if let Some((t, _)) = v.get() {
            v.set(Some((t, at)));
        }
    });
}

/// Zurück zur echten Uhr.
pub fn unfreeze() {
    VIRTUAL.with(|v| v.set(None));
}

/// Läuft auf diesem Thread die virtuelle Uhr?
pub fn is_frozen() -> bool {
    VIRTUAL.with(|v| v.get().is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn virtual_clock_only_moves_when_told() {
        assert!(!is_frozen());
        freeze();
        let t0 = now();
        let s0 = system_now();
        assert_eq!(s0, UNIX_EPOCH + Duration::from_secs(VIRTUAL_EPOCH_SECS));
        std::thread::sleep(Duration::from_millis(5));
        assert_eq!(now(), t0, "steht still");
        advance(Duration::from_millis(16));
        assert_eq!(now(), t0 + Duration::from_millis(16));
        assert_eq!(system_now(), s0 + Duration::from_millis(16));
        freeze();
        assert_eq!(now(), t0 + Duration::from_millis(16), "zweites freeze setzt nicht zurück");
        // Andere Threads behalten die echte Uhr.
        let other = std::thread::spawn(is_frozen).join().unwrap();
        assert!(!other);
        unfreeze();
        assert!(!is_frozen());
        assert!(now() >= t0);
    }
}
