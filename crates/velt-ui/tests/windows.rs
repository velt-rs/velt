//! Mehrere Fenster auf einem UI-Thread: zwei `Ui`s teilen sich Signals und Theme, aber nicht
//! Neubau-Anlässe, Fenster-Aktionen, Hook-Zustand oder Element-IDs.

use std::cell::Cell;
use std::rc::Rc;

use velt_core::{Point, Signal, Size};
use velt_render::{GlyphAtlas, Scene};
use velt_text::TextSystem;
use velt_ui::{
    Element, Theme, Ui, WindowAction, WindowHandle, col, current_window, open_window, take_window_requests, text,
    use_state, window_action,
};

struct Win {
    ui: Ui,
    scene: Scene,
    view: Box<dyn FnMut(&mut velt_ui::Cx) -> Element>,
    builds: Rc<Cell<u32>>,
}

impl Win {
    fn new(ui: Ui, mut view: impl FnMut() -> Element + 'static) -> Win {
        let builds = Rc::new(Cell::new(0));
        let b = builds.clone();
        let mut ui = ui;
        ui.fixed_dt = Some(1.0 / 60.0);
        ui.set_viewport(Size::new(400.0, 300.0), 1.0);
        // Rechtecke für Baum und Suche mitschreiben (wie Devtools und Tests).
        velt_ui::devtools::set_capture(true);
        ui.set_a11y_active(true);
        Win {
            ui,
            scene: Scene::new(),
            view: Box::new(move |_| {
                b.set(b.get() + 1);
                view()
            }),
            builds,
        }
    }

    fn frame(&mut self, atlas: &mut GlyphAtlas) {
        self.ui.frame(&mut *self.view, &mut self.scene, atlas);
    }
}

fn counter(label: &'static str, shared: Signal<i32>) -> Element {
    let local = use_state(|| 0);
    col().child(text(format!("{label}: {} / {}", shared.get(), local.get())).test_id("label")).child(
        velt_ui::widgets::button("+1").test_id("inc").on_click(move |_| {
            local.update(|n| *n += 1);
            window_action(WindowAction::Minimize);
        }),
    )
}

#[test]
fn two_windows_share_signals_but_not_their_frames() {
    let text_main = TextSystem::new_fast();
    let text_other = text_main.fork();
    assert_eq!(text_main.font_count(), text_other.font_count(), "gleiche Schriften, gleiche IDs");
    let shared = Signal::new(1);
    let mut atlas = GlyphAtlas::new();
    let other_handle = open_window(velt_ui::Window::new("Zweites"), |_| velt_ui::div());
    let _ = take_window_requests();
    let mut main = Win::new(Ui::new(text_main), move || counter("Haupt", shared));
    let mut other = Win::new(Ui::for_window(text_other, other_handle), move || counter("Zweit", shared));
    assert_eq!(other.ui.window_handle(), other_handle);
    for _ in 0..3 {
        main.frame(&mut atlas);
        other.frame(&mut atlas);
    }
    assert_eq!((main.builds.get(), other.builds.get()), (1, 1));
    assert!(!main.ui.needs_frame() && !other.ui.needs_frame());

    // Eine Änderung an einem geteilten Signal: beide Fenster bauen neu – auch das, das sie später sieht.
    shared.set(2);
    assert!(main.ui.needs_frame() && other.ui.needs_frame());
    main.frame(&mut atlas);
    assert!(other.ui.needs_frame(), "das erste Fenster hat die Änderung nicht für alle verbraucht");
    other.frame(&mut atlas);
    assert_eq!((main.builds.get(), other.builds.get()), (2, 2));
    assert!(main.ui.find_by_text("Haupt: 2 / 0").is_some());
    assert!(other.ui.find_by_text("Zweit: 2 / 0").is_some());

    // Größe ändern betrifft nur das eine Fenster.
    other.ui.set_viewport(Size::new(420.0, 300.0), 1.0);
    assert!(other.ui.needs_frame() && !main.ui.needs_frame());
    other.frame(&mut atlas);
    assert_eq!((main.builds.get(), other.builds.get()), (2, 3));

    // Klick im zweiten Fenster: eigener Hook-Zustand, Fenster-Aktion nur für dieses Fenster.
    let r = other.ui.find_by_test_id("inc").expect("Knopf im zweiten Fenster");
    other.ui.pointer_move(Point::new(r.x + r.w / 2.0, r.y + r.h / 2.0));
    other.ui.pointer_down(velt_ui::MouseButton::Left);
    other.ui.pointer_up(velt_ui::MouseButton::Left);
    assert!(main.ui.take_actions().is_empty(), "Aktion des zweiten Fensters landet nicht im ersten");
    assert_eq!(other.ui.take_actions(), [WindowAction::Minimize]);
    assert!(!main.ui.needs_frame(), "lokaler Hook weckt das andere Fenster nicht");
    assert!(other.ui.needs_frame());
    main.frame(&mut atlas);
    other.frame(&mut atlas);
    assert!(other.ui.find_by_text("Zweit: 2 / 1").is_some());
    assert!(main.ui.find_by_text("Haupt: 2 / 0").is_some(), "Hook-Zustand ist je Fenster");

    assert_eq!((main.builds.get(), other.builds.get()), (2, 4));
    velt_ui::request_rebuild();
    assert!(main.ui.needs_frame() && other.ui.needs_frame());

    // Gleich gebaute Bäume bekommen in zwei Fenstern verschiedene Element-IDs.
    let id_main = main.ui.devtools_tree("").nodes.iter().find(|n| n.test_id.as_deref() == Some("inc")).map(|n| n.node);
    let id_other =
        other.ui.devtools_tree("").nodes.iter().find(|n| n.test_id.as_deref() == Some("inc")).map(|n| n.node);
    assert!(id_main.is_some() && id_other.is_some());
    assert_ne!(id_main, id_other);
    assert_eq!(current_window(), WindowHandle::MAIN, "außerhalb jedes Fensters: das Hauptfenster");
}

#[test]
fn theme_transition_runs_at_one_speed_with_two_windows() {
    let text_main = TextSystem::new_fast();
    let text_other = text_main.fork();
    let mut atlas = GlyphAtlas::new();
    let other_handle = open_window(velt_ui::Window::new("Zweites"), |_| velt_ui::div());
    let _ = take_window_requests();
    let mut main = Win::new(Ui::new(text_main), || text("Haupt"));
    let mut other = Win::new(Ui::for_window(text_other, other_handle), || text("Zweit"));
    velt_ui::set_theme_instant(Theme::zinc(true));
    main.frame(&mut atlas);
    other.frame(&mut atlas);

    // Nur ein Fenster: so viele Frames bis zum Ende der Überblendung.
    velt_ui::set_theme(Theme::zinc(false));
    let mut alone = 0;
    while main.ui.needs_frame() && alone < 500 {
        main.frame(&mut atlas);
        alone += 1;
    }
    // Zwei Fenster abwechselnd: nicht doppelt so schnell, und beide zeichnen das Ende.
    other.frame(&mut atlas);
    velt_ui::set_theme(Theme::zinc(true));
    let mut both = 0;
    while (main.ui.needs_frame() || other.ui.needs_frame()) && both < 500 {
        main.frame(&mut atlas);
        other.frame(&mut atlas);
        both += 1;
    }
    assert!(alone > 5 && both < 500);
    assert!(both + 2 >= alone, "Überblendung lief mit zwei Fenstern schneller: {both} statt {alone} Frames");
    assert_eq!(velt_ui::theme(), Theme::zinc(true));
}
