//! `use_resource` überholen: ein `refetch()` zwischen Ergebnis und nächstem Build.
//!
//! Alles läuft durch ein echtes `Ui` (ohne GPU). Hintergrund-Arbeit wartet auf eine Freigabe aus
//! dem Test statt auf Schlafzeiten – Ergebnisse kommen so in einer festen Reihenfolge an. Die
//! übrigen `use_resource`-Tests stehen in `tests/state.rs`.

use std::cell::{Cell, RefCell};
use std::fmt::Debug;
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use velt_core::Size;
use velt_render::{GlyphAtlas, Scene};
use velt_text::TextSystem;
use velt_ui::{Cx, Element, Resource, ResourceState, Ui, col, use_resource};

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

/// `refetch()` überholt den laufenden Lauf sofort – auch wenn dessen Ergebnis noch vor dem
/// nächsten Build ankommt (erst dort startet der neue Lauf). Sonst würde der alte Wert als
/// „vorheriger Wert“ des neuen Laufs übernommen und bliebe nach dessen Fehler als `value()` stehen.
#[test]
fn result_arriving_between_refetch_and_the_next_build_is_dropped() {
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
            if n == 1 { Ok(1) } else { Err("offline") }
        });
        h.set(Some(r));
        *sh.borrow_mut() = describe(r.get());
        col()
    });
    let res = handle.get().expect("Resource");
    app.settle();
    assert_eq!(*shown.borrow(), "lädt");

    // „Neu laden“ – und noch vor dem nächsten Frame endet der erste Lauf.
    res.refetch();
    gate.open(1);
    wait_for_wake();
    // Der Frame stellt erst zu und baut dann (dabei startet der zweite Lauf).
    app.frame();
    assert_eq!(*shown.borrow(), "lädt", "das Ergebnis des überholten Laufs zählt nicht");
    assert_eq!(res.value(), None);
    app.settle();

    gate.open(2);
    wait_for_wake();
    app.settle();
    assert_eq!(*shown.borrow(), r#"Fehler: "offline""#);
    assert_eq!(res.value(), None, "kein Wert aus dem überholten Lauf");
    assert_eq!(attempts.load(Ordering::SeqCst), 2, "refetch startet genau einen weiteren Lauf");
    assert_eq!(velt_core::wake::pending_count(), 0);
}
