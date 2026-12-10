//! Drücken und Einblenden skalieren Elemente leicht (0.88–0.97). Schrift und Icons darin bleiben
//! dabei in voller Größe auf ganzen Pixeln – gestauchte Glyphen wirken bei 100 % Skalierung
//! verwaschen und springen in jedem Frame der Animation (gemeldet unter Windows). Erst bei
//! deutlicher Skalierung (Häkchen 0.45 → 1) skaliert der Inhalt mit.

use velt_core::Size;
use velt_render::{GlyphAtlas, Instance, Scene};
use velt_text::TextSystem;
use velt_ui::{Element, Ui, col, row, text};

/// Glyphen-Instanz (Maske oder farbig) – `KIND_GLYPH`/`KIND_COLOR_GLYPH` in velt-render/scene.rs.
fn is_glyph(i: &Instance) -> bool {
    matches!(i.kind[0], 2 | 3)
}

fn button(scale: f32) -> Element {
    col().p(40.0).child(
        row()
            .w(180.0)
            .h(36.0)
            .px(14.0)
            .items_center()
            .justify_center()
            .scale(scale)
            .child(text("Alles in Ordnung").font_size(13.0)),
    )
}

/// Glyphen eines Frames bei 100 % Bildschirmskalierung.
fn glyphs(scale: f32) -> Vec<[f32; 4]> {
    let mut ui = Ui::new(TextSystem::new_fast());
    ui.fixed_dt = Some(1.0 / 120.0);
    ui.set_viewport(Size::new(400.0, 200.0), 1.0);
    let (mut scene, mut atlas) = (Scene::new(), GlyphAtlas::new());
    ui.frame(&mut |_: &mut velt_ui::Cx| button(scale), &mut scene, &mut atlas);
    scene.instances.iter().filter(|i| is_glyph(i)).map(|i| i.bounds).collect()
}

#[test]
fn pressed_text_keeps_full_size_on_whole_pixels() {
    let rest = glyphs(1.0);
    assert!(rest.len() > 10, "zu wenig Glyphen: {}", rest.len());
    for scale in [0.97, 0.94, 0.9, 1.04] {
        let pressed = glyphs(scale);
        assert_eq!(pressed.len(), rest.len());
        for (p, r) in pressed.iter().zip(&rest) {
            assert_eq!((p[2], p[3]), (r[2], r[3]), "Glyphe gestaucht bei {scale}");
            assert_eq!((p[0].fract(), p[1].fract()), (r[0].fract(), r[1].fract()), "Bruchteil-Pixel bei {scale}");
        }
        // Der Text sitzt mittig im Knopf: er bleibt (bis auf Rundung) stehen, statt zu zittern.
        let shift = (pressed[0][0] - rest[0][0]).abs().max((pressed[0][1] - rest[0][1]).abs());
        assert!(shift <= 1.0, "Text wandert um {shift} px bei {scale}");
    }
}

#[test]
fn strong_scale_still_shrinks_the_content() {
    let rest = glyphs(1.0);
    let small = glyphs(0.45);
    let width = |g: &[[f32; 4]]| g.last().map(|l| l[0] + l[2]).unwrap_or(0.0) - g[0][0];
    let ratio = width(&small) / width(&rest);
    assert!((0.4..0.5).contains(&ratio), "Text bei 0.45 nicht mitskaliert: {ratio}");
}
