//! Velt Check: ein Programm zum Durchklicken, das prüft, ob Velt auf einem PC richtig aussieht,
//! sich gut bedienen lässt und schnell zeichnet – am Ende steht ein Textbericht zum Kopieren.
//! Kann es nicht starten oder stürzt es ab, erscheint trotzdem eine Meldung, und der Bericht
//! liegt in der Zwischenablage und als `velt-check-bericht.txt` neben dem Programm.

#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod bench;
mod crash;
mod diag;
mod history;
mod live;
mod platform;
mod probe;
mod relaunch;
mod report;
mod resize;
mod stats;
mod steps;

use std::time::Duration;
use velt::prelude::*;

pub const WINDOW: (f32, f32) = (1040.0, 720.0);
pub const MIN_WINDOW: (f32, f32) = (720.0, 520.0);

/// Urteil des Nutzers zu einer Prüfung.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Verdict {
    #[default]
    Open,
    Ok,
    Issue,
}

impl Verdict {
    pub fn key(self) -> &'static str {
        match self {
            Verdict::Open => "unchecked",
            Verdict::Ok => "ok",
            Verdict::Issue => "issue",
        }
    }
}

/// Eine Prüfung mit Urteil und optionaler Notiz.
#[derive(Clone, Copy)]
pub struct Check {
    pub verdict: Signal<Verdict>,
    pub note: Signal<String>,
}

impl Check {
    fn new() -> Self {
        Self { verdict: Signal::new(Verdict::Open), note: Signal::new(String::new()) }
    }
}

/// Die Schritte in Reihenfolge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Start,
    Visual,
    Input,
    Scroll,
    Window,
    Timing,
    Performance,
    Report,
}

impl Step {
    pub const ALL: [Step; 8] = [
        Step::Start,
        Step::Visual,
        Step::Input,
        Step::Scroll,
        Step::Window,
        Step::Timing,
        Step::Performance,
        Step::Report,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Step::Start => "Willkommen",
            Step::Visual => "Darstellung",
            Step::Input => "Eingabe",
            Step::Scroll => "Scrollen",
            Step::Window => "Fenster",
            Step::Timing => "Timer und Zwischenablage",
            Step::Performance => "Leistung",
            Step::Report => "Bericht",
        }
    }

    pub fn short(self) -> &'static str {
        match self {
            Step::Timing => "Timer, Kopieren",
            other => other.title(),
        }
    }

    pub fn index(self) -> usize {
        Step::ALL.iter().position(|s| *s == self).unwrap_or(0)
    }
}

/// Zeitmessung von `set_timeout`: (gewünscht ms, gemessen ms).
#[derive(Clone, Debug, Default, PartialEq)]
pub enum TimerRun {
    #[default]
    Idle,
    Running(Vec<(u64, f64)>),
    Done(Vec<(u64, f64)>),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum CopyStatus {
    #[default]
    Idle,
    /// Kopiert; Pfad der gespeicherten Datei, falls das ging.
    Copied(Option<String>),
    /// Kopieren ging nicht; Pfad der gespeicherten Datei, falls das ging.
    Failed(Option<String>),
}

/// Der ganze Zustand einer Sitzung (alles `Copy`-Griffe).
#[derive(Clone, Copy)]
pub struct Session {
    pub step: Signal<usize>,
    pub reached: Signal<usize>,
    pub page: ScrollHandle,
    pub visual: Check,
    pub input: Check,
    pub scroll: Check,
    pub window: Check,
    pub timing: Check,
    pub text: Signal<String>,
    pub entered: Signal<bool>,
    pub clicks: Signal<u32>,
    pub switch_on: Signal<bool>,
    pub toggles: Signal<u32>,
    pub list: ScrollHandle,
    pub timer: Signal<TimerRun>,
    pub clip_copy: Signal<Option<bool>>,
    pub paste: Signal<String>,
    pub live: Signal<live::State>,
    pub bench: Signal<bench::State>,
    pub adapters: Signal<Option<Vec<String>>>,
    pub notes: Signal<String>,
    pub copied: Signal<CopyStatus>,
    /// Bericht als Text unter den Knöpfen zeigen (zum Markieren, falls Kopieren nicht geht).
    pub preview_open: Signal<bool>,
    pub preview_text: Signal<String>,
}

impl Session {
    pub fn new() -> Self {
        Self {
            step: Signal::new(0),
            reached: Signal::new(0),
            page: ScrollHandle::new(),
            visual: Check::new(),
            input: Check::new(),
            scroll: Check::new(),
            window: Check::new(),
            timing: Check::new(),
            text: Signal::new(String::new()),
            entered: Signal::new(false),
            clicks: Signal::new(0),
            switch_on: Signal::new(false),
            toggles: Signal::new(0),
            list: ScrollHandle::new(),
            timer: Signal::new(TimerRun::Idle),
            clip_copy: Signal::new(None),
            paste: Signal::new(String::new()),
            live: Signal::new(live::State::Idle),
            bench: Signal::new(bench::State::Idle),
            adapters: Signal::new(None),
            notes: Signal::new(String::new()),
            copied: Signal::new(CopyStatus::Idle),
            preview_open: Signal::new(false),
            preview_text: Signal::new(String::new()),
        }
    }

    pub fn current(self) -> Step {
        Step::ALL[self.step.get().min(Step::ALL.len() - 1)]
    }

    /// Zu einem Schritt wechseln (oben beginnend).
    pub fn go(self, step: Step) {
        let i = step.index();
        self.step.set(i);
        if self.reached.get() < i {
            self.reached.set(i);
        }
        self.page.scroll_to_top();
    }

    /// Prüfung des Schritts (für die Seitenleiste und den Bericht).
    pub fn check(self, step: Step) -> Option<Check> {
        match step {
            Step::Visual => Some(self.visual),
            Step::Input => Some(self.input),
            Step::Scroll => Some(self.scroll),
            Step::Window => Some(self.window),
            Step::Timing => Some(self.timing),
            _ => None,
        }
    }

    /// Ist der Schritt erledigt?
    pub fn done(self, step: Step) -> Option<Verdict> {
        match step {
            Step::Start => (self.reached.get() > 0).then_some(Verdict::Ok),
            Step::Performance => {
                let live = self.live.with(|l| matches!(l, live::State::Done(_)));
                self.bench.with(|b| match b {
                    bench::State::Ready(_) if live => Some(Verdict::Ok),
                    bench::State::Failed(_) => Some(Verdict::Issue),
                    _ => None,
                })
            }
            Step::Report => self.copied.with(|c| matches!(c, CopyStatus::Copied(_))).then_some(Verdict::Ok),
            other => {
                let v = self.check(other)?.verdict.get();
                (v != Verdict::Open).then_some(v)
            }
        }
    }
}

impl Default for Session {
    fn default() -> Self {
        Self::new()
    }
}

/// Startet Velt Check im Fenster (ohne Kommandozeilen-Flags) oder headless.
fn main() {
    report::note_main_start();
    // Headless (`--screenshot`, `--script`, CI): keine Dialoge, Ausgabe auf der Konsole.
    let headless_flag = |a: String| ["--screenshot", "--script", "--dump-tree", "--headless"].contains(&a.as_str());
    let interactive = !std::env::args().skip(1).any(headless_flag)
        && std::env::var_os("VELT_HEADLESS").is_none_or(|v| v.is_empty() || v == "0");
    diag::install();
    if interactive {
        crash::install();
    } else {
        report::use_private_clipboard();
    }
    let (w, h) = platform::initial_window_size(WINDOW, MIN_WINDOW);
    let session = Session::new();
    let mut adapters_started = false;
    let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        App::new(move |cx| {
            // Adapterliste erst nach dem ersten sichtbaren Frame (stört die Startzeit nicht).
            if !adapters_started && (cx.stats().startup_ms > 0.0 || !interactive) {
                adapters_started = true;
                report::note_first_frame();
                if interactive {
                    history::record(cx.stats().startup_ms, report::before_main_ms());
                }
                load_adapters(session.adapters);
            }
            steps::app(cx, session)
        })
        .title("Velt Check")
        .locale("de-DE")
        .theme_recipe(Theme::zinc)
        .size(w, h)
        .min_size(MIN_WINDOW.0, MIN_WINDOW.1)
        .run();
    }));
    if let Err(payload) = run {
        let message = diag::main_panic().unwrap_or_else(|| diag::panic_message(&*payload));
        if interactive {
            crash::run_panicked(&message);
        }
        std::process::exit(101);
    }
}

/// Alle Grafikkarten aller Schnittstellen im Hintergrund auflisten (für den Bericht).
fn load_adapters(target: Signal<Option<Vec<String>>>) {
    let delivery = velt::core::wake::deferred(move |list| target.set(Some(list)));
    let worker = std::thread::Builder::new().name("velt-check-adapter".into()).spawn(move || {
        let list = std::panic::catch_unwind(bench::list_adapters)
            .unwrap_or_else(|p| vec![format!("Liste abgebrochen: {}", diag::panic_message(&*p))]);
        delivery.send(list);
    });
    if worker.is_err() {
        target.set(Some(Vec::new()));
    }
}

/// Nach `ms` zum nächsten Schritt, falls der Nutzer noch auf `from` steht.
pub fn advance_later(session: Session, from: Step) {
    set_timeout(Duration::from_millis(380), move || {
        if session.current() == from
            && let Some(next) = Step::ALL.get(from.index() + 1)
        {
            session.go(*next);
        }
    });
}
