//! Der Bericht: kompakte `schlüssel: wert`-Zeilen in Abschnitten, am Ende die Notizen des Nutzers.
//! Er enthält keine Benutzernamen, Pfade oder Gerätekennungen außer der PCI-Kennung der GPU.

use std::fmt::Write as _;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};
use velt::prelude::*;

use crate::platform::{self, Live, Monitor, System};
use crate::stats::Summary;
use crate::steps::{CLICKS, CLIP_PROBE, PROBE, SPECIALS, TIMERS_MS, backend_name};
use crate::{Session, Step, TimerRun, Verdict, bench, diag, history, live, probe};

/// Dateiname neben dem Programm.
pub const FILE_NAME: &str = "velt-check-bericht.txt";
/// Version des Berichtsformats (bei geänderten Schlüsseln erhöhen).
pub const FORMAT: u32 = 3;

/// Zeit vom Prozessstart bis `main` (nur Windows).
static BEFORE_MAIN_MS: OnceLock<Option<f64>> = OnceLock::new();

/// Gleich zu Beginn von `main` aufrufen.
pub fn note_main_start() {
    let _ = BEFORE_MAIN_MS.set(platform::live().process_age_ms);
}

/// Arbeitsspeicher beim ersten Frame, vor Adapterliste und Messungen (MiB).
static FIRST_FRAME_MIB: OnceLock<Option<f64>> = OnceLock::new();

/// Zeit vom Prozessstart bis `main` (nur Windows).
pub fn before_main_ms() -> Option<f64> {
    BEFORE_MAIN_MS.get().copied().flatten()
}

/// Beim ersten Build nach dem ersten sichtbaren Frame aufrufen.
pub fn note_first_frame() {
    let _ = FIRST_FRAME_MIB.set(platform::live().working_set_mib);
}

/// Was das Fenster beim Bauen der Berichtsseite wusste.
#[derive(Clone, Debug, PartialEq)]
pub struct WindowFacts {
    pub size: Size,
    pub refresh_hz: u32,
    pub dark: bool,
    pub startup_ms: f32,
}

impl WindowFacts {
    pub fn capture(cx: &Cx) -> Self {
        Self {
            size: cx.viewport(),
            refresh_hz: cx.window().refresh_rate_hz,
            dark: theme().dark,
            startup_ms: cx.stats().startup_ms,
        }
    }
}

/// Wie der Lauf endete.
#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    Normal,
    StartupFailed(String),
    Crashed(String),
}

/// Eine Prüfung im Bericht.
#[derive(Clone, Debug, PartialEq)]
pub struct CheckFacts {
    pub key: &'static str,
    pub verdict: Verdict,
    pub note: String,
    pub details: Vec<(&'static str, String)>,
}

/// Alles, was in den Bericht kommt – reine Daten, damit `render` testbar bleibt.
#[derive(Clone, Debug)]
pub struct Facts {
    pub created_unix: u64,
    pub outcome: Outcome,
    pub version: &'static str,
    pub commit: &'static str,
    pub profile: &'static str,
    pub target: String,
    pub exe_kib: Option<u64>,
    pub backend_env: Option<String>,
    pub system: System,
    pub cpu_threads: Option<usize>,
    pub live: Live,
    pub before_main_ms: Option<f64>,
    /// Arbeitsspeicher beim ersten Frame (vor Adapterliste und Messungen).
    pub first_frame_mib: Option<f64>,
    /// Startphasen dieses Starts (`velt::startup_phases`).
    pub startup_phases: Vec<StartupPhase>,
    /// Die letzten Starts von Velt Check auf diesem PC, ältester zuerst (der letzte ist dieser).
    pub start_history: Vec<history::Start>,
    /// Größenänderungen des Fensters in dieser Sitzung (`velt::resize_stats`).
    pub resize: ResizeStats,
    pub window: Option<WindowFacts>,
    pub scale: f32,
    pub monitors: Vec<Monitor>,
    pub gpu: Option<GpuInfo>,
    pub adapters: Option<Vec<String>>,
    pub checks: Vec<CheckFacts>,
    pub live_window: Option<live::State>,
    pub bench: Option<bench::State>,
    pub errors: Vec<diag::Entry>,
    pub errors_dropped: u64,
    pub notes: String,
}

impl Facts {
    /// Angaben, die es auch ohne Fenster und ohne Sitzung gibt.
    pub fn base(outcome: Outcome) -> Facts {
        let (errors, errors_dropped) = diag::entries();
        Facts {
            created_unix: SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs()),
            outcome,
            version: env!("CARGO_PKG_VERSION"),
            commit: env!("VELT_CHECK_COMMIT"),
            profile: if cfg!(debug_assertions) { "debug" } else { "release" },
            target: format!("{}-{}", std::env::consts::ARCH, std::env::consts::OS),
            exe_kib: std::env::current_exe().ok().and_then(|p| p.metadata().ok()).map(|m| m.len() / 1024),
            backend_env: std::env::var("WGPU_BACKEND").ok().filter(|v| !v.trim().is_empty()),
            system: platform::system(),
            cpu_threads: std::thread::available_parallelism().ok().map(usize::from),
            live: platform::live(),
            before_main_ms: BEFORE_MAIN_MS.get().copied().flatten(),
            first_frame_mib: FIRST_FRAME_MIB.get().copied().flatten(),
            startup_phases: startup_phases(),
            start_history: history::starts(),
            resize: resize_stats(),
            window: None,
            scale: 0.0,
            monitors: platform::monitors(),
            gpu: gpu_info(),
            adapters: None,
            checks: Vec::new(),
            live_window: None,
            bench: None,
            errors,
            errors_dropped,
            notes: String::new(),
        }
    }
}

/// Bericht aus der laufenden Sitzung.
pub fn collect(s: Session, window: Option<WindowFacts>) -> Facts {
    let p = probe::get();
    let mut f = Facts::base(Outcome::Normal);
    f.window = window;
    f.scale = p.scale;
    f.adapters = s.adapters.get();
    f.live_window = Some(s.live.get());
    f.bench = Some(s.bench.get());
    f.notes = s.notes.get();
    let check = |step: Step, key: &'static str, details: Vec<(&'static str, String)>| {
        let c = s.check(step).expect("Schritt mit Prüfung");
        CheckFacts { key, verdict: c.verdict.get(), note: c.note.get(), details }
    };

    let typed = s.text.get();
    let probe_state = if typed.is_empty() {
        "empty"
    } else if typed == PROBE {
        "match"
    } else {
        "differs"
    };
    let specials = SPECIALS.iter().filter(|c| typed.contains(**c)).count();
    let mut input = vec![
        ("probe", probe_state.to_owned()),
        ("specials", format!("{specials}/{}", SPECIALS.len())),
        ("enter", yes_no(s.entered.get())),
        ("clicks", format!("{}/{CLICKS}", s.clicks.get())),
        ("switch_toggles", s.toggles.get().to_string()),
    ];
    if probe_state == "differs" {
        input.push(("typed", format!("{:?}", typed.chars().take(80).collect::<String>())));
    }

    let scroll_frames = Summary::of(&p.scroll_intervals);
    let mut scroll = vec![
        ("max_row", format!("{}/{}", p.scroll_max_row, bench::ROWS)),
        ("moving_frames", p.scroll_intervals.len().to_string()),
    ];
    if let Some(sf) = scroll_frames {
        scroll.push(("frame_ms", sf.compact(2)));
    }

    let size = |s: Option<Size>| s.map_or_else(|| "-".into(), |s| format!("{:.0}x{:.0}", s.w, s.h));
    let window_details = vec![
        ("sizes_seen", p.sizes_seen.to_string()),
        ("min_pt", size(p.min_size)),
        ("max_pt", size(p.max_size)),
        ("maximized", format!("{} (restored: {})", yes_no(p.maximized_seen), yes_no(p.restored_after_max))),
        ("fullscreen_seen", yes_no(p.fullscreen_seen)),
    ];

    let timers = s.timer.get();
    let (timer_state, timer_rows) = match timers {
        TimerRun::Idle => ("not_run", Vec::new()),
        TimerRun::Running(rows) => ("running", rows),
        TimerRun::Done(rows) => ("done", rows),
    };
    let mut timing = vec![("timers", timer_state.to_owned())];
    if !timer_rows.is_empty() {
        let list: Vec<String> = timer_rows.iter().map(|(want, got)| format!("{want}={got:.1}")).collect();
        timing.push(("timers_ms", list.join(" ")));
        let late: Vec<f64> = timer_rows.iter().map(|(want, got)| got - *want as f64).collect();
        if let Some(l) = Summary::of(&late) {
            timing.push(("late_ms", format!("p50={:.1} max={:.1}", l.p50, l.max)));
        }
        debug_assert!(timer_rows.len() <= TIMERS_MS.len());
    }
    let paste = s.paste.get();
    timing.push((
        "clipboard_copy",
        match s.clip_copy.get() {
            None => "not_run".into(),
            Some(true) => "ok".into(),
            Some(false) => "failed".into(),
        },
    ));
    timing.push((
        "paste",
        if paste.is_empty() {
            "empty".into()
        } else if paste.trim() == CLIP_PROBE {
            "ok".into()
        } else {
            format!("differs {:?}", paste.chars().take(60).collect::<String>())
        },
    ));

    f.checks = vec![
        check(Step::Visual, "visual", Vec::new()),
        check(Step::Input, "input", input),
        check(Step::Scroll, "scroll", scroll),
        check(Step::Window, "window", window_details),
        check(Step::Timing, "timing", timing),
    ];
    f
}

fn yes_no(v: bool) -> String {
    if v { "yes" } else { "no" }.to_owned()
}

/// `2026-12-10T13:03:12Z` aus Unix-Sekunden (Kalender nach Howard Hinnant, ohne Abhängigkeiten).
pub fn utc(unix: u64) -> String {
    let days = (unix / 86_400) as i64;
    let secs = unix % 86_400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z", secs / 3600, secs % 3600 / 60, secs % 60)
}

/// Dauer kurz: `95s`, `12min`, `5h`, `3d`.
fn duration(secs: u64) -> String {
    match secs {
        0..120 => format!("{secs}s"),
        120..7200 => format!("{}min", secs / 60),
        7200..172_800 => format!("{}h", secs / 3600),
        _ => format!("{}d", secs / 86_400),
    }
}

fn opt<T: std::fmt::Display>(v: Option<T>) -> String {
    v.map_or_else(|| "unknown".into(), |v| v.to_string())
}

/// Text ohne Zeilenumbrüche (für eine Berichtszeile).
fn one_line(s: &str) -> String {
    s.replace("\r\n", " ⏎ ").replace(['\n', '\r'], " ⏎ ")
}

fn monitor_line(m: &Monitor) -> String {
    let mut s = format!("{}x{} @{}Hz", m.width, m.height, m.refresh_hz);
    if let Some(pct) = m.scale_pct {
        let _ = write!(s, " {pct}%");
    }
    if m.primary {
        s.push_str(" primary");
    }
    if m.current {
        s.push_str(" current");
    }
    s
}

fn backend_key(backend: &str) -> String {
    backend.to_ascii_lowercase()
}

/// Zeilen einer Neustart-Variante: Zeiten aller Starts, Phasen des mittleren.
fn relaunch_lines(r: &mut String, v: &crate::relaunch::Variant) {
    let ms = |m: f32| format!("{m:.1}");
    let all: Vec<String> = v.launches.iter().map(|l| ms(l.run_ms)).collect();
    let mut head =
        format!("runs={} first_frame_ms={}", v.launches.len(), if all.is_empty() { "-".into() } else { all.join(" ") });
    if let Some(m) = v.median() {
        let _ = write!(
            head,
            " | process_ms={} | memory_mib={}",
            opt(m.process_ms.map(ms)),
            opt(m.memory_kib.map(|k| format!("{:.1}", k as f64 / 1024.0)))
        );
        if let Some(k) = m.private_kib.filter(|k| Some(*k) != m.memory_kib) {
            let _ = write!(head, " private_mib={:.1}", k as f64 / 1024.0);
        }
    }
    let _ = writeln!(r, "{}: {head}", v.key);
    if let Some(m) = v.median() {
        let join = |bg: bool| {
            m.phases
                .iter()
                .filter(|p| p.background == bg)
                .map(|p| {
                    if bg {
                        format!("{} {:.1} (end {:.1})", p.name, p.ms, p.end_ms)
                    } else {
                        format!("{} {:.1}", p.name, p.ms)
                    }
                })
                .collect::<Vec<_>>()
                .join(" | ")
        };
        let _ = writeln!(r, "{}.ui: {}", v.key, join(false));
        let _ = writeln!(r, "{}.bg: {}", v.key, join(true));
    }
    if let Some(e) = &v.error {
        let _ = writeln!(r, "{}.error: {}", v.key, one_line(e));
    }
}

/// Kurzfassung in einer Zeile ganz oben.
fn summary(f: &Facts) -> String {
    let mut parts = Vec::new();
    match &f.outcome {
        Outcome::StartupFailed(_) => parts.push("STARTUP FAILED".to_owned()),
        Outcome::Crashed(_) => parts.push("CRASHED".to_owned()),
        Outcome::Normal => {}
    }
    if !f.checks.is_empty() {
        let count = |v: Verdict| f.checks.iter().filter(|c| c.verdict == v).count();
        parts.push(format!(
            "checks ok={} issue={} unchecked={}",
            count(Verdict::Ok),
            count(Verdict::Issue),
            count(Verdict::Open)
        ));
    }
    let errors = f.errors.iter().filter(|e| e.level != "warn").count();
    let warnings = f.errors.len() - errors;
    parts.push(format!("errors={errors} warnings={warnings}"));
    if let Some(g) = &f.gpu {
        parts.push(format!("gpu={} ({})", g.adapter, g.backend));
    }
    if let Some(live::State::Done(o)) = &f.live_window
        && let Some(h) = &o.heavy
    {
        parts.push(format!("window heavy p50={:.2}ms slow={} @{}Hz", h.interval.p50, h.slow, o.refresh_hz));
    }
    if let Some(bench::State::Ready(r)) = &f.bench
        && let Some(run) = r.runs.first()
        && let Some(x) = run.scenarios.iter().find(|x| x.scenario == bench::Scenario::Rebuild)
    {
        parts.push(format!("offscreen rebuild p50={:.2}ms ({})", x.frame.p50, run.backend));
    }
    parts.join(" · ")
}

/// Bericht als Text.
pub fn render(f: &Facts) -> String {
    let mut r = String::new();
    let line = |r: &mut String, key: &str, value: &str| {
        let _ = writeln!(r, "{key}: {value}");
    };
    let _ = writeln!(r, "Velt Check – Bericht");
    line(&mut r, "format", &FORMAT.to_string());
    line(&mut r, "created_utc", &utc(f.created_unix));
    line(&mut r, "summary", &summary(f));
    match &f.outcome {
        Outcome::Normal => {}
        Outcome::StartupFailed(e) => line(&mut r, "startup_error", &one_line(e)),
        Outcome::Crashed(e) => line(&mut r, "crash", &one_line(e)),
    }

    r.push_str("\n[app]\n");
    line(&mut r, "version", f.version);
    line(&mut r, "commit", f.commit);
    line(&mut r, "build", &format!("{} {}", f.profile, f.target));
    line(&mut r, "exe_kib", &opt(f.exe_kib));
    if let Some(b) = &f.backend_env {
        line(&mut r, "wgpu_backend_env", b);
    }

    r.push_str("\n[system]\n");
    line(&mut r, "os", &f.system.os);
    line(&mut r, "os_build", &opt(f.system.os_build.as_deref()));
    line(&mut r, "cpu", &opt(f.system.cpu.as_deref()));
    line(&mut r, "cpu_threads", &opt(f.cpu_threads));
    line(&mut r, "ram_mib", &format!("total={} free={}", opt(f.system.ram_total_mib), opt(f.live.ram_free_mib)));
    line(&mut r, "power", &opt(f.live.power.as_deref()));
    line(&mut r, "remote_session", &opt(f.live.remote_session.map(|v| if v { "yes" } else { "no" })));

    r.push_str("\n[display]\n");
    if let Some(w) = &f.window {
        line(&mut r, "window_pt", &format!("{:.0}x{:.0}", w.size.w, w.size.h));
        if f.scale > 0.0 {
            line(&mut r, "window_px", &format!("{:.0}x{:.0}", w.size.w * f.scale, w.size.h * f.scale));
        }
        line(&mut r, "refresh_hz", &w.refresh_hz.to_string());
        line(&mut r, "theme", if w.dark { "dark" } else { "light" });
    } else {
        line(&mut r, "window", "none");
    }
    line(&mut r, "scale", &if f.scale > 0.0 { format!("{:.2}", f.scale) } else { "unknown".into() });
    line(&mut r, "dpi_awareness", &opt(f.live.dpi_awareness));
    line(&mut r, "monitors", &if f.monitors.is_empty() { "unknown".into() } else { f.monitors.len().to_string() });
    for (i, m) in f.monitors.iter().enumerate() {
        line(&mut r, &format!("monitor.{}", i + 1), &monitor_line(m));
    }

    r.push_str("\n[gpu]\n");
    match &f.gpu {
        Some(g) => {
            line(&mut r, "adapter", &g.adapter);
            line(&mut r, "backend", &format!("{} ({})", g.backend, backend_name(&g.backend)));
            line(&mut r, "device_type", &g.device_type);
            let driver = format!("{} {}", g.driver, g.driver_info);
            line(&mut r, "driver", if driver.trim().is_empty() { "unknown" } else { driver.trim() });
            line(&mut r, "pci_id", &format!("{:04x}:{:04x}", g.vendor_id, g.device_id));
            line(&mut r, "present_mode", &g.present_mode);
            line(
                &mut r,
                "present_modes",
                &if g.present_modes.is_empty() { "-".into() } else { g.present_modes.join(", ") },
            );
            line(&mut r, "surface_format", &g.surface_format);
        }
        None => line(&mut r, "adapter", "none (no GPU initialized)"),
    }
    match &f.adapters {
        Some(list) => {
            line(&mut r, "adapters", &list.len().to_string());
            for (i, a) in list.iter().enumerate() {
                line(&mut r, &format!("adapter.{}", i + 1), a);
            }
        }
        None => line(&mut r, "adapters", "not listed"),
    }

    r.push_str("\n[startup]\n");
    let first = f.window.as_ref().map(|w| w.startup_ms).filter(|ms| *ms > 0.0);
    line(&mut r, "first_frame_ms", &opt(first.map(|ms| format!("{ms:.1}"))));
    line(&mut r, "before_main_ms", &opt(f.before_main_ms.map(|ms| format!("{ms:.1}"))));
    if let (Some(first), Some(pre)) = (first, f.before_main_ms) {
        line(&mut r, "process_to_first_frame_ms", &format!("{:.1}", f64::from(first) + pre));
    }
    line(
        &mut r,
        "memory_mib",
        &format!(
            "first_frame={} working_set={} peak={} private={}",
            opt(f.first_frame_mib.map(|m| format!("{m:.1}"))),
            opt(f.live.working_set_mib.map(|m| format!("{m:.1}"))),
            opt(f.live.peak_working_set_mib.map(|m| format!("{m:.1}"))),
            opt(f.live.private_mib.map(|m| format!("{m:.1}")))
        ),
    );
    for (i, p) in f.startup_phases.iter().enumerate() {
        let bg = if p.background { " · bg" } else { "" };
        line(&mut r, &format!("phase.{:02}", i + 1), &format!("{} · {:.1} ms · end {:.1}{bg}", p.name, p.ms, p.end_ms));
    }

    if !f.start_history.is_empty() {
        r.push_str("\n[start_history]\n");
        line(
            &mut r,
            "method",
            &format!(
                "every start of Velt Check on this PC (last {}), oldest first; slow = phases >= {:.0} ms",
                f.start_history.len(),
                history::SLOW_PHASE_MS
            ),
        );
        for (i, s) in f.start_history.iter().enumerate() {
            let key = format!("start.{}", i + 1);
            let mut parts = vec![utc(s.unix), format!("first_frame={:.1} ms", s.first_frame_ms)];
            if let Some(p) = s.process_ms {
                parts.push(format!("process={p:.1} ms"));
            }
            if let Some(up) = s.uptime_s {
                parts.push(format!("since_boot={}", duration(up)));
            }
            parts.extend([s.backend.clone(), s.commit.clone()].into_iter().filter(|p| !p.is_empty()));
            if s.current {
                parts.push("this run".into());
            }
            line(&mut r, &key, &parts.join(" · "));
            let slow: Vec<String> = s
                .phases
                .iter()
                .map(|(name, bg, ms)| format!("{}{name} {ms:.1}", if *bg { "bg " } else { "" }))
                .collect();
            if !slow.is_empty() {
                line(&mut r, &format!("{key}.slow"), &slow.join(" | "));
            }
        }
    }

    if !f.checks.is_empty() {
        r.push_str("\n[checks]\n");
        for c in &f.checks {
            line(&mut r, c.key, c.verdict.key());
            if !c.note.trim().is_empty() {
                line(&mut r, &format!("{}.note", c.key), &format!("{:?}", c.note.trim()));
            }
            for (k, v) in &c.details {
                line(&mut r, &format!("{}.{k}", c.key), v);
            }
        }
    }

    if let Some(state) = &f.live_window {
        r.push_str("\n[window_frames]\n");
        line(&mut r, "method", "real window with vsync, view rebuilt every frame, interval between builds");
        match state {
            live::State::Idle => line(&mut r, "status", "not_run"),
            live::State::Running(_) => line(&mut r, "status", "running"),
            live::State::Done(o) => {
                line(&mut r, "status", "done");
                line(&mut r, "refresh_hz", &format!("{} (expected {:.2} ms)", o.refresh_hz, o.expected_ms()));
                for (phase, result) in [(live::Phase::Light, &o.light), (live::Phase::Heavy, &o.heavy)] {
                    let value = match result {
                        Some(p) => format!(
                            "frames={} fps={:.1} interval {} slow={} | cpu {} | build={} layout={} paint={} submit={} us",
                            p.frames,
                            p.fps,
                            p.interval.compact(2),
                            p.slow,
                            p.cpu.map_or_else(|| "-".into(), |c| format!("p50={:.2} p95={:.2}", c.p50, c.p95)),
                            p.build_us,
                            p.layout_us,
                            p.paint_us,
                            p.submit_us
                        ),
                        None => "too few frames".into(),
                    };
                    line(&mut r, phase.key(), &value);
                }
            }
        }
    }

    if let Some(state) = &f.bench {
        r.push_str("\n[benchmark]\n");
        line(
            &mut r,
            "method",
            &format!(
                "offscreen {}x{} @1x, no vsync, waits for the GPU every frame, warmup={} samples={}",
                bench::WIDTH,
                bench::HEIGHT,
                bench::WARMUP,
                bench::SAMPLES
            ),
        );
        match state {
            bench::State::Idle => line(&mut r, "status", "not_run"),
            bench::State::Running => line(&mut r, "status", "running"),
            bench::State::Failed(e) => {
                line(&mut r, "status", "failed");
                line(&mut r, "error", &one_line(e));
            }
            bench::State::Ready(results) => {
                line(&mut r, "status", "done");
                line(&mut r, "duration_s", &format!("{:.1}", results.duration_ms / 1000.0));
                for run in &results.runs {
                    let key = backend_key(&run.backend);
                    let mut parts = vec![run.adapter.as_str(), run.device_type.as_str(), run.driver.trim()];
                    if run.window_backend {
                        parts.push("same backend as window");
                    }
                    parts.retain(|p| !p.is_empty());
                    line(&mut r, &key, &parts.join(" · "));
                    line(
                        &mut r,
                        &format!("{key}.init_ms"),
                        &format!("device={:.1} renderer={:.1} text={:.1}", run.device_ms, run.renderer_ms, run.text_ms),
                    );
                    for x in &run.scenarios {
                        line(
                            &mut r,
                            &format!("{key}.{}", x.scenario.key()),
                            &format!(
                                "frame {} | submit p50={:.2} | build={} layout={} paint={} render={} us | elements={} instances={} draws={}",
                                x.frame.compact(2),
                                x.submit_p50,
                                x.build_us,
                                x.layout_us,
                                x.paint_us,
                                x.render_us,
                                x.elements,
                                x.instances,
                                x.draw_calls
                            ),
                        );
                    }
                    if let Some(e) = &run.error {
                        line(&mut r, &format!("{key}.error"), &one_line(e));
                    }
                }
            }
        }
    }

    if let Some(bench::State::Ready(results)) = &f.bench
        && !results.startup.is_empty()
    {
        r.push_str("\n[relaunch]\n");
        line(
            &mut r,
            "method",
            "Velt Check restarts itself with VELT_BENCH_STARTUP=1; first_frame = App::run to first visible frame; phases of the median start",
        );
        for v in &results.startup {
            relaunch_lines(&mut r, v);
        }
    }

    let auto = match &f.bench {
        Some(bench::State::Ready(results)) => results.resize.as_slice(),
        _ => &[],
    };
    if !f.resize.samples.is_empty() || !auto.is_empty() {
        r.push_str("\n[resize]\n");
        line(
            &mut r,
            "method",
            "live = window resizes in this session (dragging the edge, maximize); auto = Velt Check restarts itself with \
             VELT_BENCH_RESIZE=1 and resizes its window 40 times; step = interval between resizes of one drag; \
             frame = draw + acquire + present after configure",
        );
        if !f.resize.samples.is_empty() {
            let older = f.resize.events as usize - f.resize.samples.len().min(f.resize.events as usize);
            let note =
                if older > 0 { format!(" (last {}, {older} older)", f.resize.samples.len()) } else { String::new() };
            line(&mut r, "live", &format!("{}{note}", crate::resize::summary(&f.resize.samples)));
        }
        for run in auto {
            let key = format!("auto.{}", run.key);
            match &run.error {
                Some(e) => line(&mut r, &key, &format!("error: {}", one_line(e))),
                None => line(
                    &mut r,
                    &key,
                    &format!(
                        "backend={} missed={} | {}",
                        if run.backend.is_empty() { "?" } else { &run.backend },
                        run.missed,
                        crate::resize::summary(&run.steps)
                    ),
                ),
            }
        }
    }

    r.push_str("\n[errors]\n");
    let dropped = if f.errors_dropped > 0 { format!(" ({} more dropped)", f.errors_dropped) } else { String::new() };
    line(&mut r, "count", &format!("{}{dropped}", f.errors.len()));
    for (i, e) in f.errors.iter().enumerate() {
        let times = if e.count > 1 { format!(" (x{})", e.count) } else { String::new() };
        line(&mut r, &(i + 1).to_string(), &format!("[{} {}] {}{times}", e.level, e.source, one_line(&e.text)));
    }

    r.push_str("\n[notes]\n");
    let notes = f.notes.trim();
    r.push_str(if notes.is_empty() { "-" } else { notes });
    r.push('\n');
    r
}

/// Bericht neben dem Programm speichern; geht das nicht (schreibgeschützter Ordner), auf dem
/// Desktop bzw. im Temp-Ordner.
pub fn save(text: &str) -> Result<PathBuf, String> {
    let mut places = Vec::new();
    if let Some(dir) = std::env::current_exe().ok().and_then(|p| p.parent().map(PathBuf::from)) {
        places.push(dir);
    }
    if let Some(home) = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")) {
        places.push(PathBuf::from(home).join("Desktop"));
    }
    places.push(std::env::temp_dir());
    let body = if cfg!(windows) { text.replace('\n', "\r\n") } else { text.to_owned() };
    let mut last = String::from("kein Ordner gefunden");
    for dir in places {
        let path = dir.join(FILE_NAME);
        match std::fs::write(&path, body.as_bytes()) {
            Ok(()) => return Ok(path),
            Err(e) => last = format!("{}: {e}", path.display()),
        }
    }
    Err(last)
}

/// Headless (Skripte, CI): eine eigene Zwischenablage statt der des Systems.
static PRIVATE_CLIPBOARD: AtomicBool = AtomicBool::new(false);
static PRIVATE_BOARD: Mutex<String> = Mutex::new(String::new());

pub fn use_private_clipboard() {
    PRIVATE_CLIPBOARD.store(true, Ordering::Relaxed);
}

/// In die Zwischenablage legen und prüfen, ob es angekommen ist.
pub fn copy(value: &str) -> bool {
    if PRIVATE_CLIPBOARD.load(Ordering::Relaxed) {
        *PRIVATE_BOARD.lock().unwrap_or_else(|e| e.into_inner()) = value.to_owned();
        return true;
    }
    clipboard::set(value);
    // Manche Zwischenablagen wandeln beim Kopieren die Zeilenenden um.
    clipboard::get().is_some_and(|got| got == value || got.replace("\r\n", "\n") == value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stats::Summary;

    fn sample() -> Facts {
        let mut f = Facts::base(Outcome::Normal);
        f.created_unix = 1_797_000_000;
        f.errors.clear();
        f.errors_dropped = 0;
        f.window = Some(WindowFacts { size: Size::new(1040.0, 720.0), refresh_hz: 144, dark: true, startup_ms: 120.5 });
        f.scale = 1.5;
        f.first_frame_mib = Some(88.0);
        f.start_history = vec![
            history::Start {
                unix: 1_796_990_000,
                first_frame_ms: 1032.8,
                process_ms: Some(1062.6),
                uptime_s: Some(95),
                backend: "Vulkan".into(),
                commit: "6ae793bc3".into(),
                phases: vec![("Fenster anlegen".into(), false, 640.2), ("GPU wählen (Vulkan)".into(), true, 310.0)],
                current: false,
            },
            history::Start {
                unix: 1_797_000_000,
                first_frame_ms: 120.5,
                process_ms: None,
                uptime_s: Some(10_800),
                backend: "Vulkan".into(),
                commit: "9a8c1bf".into(),
                phases: Vec::new(),
                current: true,
            },
        ];
        f.startup_phases = vec![StartupPhase { name: "Fenster anlegen", background: false, ms: 12.5, end_ms: 30.0 }];
        f.resize = ResizeStats {
            events: 1,
            samples: vec![ResizeSample {
                configure_us: 41_000,
                frame_us: 6_000,
                acquire_us: 900,
                present_us: 300,
                gap_us: 0,
            }],
        };
        f.monitors = vec![Monitor {
            width: 2560,
            height: 1440,
            refresh_hz: 144,
            scale_pct: Some(150),
            primary: true,
            current: true,
        }];
        f.gpu = Some(GpuInfo {
            adapter: "NVIDIA GeForce RTX 3060".into(),
            backend: "Vulkan".into(),
            device_type: "DiscreteGpu".into(),
            driver: "NVIDIA".into(),
            driver_info: "566.36".into(),
            vendor_id: 0x10de,
            device_id: 0x2503,
            present_mode: "Fifo".into(),
            present_modes: vec!["Fifo".into(), "Mailbox".into()],
            surface_format: "Bgra8Unorm".into(),
        });
        f.checks = vec![
            CheckFacts { key: "visual", verdict: Verdict::Ok, note: String::new(), details: Vec::new() },
            CheckFacts {
                key: "input",
                verdict: Verdict::Issue,
                note: "ä kommt als ?\nzweite Zeile".into(),
                details: vec![("probe", "differs".into())],
            },
        ];
        let frame = Summary::of(&[1.0, 2.0, 3.0]).unwrap();
        let x = bench::ScenarioResult {
            scenario: bench::Scenario::Rebuild,
            frame,
            submit_p50: 0.5,
            build_us: 300,
            layout_us: 200,
            paint_us: 100,
            render_us: 50,
            elements: 400,
            instances: 900,
            draw_calls: 3,
        };
        f.bench = Some(bench::State::Ready(Box::new(bench::Results {
            runs: vec![bench::Run {
                backend: "Vulkan".into(),
                adapter: "NVIDIA GeForce RTX 3060".into(),
                device_type: "DiscreteGpu".into(),
                driver: "NVIDIA 566.36".into(),
                window_backend: true,
                device_ms: 40.0,
                renderer_ms: 90.0,
                text_ms: 150.0,
                scenarios: vec![x],
                error: None,
            }],
            startup: vec![crate::relaunch::Variant {
                key: "standard",
                launches: vec![crate::relaunch::Launch {
                    run_ms: 301.5,
                    process_ms: Some(330.0),
                    memory_kib: Some(102_400),
                    private_kib: Some(51_200),
                    phases: vec![
                        crate::relaunch::Phase {
                            name: "Fenster anlegen".into(),
                            background: false,
                            ms: 20.0,
                            end_ms: 40.0,
                        },
                        crate::relaunch::Phase {
                            name: "GPU wählen (Vulkan)".into(),
                            background: true,
                            ms: 80.0,
                            end_ms: 90.0,
                        },
                    ],
                }],
                error: None,
            }],
            resize: vec![crate::relaunch::ResizeRun {
                key: "dx12",
                backend: "Dx12".into(),
                missed: 0,
                steps: vec![
                    ResizeSample { configure_us: 2000, frame_us: 4000, acquire_us: 500, present_us: 200, gap_us: 0 },
                    ResizeSample {
                        configure_us: 3000,
                        frame_us: 5000,
                        acquire_us: 600,
                        present_us: 300,
                        gap_us: 16_000,
                    },
                ],
                error: None,
            }],
            duration_ms: 4200.0,
        })));
        f.errors =
            vec![diag::Entry { level: "warn", source: "wgpu_hal".into(), text: "langsam\nsehr".into(), count: 3 }];
        f.notes = "Alles prima".into();
        f
    }

    #[test]
    fn bericht_hat_alle_abschnitte_und_schluessel() {
        let r = render(&sample());
        for needle in [
            "Velt Check – Bericht\n",
            "\ncreated_utc: 2026-12-11T",
            "\n[app]\nversion: ",
            "\n[system]\nos: ",
            "\nwindow_pt: 1040x720\nwindow_px: 1560x1080\nrefresh_hz: 144\ntheme: dark\nscale: 1.50\n",
            "\nmonitor.1: 2560x1440 @144Hz 150% primary current\n",
            "\nbackend: Vulkan (Vulkan)\n",
            "\npci_id: 10de:2503\n",
            "\npresent_modes: Fifo, Mailbox\n",
            "\nfirst_frame_ms: 120.5\n",
            "\nvisual: ok\n",
            "\ninput: issue\ninput.note: \"ä kommt als ?\\nzweite Zeile\"\ninput.probe: differs\n",
            "\nvulkan: NVIDIA GeForce RTX 3060 · DiscreteGpu · NVIDIA 566.36 · same backend as window\n",
            "\nvulkan.rebuild: frame p50=2.00 p95=3.00 max=3.00 | submit p50=0.50 | build=300 layout=200 paint=100 render=50 us",
            "\nmemory_mib: first_frame=88.0 working_set=",
            "\nphase.01: Fenster anlegen · 12.5 ms · end 30.0\n",
            "\n[start_history]\nmethod: every start of Velt Check on this PC (last 2), oldest first",
            "\nstart.1: 2026-12-11T11:53:20Z",
            " · first_frame=1032.8 ms · process=1062.6 ms · since_boot=95s · Vulkan · 6ae793bc3\nstart.1.slow: Fenster anlegen 640.2 | bg GPU wählen (Vulkan) 310.0\n",
            " · first_frame=120.5 ms · since_boot=3h · Vulkan · 9a8c1bf · this run\n",
            "\n[relaunch]\nmethod: ",
            "\nstandard: runs=1 first_frame_ms=301.5 | process_ms=330.0 | memory_mib=100.0 private_mib=50.0\n",
            "\nstandard.ui: Fenster anlegen 20.0\nstandard.bg: GPU wählen (Vulkan) 80.0 (end 90.0)\n",
            "\n[resize]\nmethod: ",
            "\nlive: events=1 | configure p50=41.0 p95=41.0 max=41.0 ms | frame p50=6.0 ",
            "\nauto.dx12: backend=Dx12 missed=0 | events=2 | step p50=16.0 p95=16.0 max=16.0 ms (62 steps/s) | configure p50=3.0 ",
            "\n[errors]\ncount: 1\n1: [warn wgpu_hal] langsam ⏎ sehr (x3)\n",
            "\n[notes]\nAlles prima\n",
        ] {
            assert!(r.contains(needle), "fehlt: {needle:?}\n\n{r}");
        }
        assert!(
            r.lines().nth(3).unwrap().starts_with("summary: checks ok=1 issue=1 unchecked=0 · errors=0 warnings=1")
        );
        // Jede Zeile außerhalb der Notizen ist `schlüssel: wert`, eine Überschrift oder leer.
        let body = r.split("\n[notes]\n").next().unwrap();
        for l in body.lines().skip(1) {
            assert!(l.is_empty() || l.starts_with('[') || l.contains(": "), "Zeile ohne Schlüssel: {l:?}");
        }
    }

    #[test]
    fn startfehler_bericht_ohne_fenster() {
        let mut f = Facts::base(Outcome::StartupFailed("Keine nutzbare Grafikschnittstelle\nDetails".into()));
        f.gpu = None;
        let r = render(&f);
        assert!(r.contains("\nsummary: STARTUP FAILED · errors="));
        assert!(r.contains("\nstartup_error: Keine nutzbare Grafikschnittstelle ⏎ Details\n"));
        assert!(r.contains("\nwindow: none\n"));
        assert!(r.contains("\nadapter: none (no GPU initialized)\n"));
        assert!(!r.contains("[checks]"));
    }

    #[test]
    fn utc_kalender() {
        assert_eq!(utc(0), "1970-01-01T00:00:00Z");
        assert_eq!(utc(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(utc(1_797_000_000), "2026-12-11T14:40:00Z");
        assert_eq!(utc(4_102_444_799), "2099-12-31T23:59:59Z");
    }

    #[test]
    fn einzeilig() {
        assert_eq!(one_line("a\nb\r\nc"), "a ⏎ b ⏎ c");
    }
}
