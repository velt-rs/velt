//! Zustand, der *außerhalb* von Ereignissen entsteht – Timer, `wake_ui()` aus anderen Threads,
//! `use_resource`-Ergebnisse – baut headless neu und weckt die Schleife zur richtigen Zeit:
//! einmal über den echten Script-Ausführer (`--script`), einmal über die Warte-Logik des
//! Headless-Servers (`--headless`, Devtools). Ohne GPU: Baum, Layout und Ereignisse laufen echt.

use std::rc::Rc;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use velt_core::{Signal, Size};
use velt_ui::devtools::{self, Selector};
use velt_ui::{Cx, Element, ResourceState, Ui, col, set_timeout, text, use_resource, use_state};

use crate::devtools_exec::{Host, ScriptRun, parse_script};

struct TestHost {
    ui: Ui,
    view: crate::View,
    scene: velt_render::Scene,
    atlas: velt_render::GlyphAtlas,
    frames: u32,
}

impl Host for TestHost {
    fn ui(&mut self) -> &mut Ui {
        &mut self.ui
    }

    fn frame(&mut self) {
        self.frames += 1;
        self.ui.frame(&mut *self.view, &mut self.scene, &mut self.atlas);
    }

    fn tick(&mut self) {
        self.frame();
    }

    fn capture(&mut self) -> Result<(u32, u32, Vec<u8>), String> {
        Err("keine GPU im Test".into())
    }

    fn resize(&mut self, w: f32, h: f32) {
        self.ui.set_viewport(Size::new(w, h), 1.0);
    }

    fn title(&self) -> String {
        "Wecken".into()
    }

    fn quit(&mut self) {}

    fn headless(&self) -> bool {
        true
    }
}

fn host(view: impl FnMut(&mut Cx) -> Element + 'static) -> TestHost {
    devtools::set_capture(true);
    let mut ui = Ui::new(velt_text::TextSystem::new_fast());
    ui.fixed_dt = Some(1.0 / 60.0);
    ui.set_viewport(Size::new(640.0, 480.0), 1.0);
    let (scene, atlas) = (velt_render::Scene::new(), velt_render::GlyphAtlas::new());
    TestHost { ui, view: Box::new(view), scene, atlas, frames: 0 }
}

/// Intervall aus `set_timeout` (wie im Guide): zählt bis 3 und hört dann auf.
fn every(interval: Duration, n: Signal<u32>) {
    set_timeout(interval, move || {
        n.update(|v| *v += 1);
        if n.try_get().is_some_and(|v| v < 3) {
            every(interval, n);
        }
    });
}

fn shows(h: &mut TestHost, s: &str) -> bool {
    h.ui.devtools_find_visible(&Selector::text(s)).is_ok()
}

/// Script ausführen, bis es fertig ist (wie `headless::run`).
fn run_script(h: &mut TestHost, src: &str) {
    let mut run = ScriptRun::new(parse_script(src).expect("Script"));
    let t0 = Instant::now();
    while let Some(t) = run.poll(h) {
        let now = Instant::now();
        if t > now {
            std::thread::sleep(t - now);
        }
        assert!(t0.elapsed() < Duration::from_secs(30), "Script hängt");
    }
    assert!(run.outcome().failure.is_none(), "{src}: {}", run.outcome().summary());
}

/// Timer (einmalig und als Intervall), ein Hintergrund-Thread mit `wake_ui()` und `use_resource`:
/// alles erscheint im Script-Lauf, ohne dass ein Klick oder eine Taste den Neuaufbau anstößt.
#[test]
fn script_run_rebuilds_after_timers_wake_ui_and_resources() {
    // Dieser Test-Thread ist der UI-Thread der „App“: Ziel von `wake_ui()`.
    velt_core::wake::set_main_thread();
    let (tx, rx) = mpsc::channel::<String>();
    // Der Hintergrund-Thread meldet sich erst, wenn alle Timer durch sind: dann kann nur noch
    // `wake_ui()` (am Ende von `spawn_bg`) den Neuaufbau auslösen, der den Kanal leert.
    let (go_tx, go_rx) = mpsc::channel::<()>();
    let go_rx = std::sync::Arc::new(std::sync::Mutex::new(go_rx));
    let status = Signal::new(String::from("wartet"));
    let view = move |_cx: &mut Cx| {
        // Ergebnisse aus Hintergrund-Threads abholen (das Muster aus dem Guide).
        while let Ok(msg) = rx.try_recv() {
            status.set(msg);
        }
        // Einmal beim ersten Erscheinen starten: der Initialisierer von use_state.
        let fired = use_state(|| false);
        use_state(|| set_timeout(Duration::from_millis(40), move || fired.set(true)));
        let ticks = use_state(|| 0_u32);
        use_state(|| every(Duration::from_millis(15), ticks));
        let (tx, go) = (tx.clone(), go_rx.clone());
        use_state(move || {
            crate::cloud::spawn_bg(move || {
                let _ = go.lock().map(|rx| rx.recv());
                let _ = tx.send("fertig".into());
            })
        });
        let loaded = use_resource("profil", || {
            std::thread::sleep(Duration::from_millis(25));
            Ok::<_, String>(String::from("Ada"))
        });
        col()
            .child(text(if fired.get() { "Timer: ja" } else { "Timer: nein" }))
            .child(text(format!("Takte: {}", ticks.get())))
            .child(text(format!("Hintergrund: {}", status.get())))
            .child(text(match loaded.get() {
                ResourceState::Loading(_) => "Profil: lädt".to_string(),
                ResourceState::Ready(name) => format!("Profil: {name}"),
                ResourceState::Error(e) => format!("Profil: Fehler {e}"),
            }))
    };
    let mut h = host(view);
    h.frame();
    assert!(shows(&mut h, "Timer: nein") && shows(&mut h, "Profil: lädt"));

    run_script(&mut h, "wait-text Timer: ja; wait-text Takte: 3; wait-text Profil: Ada; wait 5");
    assert!(shows(&mut h, "Hintergrund: wartet"));
    go_tx.send(()).expect("Hintergrund freigeben");
    run_script(&mut h, "wait-text Hintergrund: fertig; assert-text Timer: ja");
}

/// Die Warte-Logik des Headless-Servers (`headless::serve`): ohne Arbeit schläft die Schleife bis
/// zur nächsten Timer-Frist – ein Ergebnis aus dem Hintergrund weckt sie sofort.
#[test]
fn serve_loop_wakes_at_timer_deadline_and_on_results() {
    let built = Rc::new(std::cell::Cell::new(0_u32));
    let b = built.clone();
    let (go_tx, go_rx) = mpsc::channel::<()>();
    let go_rx = std::sync::Arc::new(std::sync::Mutex::new(go_rx));
    let view = move |_cx: &mut Cx| {
        b.set(b.get() + 1);
        let due = use_state(|| false);
        use_state(|| set_timeout(Duration::from_millis(60), move || due.set(true)));
        let gate = go_rx.clone();
        let data = use_resource(1, move || {
            // Wartet, bis der Test den Lauf freigibt (deterministisch statt Schlafzeiten).
            let _ = gate.lock().map(|rx| rx.recv());
            Ok::<_, ()>(7)
        });
        col().child(text(if due.get() { "frist: um" } else { "frist: läuft" })).child(text(match data.get() {
            ResourceState::Ready(v) => format!("daten: {v}"),
            _ => "daten: lädt".to_string(),
        }))
    };
    let mut h = host(view);
    h.frame();
    let settle = |h: &mut TestHost| {
        while h.ui.needs_frame() && h.frames < 500 {
            h.frame();
        }
    };
    settle(&mut h);
    let builds = built.get();

    // 1) Nichts zu tun außer dem Timer: die Schleife schläft genau bis zu seiner Frist.
    let deadline = h.ui.next_wakeup().expect("Timer meldet seine Frist");
    assert!(!h.ui.needs_frame(), "vor der Frist ist nichts zu tun");
    velt_core::wake::park_until(deadline);
    assert!(Instant::now() >= deadline);
    h.ui.run_pending();
    assert!(h.ui.needs_frame(), "fälliger Timer hat ein Signal gesetzt → Frame nötig");
    h.frame();
    assert!(built.get() > builds, "Timer-Änderung baut neu");
    assert!(shows(&mut h, "frist: um"));
    settle(&mut h);

    // 2) Kein Timer mehr: ohne Weckruf schliefe die Schleife bis zur Rückfallfrist (hier 30 s).
    assert_eq!(h.ui.next_wakeup(), None);
    let t0 = Instant::now();
    go_tx.send(()).expect("Lauf freigeben");
    velt_core::wake::park_until(t0 + Duration::from_secs(30));
    assert!(t0.elapsed() < Duration::from_secs(20), "das Ergebnis weckt die wartende Schleife");
    assert!(h.ui.needs_frame(), "angekommenes Ergebnis → Frame nötig");
    let before = built.get();
    h.frame();
    assert!(built.get() > before, "Ergebnis baut neu");
    assert!(shows(&mut h, "daten: 7"));
}
