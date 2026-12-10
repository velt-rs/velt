//! Zustand über Builds hinweg: `use_resource` (Laden im Hintergrund), `use_memo`, verschachtelte
//! `memo`s, veraltete Signal-Handles in Timern und die Warnung vor `Signal::new` im View.
//!
//! Alles läuft durch ein echtes `Ui` (ohne GPU). Hintergrund-Arbeit wartet auf eine Freigabe aus
//! dem Test statt auf Schlafzeiten – das Ergebnis kommt so in einer festen Reihenfolge an.

use std::cell::{Cell, RefCell};
use std::fmt::Debug;
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use velt_core::signal::Diag;
use velt_core::{Signal, Size, signal_count};
use velt_render::{GlyphAtlas, Scene};
use velt_text::TextSystem;
use velt_ui::{
    Cx, Element, Resource, ResourceState, Ui, col, memo, request_rebuild, set_timeout, text, use_memo, use_resource,
    use_state,
};

struct App {
    ui: Ui,
    scene: Scene,
    atlas: GlyphAtlas,
    view: Box<dyn FnMut(&mut Cx) -> Element>,
}

impl App {
    fn new(view: impl FnMut(&mut Cx) -> Element + 'static) -> App {
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.fixed_dt = Some(1.0 / 60.0);
        ui.set_viewport(Size::new(480.0, 320.0), 1.0);
        let mut app = App { ui, scene: Scene::new(), atlas: GlyphAtlas::new(), view: Box::new(view) };
        app.frame();
        app
    }

    fn frame(&mut self) {
        self.ui.frame(&mut *self.view, &mut self.scene, &mut self.atlas);
    }

    /// Frames, bis nichts mehr ansteht (ein Schreiben im Build baut ein weiteres Mal).
    fn settle(&mut self) {
        for _ in 0..20 {
            if !self.ui.needs_frame() {
                return;
            }
            self.frame();
        }
        panic!("UI kommt nicht zur Ruhe");
    }

    /// Ein Build ohne Zustandsänderung (z. B. damit nicht mehr Gebautes eingesammelt wird).
    fn rebuild(&mut self) {
        request_rebuild();
        self.frame();
    }
}

/// Freigabe für Hintergrund-Läufe: Lauf `n` wartet, bis der Test `open(n)` ruft.
#[derive(Clone, Default)]
struct Gate(Arc<(Mutex<Vec<u32>>, Condvar)>);

impl Gate {
    fn open(&self, n: u32) {
        let (m, cv) = &*self.0;
        m.lock().expect("Gate").push(n);
        cv.notify_all();
    }

    fn wait(&self, n: u32) {
        let (m, cv) = &*self.0;
        let mut open = m.lock().expect("Gate");
        while !open.contains(&n) {
            open = cv.wait(open).expect("Gate");
        }
    }
}

/// Wartet, bis ein Ergebnis den UI-Thread weckt (wie die schlafende Event-Loop).
fn wait_for_wake() {
    let deadline = Instant::now() + Duration::from_secs(20);
    while !velt_core::wake::rebuild_pending() {
        assert!(Instant::now() < deadline, "kein Weckruf vom Hintergrund-Thread");
        velt_core::wake::park_until(deadline);
    }
}

fn describe<T: Debug, E: Debug>(s: ResourceState<T, E>) -> String {
    match s {
        ResourceState::Loading(None) => "lädt".into(),
        ResourceState::Loading(Some(prev)) => format!("lädt neu ({prev:?})"),
        ResourceState::Ready(v) => format!("fertig: {v:?}"),
        ResourceState::Error(e) => format!("Fehler: {e:?}"),
    }
}

#[test]
fn resource_goes_from_loading_to_ready_and_wakes_the_ui() {
    let gate = Gate::default();
    let shown = Rc::new(RefCell::new(String::new()));
    let (g, sh) = (gate.clone(), shown.clone());
    let mut app = App::new(move |_| {
        let g = g.clone();
        let user = use_resource("ada", move || {
            g.wait(1);
            Ok::<_, String>(String::from("Ada"))
        });
        *sh.borrow_mut() = describe(user.get());
        col()
    });
    app.settle();
    assert_eq!(*shown.borrow(), "lädt");
    assert!(!app.ui.needs_frame(), "während des Ladens ist nichts zu tun – kein Frame");

    gate.open(1);
    wait_for_wake();
    assert!(app.ui.needs_frame(), "das Ergebnis weckt die UI");
    app.frame();
    assert!(app.ui.stats().rebuilt, "das Ergebnis baut neu");
    assert_eq!(*shown.borrow(), r#"fertig: "Ada""#);
    app.settle();
    assert_eq!(velt_core::wake::pending_count(), 0);
}

#[test]
fn result_of_an_outdated_run_is_dropped_after_a_key_change() {
    let gate = Gate::default();
    let key = Signal::new(1_u32);
    let shown = Rc::new(RefCell::new(String::new()));
    let (g, sh) = (gate.clone(), shown.clone());
    let mut app = App::new(move |_| {
        let k = key.get();
        let g = g.clone();
        // Der Lauf für Schlüssel k wartet auf Freigabe k: der Test bestimmt die Reihenfolge.
        let r = use_resource(k, move || {
            g.wait(k);
            Ok::<_, String>(k * 10)
        });
        *sh.borrow_mut() = describe(r.get());
        col()
    });
    app.settle();
    assert_eq!(*shown.borrow(), "lädt");

    key.set(2);
    app.settle();
    assert_eq!(*shown.borrow(), "lädt");
    gate.open(2);
    wait_for_wake();
    app.settle();
    assert_eq!(*shown.borrow(), "fertig: 20");

    // Der überholte Lauf für Schlüssel 1 endet erst jetzt – sein Ergebnis wird verworfen.
    gate.open(1);
    wait_for_wake();
    app.settle();
    assert_eq!(*shown.borrow(), "fertig: 20");
    assert_eq!(velt_core::wake::pending_count(), 0, "beide Läufe sind abgeschlossen");

    // Nächster Schlüssel: neuer Lauf, der vorige Wert bleibt bis zum Ergebnis sichtbar.
    key.set(3);
    app.settle();
    assert_eq!(*shown.borrow(), "lädt neu (20)");
    gate.open(3);
    wait_for_wake();
    app.settle();
    assert_eq!(*shown.borrow(), "fertig: 30");
}

#[test]
fn error_state_and_refetch_keep_the_last_good_value() {
    let gate = Gate::default();
    let attempts = Arc::new(AtomicU32::new(0));
    let shown = Rc::new(RefCell::new(String::new()));
    let handle: Rc<Cell<Option<Resource<u32, &'static str>>>> = Rc::new(Cell::new(None));
    let (g, a, sh, h) = (gate.clone(), attempts.clone(), shown.clone(), handle.clone());
    let mut app = App::new(move |_| {
        let (g, a) = (g.clone(), a.clone());
        let r = use_resource((), move || {
            let n = a.fetch_add(1, Ordering::SeqCst) + 1;
            g.wait(n);
            if n == 1 { Err("offline") } else { Ok(n) }
        });
        h.set(Some(r));
        *sh.borrow_mut() = describe(r.get());
        col()
    });
    let res = handle.get().expect("Resource");
    gate.open(1);
    wait_for_wake();
    app.settle();
    assert_eq!(*shown.borrow(), r#"Fehler: "offline""#);
    assert_eq!((res.value(), res.is_loading()), (None, false));

    // „Erneut versuchen“: noch kein guter Wert → einfach „lädt“.
    res.refetch();
    app.settle();
    assert_eq!(*shown.borrow(), "lädt");
    assert!(res.is_loading());
    gate.open(2);
    wait_for_wake();
    app.settle();
    assert_eq!(*shown.borrow(), "fertig: 2");

    // Neu laden mit gutem Wert: der bleibt sichtbar, bis das neue Ergebnis da ist.
    res.refetch();
    app.settle();
    assert_eq!(*shown.borrow(), "lädt neu (2)");
    assert_eq!(res.value(), Some(2));
    gate.open(3);
    wait_for_wake();
    app.settle();
    assert_eq!(*shown.borrow(), "fertig: 3");
    assert_eq!(attempts.load(Ordering::SeqCst), 3, "jeder refetch genau ein Lauf");
    res.with(|s| assert_eq!(s, ResourceState::Ready(&3)));
}

thread_local! {
    static SEEN: RefCell<Vec<(Diag, String)>> = const { RefCell::new(Vec::new()) };
}

fn capture(level: Diag, msg: &str) {
    SEEN.with(|s| s.borrow_mut().push((level, msg.to_string())));
}

fn take_seen() -> Vec<(Diag, String)> {
    SEEN.with(|s| std::mem::take(&mut *s.borrow_mut()))
}

#[test]
fn result_after_unmount_is_dropped_quietly_and_frees_the_signal() {
    let gate = Gate::default();
    let show = Signal::new(true);
    let g = gate.clone();
    let mut app = App::new(move |_| {
        if show.get() {
            let g = g.clone();
            let r = use_resource(7, move || {
                g.wait(7);
                Ok::<_, ()>(7)
            });
            let _ = r.is_loading();
        }
        col()
    });
    velt_core::signal::set_diagnostics(Some(capture));
    app.settle();
    let with_resource = signal_count();
    show.set(false);
    app.settle();
    app.rebuild();
    assert_eq!(signal_count(), with_resource - 1, "Zustand der verschwundenen Komponente ist freigegeben");

    gate.open(7);
    wait_for_wake();
    app.settle();
    assert_eq!(velt_core::wake::pending_count(), 0);
    assert!(take_seen().is_empty(), "ein spätes Ergebnis ist kein Fehler – kein Hinweis");
    velt_core::signal::set_diagnostics(None);
}

#[test]
fn use_memo_recomputes_only_when_deps_or_read_signals_change() {
    let calls = Rc::new(Cell::new(0_u32));
    let items = Signal::new(vec![3, 1, 2]);
    let descending = Signal::new(false);
    let unrelated = Signal::new(0);
    let out = Rc::new(RefCell::new(Vec::new()));
    let (c, o) = (calls.clone(), out.clone());
    let mut app = App::new(move |_| {
        let desc = descending.get();
        let _ = unrelated.get();
        let c = c.clone();
        let sorted = use_memo(desc, move || {
            c.set(c.get() + 1);
            let mut v = items.get();
            v.sort();
            if desc {
                v.reverse();
            }
            v
        });
        *o.borrow_mut() = sorted;
        col()
    });
    assert_eq!((calls.get(), out.borrow().clone()), (1, vec![1, 2, 3]));
    app.rebuild();
    unrelated.set(1);
    app.frame();
    assert!(app.ui.stats().rebuilt);
    assert_eq!(calls.get(), 1, "Rebuild ohne geänderte Eingaben rechnet nicht neu");

    items.update(|v| v.push(0));
    app.frame();
    assert_eq!((calls.get(), out.borrow().clone()), (2, vec![0, 1, 2, 3]), "gelesenes Signal geändert");
    descending.set(true);
    app.frame();
    assert_eq!((calls.get(), out.borrow().clone()), (3, vec![3, 2, 1, 0]), "deps geändert");
    descending.set(true);
    app.frame();
    assert_eq!(calls.get(), 3, "gleiche deps, gleiche Signals");
}

#[test]
fn outer_memo_rebuilds_when_a_cached_inner_memo_or_use_memo_would() {
    let outer_sig = Signal::new(0);
    let inner_sig = Signal::new(1);
    let derived_sig = Signal::new(10);
    let (outer_seen, inner_seen) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
    let (o, i) = (outer_seen.clone(), inner_seen.clone());
    let mut app = App::new(move |_| {
        let (o, i) = (o.clone(), i.clone());
        memo("outer", move || {
            let _ = outer_sig.get();
            let derived = use_memo((), || derived_sig.get() * 2);
            o.set(derived);
            col().child(text(format!("{derived}"))).child(memo("inner", move || {
                i.set(inner_sig.get());
                text(format!("{}", inner_sig.get()))
            }))
        })
    });
    assert_eq!((outer_seen.get(), inner_seen.get()), (20, 1));
    // Das äußere memo baut neu, das innere und use_memo treffen dabei ihren Cache …
    outer_sig.set(1);
    app.frame();
    // … eine Änderung *nur* ihrer Signals muss danach trotzdem durchkommen.
    inner_sig.set(2);
    app.frame();
    assert_eq!(inner_seen.get(), 2, "inneres memo ist veraltet");
    derived_sig.set(11);
    app.frame();
    assert_eq!(outer_seen.get(), 22, "use_memo im memo ist veraltet");
}

#[test]
fn timer_of_a_vanished_component_cannot_touch_a_reused_slot() {
    let show = Signal::new(true);
    let counter: Rc<Cell<Option<Signal<i32>>>> = Rc::new(Cell::new(None));
    let c = counter.clone();
    let mut app = App::new(move |_| {
        if show.get() {
            let n = use_state(|| 0);
            c.set(Some(n));
            use_state(|| set_timeout(Duration::from_millis(20), move || n.set(99)));
        }
        col()
    });
    let old = counter.get().expect("Zähler");
    show.set(false);
    app.settle();
    app.rebuild();
    assert_eq!(old.try_get(), None, "Zustand der Komponente ist freigegeben");
    // Freie Plätze werden wiederverwendet: einer der neuen Signals liegt, wo der Zähler lag.
    let fresh: Vec<Signal<i32>> = (0..4).map(|_| Signal::new(5)).collect();
    let reused = *fresh.iter().find(|s| s.debug_index() == old.debug_index()).expect("Platz wiederverwendet");

    std::thread::sleep(Duration::from_millis(30));
    app.ui.run_pending();
    assert_eq!(reused.get(), 5, "der alte Timer darf das neue Signal nicht ändern");
    assert_eq!(old.try_get(), None);
}

#[cfg(debug_assertions)]
#[test]
fn signal_new_in_the_view_warns_once_but_not_in_hooks() {
    let mut app = App::new(|_| {
        let leaked = Signal::new(0_u8);
        let in_hook = use_state(|| Signal::new(1_u8));
        let in_memo = use_memo((), || Signal::new(2_u8));
        let _ = (leaked, in_hook, in_memo);
        col()
    });
    velt_core::signal::set_diagnostics(Some(capture));
    app.rebuild();
    app.rebuild();
    app.rebuild();
    let seen = take_seen();
    assert_eq!(seen.len(), 1, "genau eine Warnung je Aufrufstelle: {seen:?}");
    assert_eq!(seen[0].0, Diag::Warn);
    // Unter Windows nennt `Location::caller()` den Pfad mit Backslashes.
    assert!(seen[0].1.replace('\\', "/").contains("tests/state.rs") && seen[0].1.contains("use_state"), "{seen:?}");
    // Außerhalb eines Builds (main(), Handler, Timer) ist Signal::new richtig.
    let _ok = Signal::new(3_u8);
    assert!(take_seen().is_empty());
    velt_core::signal::set_diagnostics(None);
}
