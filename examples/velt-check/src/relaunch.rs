//! Startzeit messen: Velt Check startet sich selbst mit `VELT_BENCH_STARTUP=1` neu. Velt meldet dann
//! nach dem ersten sichtbaren Frame Zeit, Speicher und Startphasen auf stderr und beendet sich.
//! Unter Windows zusätzlich mit DirectX 12 und mit Vulkan + DirectX 12 in einer Instanz (so wählte
//! Velt bis 0.2 die GPU) – zum Vergleich der Schnittstellen auf genau diesem PC.
//!
//! Ebenso die Fenstergröße: mit `VELT_BENCH_RESIZE=1` zieht Velt das Fenster selbst kleiner und
//! wieder größer und meldet jeden Schritt (Swapchain anpassen, zeichnen, anzeigen).

use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use velt::prelude::ResizeSample;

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
    /// Private Bytes (Windows) bzw. physischer Footprint (macOS) beim ersten Frame.
    pub private_kib: Option<u64>,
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

/// Neustarts zum Ziehen der Fenstergröße: (Schlüssel, `WGPU_BACKEND`).
fn resize_plan() -> Vec<(&'static str, Option<&'static str>)> {
    let mut plan = vec![("standard", None)];
    if cfg!(windows) {
        plan.push(("dx12", Some("dx12")));
    }
    plan
}

/// Alle geplanten Neustarts (für die Fortschrittsanzeige).
pub fn planned() -> usize {
    plan().iter().map(|(_, _, n)| n).sum::<usize>() + resize_plan().len()
}

/// Automatisches Ziehen der Fenstergröße in einem Neustart.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResizeRun {
    /// Schlüssel im Bericht: `standard`, `dx12`.
    pub key: &'static str,
    /// Grafikschnittstelle, die der Neustart gemeldet hat.
    pub backend: String,
    /// Schritte, deren Größenänderung nicht ankam.
    pub missed: u32,
    pub steps: Vec<ResizeSample>,
    pub error: Option<String>,
}

/// Die Fenstergröße je Grafikschnittstelle automatisch ziehen lassen; `done` nach jedem Neustart.
pub fn measure_resize(mut done: impl FnMut()) -> Vec<ResizeRun> {
    let Ok(exe) = std::env::current_exe() else { return Vec::new() };
    resize_plan()
        .into_iter()
        .map(|(key, backend)| {
            let run = match run_child(&exe, "VELT_BENCH_RESIZE", backend) {
                Ok((text, status)) => parse_resize(&text).map_or_else(
                    || ResizeRun { key, error: Some(no_output(&text, status)), ..ResizeRun::default() },
                    |r| ResizeRun { key, ..r },
                ),
                Err(e) => ResizeRun { key, error: Some(e), ..ResizeRun::default() },
            };
            done();
            run
        })
        .collect()
}

/// `velt-resize:`- und `velt-resize-step:`-Zeilen lesen (Format: velt-shell `resize_bench.rs`).
pub fn parse_resize(text: &str) -> Option<ResizeRun> {
    let mut run: Option<ResizeRun> = None;
    let mut steps = Vec::new();
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("velt-resize:") {
            run = Some(ResizeRun {
                backend: field(rest, "backend").unwrap_or_default(),
                missed: field(rest, "missed").and_then(|v| v.parse().ok()).unwrap_or(0),
                ..ResizeRun::default()
            });
        } else if let Some(rest) = line.strip_prefix("velt-resize-step:") {
            let us = |key: &str| field(rest, key).and_then(|v| v.parse::<u32>().ok());
            let (Some(configure_us), Some(frame_us)) = (us("configure_us"), us("frame_us")) else { continue };
            steps.push(ResizeSample {
                configure_us,
                frame_us,
                acquire_us: us("acquire_us").unwrap_or(0),
                present_us: us("present_us").unwrap_or(0),
                gap_us: us("gap_us").unwrap_or(0),
            });
        }
    }
    let mut run = run?;
    run.steps = steps;
    Some(run)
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
    let (text, status) = run_child(exe, "VELT_BENCH_STARTUP", backend)?;
    parse(&text).ok_or_else(|| no_output(&text, status))
}

fn no_output(text: &str, status: std::process::ExitStatus) -> String {
    let last = text.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("keine Ausgabe");
    format!("keine Messung gemeldet ({status}): {}", last.trim())
}

/// Velt Check mit `mode=1` neu starten und stderr einsammeln.
fn run_child(exe: &Path, mode: &str, backend: Option<&str>) -> Result<(String, std::process::ExitStatus), String> {
    let mut cmd = Command::new(exe);
    cmd.env(mode, "1")
        .env("VELT_QUIET", "1")
        .env_remove("VELT_TRACE")
        .env_remove(if mode == "VELT_BENCH_STARTUP" { "VELT_BENCH_RESIZE" } else { "VELT_BENCH_STARTUP" })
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
    Ok((text, status))
}

/// Wert `key=…` aus einer Zeile mit Leerzeichen-getrennten Feldern.
fn field(line: &str, key: &str) -> Option<String> {
    line.split_whitespace().find_map(|w| w.strip_prefix(key).and_then(|v| v.strip_prefix('='))).map(str::to_owned)
}

/// `velt-startup:`- und `velt-startup-phase:`-Zeilen lesen (Format: velt-shell `startup.rs`).
pub fn parse(text: &str) -> Option<Launch> {
    let mut launch: Option<Launch> = None;
    let mut phases = Vec::new();
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("velt-startup:") {
            let run_ms = field(rest, "run_ms")?.parse().ok()?;
            let process_ms = field(rest, "process_ms").and_then(|v| v.parse::<f32>().ok()).filter(|v| *v >= 0.0);
            let kib = |key: &str| field(rest, key).and_then(|v| v.parse::<u64>().ok()).filter(|v| *v > 0);
            let (memory_kib, private_kib) = (kib("rss_kb"), kib("footprint_kb"));
            launch = Some(Launch { run_ms, process_ms, memory_kib, private_kib, phases: Vec::new() });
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
        assert_eq!((l.memory_kib, l.private_kib), (Some(98304), Some(98304)));
        assert_eq!(l.phases.len(), 2);
        assert_eq!(l.phases[1].name, "GPU wählen (Vulkan)");
        assert!(l.phases[1].background);
        assert!(parse("velt-startup-phase: bg=0 ms=1 end_ms=1 name=x").is_none());
    }

    #[test]
    fn ziehen_wird_gelesen() {
        let text = "velt-resize: steps=2 missed=1 ms=812.0 backend=Vulkan\n\
                    velt-resize-step: configure_us=41000 frame_us=6200 acquire_us=900 present_us=300 gap_us=0\n\
                    velt-resize-step: configure_us=39000 frame_us=5800 acquire_us=800 present_us=250 gap_us=47000\n";
        let r = parse_resize(text).expect("lesbar");
        assert_eq!((r.backend.as_str(), r.missed, r.steps.len()), ("Vulkan", 1, 2));
        assert_eq!(
            r.steps[1],
            ResizeSample { configure_us: 39000, frame_us: 5800, acquire_us: 800, present_us: 250, gap_us: 47000 }
        );
        assert!(parse_resize("velt-resize-step: configure_us=1 frame_us=2").is_none());
    }

    #[test]
    fn median_nach_startzeit() {
        let l = |ms| Launch { run_ms: ms, ..Launch::default() };
        let v = Variant { key: "standard", launches: vec![l(300.0), l(900.0), l(310.0)], error: None };
        assert_eq!(v.median().map(|l| l.run_ms), Some(310.0));
    }
}
