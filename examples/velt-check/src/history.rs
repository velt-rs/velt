//! Startverlauf: jeder Start von Velt Check (mit Fenster) merkt sich Startzeit und langsame Phasen in
//! einer kleinen Datei im Temp-Ordner. Der Bericht zeigt die letzten Starts – kalt nach dem
//! Hochfahren, nach dem Herunterladen, warm –, ohne dass jemand Zeiten abschreiben muss.

use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};
use velt::prelude::*;

use crate::platform;

/// So viele Starts bleiben in der Datei.
const KEEP: usize = 12;
/// Kürzere Phasen lässt der Verlauf weg (der aktuelle Start steht vollständig im Bericht).
pub const SLOW_PHASE_MS: f32 = 10.0;
const FILE_NAME: &str = "velt-check-starts.txt";
/// Kennung der Zeilen; ändert sich das Format, werden alte Zeilen übergangen.
const TAG: &str = "v1";

/// Ein Start.
#[derive(Clone, Debug, PartialEq)]
pub struct Start {
    pub unix: u64,
    /// `App::run` bis zum ersten sichtbaren Frame.
    pub first_frame_ms: f32,
    /// Prozessstart bis zum ersten sichtbaren Frame.
    pub process_ms: Option<f32>,
    /// Sekunden seit dem Hochfahren des PCs.
    pub uptime_s: Option<u64>,
    /// Grafikschnittstelle des Fensters (`Vulkan`, `Dx12` …).
    pub backend: String,
    /// Version von Velt Check (Commit).
    pub commit: String,
    /// Langsame Phasen: (Name, Hintergrund-Thread, ms).
    pub phases: Vec<(String, bool, f32)>,
    /// Dieser Lauf (nicht gespeichert).
    pub current: bool,
}

impl Start {
    fn to_line(&self) -> String {
        let phases: Vec<String> = self
            .phases
            .iter()
            .map(|(name, bg, ms)| format!("{}{}={ms:.1}", if *bg { "bg:" } else { "" }, clean(name)))
            .collect();
        format!(
            "{TAG}\t{}\t{:.1}\t{}\t{}\t{}\t{}\t{}",
            self.unix,
            self.first_frame_ms,
            self.process_ms.map_or_else(|| "-".into(), |m| format!("{m:.1}")),
            self.uptime_s.map_or_else(|| "-".into(), |s| s.to_string()),
            clean(&self.backend),
            clean(&self.commit),
            phases.join(";")
        )
    }

    fn from_line(line: &str) -> Option<Start> {
        let mut f = line.split('\t');
        if f.next()? != TAG {
            return None;
        }
        let unix = f.next()?.parse().ok()?;
        let first_frame_ms = f.next()?.parse().ok()?;
        let process_ms = f.next()?.parse().ok();
        let uptime_s = f.next()?.parse().ok();
        let backend = f.next()?.to_owned();
        let commit = f.next()?.to_owned();
        let phases = f
            .next()
            .unwrap_or_default()
            .split(';')
            .filter_map(|p| {
                let (name, ms) = p.rsplit_once('=')?;
                let (name, bg) = match name.strip_prefix("bg:") {
                    Some(n) => (n, true),
                    None => (name, false),
                };
                Some((name.to_owned(), bg, ms.parse().ok()?))
            })
            .collect();
        Some(Start { unix, first_frame_ms, process_ms, uptime_s, backend, commit, phases, current: false })
    }
}

/// Trenner der Datei aus Namen entfernen.
fn clean(s: &str) -> String {
    s.replace(['\t', ';', '=', '\n', '\r'], " ")
}

fn path() -> PathBuf {
    std::env::temp_dir().join(FILE_NAME)
}

/// Frühere Starts plus dieser (der letzte Eintrag), sobald [`record`] fertig ist.
static STARTS: OnceLock<Vec<Start>> = OnceLock::new();

/// Alle bekannten Starts, ältester zuerst; leer, solange dieser Start noch nicht eingetragen ist.
pub fn starts() -> Vec<Start> {
    STARTS.get().cloned().unwrap_or_default()
}

/// Diesen Start eintragen (einmal, nach dem ersten sichtbaren Frame; im Hintergrund).
pub fn record(first_frame_ms: f32, before_main_ms: Option<f64>) {
    // Die Neustarts der Startzeit-Messung beenden sich vor dem zweiten Frame – zur Sicherheit trotzdem.
    if std::env::var_os("VELT_BENCH_STARTUP").is_some() || first_frame_ms <= 0.0 {
        return;
    }
    let phases = startup_phases()
        .into_iter()
        .filter(|p| p.ms >= SLOW_PHASE_MS)
        .map(|p| (p.name.to_owned(), p.background, p.ms))
        .collect();
    let current = Start {
        unix: SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs()),
        first_frame_ms,
        process_ms: before_main_ms.map(|b| first_frame_ms + b as f32),
        uptime_s: platform::uptime_s(),
        backend: gpu_info().map(|g| g.backend).unwrap_or_default(),
        commit: env!("VELT_CHECK_COMMIT").to_owned(),
        phases,
        current: true,
    };
    let _ = std::thread::Builder::new().name("velt-check-verlauf".into()).spawn(move || {
        let file = path();
        let mut starts: Vec<Start> =
            std::fs::read_to_string(&file).unwrap_or_default().lines().filter_map(Start::from_line).collect();
        starts.push(current);
        let skip = starts.len().saturating_sub(KEEP);
        starts.drain(..skip);
        let text: String = starts.iter().map(|s| s.to_line() + "\n").collect();
        let _ = std::fs::write(&file, text);
        let _ = STARTS.set(starts);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zeile_hin_und_zurueck() {
        let s = Start {
            unix: 1_797_000_000,
            first_frame_ms: 1032.8,
            process_ms: Some(1062.6),
            uptime_s: Some(95),
            backend: "Vulkan".into(),
            commit: "9a8c1bf".into(),
            phases: vec![("Fenster anlegen".into(), false, 640.2), ("GPU wählen (Vulkan)".into(), true, 310.0)],
            current: true,
        };
        let back = Start::from_line(&s.to_line()).expect("lesbar");
        assert_eq!(back, Start { current: false, ..s });
        assert!(Start::from_line("v0\t1\t2").is_none());
        assert!(Start::from_line("kaputt").is_none());
    }

    #[test]
    fn trenner_in_namen_stoeren_nicht() {
        let s = Start {
            unix: 1,
            first_frame_ms: 2.0,
            process_ms: None,
            uptime_s: None,
            backend: String::new(),
            commit: "x".into(),
            phases: vec![("a=b;c".into(), false, 12.0)],
            current: false,
        };
        let back = Start::from_line(&s.to_line()).expect("lesbar");
        assert_eq!(back.phases, vec![("a b c".to_owned(), false, 12.0)]);
        assert_eq!(back.process_ms, None);
    }
}
