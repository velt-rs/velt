//! Regressionswächter für die Frame-Pipeline (läuft in CI auf allen Plattformen):
//!
//! - Ein Frame ohne Änderung baut nicht neu, layoutet nicht neu und alloziert nichts.
//! - Hover und Scrollen sind reine Paint-Frames: kein Rebuild, kein Layout.
//! - `Element` wird nicht größer als 384 Byte (Builder-Ketten verschieben es bei jedem Aufruf).
//!
//! Gezählt werden Ereignisse und Allokationen statt Zeiten – deterministisch und unabhängig davon,
//! wie beschäftigt die CI-Maschine gerade ist. Eine eigene Testdatei, weil der zählende Allokator
//! global ist (er zählt nur auf dem Thread, der gerade misst).

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use velt_core::{Point, Signal, Size};
use velt_render::{GlyphAtlas, Scene};
use velt_text::TextSystem;
use velt_ui::widgets::{badge, body, button, caption, heading, progress, search_input};
use velt_ui::{Cursor, Element, ScrollPhase, Shadow, Ui, col, row, scroll, text, theme};

struct CountingAlloc;

thread_local! {
    static COUNTING: Cell<bool> = const { Cell::new(false) };
    static ALLOCS: Cell<u64> = const { Cell::new(0) };
}

fn bump() {
    // `try_with`: beim Abbau des Threads gibt es den Zähler evtl. nicht mehr.
    let _ = COUNTING.try_with(|on| {
        if on.get() {
            let _ = ALLOCS.try_with(|n| n.set(n.get() + 1));
        }
    });
}

// SAFETY: reicht alles unverändert an den System-Allokator weiter und zählt nur mit.
unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        bump();
        // SAFETY: gleicher Vertrag wie `GlobalAlloc::alloc`.
        unsafe { System.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        bump();
        // SAFETY: gleicher Vertrag wie `GlobalAlloc::alloc_zeroed`.
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        bump();
        // SAFETY: gleicher Vertrag wie `GlobalAlloc::realloc`.
        unsafe { System.realloc(ptr, layout, new_size) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: gleicher Vertrag wie `GlobalAlloc::dealloc`.
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static ALLOC: CountingAlloc = CountingAlloc;

/// Allokationen dieses Threads während `f`.
fn count_allocs(f: impl FnOnce()) -> u64 {
    ALLOCS.with(|n| n.set(0));
    COUNTING.with(|on| on.set(true));
    f();
    COUNTING.with(|on| on.set(false));
    ALLOCS.with(|n| n.get())
}

/// Typische App-Seite: Kopfzeile mit Suchfeld, Karten mit Schatten, eine scrollbare Liste mit
/// Hover-Zeilen und Fließtext – rund 700 Elemente.
fn page(query: Signal<String>) -> Element {
    let t = theme();
    let hover = t.accent;
    let header = row()
        .w_full()
        .gap(12.0)
        .items_center()
        .child(heading("Leerlauf"))
        .child(badge("neu", t.info))
        .child(search_input(query, "Suchen …").w(240.0))
        .child(button("Speichern").on_click(|_| {}));
    let cards = row().w_full().gap(12.0).children((0..4).map(|i| {
        col()
            .grow(1.0)
            .p(12.0)
            .gap(6.0)
            .bg(t.card)
            .radius(t.radius_md())
            .shadow(Shadow::new(t.border, 0.0, 2.0, 8.0, 0.0))
            .child(text(format!("Karte {i}")).semibold())
            .child(caption("Unveränderter Inhalt wird nicht neu gesetzt."))
            .child(progress(0.2 * i as f32))
    }));
    let list = scroll().w_full().h(400.0).child(col().w_full().children((0..120).map(|i| {
        row()
            .h(32.0)
            .w_full()
            .px(10.0)
            .gap(8.0)
            .items_center()
            .cursor(Cursor::Pointer)
            .hover(move |v| v.bg(hover))
            .child(text(format!("#{i:03}")).mono().w(48.0))
            .child(text("Zeile mit etwas Text").grow(1.0))
            .child(badge(if i % 2 == 0 { "ok" } else { "offen" }, t.success))
    })));
    col()
        .full()
        .p(16.0)
        .gap(12.0)
        .child(header)
        .child(cards)
        .child(list)
        .child(body("Ein Frame ohne Ereignis und ohne Animation zeichnet nur neu – Build und Layout bleiben aus."))
}

#[test]
fn idle_hover_and_scroll_frames_skip_build_and_layout() {
    let mut ui = Ui::new(TextSystem::new_fast());
    ui.fixed_dt = Some(1.0 / 120.0);
    ui.set_viewport(Size::new(1100.0, 760.0), 2.0);
    let mut scene = Scene::new();
    let mut atlas = GlyphAtlas::new();
    let query = Signal::new(String::from("velt"));
    let builds = std::rc::Rc::new(Cell::new(0u32));
    let b = builds.clone();
    let mut view = move |_: &mut velt_ui::Cx| {
        b.set(b.get() + 1);
        page(query)
    };

    // Aufwärmen: erster Build, Text setzen, Glyphen rastern, Kapazitäten wachsen lassen.
    for _ in 0..3 {
        ui.frame(&mut view, &mut scene, &mut atlas);
    }
    assert_eq!(builds.get(), 1, "nur der erste Frame baut");
    assert!(ui.stats().elements > 500, "Testseite zu klein: {} Elemente", ui.stats().elements);
    let instances = scene.len();

    // 1) Leerlauf: kein Build, kein Layout, keine Allokation.
    let allocs = count_allocs(|| {
        for _ in 0..30 {
            ui.frame(&mut view, &mut scene, &mut atlas);
            let s = ui.stats();
            assert!(!s.rebuilt, "Leerlauf-Frame hat neu gebaut");
            assert_eq!(s.layout_us, 0, "Leerlauf-Frame hat neu gelayoutet");
        }
    });
    assert_eq!(builds.get(), 1);
    assert_eq!(scene.len(), instances, "Leerlauf-Frame zeichnet anders");
    assert_eq!(allocs, 0, "Leerlauf-Frames allozieren ({allocs} in 30 Frames)");

    // 2) Hover über die Listenzeilen: nur Paint.
    for y in [400.0, 420.0, 460.0, 520.0] {
        ui.pointer_move(Point::new(300.0, y));
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert!(!ui.stats().rebuilt, "Hover hat neu gebaut");
        assert_eq!(ui.stats().layout_us, 0, "Hover hat neu gelayoutet");
    }

    // 2b) Maus ruhig über einer Zeile: auch dann keine Allokationen im Leerlauf-Frame.
    ui.pointer_move(Point::new(300.0, 420.0));
    for _ in 0..2 {
        ui.frame(&mut view, &mut scene, &mut atlas);
    }
    let allocs = count_allocs(|| {
        for _ in 0..30 {
            ui.frame(&mut view, &mut scene, &mut atlas);
            let s = ui.stats();
            assert!(!s.rebuilt, "Leerlauf-Frame mit Maus hat neu gebaut");
            assert_eq!(s.layout_us, 0, "Leerlauf-Frame mit Maus hat neu gelayoutet");
        }
    });
    assert_eq!(allocs, 0, "Leerlauf-Frames mit ruhender Maus allozieren ({allocs} in 30 Frames)");

    // 3) Scrollen einer normalen (nicht virtuellen) Liste: nur Paint.
    for _ in 0..10 {
        ui.scroll(Point::new(0.0, -12.0), true, ScrollPhase::Moved);
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert!(!ui.stats().rebuilt, "Scrollen hat neu gebaut");
        assert_eq!(ui.stats().layout_us, 0, "Scrollen hat neu gelayoutet");
    }
    assert_eq!(builds.get(), 1, "Hover und Scrollen dürfen die View nicht neu bauen");

    // 4) Eine echte Änderung baut genau einmal neu.
    query.set(String::from("velt!"));
    ui.frame(&mut view, &mut scene, &mut atlas);
    assert!(ui.stats().rebuilt);
    assert_eq!(builds.get(), 2);
}

/// Builder-Ketten (`row().gap(8.0).child(…)`) verschieben bei jedem Aufruf das ganze Element: jedes
/// Byte mehr kostet beim Bauen großer Bäume Zeit (in der Stressszene war memmove 42 % des Builds).
/// v0.1: 760 Byte, vor der Aufteilung in häufige Felder und Boxen 728, davor 408, heute 384 (64 Bit).
#[test]
#[cfg(target_pointer_width = "64")]
fn element_stays_small() {
    let size = std::mem::size_of::<Element>();
    assert!(
        size <= 384,
        "Element ist {size} Byte groß (Grenze 384) – Selten Gesetztes gehört hinter eine Box: \
         `Element::rare` (Aussehen, Bewegung), `LayoutStyle::rare` (Layout) oder `extra` (Handler)"
    );
}
