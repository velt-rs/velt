//! Lebensdauer von Komponenten-Zustand: wann `use_state` & Co. freigegeben werden.
//!
//! - Ein panischer Build lässt den letzten guten Baum stehen – dessen Zustand darf dann auch nach
//!   mehreren gescheiterten Builds nicht freigegeben werden (Handler lesen ihn weiter).
//!
//! Alles läuft durch ein echtes `Ui` (ohne GPU).

use std::cell::Cell;
use std::rc::Rc;

use velt_core::{Signal, Size, signal_count};
use velt_render::{GlyphAtlas, Scene};
use velt_text::TextSystem;
use velt_ui::{Cx, Element, MouseButton, Ui, col, div, memo, request_rebuild, text, use_state, with_key};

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
