//! Glyphen-Cache der Text-Layouts (`TextLayout::draw_glyphs`) im echten Frame: Ein `Ui`, dessen
//! Layouts ihre Atlas-Einträge über viele Frames wiederverwenden, zeichnet jede Glyphe genau dort
//! wie eines, dessen Atlas vor jedem Frame geleert wird (dort gilt kein Cache-Eintrag länger als
//! einen Frame) – beim Scrollen, bei Hover-Versatz und Skalier-Animation, mit 1,5-facher
//! Skalierung (krumme Subpixel-Lagen). Nach dem Leeren des Atlas löst der Cache alles neu auf.

use velt_core::{Point, Size};
use velt_render::{GlyphAtlas, Instance, Scene};
use velt_text::TextSystem;
use velt_ui::widgets::{badge, body, caption, heading};
use velt_ui::{Element, ScrollPhase, Ui, col, row, scroll, text, theme};

fn page() -> Element {
    let t = theme();
    let hover = t.accent;
    let list = scroll().w_full().h(300.0).child(col().w_full().children((0..80).map(|i| {
        row()
            .h(29.5)
            .w_full()
            .px(10.3)
            .gap(7.7)
            .items_center()
            .hover(move |v| v.bg(hover).offset(0.7, -0.3))
            .child(text(format!("#{i:03}")).mono().w(48.0))
            .child(text("Zeile mit etwas Text – gleiches Layout in jeder Zeile").grow(1.0))
            .child(badge(if i % 3 == 0 { "ok" } else { "offen" }, t.success))
    })));
    // Dasselbe Layout an verschiedenen x-Positionen im selben Frame.
    let labels = row().gap(13.3).children((0..5).map(|_| caption("Wiederholt ✓")));
    col()
        .full()
        .p(15.5)
        .gap(11.0)
        .child(heading("Glyphen-Cache"))
        .child(labels)
        .child(row().hover(|v| v.scale(1.04)).child(body("Skaliert beim Hover – Start 🚀, Tiếng Việt")))
        .child(list)
        .child(body("Ein Absatz, der umbricht, weil er für eine Zeile deutlich zu lang ist. ".repeat(3)))
}

struct Side {
    ui: Ui,
    scene: Scene,
    atlas: GlyphAtlas,
    /// Atlas vor jedem Frame leeren: kein Glyphen-Eintrag überlebt einen Frame.
    fresh_atlas: bool,
}

impl Side {
    fn new(fresh_atlas: bool) -> Side {
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.fixed_dt = Some(1.0 / 120.0);
        ui.set_viewport(Size::new(900.0, 700.0), 1.5);
        Side { ui, scene: Scene::new(), atlas: GlyphAtlas::new(), fresh_atlas }
    }

    fn frame(&mut self) {
        if self.fresh_atlas {
            self.atlas.clear();
        }
        self.ui.frame(&mut |_: &mut velt_ui::Cx| page(), &mut self.scene, &mut self.atlas);
        assert!(!self.atlas.take_overflow());
    }
}

/// Glyphen-Instanz (Maske oder farbig) – `KIND_GLYPH`/`KIND_COLOR_GLYPH` in velt-render/scene.rs.
fn is_glyph(i: &Instance) -> bool {
    matches!(i.kind[0], 2 | 3)
}

/// Lage, Größe, Farbe und Clip aller Glyphen – ohne UV (die hängt an der Füllreihenfolge des Atlas).
fn placed(scene: &Scene) -> Vec<String> {
    let glyphs = scene.instances.iter().filter(|i| is_glyph(i));
    glyphs.map(|i| format!("{:?} {:?} {:?} {:?}", i.bounds, i.color, i.clip, i.kind)).collect()
}

/// Eingabe vor einem Frame.
#[derive(Clone, Copy)]
enum Step {
    Nothing,
    Pointer(f32, f32),
    Scroll(f32),
}

#[test]
fn cached_glyphs_land_where_uncached_ones_do_and_follow_atlas_clears() {
    let (mut cached, mut fresh) = (Side::new(false), Side::new(true));
    let mut steps = vec![Step::Nothing; 3];
    for y in [280.0, 303.0, 331.0] {
        steps.push(Step::Pointer(300.0, y));
        steps.extend([Step::Nothing; 4]);
    }
    for dy in [-7.3, -12.0, -0.4, -31.7, 5.5, -18.25] {
        steps.extend([Step::Scroll(dy), Step::Nothing]);
    }
    // Hover über den skalierten Absatz: Skalier-Animation über mehrere Frames.
    steps.push(Step::Pointer(60.0, 95.0));
    steps.extend([Step::Nothing; 6]);

    for (n, step) in steps.into_iter().enumerate() {
        for side in [&mut cached, &mut fresh] {
            match step {
                Step::Nothing => {}
                Step::Pointer(x, y) => side.ui.pointer_move(Point::new(x, y)),
                Step::Scroll(dy) => side.ui.scroll(Point::new(0.0, dy), true, ScrollPhase::Moved),
            }
            side.frame();
        }
        let (a, b) = (placed(&cached.scene), placed(&fresh.scene));
        assert!(a.len() > 300, "zu wenig Text: {} Glyphen", a.len());
        assert_eq!(a, b, "Schritt {n}: Glyphen aus dem Cache liegen anders");
    }

    // Atlas geleert: die gespeicherten Einträge gelten nicht mehr – alles wird neu aufgelöst und
    // landet in derselben Reihenfolge im neuen Atlas wie ohne Cache.
    cached.atlas.clear();
    cached.frame();
    fresh.frame();
    assert!(cached.atlas.glyph_count() > 50, "nach dem Leeren nichts neu aufgelöst");
    assert_eq!(cached.atlas.glyph_count(), fresh.atlas.glyph_count());
    let glyphs = |s: &Scene| format!("{:?}", s.instances.iter().filter(|i| is_glyph(i)).collect::<Vec<_>>());
    assert_eq!(glyphs(&cached.scene), glyphs(&fresh.scene), "Glyphen zeigen in den alten Atlas");
}
