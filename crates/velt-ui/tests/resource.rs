//! `use_resource` überholen und abbrechen: ein `refetch()` zwischen Ergebnis und nächstem Build,
//! `resource_cancelled()` nach neuem Schlüssel, `refetch()` und Verschwinden der Komponente.
//!
//! Alles läuft durch ein echtes `Ui` (ohne GPU). Hintergrund-Arbeit wartet auf eine Freigabe aus
//! dem Test statt auf Schlafzeiten – Ergebnisse kommen so in einer festen Reihenfolge an. Die
//! übrigen `use_resource`-Tests stehen in `tests/state.rs`.

use std::cell::{Cell, RefCell};
use std::fmt::Debug;
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Condvar, Mutex, mpsc};
use std::time::{Duration, Instant};

use velt_core::{Signal, Size};
use velt_render::{GlyphAtlas, Scene};
use velt_text::TextSystem;
use velt_ui::{Cx, Element, Resource, ResourceState, Ui, col, request_rebuild, resource_cancelled, use_resource};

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

    /// Frames und kurzes Warten auf Hintergrund-Threads, bis `done` gilt (höchstens 20 s).
    fn run_until(&mut self, what: &str, mut done: impl FnMut() -> bool) {
        let deadline = Instant::now() + Duration::from_secs(20);
        loop {
            self.settle();
            if done() {
                return;
            }
            assert!(Instant::now() < deadline, "nicht erreicht: {what}");
            velt_core::wake::park_until(Instant::now() + Duration::from_millis(5));
        }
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

/// Nächste Meldung eines Hintergrund-Laufs (höchstens 20 s warten).
fn recv(rx: &mpsc::Receiver<&'static str>) -> &'static str {
    rx.recv_timeout(Duration::from_secs(20)).expect("Meldung vom Hintergrund-Thread")
}

/// Lange Arbeit, die zwischendurch fragt, ob sie noch gebraucht wird – und meldet, wie sie endet.
/// Ohne Abbruch hört sie nach 10 s von selbst auf.
fn until_cancelled(tx: mpsc::Sender<&'static str>) -> Result<u32, String> {
    let _ = tx.send("läuft");
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        if resource_cancelled() {
            let _ = tx.send("abgebrochen");
            return Err("abgebrochen".into());
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    let _ = tx.send("lief zu Ende");
    Err("lief zu Ende".into())
}

/// Ein neuer Schlüssel überholt den laufenden Lauf: dessen Arbeit sieht `resource_cancelled()`
/// und hört auf, statt bis zum Ende weiterzulaufen. Der neue Lauf ist nicht abgebrochen.
#[test]
fn a_new_key_cancels_the_running_work() {
    let (old_tx, old_rx) = mpsc::channel();
    let (new_tx, new_rx) = mpsc::channel();
    let gate = Gate::default();
    let key = Signal::new(1_u32);
    let shown = Rc::new(RefCell::new(String::new()));
    let (g, sh) = (gate.clone(), shown.clone());
    let mut app = App::new(move |_| {
        let k = key.get();
        let (old_tx, new_tx, g) = (old_tx.clone(), new_tx.clone(), g.clone());
        let r = use_resource(k, move || {
            if k == 1 {
                return until_cancelled(old_tx);
            }
            let _ = new_tx.send(if resource_cancelled() { "abgebrochen" } else { "läuft" });
            g.wait(k);
            Ok(k * 10)
        });
        *sh.borrow_mut() = describe(r.get());
        col()
    });
    app.settle();
    assert_eq!(recv(&old_rx), "läuft");

    key.set(2);
    app.settle();
    assert_eq!(recv(&old_rx), "abgebrochen", "der überholte Lauf hört auf");
    assert_eq!(recv(&new_rx), "läuft", "der neue Lauf ist nicht abgebrochen");
    gate.open(2);
    app.run_until("Ergebnis des neuen Laufs", || *shown.borrow() == "fertig: 20");
    app.run_until("alle Läufe zugestellt", || velt_core::wake::pending_count() == 0);
    assert_eq!(*shown.borrow(), "fertig: 20", "das Ergebnis des abgebrochenen Laufs zählt nicht");
}

/// `refetch()` bricht den laufenden Lauf sofort ab – noch bevor der nächste Build den neuen startet.
#[test]
fn refetch_cancels_the_running_work_right_away() {
    let (tx, rx) = mpsc::channel();
    let gate = Gate::default();
    let attempts = Arc::new(AtomicU32::new(0));
    let shown = Rc::new(RefCell::new(String::new()));
    let handle: Rc<Cell<Option<Resource<u32, String>>>> = Rc::new(Cell::new(None));
    let (g, a, sh, h) = (gate.clone(), attempts.clone(), shown.clone(), handle.clone());
    let mut app = App::new(move |_| {
        let (tx, g, a) = (tx.clone(), g.clone(), a.clone());
        let r = use_resource((), move || {
            let n = a.fetch_add(1, Ordering::SeqCst) + 1;
            if n == 1 {
                return until_cancelled(tx);
            }
            g.wait(n);
            Ok(n)
        });
        h.set(Some(r));
        *sh.borrow_mut() = describe(r.get());
        col()
    });
    let res = handle.get().expect("Resource");
    app.settle();
    assert_eq!(recv(&rx), "läuft");

    res.refetch();
    assert_eq!(recv(&rx), "abgebrochen", "ohne Frame dazwischen");
    gate.open(2);
    app.run_until("Ergebnis des zweiten Laufs", || *shown.borrow() == "fertig: 2");
    app.run_until("alle Läufe zugestellt", || velt_core::wake::pending_count() == 0);
    assert_eq!(attempts.load(Ordering::SeqCst), 2);
}

/// Verschwindet die Komponente, wird ihre laufende Arbeit abgebrochen.
#[test]
fn unmount_cancels_the_running_work() {
    let (tx, rx) = mpsc::channel();
    let show = Signal::new(true);
    let mut app = App::new(move |_| {
        if show.get() {
            let tx = tx.clone();
            let r = use_resource(7, move || until_cancelled(tx));
            let _ = r.is_loading();
        }
        col()
    });
    app.settle();
    assert_eq!(recv(&rx), "läuft");

    show.set(false);
    app.settle();
    app.rebuild();
    assert_eq!(recv(&rx), "abgebrochen");
    app.run_until("Ergebnis verworfen", || velt_core::wake::pending_count() == 0);
}

/// Außerhalb eines `use_resource`-Laufs bricht nichts ab: UI-Thread, eigene Threads.
#[test]
fn resource_cancelled_is_false_outside_of_resource_work() {
    assert!(!resource_cancelled());
    assert!(!std::thread::spawn(resource_cancelled).join().expect("Thread"));
}

#[test]
fn schnelle_suche_behaelt_nur_den_letzten_wartenden_auftrag() {
    let gate = Gate::default();
    let key = Signal::new(1u32);
    let (tx, rx) = mpsc::channel();
    let g = gate.clone();
    let result = Rc::new(Cell::new(0));
    let observed = result.clone();
    let mut app = App::new(move |_| {
        let k = key.get();
        let g = g.clone();
        let tx = tx.clone();
        let r = use_resource(k, move || {
            tx.send(k).unwrap();
            if k <= 2 {
                g.wait(k);
            }
            Ok::<_, ()>(k)
        });
        if let Some(v) = r.value() {
            observed.set(v);
        }
        col()
    });
    assert_eq!(rx.recv_timeout(Duration::from_secs(5)).unwrap(), 1);
    key.set(2);
    app.settle();
    assert_eq!(rx.recv_timeout(Duration::from_secs(5)).unwrap(), 2);
    for n in 3..=100 {
        key.set(n);
        app.settle();
    }
    assert!(rx.try_recv().is_err());
    gate.open(1);
    gate.open(2);
    assert_eq!(rx.recv_timeout(Duration::from_secs(5)).unwrap(), 100);
    app.run_until("letzter Treffer", || result.get() == 100);
}
