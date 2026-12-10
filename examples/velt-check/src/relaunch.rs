//! Startzeit messen: Velt Check startet sich selbst mit `VELT_BENCH_STARTUP=1` neu. Velt meldet dann
//! nach dem ersten sichtbaren Frame Zeit, Speicher und Startphasen auf stderr und beendet sich.
//! Unter Windows zusätzlich mit DirectX 12 und mit Vulkan + DirectX 12 in einer Instanz (so wählte
//! Velt bis 0.2 die GPU) – zum Vergleich der Schnittstellen auf genau diesem PC.

use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Eine Startphase aus einem Neustart.
#[derive(Clone, Debug, PartialEq)]
pub struct Phase {
    pub name: String,
    pub background: bool,
    pub ms: f32,
    pub end_ms: f32,
}

/// Ein Neustart: Zeit bis zum ersten Frame, Speicher und Phasen.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Launch {
    /// `App::run` bis zum ersten sichtbaren Frame.
    pub run_ms: f32,
    /// Prozessstart bis zum ersten sichtbaren Frame.
    pub process_ms: Option<f32>,
    /// Working Set (Windows) bzw. RSS beim ersten Frame.
    pub memory_kib: Option<u64>,
    pub phases: Vec<Phase>,
}

/// Neustarts mit einer Einstellung.
#[derive(Clone, Debug, PartialEq)]
pub struct Variant {
    /// Schlüssel im Bericht: `standard`, `dx12`, `vulkan_dx12`.
    pub key: &'static str,
    pub launches: Vec<Launch>,
    pub error: Option<String>,
}

impl Variant {
    /// Der mittlere Neustart (nach Startzeit).
    pub fn median(&self) -> Option<&Launch> {
        let mut sorted: Vec<&Launch> = self.launches.iter().collect();
        sorted.sort_by(|a, b| a.run_ms.total_cmp(&b.run_ms));
        sorted.get(sorted.len() / 2).copied()
    }
}

/// Wie oft Velt Check sich ohne besondere Einstellung neu startet.
const STANDARD_RUNS: usize = 3;
/// Hängt ein Neustart (Treiber, Dialog), wird er nach dieser Zeit beendet.
const TIMEOUT: Duration = Duration::from_secs(20);

/// (Schlüssel, `WGPU_BACKEND`, Anzahl)
fn plan() -> Vec<(&'static str, Option<&'static str>, usize)> {
    let mut plan = vec![("standard", None, STANDARD_RUNS)];
    if cfg!(windows) {
        plan.push(("dx12", Some("dx12"), 1));
        plan.push(("vulkan_dx12", Some("vulkan,dx12"), 1));
    }
    plan
}

/// Alle geplanten Neustarts (für die Fortschrittsanzeige).
pub fn planned() -> usize {
    plan().iter().map(|(_, _, n)| n).sum()
}

/// Alle Neustarts nacheinander; `done` nach jedem einzelnen.
pub fn measure(mut done: impl FnMut()) -> Vec<Variant> {
    let exe = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(e) => {
            return vec![Variant {
                key: "standard",
                launches: Vec::new(),
                error: Some(format!("Programmpfad unbekannt: {e}")),
            }];
        }
    };
    let mut out = Vec::new();
    for (key, backend, runs) in plan() {
        let mut variant = Variant { key, launches: Vec::new(), error: None };
        for _ in 0..runs {
            match launch(&exe, backend) {
                Ok(l) => variant.launches.push(l),
                Err(e) => variant.error = Some(e),
            }
            done();
            if variant.error.is_some() {
                break;
            }
        }
        out.push(variant);
    }
    out
}

fn launch(exe: &Path, backend: Option<&str>) -> Result<Launch, String> {
    let mut cmd = Command::new(exe);
    cmd.env("VELT_BENCH_STARTUP", "1")
        .env("VELT_QUIET", "1")
        .env_remove("VELT_TRACE")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    match backend {
        Some(b) => cmd.env("WGPU_BACKEND", b),
        None => cmd.env_remove("WGPU_BACKEND"),
    };
    let mut child = cmd.spawn().map_err(|e| format!("Neustart ging nicht: {e}"))?;
    let reader = child.stderr.take().map(|mut err| {
        std::thread::spawn(move || {
            let mut text = String::new();
            let _ = err.read_to_string(&mut text);
            text
        })
    });
    let deadline = Instant::now() + TIMEOUT;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(15)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
        }
    };
    let text = reader.and_then(|r| r.join().ok()).unwrap_or_default();
    let Some(status) = status else {
        return Err(format!("Neustart hing länger als {} s", TIMEOUT.as_secs()));
    };
    parse(&text).ok_or_else(|| {
        let last = text.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("keine Ausgabe");
        format!("keine Startzeit gemeldet ({status}): {}", last.trim())
    })
}

/// `velt-startup:`- und `velt-startup-phase:`-Zeilen lesen (Format: velt-shell `startup.rs`).
pub fn parse(text: &str) -> Option<Launch> {
    let field = |line: &str, key: &str| -> Option<String> {
        line.split_whitespace().find_map(|w| w.strip_prefix(key).and_then(|v| v.strip_prefix('='))).map(str::to_owned)
    };
    let mut launch: Option<Launch> = None;
    let mut phases = Vec::new();
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("velt-startup:") {
            let run_ms = field(rest, "run_ms")?.parse().ok()?;
            let process_ms = field(rest, "process_ms").and_then(|v| v.parse::<f32>().ok()).filter(|v| *v >= 0.0);
            let memory_kib = field(rest, "rss_kb").and_then(|v| v.parse::<u64>().ok()).filter(|v| *v > 0);
            launch = Some(Launch { run_ms, process_ms, memory_kib, phases: Vec::new() });
        } else if let Some(rest) = line.strip_prefix("velt-startup-phase:") {
            let Some((head, name)) = rest.split_once(" name=") else { continue };
            let (Some(bg), Some(ms), Some(end)) = (field(head, "bg"), field(head, "ms"), field(head, "end_ms")) else {
                continue;
            };
            let (Ok(ms), Ok(end_ms)) = (ms.parse(), end.parse()) else { continue };
            phases.push(Phase { name: name.trim().to_owned(), background: bg == "1", ms, end_ms });
        }
    }
    let mut launch = launch?;
    launch.phases = phases;
    Some(launch)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ausgabe_wird_gelesen() {
        let text = "velt-startup: run_ms=312.4 process_ms=340.0 rss_kb=98304 footprint_kb=98304\n\
                    velt-startup-phase: bg=0 ms=28.1 end_ms=0.0 name=vor App::run\n\
                    velt-startup-phase: bg=1 ms=120.5 end_ms=130.2 name=GPU wählen (Vulkan)\n\
                    irgendwas anderes\n";
        let l = parse(text).expect("lesbar");
        assert_eq!(l.run_ms, 312.4);
        assert_eq!(l.process_ms, Some(340.0));
        assert_eq!(l.memory_kib, Some(98304));
        assert_eq!(l.phases.len(), 2);
        assert_eq!(l.phases[1].name, "GPU wählen (Vulkan)");
        assert!(l.phases[1].background);
        assert!(parse("velt-startup-phase: bg=0 ms=1 end_ms=1 name=x").is_none());
    }

    #[test]
    fn median_nach_startzeit() {
        let l = |ms| Launch { run_ms: ms, ..Launch::default() };
        let v = Variant { key: "standard", launches: vec![l(300.0), l(900.0), l(310.0)], error: None };
        assert_eq!(v.median().map(|l| l.run_ms), Some(310.0));
    }
}
