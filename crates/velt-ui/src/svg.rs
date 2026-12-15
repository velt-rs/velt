//! SVG über resvg (usvg + tiny-skia): Dokumente als Element und SVG-Icons ([`Icon::Svg`]).
//!
//! ```ignore
//! svg(include_str!("logo.svg")).w(120.0)      // Höhe folgt dem Seitenverhältnis
//! svg_file("assets/chart.svg").fit(ImageFit::Contain)
//! icon(lucide::house()).icon_size(20.0)       // Feature `icons`
//! ```
//! Gerastert wird in der physischen Pixelgröße der Anzeige (scharf bei 1× und 2×), einmal je
//! (Inhalt, Pixelgröße) in den Atlas. Einfarbige SVGs (nur `currentColor`) landen als Maske im
//! Atlas und werden beim Zeichnen eingefärbt – Textfarbe, Theme-Wechsel und Hover kosten nichts.
//! Mehrfarbige SVGs bekommen für `currentColor` die geerbte Textfarbe; `.tint(c)` macht aus
//! jedem SVG eine einfarbige Silhouette. `<text>` wird nicht gesetzt (kein zweiter Font-Stack):
//! Schrift in Pfade umwandeln.
//!
//! [`Icon::Svg`]: crate::icons::Icon::Svg

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;
use velt_core::{Color, FxHashMap, Rect, hash_of};
use velt_render::{Clip, GlyphBitmap};

use resvg::{tiny_skia, usvg};

use crate::element::Element;
use crate::icons::{IconSpec, SvgIcon};
use crate::image::{ImageSpec, Src, fit_rect, inner_uv, padded, snap};
use crate::paint::PaintCx;

/// Platzhalter für `currentColor` beim Analysieren (taucht in echten Dateien praktisch nie auf).
const PROBE: [u8; 3] = [1, 2, 3];

/// Größte Rasterkante (ohne Rand); beide Atlas-Seiten sind 2048².
const MAX_PX: f32 = 2040.0;

const TAG_SVG: u64 = 0x5356_4700;
const TAG_ICON: u64 = 0x5356_4749;

/// Geparstes SVG-Dokument.
pub(crate) struct SvgDoc {
    key: u64,
    src: Arc<[u8]>,
    /// Mit `currentColor` = [`PROBE`] geparst.
    tree: usvg::Tree,
    /// Natürliche Größe (pt).
    pub size: (f32, f32),
    /// Nur `currentColor` → als Maske rastern, Farbe beim Zeichnen.
    mono: bool,
    /// Benutzt `currentColor` überhaupt (dann hängt das Farbraster von der Farbe ab).
    current: bool,
    /// Zuletzt mit echter Farbe geparster Baum (mehrfarbige SVGs mit `currentColor`).
    recolored: RefCell<Option<([u8; 3], Rc<usvg::Tree>)>>,
}

/// Geparstes Dokument oder die Fehlermeldung.
type Parsed = Result<Rc<SvgDoc>, Rc<str>>;

thread_local! {
    static DOCS: RefCell<FxHashMap<u64, Parsed>> = RefCell::new(FxHashMap::default());
}

fn parse(src: &[u8], color: [u8; 3]) -> Result<usvg::Tree, String> {
    let mut opts = usvg::Options {
        style_sheet: Some(format!("svg {{ color: #{:02x}{:02x}{:02x} }}", color[0], color[1], color[2])),
        ..Default::default()
    };
    // Keine Dateipfade aus SVGs öffnen: `<image href="/…">` ist sonst ein lokaler Datei-Read/DoS.
    opts.image_href_resolver.resolve_string = Box::new(|_, _| None);
    usvg::Tree::from_data(src, &opts).map_err(|e| e.to_string())
}

/// Welche Farben benutzt das Dokument? (`mono`, `current`)
fn analyze(g: &usvg::Group, mono: &mut bool, current: &mut bool) {
    if !g.filters().is_empty() || g.mask().is_some() {
        *mono = false;
    }
    for n in g.children() {
        match n {
            usvg::Node::Group(g) => analyze(g, mono, current),
            usvg::Node::Path(p) => {
                for paint in [p.fill().map(|f| f.paint()), p.stroke().map(|s| s.paint())].into_iter().flatten() {
                    check_paint(paint, mono, current);
                }
            }
            _ => *mono = false,
        }
    }
}

fn check_paint(paint: &usvg::Paint, mono: &mut bool, current: &mut bool) {
    let probe = usvg::Color::new_rgb(PROBE[0], PROBE[1], PROBE[2]);
    match paint {
        usvg::Paint::Color(c) if *c == probe => *current = true,
        usvg::Paint::Color(_) => *mono = false,
        usvg::Paint::LinearGradient(lg) => {
            *mono = false;
            *current |= lg.stops().iter().any(|s| s.color() == probe);
        }
        usvg::Paint::RadialGradient(rg) => {
            *mono = false;
            *current |= rg.stops().iter().any(|s| s.color() == probe);
        }
        usvg::Paint::Pattern(_) => {
            *mono = false;
            *current = true;
        }
    }
}

/// Dokument aus dem Cache oder neu geparst (`load` liefert die Bytes nur beim ersten Mal).
pub(crate) fn doc(key: u64, load: impl FnOnce() -> Arc<[u8]>) -> Parsed {
    if let Some(d) = DOCS.with(|d| d.borrow().get(&key).cloned()) {
        return d;
    }
    let src = load();
    let r = parse(&src, PROBE).map(|tree| {
        let (mut mono, mut current) = (true, false);
        analyze(tree.root(), &mut mono, &mut current);
        let size = (tree.size().width(), tree.size().height());
        Rc::new(SvgDoc { key, src, tree, size, mono: mono && current, current, recolored: RefCell::new(None) })
    });
    let r = r.map_err(Rc::<str>::from);
    DOCS.with(|d| {
        let mut d = d.borrow_mut();
        // Dynamisch erzeugte SVGs sollen den Cache nicht endlos füllen.
        if d.len() > 1024 {
            d.clear();
        }
        d.insert(key, r.clone());
    });
    r
}

impl SvgDoc {
    /// Baum mit `currentColor` = `rgb` (nur für mehrfarbige SVGs mit `currentColor`).
    fn tree_for(&self, rgb: [u8; 3]) -> Option<Rc<usvg::Tree>> {
        if let Some((c, t)) = &*self.recolored.borrow()
            && *c == rgb
        {
            return Some(t.clone());
        }
        let t = Rc::new(parse(&self.src, rgb).ok()?);
        *self.recolored.borrow_mut() = Some((rgb, t.clone()));
        Some(t)
    }

    /// Rastert das Dokument auf `w × h` Pixel (um `deg` gedreht) als Atlas-Bitmap mit Rand:
    /// Maske, wenn `mask`, sonst RGBA mit `currentColor` = `rgb`. `hint`: dünne Striche aufs
    /// Pixelraster legen (Icons bei niedriger Auflösung, siehe `icon_hint`).
    fn bitmap(&self, w: u32, h: u32, deg: f32, mask: bool, rgb: [u8; 3], hint: bool) -> Option<GlyphBitmap> {
        let recolored;
        let tree = if !mask && self.current {
            recolored = self.tree_for(rgb)?;
            &*recolored
        } else {
            &self.tree
        };
        let px = rasterize(tree, w, h, deg, mask, hint)?;
        Some(padded(w, h, &px, !mask))
    }
}

/// Rastert `tree` auf `w × h` Pixel (optional um `deg` Grad gedreht): Alpha-Maske oder RGBA
/// (nicht vormultipliziert, Farbe in transparente Pixel geblutet). Mit `hint` landen dünne
/// Striche einer Maske auf ganzen Pixeln (`icon_hint`), sofern das Dokument sich dafür eignet.
fn rasterize(tree: &usvg::Tree, w: u32, h: u32, deg: f32, mask: bool, hint: bool) -> Option<Vec<u8>> {
    let mut pm = tiny_skia::Pixmap::new(w, h)?;
    let size = tree.size();
    let mut ts = tiny_skia::Transform::from_scale(w as f32 / size.width(), h as f32 / size.height());
    if deg != 0.0 {
        ts = ts.post_rotate_at(deg, w as f32 * 0.5, h as f32 * 0.5);
    }
    let hinted = hint && mask && deg == 0.0 && crate::icon_hint::render(tree, ts, &mut pm.as_mut());
    if !hinted {
        resvg::render(tree, ts, &mut pm.as_mut());
    }
    Some(if mask {
        pm.data().as_chunks::<4>().0.iter().map(|p| p[3]).collect()
    } else {
        let mut px = pm.take_demultiplied();
        crate::decode::bleed(w, h, &mut px);
        px
    })
}

/// Rastergröße für ein Zielrechteck (physische Pixel), gedeckelt auf die Atlas-Grenzen.
fn raster_size(r: Rect) -> Option<(u32, u32)> {
    let k = (r.w.max(r.h) / MAX_PX).max(1.0);
    let (w, h) = ((r.w / k).round(), (r.h / k).round());
    (w >= 1.0 && h >= 1.0).then_some((w as u32, h as u32))
}

fn rgb_of(c: Color) -> [u8; 3] {
    let [r, g, b, _] = c.to_rgba8();
    [r, g, b]
}

// ------------------------------------------------------------------ Elemente

pub(crate) fn element_for(doc: Rc<SvgDoc>) -> Element {
    let natural = doc.size;
    crate::image::svg_element(Src::Svg(doc), natural)
}

fn from_bytes(key: u64, load: impl FnOnce() -> Arc<[u8]>) -> Element {
    match doc(key, load) {
        Ok(d) => element_for(d),
        Err(e) => {
            crate::image::report_once(&format!("SVG: {e}"));
            crate::image::svg_element(Src::Broken, (0.0, 0.0))
        }
    }
}

/// SVG aus Text, z. B. `svg(include_str!("logo.svg"))`. Einmal geparst, je Pixelgröße einmal
/// gerastert; `currentColor` ist die Textfarbe (oder `.tint(c)`). Natürliche Größe aus
/// `width`/`height` bzw. `viewBox`; `.w(…)` allein → Höhe folgt dem Seitenverhältnis.
pub fn svg(source: &str) -> Element {
    svg_bytes(source.as_bytes())
}

/// SVG aus Bytes (z. B. `include_bytes!` oder heruntergeladen).
pub fn svg_bytes(source: &[u8]) -> Element {
    from_bytes(hash_of(&(TAG_SVG, source)), || source.into())
}

/// SVG von der Platte (`~` wird aufgelöst), neu geladen, wenn sich die Datei ändert.
/// Dasselbe wie [`image_file`](crate::image_file) – das erkennt SVG am Inhalt.
pub fn svg_file(path: impl AsRef<Path>) -> Element {
    crate::image::image_file(path)
}

// ------------------------------------------------------------------ Zeichnen

/// SVG-Element zeichnen: `boxr` = Fläche jetzt (mit Transform), `layout_px` = ohne Skalier-Animation.
#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_doc(
    cx: &mut PaintCx,
    doc: &SvgDoc,
    spec: &ImageSpec,
    boxr: Rect,
    layout_px: Rect,
    scaling: bool,
    clip: Clip,
    opacity: f32,
    text_color: Color,
) {
    let (iw, ih) = doc.size;
    let dst = snap(fit_rect(boxr, iw, ih, spec.fit), scaling);
    // Während einer Skalier-Animation in Layoutgröße rastern und strecken (kein Raster je Frame).
    let target = if scaling { snap(fit_rect(layout_px, iw, ih, spec.fit), false) } else { dst };
    let mask = doc.mono || spec.tint.is_some();
    let color = spec.tint.unwrap_or(text_color);
    let Some((mut w, mut h)) = raster_size(target) else { return };
    // Atlas-Budget des Frames erschöpft: gröber rastern und hochskaliert zeichnen.
    while w.max(h) > 64 && !crate::image::reserve_atlas(cx.now, w, h, !mask) {
        (w, h) = (w.div_ceil(2), h.div_ceil(2));
    }
    let rgb = if !mask && doc.current { rgb_of(color) } else { [0; 3] };
    let key = hash_of(&(TAG_SVG, doc.key, w, h, mask, rgb));
    let Some(e) = cx.atlas.get_or_insert(key, || doc.bitmap(w, h, 0.0, mask, rgb, false)) else { return };
    // Maske: Farbe beim Zeichnen; Farbraster: nur die Deckkraft zählt.
    let c = if mask { color.fade(opacity) } else { Color::WHITE.fade(opacity) };
    cx.scene.glyph(dst, inner_uv(&e), c, !mask, clip);
}

/// Dokument eines SVG-Icons; Lucide-Körper werden mit der gewünschten Strichstärke umhüllt.
fn icon_doc(icon: &SvgIcon, stroke: f32) -> Parsed {
    let (body, lucide) = icon.source();
    let sw = if lucide { (stroke.max(0.25) * 100.0).round() / 100.0 } else { 0.0 };
    let key = hash_of(&(TAG_ICON, body.as_ptr() as usize, body.len(), sw.to_bits()));
    doc(key, || {
        if lucide {
            format!(
                "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" \
                 fill=\"none\" stroke=\"currentColor\" stroke-width=\"{sw}\" stroke-linecap=\"round\" \
                 stroke-linejoin=\"round\">{body}</svg>"
            )
            .into_bytes()
            .into()
        } else {
            body.as_bytes().into()
        }
    })
}

/// Unter dieser Anzeigeskalierung werden Icons gehintet (`icon_hint`); Retina (2×) braucht es nicht.
const HINT_BELOW_SCALE: f32 = 1.75;

/// Schritte einer Umdrehung bei `.spin()`: 6° – flüssig und trotzdem gecacht.
const SPIN_STEPS: f32 = 60.0;
/// Dauer eines Dreh-Schritts (s) – so oft muss ein drehendes Icon neu gezeichnet werden.
pub(crate) const SPIN_STEP: f32 = 1.0 / SPIN_STEPS;

/// Raster für `.rotate(..)`: so fein werden gedrehte Icons gerastert (und gecacht).
const ROTATE_STEP: f32 = 3.0;

/// Gerasterter Drehwinkel eines SVG-Icons (0..360°): `.spin()` eine Umdrehung pro Sekunde wie
/// Tailwinds `animate-spin`, dazu `.rotate(..)` auf `ROTATE_STEP` gerundet.
fn icon_angle(time: f32, spin: bool, rotate: f32) -> f32 {
    let spun = if spin { (time.rem_euclid(1.0) * SPIN_STEPS).floor() * (360.0 / SPIN_STEPS) } else { 0.0 };
    (spun + (rotate / ROTATE_STEP).round() * ROTATE_STEP).rem_euclid(360.0)
}

/// SVG-Icon zeichnen: quadratisch, mittig in `rect` (physische Pixel), auf ganze Pixel gelegt,
/// um `rotate` Grad gedreht.
#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_icon(
    cx: &mut PaintCx,
    icon: &SvgIcon,
    spec: &IconSpec,
    rect: Rect,
    color: Color,
    spin: bool,
    rotate: f32,
    clip: Clip,
) {
    if color.a <= 0.002 || rect.w < 1.0 || rect.h < 1.0 {
        return;
    }
    let side = rect.w.min(rect.h).round().max(1.0);
    let n = side as u32;
    // Wie die eingebauten Icons: Striche nie dünner als 1,25 px (sonst grau und unscharf).
    let stroke = spec.stroke.max(1.25 * 24.0 / side);
    let doc = match icon_doc(icon, stroke) {
        Ok(d) => d,
        Err(e) => {
            crate::image::report_once(&format!("SVG icon {}: {e}", icon.name()));
            return;
        }
    };
    let x = (rect.x + (rect.w - side) * 0.5).round();
    let y = (rect.y + (rect.h - side) * 0.5).round();
    let deg = icon_angle(cx.time, spin, rotate);
    let mask = doc.mono;
    let rgb = if !mask && doc.current { rgb_of(color) } else { [0; 3] };
    // Ohne Retina (Windows bei 100–150 %): dünne Striche aufs Pixelraster, sonst wirken sie grau.
    let hint = cx.scale < HINT_BELOW_SCALE;
    let key = hash_of(&(TAG_ICON, doc.key, n, deg.to_bits(), rgb, hint));
    let Some(e) = cx.atlas.get_or_insert(key, || doc.bitmap(n, n, deg, mask, rgb, hint)) else { return };
    let c = if mask { color } else { Color::WHITE.fade(color.a) };
    cx.scene.glyph(Rect::new(x, y, side, side), inner_uv(&e), c, !mask, clip);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::element::Kind;

    const MONO: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="12" viewBox="0 0 24 12">
        <path d="M2 6h20" fill="none" stroke="currentColor" stroke-width="2"/><circle cx="12" cy="6" r="3" fill="currentColor"/></svg>"#;
    const COLORED: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10">
        <rect width="10" height="5" fill="#ff0000"/><rect y="5" width="10" height="5" fill="currentColor"/></svg>"##;
    const FIXED: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"><rect width="8" height="8" fill="#00f"/></svg>"##;

    fn parsed(src: &str) -> Rc<SvgDoc> {
        doc(hash_of(&src), || src.as_bytes().into()).unwrap()
    }

    #[test]
    fn classifies_current_color_usage() {
        let m = parsed(MONO);
        assert!(m.mono && m.current);
        assert_eq!(m.size, (24.0, 12.0));
        let c = parsed(COLORED);
        assert!(!c.mono && c.current, "rot + currentColor → farbig, aber farbabhängig");
        let f = parsed(FIXED);
        assert!(!f.mono && !f.current);
    }

    #[test]
    fn rasterizes_masks_and_recolors_current_color() {
        let m = parsed(MONO);
        let a = rasterize(&m.tree, 48, 24, 0.0, true, false).unwrap();
        assert_eq!(a.len(), 48 * 24);
        assert_eq!(a[12 * 48 + 24], 255, "Kreismitte deckend");
        assert_eq!(a[0], 0, "Ecke frei");
        let b = m.bitmap(48, 24, 0.0, true, [0; 3], false).unwrap();
        assert_eq!((b.width, b.height, b.color, b.data.len()), (50, 26, false, 50 * 26), "mit Rand");
        let c = parsed(COLORED);
        let green = c.tree_for([0, 200, 0]).unwrap();
        let px = rasterize(&green, 10, 10, 0.0, false, false).unwrap();
        assert_eq!(&px[..4], &[255, 0, 0, 255], "feste Farbe bleibt");
        assert_eq!(&px[(8 * 10 + 5) * 4..][..4], &[0, 200, 0, 255], "currentColor = übergebene Farbe");
        assert!(Rc::ptr_eq(&green, &c.tree_for([0, 200, 0]).unwrap()), "gleiche Farbe: kein neues Parsen");
    }

    #[test]
    fn parse_errors_become_a_placeholder() {
        let e = svg("<svg><path d=");
        assert!(matches!(&e.kind, Kind::Image(s) if matches!(s.src, Src::Broken)));
        let ok = svg(MONO);
        let Kind::Image(s) = &ok.kind else { panic!() };
        assert_eq!(s.natural, (24.0, 12.0));
        assert_eq!(ok.layout.rare().aspect, Some(2.0));
    }

    #[test]
    fn image_bytes_detects_svg() {
        let e = crate::image::image_bytes(FIXED.as_bytes());
        assert!(matches!(&e.kind, Kind::Image(s) if matches!(s.src, Src::Svg(_))));
    }

    #[test]
    fn raster_size_respects_atlas_limits() {
        assert_eq!(raster_size(Rect::new(0.0, 0.0, 47.6, 23.2)), Some((48, 23)));
        assert_eq!(raster_size(Rect::new(0.0, 0.0, 4080.0, 1000.0)), Some((2040, 500)));
        assert_eq!(raster_size(Rect::new(0.0, 0.0, 0.2, 10.0)), None);
    }

    #[test]
    fn icon_docs_are_cached_per_stroke_width() {
        let i = SvgIcon::lucide("x", r#"<path d="M18 6 6 18"/><path d="m6 6 12 12"/>"#);
        let a = icon_doc(&i, 2.0).unwrap();
        assert!(a.mono && a.current);
        assert!(Rc::ptr_eq(&a, &icon_doc(&i, 2.0).unwrap()));
        assert!(!Rc::ptr_eq(&a, &icon_doc(&i, 1.5).unwrap()));
        let px = rasterize(&a.tree, 24, 24, 0.0, true, false).unwrap();
        assert!(px[12 * 24 + 12] > 200, "Kreuzungspunkt gezeichnet");
        assert_eq!(px[12], 0, "oben mittig frei");
    }

    #[test]
    fn rotate_rasters_in_steps_and_turns_the_bitmap() {
        assert_eq!(icon_angle(0.3, false, 90.0), 90.0);
        assert_eq!(icon_angle(0.3, false, 44.0), 45.0, "auf 3° gerastert");
        assert_eq!(icon_angle(0.0, false, -90.0), 270.0);
        assert_eq!(icon_angle(0.5, true, 90.0), 270.0, "Drehen und Rotation addieren sich");
        let i = SvgIcon::lucide("bar", r#"<path d="M4 12h16"/>"#);
        let d = icon_doc(&i, 2.0).unwrap();
        let flat = rasterize(&d.tree, 24, 24, 0.0, true, false).unwrap();
        let up = rasterize(&d.tree, 24, 24, icon_angle(0.0, false, 90.0), true, false).unwrap();
        assert!(flat[12 * 24 + 6] > 200 && flat[6 * 24 + 12] == 0, "waagerecht");
        assert!(up[6 * 24 + 12] > 200 && up[12 * 24 + 6] == 0, "um 90° senkrecht");
    }

    #[cfg(feature = "icons")]
    #[test]
    fn every_lucide_icon_parses_as_a_mask() {
        use crate::icons::Icon;
        assert!(crate::lucide::ALL.len() > 2000);
        for (name, f) in crate::lucide::ALL {
            let Icon::Svg(i) = f() else { panic!("{name}") };
            assert_eq!(i.name(), *name);
            let d = icon_doc(&i, 2.0).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert!(d.mono && d.current, "{name}: nicht einfarbig");
        }
        assert_eq!(crate::lucide::home(), crate::lucide::house(), "alter Name");
    }
}
