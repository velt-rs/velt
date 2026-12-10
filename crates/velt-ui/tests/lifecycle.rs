//! Lebensdauer von Komponenten-Zustand: wann `use_state` & Co. freigegeben werden.
//!
//! - Ein panischer Build lässt den letzten guten Baum stehen – dessen Zustand darf dann auch nach
//!   mehreren gescheiterten Builds nicht freigegeben werden (Handler lesen ihn weiter).
//! - Verschwindet eine Komponente, ist ihr Zustand nach genau diesem Build frei – nicht erst nach
//!   einem weiteren, den eine ruhende App vielleicht nie baut.
//! - Zeilen einer `virtual_list` bauen ihre Hooks erst im Layout: auch sie behalten ihren Zustand.
//!
//! Alles läuft durch ein echtes `Ui` (ohne GPU).

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use velt_core::{Signal, Size, clock, signal_count};
use velt_render::{GlyphAtlas, Scene};
use velt_text::TextSystem;
use velt_ui::{
    Cx, DragPhase, Element, MouseButton, Timer, Ui, col, div, memo, portal, request_rebuild, text, use_state,
    use_timer, virtual_list, with_key,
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

    /// Ein Build ohne Zustandsänderung.
    fn rebuild(&mut self) {
        request_rebuild();
        self.frame();
    }

    fn click(&mut self, test_id: &str) {
        let r = self.ui.find_by_test_id(test_id).unwrap_or_else(|| panic!("kein Element `{test_id}`"));
        self.ui.pointer_move(r.center());
        self.ui.pointer_down(MouseButton::Left);
        self.ui.pointer_up(MouseButton::Left);
    }
}

#[test]
fn failed_builds_keep_the_state_of_the_last_good_tree() {
    let fail = Signal::new(false);
    let seen: Rc<Cell<Option<Signal<i32>>>> = Rc::new(Cell::new(None));
    let s = seen.clone();
    let mut app = App::new(move |_| {
        if fail.get() {
            panic!("View kaputt (gewollt)");
        }
        let n = use_state(|| 0);
        s.set(Some(n));
        col().child(div().size(120.0, 40.0).test_id("plus").on_click(move |_| {
            // Liest den Zustand: nach einem `dispose` bräche das ab.
            let v = n.get();
            n.set(v + 1);
        }))
    });
    let n = seen.get().expect("Zustand");
    n.set(5);
    app.settle();

    // Drei Builds hintereinander scheitern: der Baum vom letzten guten Build bleibt stehen.
    fail.set(true);
    app.frame();
    app.rebuild();
    app.rebuild();
    assert_eq!(n.try_get(), Some(5), "Zustand des stehenden Baums ist freigegeben worden");

    // Seine Handler arbeiten weiter …
    app.click("plus");
    assert_eq!(n.try_get(), Some(6));
    // … und der nächste gute Build findet denselben Zustand wieder.
    fail.set(false);
    app.settle();
    let again = seen.get().expect("Zustand");
    assert_eq!(again.debug_index(), n.debug_index());
    assert_eq!(again.get(), 6);
}

#[test]
fn failed_builds_restore_the_memo_and_dispose_their_new_hooks() {
    let attempt = Signal::new(0);
    let leaked: Rc<Cell<Option<Signal<u32>>>> = Rc::new(Cell::new(None));
    let s = leaked.clone();
    let mut app = App::new(move |_| {
        let content = memo("Inhalt", || {
            let n = attempt.get();
            text(format!("Versuch {n}")).test_id("memo")
        });
        if attempt.get() != 0 {
            with_key(attempt.get(), || s.set(Some(use_state(|| 1))));
            panic!("View kaputt (gewollt)");
        }
        col().child(content)
    });
    let count = signal_count();
    for n in 1..=4 {
        attempt.set(n);
        app.frame();
        assert!(app.ui.find_by_text("Versuch 0").is_some(), "der zuletzt gemalte Memo-Baum wurde verändert");
        assert!(app.ui.find_by_text(&format!("Versuch {n}")).is_none());
        assert_eq!(leaked.get().expect("versuchsweiser Zustand").try_get(), None);
        assert_eq!(signal_count(), count);
    }
}

#[test]
fn removed_component_frees_its_state_with_the_removal_build() {
    let show = Signal::new(true);
    let seen: Rc<Cell<Option<Signal<i32>>>> = Rc::new(Cell::new(None));
    let s = seen.clone();
    let mut app = App::new(move |_| {
        if show.get() {
            s.set(Some(use_state(|| 1)));
        }
        col()
    });
    app.settle();
    let n = seen.get().expect("Zustand");
    let with_component = signal_count();

    show.set(false);
    app.settle();
    // Kein weiterer Build: eine ruhende App baut vielleicht lange nicht mehr.
    assert!(!app.ui.needs_frame());
    assert_eq!(n.try_get(), None, "Zustand der verschwundenen Komponente lebt noch");
    assert_eq!(signal_count(), with_component - 1);

    // Ein später Schreibzugriff (Timer, Hintergrund-Ergebnis) ändert nichts und baut nicht neu.
    n.set(99);
    assert_eq!(n.try_get(), None);
    assert!(!app.ui.needs_frame(), "Schreiben auf freigegebenen Zustand löst keinen Build aus");
}

#[test]
fn virtual_list_rows_keep_their_state_across_rebuilds() {
    let rows: Rc<Cell<Option<Signal<u32>>>> = Rc::new(Cell::new(None));
    let tick = Signal::new(0_u32);
    let show = Signal::new(true);
    let r = rows.clone();
    let mut app = App::new(move |_| {
        let r = r.clone();
        let list = show.get().then(|| {
            virtual_list(1000, 24.0, move |i| {
                // Zeilen entstehen im Layout, nicht im View-Build.
                let n = use_state(|| i as u32);
                if i == 3 {
                    r.set(Some(n));
                }
                text(format!("Zeile {}", n.get()))
            })
            .size(300.0, 200.0)
        });
        col().child(text(format!("Stand {}", tick.get()))).children(list)
    });
    app.settle();
    let row3 = rows.get().expect("Zeile 3");
    row3.set(333);
    app.settle();
    for k in 1..=4 {
        tick.set(k);
        app.settle();
        assert_eq!(row3.try_get(), Some(333), "Zustand der sichtbaren Zeile 3 nach Build {k}");
    }
    let again = rows.get().expect("Zeile 3");
    assert_eq!(again.debug_index(), row3.debug_index(), "Zeile 3 hat neuen Zustand bekommen");

    // Liste weg: ihre Zeilen geben den Zustand mit diesem Build frei.
    show.set(false);
    app.settle();
    assert_eq!(row3.try_get(), None, "Zeile 3 wird nicht mehr gebaut");
}

#[test]
fn virtual_rows_of_a_memoized_portal_keep_their_state() {
    let seen: Rc<Cell<Option<Signal<u32>>>> = Rc::new(Cell::new(None));
    let s = seen.clone();
    let tick = Signal::new(0);
    let mut app = App::new(move |_| {
        let s = s.clone();
        col().child(text(format!("Stand {}", tick.get()))).child(memo("Portal", || {
            portal(
                virtual_list(1000, 24.0, move |i| {
                    if i == 3 {
                        let n = use_state(|| 7_u32);
                        s.set(Some(n));
                        return text(format!("Zeile {}", n.get()));
                    }
                    text(format!("Zeile {i}"))
                })
                .size(300.0, 200.0),
            )
        }))
    });
    let row = seen.get().expect("Zeile 3 im Portal");
    row.set(333);
    app.settle();
    for n in 1..=4 {
        tick.set(n);
        app.settle();
        assert_eq!(row.try_get(), Some(333), "Zeile 3 nach Wiederverwenden des Portals");
        assert_eq!(seen.get().unwrap().debug_index(), row.debug_index());
    }
}

/// Verschwindet ein Element mitten im Ziehen, laufen seine Drag-Handler (aus dem alten Baum) bis
/// zum Loslassen weiter – sein Zustand bleibt so lange stehen und geht erst danach.
#[test]
fn a_removed_drag_target_keeps_its_state_until_the_button_is_released() {
    let show = Signal::new(true);
    let seen: Rc<Cell<Option<Signal<i32>>>> = Rc::new(Cell::new(None));
    let moves = Rc::new(Cell::new(0));
    let ends = Rc::new(Cell::new(0));
    let (s, m, e) = (seen.clone(), moves.clone(), ends.clone());
    let mut app = App::new(move |_| {
        col().children(show.get().then(|| {
            let state = use_state(|| 7);
            s.set(Some(state));
            let (m, e) = (m.clone(), e.clone());
            div().size(100.0, 48.0).test_id("drag").on_drag(move |ev| match ev.phase {
                DragPhase::Move => m.set(state.get()),
                DragPhase::End => e.set(state.get()),
                _ => {}
            })
        }))
    });
    let state = seen.get().expect("Zustand");
    let p = app.ui.find_by_test_id("drag").unwrap().center();
    app.ui.pointer_move(p);
    app.ui.pointer_down(MouseButton::Left);
    show.set(false);
    app.settle();
    assert!(app.ui.find_by_test_id("drag").is_none());
    assert_eq!(state.try_get(), Some(7), "der Drag läuft noch, sein Zustand muss bleiben");
    app.ui.pointer_move(p + velt_core::Point::new(10.0, 0.0));
    assert_eq!(moves.get(), 7);
    app.ui.pointer_up(MouseButton::Left);
    assert_eq!(ends.get(), 7, "Drag-Ende liest den Zustand noch");
    assert_eq!(state.try_get(), None, "nach dem Loslassen ist der Zustand frei");
}

#[test]
fn component_timer_debounces_cancels_and_dies_with_its_component() {
    clock::freeze();
    let show = Signal::new(true);
    let timer: Rc<Cell<Option<Timer>>> = Rc::new(Cell::new(None));
    let t = timer.clone();
    let mut app = App::new(move |_| {
        if show.get() {
            t.set(Some(use_timer()));
        }
        col()
    });
    let tm = timer.get().expect("Timer");
    let fired = Rc::new(Cell::new(0_u32));
    let add = |n: u32| {
        let f = fired.clone();
        move || f.set(f.get() + n)
    };
    let step = |app: &mut App, ms: u64| {
        clock::advance(Duration::from_millis(ms));
        app.frame();
    };

    // Läuft einmal zur Fälligkeit.
    tm.start(Duration::from_millis(100), add(1));
    assert!(tm.is_pending());
    step(&mut app, 100);
    assert_eq!(fired.get(), 1);
    assert!(!tm.is_pending());

    // Neu stellen ersetzt den gestellten Lauf (Entprellen).
    tm.start(Duration::from_millis(100), add(10));
    step(&mut app, 60);
    tm.start(Duration::from_millis(100), add(100));
    step(&mut app, 60);
    assert_eq!(fired.get(), 1, "der ersetzte Lauf darf nicht mehr feuern");
    step(&mut app, 40);
    assert_eq!(fired.get(), 101);

    // Abbrechen.
    tm.start(Duration::from_millis(100), add(1000));
    tm.cancel();
    assert!(!tm.is_pending());
    step(&mut app, 200);
    assert_eq!(fired.get(), 101);

    // Komponente weg: der gestellte Lauf verfällt sofort (samt seinen Captures) …
    let held = Rc::new(());
    let h = held.clone();
    let f = fired.clone();
    tm.start(Duration::from_millis(100), move || {
        let _ = &h;
        f.set(f.get() + 10_000);
    });
    assert_eq!(Rc::strong_count(&held), 2);
    show.set(false);
    app.settle();
    assert!(!tm.is_pending());
    assert_eq!(Rc::strong_count(&held), 1, "Captures des verfallenen Laufs sind frei");
    step(&mut app, 200);
    assert_eq!(fired.get(), 101);
    // … und ein späteres `start` (etwa aus einem Hintergrund-Ergebnis) stellt nichts mehr.
    tm.start(Duration::from_millis(10), add(1));
    assert!(!tm.is_pending());
    step(&mut app, 50);
    assert_eq!(fired.get(), 101);
    clock::unfreeze();
}
