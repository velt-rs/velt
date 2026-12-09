//! Strukturierte Logs: Ringpuffer (für `logs` im Devtools-Endpunkt) + Ausgabe auf stderr.
//!
//! `VELT_LOG` steuert die Ausgabe:
//! - `VELT_LOG=json` → eine JSON-Zeile je Meldung (für KI-Agents und Log-Sammler)
//! - `VELT_LOG=debug|info|warn|error|off` → Mindest-Level (Vorgabe `info`)
//! - kombinierbar: `VELT_LOG=json,debug`
//!
//! ```ignore
//! use velt::ui::devtools::log;
//! log::info("Sync fertig");
//! log::warn(format!("{n} Einträge übersprungen"));
//! ```

use std::collections::VecDeque;
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

use super::json::Json;

/// Schweregrad einer Meldung.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Level {
    Debug,
    Info,
    Warn,
    Error,
}

impl Level {
    pub fn as_str(self) -> &'static str {
        match self {
            Level::Debug => "debug",
            Level::Info => "info",
            Level::Warn => "warn",
            Level::Error => "error",
        }
    }

    pub fn parse(s: &str) -> Option<Level> {
        match s.trim().to_ascii_lowercase().as_str() {
            "debug" | "trace" => Some(Level::Debug),
            "info" => Some(Level::Info),
            "warn" | "warning" => Some(Level::Warn),
            "error" | "err" => Some(Level::Error),
            _ => None,
        }
    }
}

/// Ein Eintrag im Ringpuffer.
#[derive(Clone, Debug, PartialEq)]
pub struct LogEntry {
    /// Laufende Nummer (für `logs --since`).
    pub seq: u64,
    /// Unix-Zeit in Millisekunden.
    pub ts_ms: u64,
    pub level: Level,
    /// Herkunft: `app`, `panic`, `error`, `headless`, `devtools`, …
    pub target: String,
    pub msg: String,
    /// Zusätzliche Felder (z. B. `element`, `hint`, `location`).
    pub fields: Vec<(String, Json)>,
}

impl LogEntry {
    pub fn to_json(&self) -> Json {
        let mut o = Json::obj()
            .with("seq", self.seq)
            .with("ts", self.ts_ms)
            .with("level", self.level.as_str())
            .with("target", self.target.as_str())
            .with("msg", self.msg.as_str());
        for (k, v) in &self.fields {
            o.set(k, v.clone());
        }
        o
    }

    /// Menschenlesbar, so wie Velt bisher auf stderr schreibt (`velt headless: …`).
    pub fn to_text(&self) -> String {
        let mut s = match self.target.as_str() {
            "" | "velt" => format!("velt: {}", self.msg),
            "app" => format!("app [{}]: {}", self.level.as_str(), self.msg),
            t => format!("velt {t}: {}", self.msg),
        };
        for (k, v) in &self.fields {
            let label = match k.as_str() {
                "element" => "Element",
                "hint" => "Hinweis",
                _ => continue,
            };
            let text = v.as_str().map(str::to_string).unwrap_or_else(|| v.to_string());
            s.push_str(&format!("\n  {label}: {text}"));
        }
        s
    }
}

/// Größe des Ringpuffers.
const CAPACITY: usize = 500;

struct Ring {
    entries: VecDeque<LogEntry>,
    next_seq: u64,
    dropped: u64,
}

static RING: Mutex<Ring> = Mutex::new(Ring { entries: VecDeque::new(), next_seq: 1, dropped: 0 });

#[derive(Clone, Copy, Debug)]
struct Config {
    json: bool,
    min: Option<Level>,
}

fn config() -> Config {
    static CFG: OnceLock<Config> = OnceLock::new();
    *CFG.get_or_init(|| parse_config(std::env::var("VELT_LOG").ok().as_deref()))
}

fn parse_config(v: Option<&str>) -> Config {
    let mut cfg = Config { json: false, min: Some(Level::Info) };
    for part in v.unwrap_or("").split([',', ' ']).map(str::trim).filter(|p| !p.is_empty()) {
        match part.to_ascii_lowercase().as_str() {
            "json" => cfg.json = true,
            "text" => cfg.json = false,
            "off" | "none" | "quiet" => cfg.min = None,
            p => {
                if let Some(l) = Level::parse(p) {
                    cfg.min = Some(l);
                }
            }
        }
    }
    cfg
}

/// Gibt `VELT_LOG=json` vor? (Dann schreiben auch Headless-Runner & Co. JSON-Zeilen.)
pub fn json_output() -> bool {
    config().json
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// Meldung mit Zusatzfeldern: landet im Ringpuffer und – je nach `VELT_LOG` – auf stderr.
pub fn log_with(level: Level, target: &str, msg: &str, fields: Vec<(String, Json)>) -> u64 {
    let entry = {
        let mut ring = RING.lock().unwrap_or_else(|e| e.into_inner());
        let seq = ring.next_seq;
        ring.next_seq += 1;
        let entry = LogEntry { seq, ts_ms: now_ms(), level, target: target.to_string(), msg: msg.to_string(), fields };
        if ring.entries.len() >= CAPACITY {
            ring.entries.pop_front();
            ring.dropped += 1;
        }
        ring.entries.push_back(entry.clone());
        entry
    };
    let cfg = config();
    if cfg.min.is_some_and(|m| level >= m) {
        if cfg.json {
            eprintln!("{}", entry.to_json());
        } else {
            eprintln!("{}", entry.to_text());
        }
    }
    entry.seq
}

/// Meldung ohne Zusatzfelder.
pub fn log(level: Level, target: &str, msg: &str) -> u64 {
    log_with(level, target, msg, Vec::new())
}

/// Nur in den Ringpuffer (ohne stderr) – z. B. für Meldungen, die schon anders ausgegeben wurden.
pub fn record(level: Level, target: &str, msg: &str, fields: Vec<(String, Json)>) -> u64 {
    let mut ring = RING.lock().unwrap_or_else(|e| e.into_inner());
    let seq = ring.next_seq;
    ring.next_seq += 1;
    if ring.entries.len() >= CAPACITY {
        ring.entries.pop_front();
        ring.dropped += 1;
    }
    ring.entries.push_back(LogEntry {
        seq,
        ts_ms: now_ms(),
        level,
        target: target.to_string(),
        msg: msg.to_string(),
        fields,
    });
    seq
}

/// App-Meldung (Ziel `app`) – Debug.
pub fn debug(msg: impl AsRef<str>) {
    log(Level::Debug, "app", msg.as_ref());
}

/// App-Meldung (Ziel `app`) – Info.
pub fn info(msg: impl AsRef<str>) {
    log(Level::Info, "app", msg.as_ref());
}

/// App-Meldung (Ziel `app`) – Warnung.
pub fn warn(msg: impl AsRef<str>) {
    log(Level::Warn, "app", msg.as_ref());
}

/// App-Meldung (Ziel `app`) – Fehler (erscheint nicht als Hinweis im Fenster; dafür `report_error`).
pub fn error(msg: impl AsRef<str>) {
    log(Level::Error, "app", msg.as_ref());
}

/// Einträge nach `since` (exklusiv), höchstens `limit`, ab Level `min`: mit `since == 0` die
/// neuesten (`tail`), sonst die ältesten danach (seitenweises Mitlesen ohne Lücken).
/// Liefert (Einträge, letzte vergebene Nummer, insgesamt verdrängte Einträge).
pub fn entries_since(since: u64, limit: usize, min: Level) -> (Vec<LogEntry>, u64, u64) {
    let ring = RING.lock().unwrap_or_else(|e| e.into_inner());
    let matching: Vec<&LogEntry> = ring.entries.iter().filter(|e| e.seq > since && e.level >= min).collect();
    let skip = if since == 0 { matching.len().saturating_sub(limit) } else { 0 };
    let out = matching.into_iter().skip(skip).take(limit).cloned().collect();
    (out, ring.next_seq - 1, ring.dropped)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_parsing() {
        let c = parse_config(Some("json,debug"));
        assert!(c.json);
        assert_eq!(c.min, Some(Level::Debug));
        let c = parse_config(Some("off"));
        assert_eq!(c.min, None);
        let c = parse_config(None);
        assert!(!c.json);
        assert_eq!(c.min, Some(Level::Info));
    }

    #[test]
    fn ring_and_formats() {
        // Sicherstellen, dass `a - 1 > 0` ist (since = 0 hieße „die neuesten“).
        record(Level::Debug, "test-ring", "start", Vec::new());
        let a = record(Level::Info, "test-ring", "eins", Vec::new());
        let b = record(
            Level::Error,
            "panic",
            "Klick-Handler: boom",
            vec![("element".into(), Json::from("Button \"+1\"")), ("hint".into(), Json::from("prüfen"))],
        );
        let (all, last, _) = entries_since(a - 1, 100, Level::Debug);
        assert!(last >= b);
        assert!(all.iter().any(|e| e.seq == a && e.msg == "eins"));
        let (errs, _, _) = entries_since(a - 1, 100, Level::Error);
        let e = errs.iter().find(|e| e.seq == b).unwrap();
        assert_eq!(e.to_text(), "velt panic: Klick-Handler: boom\n  Element: Button \"+1\"\n  Hinweis: prüfen");
        let j = e.to_json();
        assert_eq!(j.get("level").and_then(Json::as_str), Some("error"));
        assert_eq!(j.get("element").and_then(Json::as_str), Some("Button \"+1\""));
        let (first, _, _) = entries_since(a - 1, 1, Level::Debug);
        assert_eq!(first.len(), 1);
        assert_eq!(first[0].seq, a, "mit since > 0 kommen die ältesten zuerst");
        let (tail, _, _) = entries_since(0, 1, Level::Debug);
        assert_eq!(tail.len(), 1);
        assert!(tail[0].seq >= b, "since = 0 liefert die neuesten");
    }
}
