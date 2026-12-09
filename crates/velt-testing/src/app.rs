//! [`TestApp`]: eine Velt-App ohne Fenster, bedient wie mit `velt devtools` – aus `cargo test`.

use std::cell::RefCell;
use std::fmt::Write as _;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use velt_core::{Size, clock};
use velt_render::{GlyphAtlas, Scene};
use velt_shell::App;
use velt_shell::test_support::{self, CmdError, Command, Exec, Host, Poll, ScriptRun, parse_script};
use velt_text::TextSystem;
use velt_ui::devtools::{self, DevTree, Json, NotFound, Selector};
use velt_ui::{Cx, Element, MouseButton, Theme, ThemeMode, Ui, WindowAction, WindowMetrics};

use crate::gpu::{self, Gpu};
use crate::image::Image;
use crate::query::{self, Node, quoted};

type View = Box<dyn FnMut(&mut Cx) -> Element>;

/// Ein Frame = 1/60 s virtuelle Zeit.
pub(crate) const FRAME: Duration = Duration::from_nanos(16_666_667);
/// `settle()`: höchstens so viele Frames (10 s virtuell), dann gilt die UI als „animiert weiter“.
const SETTLE_FRAMES: u32 = 600;
/// `wait_for` / `wait_gone`: 5 s wie `wait` bei `velt devtools`.
const WAIT_FRAMES: u32 = 300;
/// Höchstens so viele Zeilen des Baums in Fehlermeldungen.
const EXCERPT_LINES: usize = 40;

const NOT_FOUND_TIP: &str = "app.tree_text() zeigt alles Sichtbare mit Rolle, Name und #test_id. Weggescrolltes erst \
                             mit app.scroll(..) holen, Erscheinendes mit app.wait_for(..) abwarten.";

thread_local! {
    /// Fehler, die der Fehler-Hook auf diesem Thread gesehen hat (abgefangene Panics, `report_error`).
    static SEEN_ERRORS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// Für jede neue `TestApp`: virtuelle Uhr, Rechtecke mitschreiben, Fehler einsammeln.
fn prepare_thread() -> usize {
    clock::freeze();
    devtools::set_capture(true);
    // Setzt die App selbst einen Hook (z. B. in `main`), gilt ihrer – `errors()` liest dann die
    // angezeigten Fehlerhinweise.
    velt_ui::set_error_hook(|msg| SEEN_ERRORS.with(|s| s.borrow_mut().push(msg.to_string())));
    SEEN_ERRORS.with(|s| s.borrow().len())
}

/// Einstellungen bis zum ersten Frame.
struct Config {
    title: String,
    size: Size,
    scale: f32,
    /// `None`: wie die App es vorgibt; „System“ ist in Tests hell.
    mode: Option<ThemeMode>,
    /// `App::theme(..)`.
    theme: Option<Theme>,
    /// `None`: `en-US`.
    locale: Option<String>,
    font_dir: Option<PathBuf>,
    view: Option<View>,
}

/// Eine Velt-App im Test: ohne Fenster, mit fester Größe, festem Theme und fester Sprache, einer
/// virtuellen Uhr (ein Frame = 1/60 s) und denselben Befehlen wie `velt devtools`.
///
/// Ziele (`target`) schreibt man wie bei `velt devtools`: `"#save"` (test_id), `"Speichern"`
/// (sichtbarer Text), `"role:button:Speichern"`, `"120,48"` (Punkt in pt) oder `"node:42"`.
///
/// ```ignore
/// use velt::prelude::*;
/// use velt::testing::TestApp;
///
/// let count = Signal::new(0);
/// let mut app = TestApp::new(move |_cx| {
///     col()
///         .child(text(format!("Klicks: {}", count.get())).test_id("count"))
///         .child(button_primary("+1").test_id("inc").on_click(move |_| count.update(|n| *n += 1)))
/// });
/// app.click("#inc").click("#inc");
/// app.assert_text("#count", "Klicks: 2");
/// ```
///
/// Jede Aktion wartet danach, bis Animationen zur Ruhe gekommen sind; Prüfungen sehen also den
/// fertigen Zustand. Was nicht klappt, lässt den Test mit einer Meldung scheitern, die sagt, was
/// gesucht war, was es Ähnliches gibt und was gerade zu sehen ist.
///
/// Velt-Zustand (Signals, Theme, Sprache) gilt je Thread – libtest gibt jedem Test einen eigenen,
/// parallele Tests stören sich also nicht. Eine `TestApp` je Test.
pub struct TestApp {
    cfg: Config,
    host: Option<Harness>,
    errors_from: usize,
}

impl TestApp {
    // ------------------------------------------------------------------ Anlegen

    /// App aus einer View-Funktion (800 × 600 pt, Titel „Velt“) – für Komponenten und kleine Beispiele.
    pub fn new(view: impl FnMut(&mut Cx) -> Element + 'static) -> TestApp {
        let errors_from = prepare_thread();
        TestApp {
            cfg: Config {
                title: "Velt".into(),
                size: Size::new(800.0, 600.0),
                scale: 1.0,
                mode: None,
                theme: None,
                locale: None,
                font_dir: None,
                view: Some(Box::new(view)),
            },
            host: None,
            errors_from,
        }
    }

    /// Eine fertig gebaute [`App`] – Titel, Größe, Theme und Sprache kommen aus ihr.
    pub fn from_app(app: App) -> TestApp {
        let errors_from = prepare_thread();
        let p = test_support::into_parts(app);
        TestApp {
            cfg: Config {
                title: p.title,
                size: Size::new(p.size.0, p.size.1),
                scale: 1.0,
                mode: None,
                theme: p.theme,
                locale: p.locale,
                font_dir: None,
                view: Some(p.view),
            },
            host: None,
            errors_from,
        }
    }

    /// Ruft `main` auf (z. B. das `main()` der App) und übernimmt die App, die darin mit
    /// `App::new(..)…run()` gestartet wird – ohne Fenster und ohne die Kommandozeile zu lesen.
    /// Alles, was `main` vorher einrichtet (Signals, Übersetzungen, Timer), gilt wie im echten Start.
    ///
    /// ```ignore
    /// // tests/ui.rs – die App aus src/main.rs einbinden (`mod …;` und `crate::…` gehen weiter):
    /// include!("../src/main.rs");
    ///
    /// #[test]
    /// fn startet() {
    ///     let mut app = velt::testing::TestApp::from_main(main);
    ///     app.assert_no_errors();
    /// }
    /// ```
    ///
    /// Beginnt main.rs mit `//!` oder `#![…]`, geht `include!` nicht: dort `pub fn main()`, im Test
    /// `#[path = "../src/main.rs"] mod app;` und `TestApp::from_main(app::main)`.
    #[track_caller]
    pub fn from_main(main: impl FnOnce()) -> TestApp {
        prepare_thread();
        match test_support::capture(main) {
            Some(app) => TestApp::from_app(app),
            None => panic!(
                "TestApp::from_main: die Funktion hat keine App gestartet – sie muss `App::new(..)…run()` aufrufen \
                 (beendet sie sich vorher, z. B. wegen fehlender Argumente?)"
            ),
        }
    }

    // ------------------------------------------------------------------ Einstellungen (Builder)

    /// Fenstergröße in pt (Vorgabe: die der App bzw. 800 × 600).
    pub fn size(mut self, w: f32, h: f32) -> TestApp {
        self.cfg.size = Size::new(w, h);
        if let Some(host) = &mut self.host {
            host.resize(w, h);
            host.settle(SETTLE_FRAMES);
        }
        self
    }

    /// Pixel je pt (Vorgabe 1.0 – kleine, schnelle Bilder; 2.0 wie ein Retina-Display).
    pub fn scale(mut self, scale: f32) -> TestApp {
        assert!(scale > 0.0 && scale <= 4.0, "TestApp::scale: {scale} – erlaubt sind Werte über 0 bis 4");
        self.cfg.scale = scale;
        if let Some(host) = &mut self.host {
            host.scale = scale;
            let vp = host.ui.viewport();
            host.ui.set_viewport(vp, scale);
            host.settle(SETTLE_FRAMES);
        }
        self
    }

    /// Helles Theme (auch für Apps, die dem System folgen – das ist in Tests ohnehin hell).
    pub fn light(self) -> TestApp {
        self.with_mode(ThemeMode::Light)
    }

    /// Dunkles Theme.
    pub fn dark(self) -> TestApp {
        self.with_mode(ThemeMode::Dark)
    }

    fn with_mode(mut self, mode: ThemeMode) -> TestApp {
        self.cfg.mode = Some(mode);
        if let Some(host) = &mut self.host {
            velt_ui::set_theme_mode(mode);
            velt_ui::set_theme_instant(velt_ui::target_theme());
            host.settle(SETTLE_FRAMES);
        }
        self
    }

    /// Sprache, z. B. `"de-DE"` (Vorgabe: die der App, sonst `en-US` – nie die des Rechners).
    pub fn locale(mut self, tag: &str) -> TestApp {
        self.cfg.locale = Some(tag.to_string());
        if let Some(host) = &mut self.host {
            velt_ui::i18n::set_locale(tag);
            host.settle(SETTLE_FRAMES);
        }
        self
    }

    /// Fenstertitel (steht im Baum; Vorgabe: der der App bzw. „Velt“).
    pub fn title(mut self, title: &str) -> TestApp {
        self.cfg.title = title.to_string();
        if let Some(host) = &mut self.host {
            host.title = title.to_string();
        }
        self
    }

    /// Nur die Schriften aus diesem Ordner verwenden (`.ttf`/`.otf`/`.ttc`) statt der Systemschriften
    /// – dieselben Glyphen auf jedem Rechner, damit Bild-Snapshots über Betriebssysteme hinweg
    /// vergleichbar werden. Muss vor der ersten Aktion stehen.
    #[track_caller]
    pub fn font_dir(mut self, dir: impl Into<PathBuf>) -> TestApp {
        assert!(self.host.is_none(), "TestApp::font_dir muss vor der ersten Aktion stehen");
        self.cfg.font_dir = Some(dir.into());
        self
    }

    // ------------------------------------------------------------------ Start & Frames

    fn host(&mut self) -> &mut Harness {
        if self.host.is_none() {
            let h = self.start();
            self.host = Some(h);
        }
        match &mut self.host {
            Some(h) => h,
            None => unreachable!("gerade gestartet"),
        }
    }

    fn start(&mut self) -> Harness {
        let cfg = &mut self.cfg;
        // Theme wie beim echten Start (velt-shell `App::run`), mit „System = hell“.
        let system_dark = cfg.mode == Some(ThemeMode::Dark);
        match cfg.theme {
            None => velt_ui::set_system_dark_instant(system_dark),
            Some(t) => {
                velt_ui::set_theme_instant(t);
                let explicit_dark = velt_ui::is_dark();
                velt_ui::set_system_dark_instant(system_dark);
                velt_ui::set_dark(explicit_dark);
                velt_ui::set_theme_instant(velt_ui::target_theme());
            }
        }
        if let Some(mode) = cfg.mode {
            velt_ui::set_theme_mode(mode);
            velt_ui::set_theme_instant(velt_ui::target_theme());
        }
        let locale = cfg.locale.clone().unwrap_or_else(|| "en-US".into());
        velt_ui::i18n::set_locale(&locale);

        let db = gpu::font_db(cfg.font_dir.as_deref()).unwrap_or_else(|e| panic!("TestApp::font_dir: {e}"));
        let mut ui = Ui::new(TextSystem::with_db(db, &locale));
        ui.fixed_dt = Some(FRAME.as_secs_f32());
        // Wie ein echtes Fenster auf diesem System (macOS: Ampel-Platz links, sonst keiner).
        ui.set_window_metrics(WindowMetrics::platform_default(velt_ui::is_dark()));
        let max = 8192.0 / cfg.scale;
        ui.set_viewport(Size::new(cfg.size.w.clamp(1.0, max), cfg.size.h.clamp(1.0, max)), cfg.scale);
        ui.set_a11y_active(true);
        let view = cfg.view.take().unwrap_or_else(|| Box::new(|_| velt_ui::div()));
        let mut h = Harness {
            ui,
            view,
            scene: Scene::new(),
            atlas: GlyphAtlas::new(),
            gpu: None,
            title: cfg.title.clone(),
            scale: cfg.scale,
            wakes: test_support::wakes(),
            closed: false,
        };
        h.frame();
        h.settle(SETTLE_FRAMES);
        h
    }

    /// Einen Frame rechnen, falls etwas aussteht (Zustand geändert, Hintergrund-Thread hat geweckt).
    fn fresh(&mut self) -> &mut Harness {
        let h = self.host();
        if h.woke() || h.ui.needs_frame() {
            h.frame();
        }
        h
    }

    // ------------------------------------------------------------------ Befehle ausführen

    /// Befehl wie vom Devtools-Endpunkt ausführen: frischer Frame davor, Ruhe abwarten danach.
    fn exec(&mut self, cmd: Command) -> Result<Json, CmdError> {
        let h = self.fresh();
        let mut ex = Exec::new(cmd, true);
        // Wartende Phasen rechnen bei jeder Abfrage einen Frame weiter (virtuelle Zeit) – sie
        // enden also sicher; die Grenze ist nur ein Netz.
        for _ in 0..1_000_000 {
            match ex.poll(&mut *h) {
                Poll::Ready(r) => return r,
                Poll::Pending(_) => {}
            }
        }
        Err(CmdError::new("timeout", "Befehl wurde nicht fertig"))
    }

    #[track_caller]
    fn act(&mut self, call: &str, cmd: Command) -> Json {
        match self.exec(cmd) {
            Ok(j) => j,
            Err(e) => {
                let msg = self.failure(&format!("{call} fehlgeschlagen: {}", e.message), Some(&e));
                panic!("{msg}")
            }
        }
    }

    // ------------------------------------------------------------------ Aktionen

    /// Klicken (Maus runter und hoch in der Mitte des sichtbaren Teils).
    #[track_caller]
    pub fn click(&mut self, target: &str) -> &mut TestApp {
        let call = format!("click({target:?})");
        let sel = parse(&call, target);
        self.act(&call, Command::Click { target: sel, button: MouseButton::Left, count: 1 });
        self
    }

    /// Doppelklick.
    #[track_caller]
    pub fn double_click(&mut self, target: &str) -> &mut TestApp {
        let call = format!("double_click({target:?})");
        let sel = parse(&call, target);
        self.act(&call, Command::Click { target: sel, button: MouseButton::Left, count: 2 });
        self
    }

    /// Rechtsklick (Kontextmenü).
    #[track_caller]
    pub fn right_click(&mut self, target: &str) -> &mut TestApp {
        let call = format!("right_click({target:?})");
        let sel = parse(&call, target);
        self.act(&call, Command::Click { target: sel, button: MouseButton::Right, count: 1 });
        self
    }

    /// Maus über ein Element bewegen (Hover-Zustand). Tooltips erscheinen erst nach ihrer
    /// Verzögerung – danach `wait_ms(..)`.
    #[track_caller]
    pub fn hover(&mut self, target: &str) -> &mut TestApp {
        let call = format!("hover({target:?})");
        let sel = parse(&call, target);
        self.act(&call, Command::Hover { target: sel });
        self
    }

    /// Tastaturfokus auf ein Element (Eingabefeld, Schaltfläche …).
    #[track_caller]
    pub fn focus(&mut self, target: &str) -> &mut TestApp {
        let call = format!("focus({target:?})");
        let sel = parse(&call, target);
        self.act(&call, Command::Focus { target: sel });
        self
    }

    /// Text ins fokussierte Feld tippen (Zeichen für Zeichen). Ohne fokussiertes Feld scheitert der
    /// Test – erst `click`/`focus` oder gleich [`type_into`](Self::type_into).
    #[track_caller]
    pub fn type_text(&mut self, text: &str) -> &mut TestApp {
        let call = format!("type_text({text:?})");
        self.typing(&call, text, None, false);
        self
    }

    /// Feld fokussieren und Text anhängen.
    #[track_caller]
    pub fn type_into(&mut self, target: &str, text: &str) -> &mut TestApp {
        let call = format!("type_into({target:?}, {text:?})");
        let sel = parse(&call, target);
        self.typing(&call, text, Some(sel), false);
        self
    }

    /// Feld fokussieren, leeren und `text` eintippen.
    #[track_caller]
    pub fn fill(&mut self, target: &str, text: &str) -> &mut TestApp {
        let call = format!("fill({target:?}, {text:?})");
        let sel = parse(&call, target);
        self.typing(&call, text, Some(sel), true);
        self
    }

    #[track_caller]
    fn typing(&mut self, call: &str, text: &str, target: Option<Selector>, clear: bool) {
        let r = self.act(call, Command::Type { text: text.to_string(), target, clear, submit: false });
        if r.get("warning").is_some() {
            let msg = self.failure(
                &format!(
                    "{call} fehlgeschlagen: kein Textfeld fokussiert – die Tasten gingen an Tastenkürzel.\n  Tipp: \
                     app.type_into(\"#feld\", ..) oder vorher app.click(\"#feld\")"
                ),
                None,
            );
            panic!("{msg}");
        }
    }

    /// Taste oder Kürzel: `"Enter"`, `"Escape"`, `"Tab"`, `"Down"`, `"Shift+Tab"`, `"Ctrl+S"`,
    /// `"Cmd+S"`. `"CmdOrCtrl+S"` (auch `"Primary+S"`) ist ⌘ auf macOS und Strg sonst – damit
    /// laufen Tests für App-Kürzel auf jedem System.
    #[track_caller]
    pub fn press(&mut self, keys: &str) -> &mut TestApp {
        let call = format!("press({keys:?})");
        let cmd = Command::from_json(&Json::obj().with("cmd", "press").with("key", keys));
        match cmd {
            Ok(cmd) => {
                self.act(&call, cmd);
            }
            Err(e) => panic!("{call}: {}{}", e.message, e.hint.map(|h| format!(" – {h}")).unwrap_or_default()),
        }
        self
    }

    /// Über einem Element scrollen: `dy` in pt, positiv = nach unten (wie ein Trackpad).
    #[track_caller]
    pub fn scroll(&mut self, target: &str, dy: f32) -> &mut TestApp {
        let call = format!("scroll({target:?}, {dy})");
        let sel = parse(&call, target);
        self.act(&call, Command::Scroll { target: Some(sel), dx: 0.0, dy, precise: true });
        self
    }

    /// In der Fenstermitte scrollen (`dx`, `dy` in pt; positiv = nach rechts/unten).
    #[track_caller]
    pub fn scroll_by(&mut self, dx: f32, dy: f32) -> &mut TestApp {
        let call = format!("scroll_by({dx}, {dy})");
        self.act(&call, Command::Scroll { target: None, dx, dy, precise: true });
        self
    }

    /// Von einem Ziel zum anderen ziehen (Maus gedrückt, zehn Zwischenschritte). Ziele dürfen
    /// auch Punkte sein: `app.drag("#karte", "400,300")`.
    #[track_caller]
    pub fn drag(&mut self, from: &str, to: &str) -> &mut TestApp {
        let call = format!("drag({from:?}, {to:?})");
        let (a, b) = (parse(&call, from), parse(&call, to));
        self.act(&call, Command::Drag { from: a, to: b, steps: 10 });
        self
    }

    /// Fenstergröße ändern (pt) – Layout passt sich an wie beim Ziehen am Fensterrand.
    #[track_caller]
    pub fn resize(&mut self, w: f32, h: f32) -> &mut TestApp {
        let call = format!("resize({w}, {h})");
        self.cfg.size = Size::new(w, h);
        self.act(&call, Command::Resize { w, h });
        self
    }

    /// Hell/Dunkel umschalten – mit der echten Überblendung (danach in Ruhe).
    #[track_caller]
    pub fn set_dark(&mut self, dark: bool) -> &mut TestApp {
        let mode = if dark { ThemeMode::Dark } else { ThemeMode::Light };
        self.cfg.mode = Some(mode);
        self.act(&format!("set_dark({dark})"), Command::Theme(mode));
        self
    }

    /// Sprache wechseln, z. B. `"de-DE"`.
    #[track_caller]
    pub fn set_locale(&mut self, tag: &str) -> &mut TestApp {
        self.cfg.locale = Some(tag.to_string());
        self.act(&format!("set_locale({tag:?})"), Command::Locale(tag.to_string()));
        self
    }

    /// Ein Script wie bei `--script` bzw. `velt devtools script`, z. B.
    /// `"click-id inc; wait 10; assert-text 2"` – Schritt für Schritt mit genau einem Frame
    /// dazwischen. Scheitert ein Schritt, scheitert der Test mit Zeile und Grund.
    #[track_caller]
    pub fn run_script(&mut self, script: &str) -> &mut TestApp {
        let steps = match parse_script(script) {
            Ok(s) => s,
            Err(errors) => {
                let mut m = format!("run_script: Script ungültig ({} Fehler), nichts ausgeführt", errors.len());
                for e in &errors {
                    let _ = write!(m, "\n  {e}");
                }
                panic!("{m}");
            }
        };
        let mut run = ScriptRun::new(steps);
        let h = self.host();
        while run.poll(&mut *h).is_some() {}
        if run.outcome().failure.is_some() {
            let j = run.to_json();
            let f = j.get("failure").cloned().unwrap_or(Json::Null);
            let mut head = format!("run_script: {}", run.outcome().summary().trim_start_matches("velt headless: "));
            if let Some(hint) = f.get("hint").and_then(Json::as_str) {
                let _ = write!(head, "\n  Hinweis: {hint}");
            }
            if let Some(Json::Arr(s)) = f.get("suggestions") {
                let s: Vec<String> = s.iter().filter_map(Json::as_str).map(str::to_string).collect();
                let _ = write!(head, "\n  Ähnlich: {}", s.join(", "));
            }
            let msg = self.failure(&head, None);
            panic!("{msg}");
        }
        self
    }

    // ------------------------------------------------------------------ Zeit & Warten

    /// `n` Frames weiterrechnen (je 1/60 s virtuelle Zeit).
    pub fn wait_frames(&mut self, n: u32) -> &mut TestApp {
        let h = self.host();
        for _ in 0..n {
            h.frame();
        }
        self
    }

    /// Virtuelle Zeit vergehen lassen: Timer (`set_timeout`), Tooltips, Toasts laufen weiter –
    /// ohne dass der Test so lange wartet.
    pub fn wait_ms(&mut self, ms: u32) -> &mut TestApp {
        let n = (Duration::from_millis(u64::from(ms)).as_nanos()).div_ceil(FRAME.as_nanos()) as u32;
        self.wait_frames(n)
    }

    /// Frames rechnen, bis nichts mehr animiert (höchstens 10 s virtuell). `false`, wenn die UI
    /// danach noch animiert (Spinner, Endlos-Animation). Aktionen tun das schon von selbst.
    pub fn settle(&mut self) -> bool {
        self.host().settle(SETTLE_FRAMES)
    }

    /// Bis `cond` gilt, höchstens `frames` Frames (60 = 1 s virtuelle Zeit). Ergebnisse von
    /// Hintergrund-Threads (`wake_ui()`) brauchen echte Zeit: die Frist gilt darum auch in echter
    /// Zeit, gewartet wird aber nur, solange nichts passiert. Scheitert mit Meldung.
    ///
    /// ```ignore
    /// app.click("#laden");
    /// app.wait_until(|app| app.find_all("role:row").len() >= 10, 300);
    /// ```
    #[track_caller]
    pub fn wait_until(&mut self, cond: impl FnMut(&mut TestApp) -> bool, frames: u32) -> &mut TestApp {
        if !self.try_wait_until(cond, frames) {
            let secs = frames as f32 / 60.0;
            let msg =
                self.failure(&format!("wait_until: Bedingung nach {frames} Frames ({secs:.1} s) nicht erfüllt"), None);
            panic!("{msg}");
        }
        self
    }

    /// Wie [`wait_until`](Self::wait_until), aber `false` statt Fehlschlag.
    pub fn try_wait_until(&mut self, mut cond: impl FnMut(&mut TestApp) -> bool, frames: u32) -> bool {
        let real_budget = FRAME * frames;
        let started = Instant::now();
        let mut n = 0u32;
        loop {
            self.fresh();
            if cond(self) {
                return true;
            }
            if n < frames {
                self.host().frame();
                n += 1;
                continue;
            }
            // Virtuelle Frist vorbei, echte noch nicht: nur noch auf Hintergrund-Threads warten.
            if started.elapsed() >= real_budget {
                return false;
            }
            let h = self.host();
            // Auf Hintergrund-Threads warten: `wake_ui()` (Zähler) oder eine Zustellung an diesen
            // Thread (`velt_core::wake`, z. B. `use_resource`) – `park_until` kehrt dann sofort zurück.
            while !h.woke() && !h.ui.needs_frame() && started.elapsed() < real_budget {
                velt_core::wake::park_until(Instant::now() + Duration::from_millis(2));
            }
        }
    }

    /// Warten, bis das Ziel sichtbar ist (höchstens 5 s).
    #[track_caller]
    pub fn wait_for(&mut self, target: &str) -> &mut TestApp {
        let call = format!("wait_for({target:?})");
        let sel = parse(&call, target);
        if !self.try_wait_until(|app| app.locate(&sel).is_ok(), WAIT_FRAMES) {
            let nf = self.locate(&sel).err();
            let msg = self.failure_not_found(&format!("{call}: nach 5 s nicht erschienen"), nf.as_ref());
            panic!("{msg}");
        }
        self
    }

    /// Warten, bis das Ziel verschwunden ist (höchstens 5 s).
    #[track_caller]
    pub fn wait_gone(&mut self, target: &str) -> &mut TestApp {
        let call = format!("wait_gone({target:?})");
        let sel = parse(&call, target);
        if !self.try_wait_until(|app| app.locate(&sel).is_err(), WAIT_FRAMES) {
            let still = self.locate(&sel).map(|n| n.to_string()).unwrap_or_default();
            let msg = self.failure(&format!("{call}: nach 5 s noch sichtbar: {still}"), None);
            panic!("{msg}");
        }
        self
    }

    // ------------------------------------------------------------------ Abfragen

    /// Bestes sichtbares Element zum Ziel (auch hinter einem offenen Dialog). Ohne Treffer
    /// scheitert der Test mit ähnlichen Namen und dem, was zu sehen ist.
    #[track_caller]
    pub fn find(&mut self, target: &str) -> Node {
        let call = format!("find({target:?})");
        self.find_for(&call, target)
    }

    #[track_caller]
    fn find_for(&mut self, call: &str, target: &str) -> Node {
        let sel = parse(call, target);
        match self.locate(&sel) {
            Ok(n) => n,
            Err(nf) => {
                let msg = self.failure_not_found(&format!("{call}: {}", nf.message), Some(&nf));
                panic!("{msg}")
            }
        }
    }

    /// Wie [`find`](Self::find), aber `None` statt Fehlschlag.
    #[track_caller]
    pub fn try_find(&mut self, target: &str) -> Option<Node> {
        let sel = parse(&format!("try_find({target:?})"), target);
        self.locate(&sel).ok()
    }

    /// Ist das Ziel sichtbar?
    #[track_caller]
    pub fn exists(&mut self, target: &str) -> bool {
        self.try_find(target).is_some()
    }

    /// Alle sichtbaren Elemente, die zum Ziel passen – in Baum-Reihenfolge (oben vor unten,
    /// Eltern vor Kindern). Bei offenem Dialog nur dessen Inhalt.
    #[track_caller]
    pub fn find_all(&mut self, target: &str) -> Vec<Node> {
        let sel = parse(&format!("find_all({target:?})"), target);
        let tree = self.tree();
        tree.flatten().into_iter().filter(|n| sel.score(n).is_some()).map(Node::from_dev).collect()
    }

    /// Text des Ziels (siehe [`Node::text`]).
    #[track_caller]
    pub fn text(&mut self, target: &str) -> String {
        let call = format!("text({target:?})");
        self.find_for(&call, target).text
    }

    /// Element mit Tastaturfokus.
    pub fn focused(&mut self) -> Option<Node> {
        self.tree().flatten().into_iter().find(|n| n.focused).map(Node::from_dev)
    }

    /// Der semantische Baum wie bei `velt devtools tree`: Rollen, Namen, `#test_id`, Werte,
    /// Zustände und Rechtecke. `tree().to_json()` ist das JSON der Devtools.
    pub fn tree(&mut self) -> DevTree {
        let title = self.fresh().title.clone();
        self.host().ui.devtools_tree(&title)
    }

    /// Stabile Textform des Baums – ohne Koordinaten, darum auf jedem System gleich (das Format
    /// von [`assert_tree_snapshot!`](crate::assert_tree_snapshot)).
    pub fn tree_text(&mut self) -> String {
        query::stable_text(&self.tree())
    }

    /// Zustand wie `velt devtools state`: benannte Signals (`devtools::expose`), `use_state`-Hooks
    /// mit Aufrufstelle und weitere Signals (Passwörter verborgen).
    pub fn state(&mut self) -> Json {
        self.fresh().ui.devtools_state(200)
    }

    /// Details zu einem Element wie `velt devtools inspect`: Pfad, Layout, Stil, Handler.
    #[track_caller]
    pub fn inspect(&mut self, target: &str) -> Json {
        let call = format!("inspect({target:?})");
        let sel = parse(&call, target);
        match self.fresh().ui.devtools_inspect(&sel) {
            Ok(j) => j,
            Err(nf) => {
                let msg = self.failure_not_found(&format!("{call}: {}", nf.message), Some(&nf));
                panic!("{msg}")
            }
        }
    }

    /// Fehler, die die App seit dem Start dieser `TestApp` gemeldet hat: abgefangene Panics in
    /// Handlern und View, `report_error(..)` – mit Element und Hinweis, wo bekannt.
    pub fn errors(&mut self) -> Vec<String> {
        let mut out: Vec<String> =
            SEEN_ERRORS.with(|s| s.borrow().get(self.errors_from..).map(<[String]>::to_vec).unwrap_or_default());
        // Hat die App einen eigenen Fehler-Hook, bleiben die angezeigten Hinweise.
        for banner in self.tree().errors {
            let head = banner.split(" · ").next().unwrap_or(&banner);
            if !out.iter().any(|e| e.starts_with(head)) {
                out.push(banner);
            }
        }
        out
    }

    /// Bildschirmfoto in physischen Pixeln (Größe × `scale`). Öffnet beim ersten Mal die GPU
    /// (echte GPU, sonst Software-Rendering); ohne nutzbare GPU scheitert der Test.
    #[track_caller]
    pub fn screenshot(&mut self) -> Image {
        match self.try_screenshot() {
            Ok(img) => img,
            Err(e) => panic!("screenshot: {e}"),
        }
    }

    /// Wie [`screenshot`](Self::screenshot), aber mit `Err` statt Fehlschlag (z. B. ohne GPU).
    pub fn try_screenshot(&mut self) -> Result<Image, String> {
        let h = self.fresh();
        let (w, hh, px) = h.capture()?;
        Ok(Image::new(w, hh, px))
    }

    /// Fenstergröße in pt.
    pub fn viewport(&mut self) -> (f32, f32) {
        let v = self.host().ui.viewport();
        (v.w, v.h)
    }

    /// Hat die App ihr Fenster geschlossen (`window_action(WindowAction::Close)`)?
    pub fn closed(&mut self) -> bool {
        self.host().closed
    }

    // ------------------------------------------------------------------ Prüfungen

    /// Das Ziel zeigt genau `expected` (Leerraum am Rand zählt nicht) – bei Eingaben der Inhalt,
    /// sonst der Text (siehe [`Node::text`]).
    #[track_caller]
    pub fn assert_text(&mut self, target: &str, expected: &str) -> &mut TestApp {
        let call = format!("assert_text({target:?}, {expected:?})");
        let n = self.find_for(&call, target);
        if n.text.trim() != expected.trim() {
            let head = format!(
                "{call} fehlgeschlagen:\n  Element:  {n}\n  zeigt:    {}\n  erwartet: {}",
                quoted(&n.text),
                quoted(expected)
            );
            let head = self.with_text_elsewhere(head, expected);
            let msg = self.failure(&head, None);
            panic!("{msg}");
        }
        self
    }

    /// Das Ziel enthält `part` in seinem Text.
    #[track_caller]
    pub fn assert_text_contains(&mut self, target: &str, part: &str) -> &mut TestApp {
        let call = format!("assert_text_contains({target:?}, {part:?})");
        let n = self.find_for(&call, target);
        if !n.text.contains(part) {
            let head = format!(
                "{call} fehlgeschlagen:\n  Element:  {n}\n  zeigt:    {}\n  erwartet: enthält {}",
                quoted(&n.text),
                quoted(part)
            );
            let head = self.with_text_elsewhere(head, part);
            let msg = self.failure(&head, None);
            panic!("{msg}");
        }
        self
    }

    /// Das Ziel ist sichtbar (auch hinter einem offenen Dialog).
    #[track_caller]
    pub fn assert_visible(&mut self, target: &str) -> &mut TestApp {
        let call = format!("assert_visible({target:?})");
        self.find_for(&call, target);
        self
    }

    /// Das Ziel ist nicht (mehr) sichtbar.
    #[track_caller]
    pub fn assert_gone(&mut self, target: &str) -> &mut TestApp {
        let call = format!("assert_gone({target:?})");
        if let Some(n) = self.try_find(target) {
            let msg = self.failure(&format!("{call} fehlgeschlagen: noch sichtbar: {n}"), None);
            panic!("{msg}");
        }
        self
    }

    /// Das Ziel hat den Tastaturfokus.
    #[track_caller]
    pub fn assert_focused(&mut self, target: &str) -> &mut TestApp {
        let call = format!("assert_focused({target:?})");
        let n = self.find_for(&call, target);
        if !n.focused {
            let now = match self.focused() {
                Some(f) => f.to_string(),
                None => "nichts".into(),
            };
            let hint = if n.focusable || n.role == "textbox" {
                "app.focus(..) oder app.click(..) setzt den Fokus; Tab wandert weiter"
            } else {
                "das Element ist nicht fokussierbar (nur Eingaben und Bedienelemente)"
            };
            let msg = self.failure(
                &format!("{call} fehlgeschlagen:\n  Element:      {n}\n  Fokus liegt auf: {now}\n  Tipp: {hint}"),
                None,
            );
            panic!("{msg}");
        }
        self
    }

    /// Die App hat seit dem Start keine Fehler gemeldet (abgefangene Panics, `report_error`).
    #[track_caller]
    pub fn assert_no_errors(&mut self) -> &mut TestApp {
        let errors = self.errors();
        if !errors.is_empty() {
            let mut m = format!("assert_no_errors: die App hat {} Fehler gemeldet:", errors.len());
            for e in &errors {
                let _ = write!(m, "\n  ✗ {}", e.replace('\n', "\n    "));
            }
            panic!("{m}");
        }
        self
    }

    // ------------------------------------------------------------------ intern

    /// Sichtbares Element zum Selektor als [`Node`] (frischer Frame davor).
    pub(crate) fn locate(&mut self, sel: &Selector) -> Result<Node, NotFound> {
        let title = self.fresh().title.clone();
        let ui = &self.host().ui;
        let found = ui.devtools_find_visible(sel)?;
        let tree = ui.devtools_tree(&title);
        let node = found.node.and_then(|id| {
            let id = devtools::short_id(id);
            tree.flatten().into_iter().find(|n| devtools::short_id(n.node) == id).map(Node::from_dev)
        });
        Ok(node.unwrap_or_else(|| Node::from_found(&found)))
    }

    /// Wo `text` sonst zu sehen ist – für `assert_text`, wenn das Ziel etwas anderes zeigt.
    fn with_text_elsewhere(&mut self, mut head: String, text: &str) -> String {
        if text.trim().is_empty() {
            return head;
        }
        let sel = Selector::text(text.trim());
        let hits: Vec<String> = self
            .tree()
            .flatten()
            .into_iter()
            .filter(|n| sel.score(n).is_some_and(|s| s <= 1))
            .take(3)
            .map(|n| Node::from_dev(n).to_string())
            .collect();
        if !hits.is_empty() {
            let _ = write!(head, "\n  {} steht hier: {}", quoted(text.trim()), hits.join(" | "));
        }
        head
    }

    fn failure_not_found(&mut self, head: &str, nf: Option<&NotFound>) -> String {
        let mut m = head.to_string();
        if let Some(nf) = nf
            && !nf.suggestions.is_empty()
        {
            let _ = write!(m, "\n  Ähnlich: {}", nf.suggestions.join(", "));
        }
        let _ = write!(m, "\n  Tipp: {NOT_FOUND_TIP}");
        self.with_context(m)
    }

    /// Meldung + Hinweise zum Befehl + was die App gerade zeigt.
    pub(crate) fn failure(&mut self, head: &str, err: Option<&CmdError>) -> String {
        let mut m = head.to_string();
        if let Some(e) = err {
            if !e.suggestions.is_empty() {
                let _ = write!(m, "\n  Ähnlich: {}", e.suggestions.join(", "));
            }
            match e.code {
                "not_found" | "timeout" => {
                    let _ = write!(m, "\n  Tipp: {NOT_FOUND_TIP}");
                }
                _ => {
                    if let Some(h) = &e.hint {
                        let _ = write!(m, "\n  Hinweis: {h}");
                    }
                }
            }
        }
        self.with_context(m)
    }

    fn with_context(&mut self, mut m: String) -> String {
        let errors = self.errors();
        if !errors.is_empty() {
            m.push_str("\n  Fehler in der App:");
            for e in errors.iter().take(5) {
                let _ = write!(m, "\n    ✗ {}", e.replace('\n', "\n      "));
            }
        }
        let tree = self.tree();
        if tree.modal {
            m.push_str(
                "\n  Ein Dialog ist offen – nur sein Inhalt ist bedienbar (app.press(\"Escape\") schließt ihn meist).",
            );
        }
        m.push_str("\n  Sichtbar (app.tree_text()):\n");
        m.push_str(&query::excerpt(&tree, EXCERPT_LINES, "    "));
        m
    }
}

#[track_caller]
fn parse(call: &str, target: &str) -> Selector {
    query::parse_selector(target).unwrap_or_else(|e| panic!("{call}: {e}"))
}

// ====================================================================== Host

/// Die App offscreen: Frames auf der CPU (Layout + Zeichenliste), GPU erst für Bilder.
pub(crate) struct Harness {
    pub ui: Ui,
    view: View,
    scene: Scene,
    /// Glyphen-Atlas, solange es keinen Renderer gibt (danach lebt er dort).
    atlas: GlyphAtlas,
    gpu: Option<Gpu>,
    pub title: String,
    scale: f32,
    /// Stand von `wake_ui()` beim letzten Frame.
    wakes: u64,
    closed: bool,
}

impl Harness {
    /// Hat seit dem letzten Frame ein Thread `wake_ui()` gerufen?
    fn woke(&self) -> bool {
        test_support::wakes() != self.wakes
    }

    /// Frames, bis nichts mehr ansteht; `false`, wenn es nach `max` Frames noch animiert.
    fn settle(&mut self, max: u32) -> bool {
        for _ in 0..max {
            if !self.woke() && !self.ui.needs_frame() {
                return true;
            }
            self.frame();
        }
        !self.woke() && !self.ui.needs_frame()
    }

    fn pixel_size(&self) -> (u32, u32) {
        let v = self.ui.viewport();
        (((v.w * self.scale) as u32).max(1), ((v.h * self.scale) as u32).max(1))
    }
}

impl Host for Harness {
    fn ui(&mut self) -> &mut Ui {
        &mut self.ui
    }

    fn frame(&mut self) {
        clock::advance(FRAME);
        let wakes = test_support::wakes();
        if wakes != self.wakes {
            // Wie die Event-Loop nach `wake_ui()`: View neu bauen.
            self.wakes = wakes;
            velt_core::mark_dirty();
        }
        let Harness { ui, view, scene, atlas, gpu, .. } = self;
        let atlas = match gpu {
            Some(g) => g.atlas(),
            None => atlas,
        };
        ui.frame(&mut **view, scene, atlas);
        if atlas.take_overflow() {
            // Atlas voll: leeren und gleich nochmal (wie im Fenster).
            atlas.clear();
            ui.frame(&mut **view, scene, atlas);
        }
        for a in ui.take_actions() {
            if a == WindowAction::Close {
                self.closed = true;
            }
        }
    }

    fn tick(&mut self) {
        self.frame();
    }

    fn capture(&mut self) -> Result<(u32, u32, Vec<u8>), String> {
        if self.gpu.is_none() {
            self.gpu = Some(Gpu::new(&mut self.atlas)?);
        }
        let (w, h) = self.pixel_size();
        let Harness { gpu, scene, .. } = self;
        match gpu {
            Some(g) => Ok((w, h, g.capture(scene, w, h))),
            None => Err("keine GPU".into()),
        }
    }

    fn resize(&mut self, w: f32, h: f32) {
        // GPU-Texturen: höchstens 8192 px je Kante.
        let max = 8192.0 / self.scale;
        self.ui.set_viewport(Size::new(w.clamp(1.0, max), h.clamp(1.0, max)), self.scale);
    }

    fn title(&self) -> String {
        self.title.clone()
    }

    fn quit(&mut self) {
        self.closed = true;
    }

    fn headless(&self) -> bool {
        true
    }
}
