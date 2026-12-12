//! Symbole bei niedriger Auflösung aufs Pixelraster legen („Hinting“).
//!
//! Ein Lucide-Strich (1,5 im 24er-Raster) ist bei 16 px genau 1 px breit, liegt aber fast nie auf
//! einer Pixelmitte: aus einer scharfen Linie werden zwei halb deckende, das Symbol wirkt grau und
//! verschwommen – unter Windows bei 100 % oder auf jedem anderen Bildschirm ohne Retina. [`render`]
//! legt deshalb die Ankerpunkte der Striche auf Pixelmitten und zieht sie genau 1 px breit, wie
//! es Symbolschriften tun. Kontrollpunkte wandern mit ihrem Anker mit: Kreise und Rundungen
//! bleiben rund, nur um höchstens einen halben Pixel verschoben. Flächen (Logos) bleiben, wie sie
//! sind. Bei Retina (2×) sind die Striche dicker als [`MAX_STROKE`] – dort zeichnet resvg wie immer.

use resvg::tiny_skia::{self, FillRule, LineCap, LineJoin, Paint, PathBuilder, PathSegment, PixmapMut, Point};
use resvg::usvg;

/// Striche unter dieser Breite (Pixel) werden auf genau 1 px gelegt; dickere bleiben, wie sie sind.
pub(crate) const MAX_STROKE: f32 = 1.5;

/// Zeichnet `tree` mit Transformation `view` (SVG-Einheiten → Pixel) gerastert in `pm` – oder
/// gar nichts und `false`, wenn sich das Dokument nicht dafür eignet: alles außer schlichten
/// Pfaden in einfarbigen, unverdrehten Gruppen, oder ein Strich ab [`MAX_STROKE`]. Dann zeichnet
/// der Aufrufer wie gewohnt mit resvg.
pub(crate) fn render(tree: &usvg::Tree, view: tiny_skia::Transform, pm: &mut PixmapMut) -> bool {
    let mut paths = Vec::new();
    if !collect(tree.root(), &mut paths) || paths.is_empty() {
        return false;
    }
    // Nur Flächen (Logos): nichts einzurasten, resvg zeichnet sie wie immer.
    if paths.iter().all(|p| p.stroke().is_none()) {
        return false;
    }
    let mut jobs = Vec::with_capacity(paths.len());
    for p in paths {
        let t = view.pre_concat(p.abs_transform());
        // Nur gleichmäßig skaliert und verschoben: gedreht oder verzerrt gibt es kein Raster.
        if t.kx.abs() > 1e-6 || t.ky.abs() > 1e-6 || (t.sx - t.sy).abs() > 1e-4 * t.sx.abs().max(1e-6) {
            return false;
        }
        if let Some(s) = p.stroke()
            && (s.dasharray().is_some() || s.width().get() * t.sx.abs() >= MAX_STROKE)
        {
            return false;
        }
        jobs.push((p, t));
    }
    for (p, t) in jobs {
        let Some(data) = p.data().clone().transform(t) else { continue };
        // Ein Pfad mit Strich wird als Ganzes eingerastet – auch seine Fläche, damit beide passen.
        let shape = if p.stroke().is_some() { snapped(&data) } else { None };
        let shape = shape.as_ref().unwrap_or(&data);
        let fill = |pm: &mut PixmapMut| {
            if let Some(f) = p.fill() {
                let rule = match f.rule() {
                    usvg::FillRule::NonZero => FillRule::Winding,
                    usvg::FillRule::EvenOdd => FillRule::EvenOdd,
                };
                pm.fill_path(shape, &paint(f.opacity().get()), rule, tiny_skia::Transform::identity(), None);
            }
        };
        let stroke = |pm: &mut PixmapMut| {
            if let Some(s) = p.stroke() {
                let pen = tiny_skia::Stroke {
                    width: 1.0,
                    miter_limit: s.miterlimit().get(),
                    line_cap: match s.linecap() {
                        usvg::LineCap::Butt => LineCap::Butt,
                        usvg::LineCap::Round => LineCap::Round,
                        usvg::LineCap::Square => LineCap::Square,
                    },
                    line_join: match s.linejoin() {
                        usvg::LineJoin::Miter => LineJoin::Miter,
                        usvg::LineJoin::MiterClip => LineJoin::MiterClip,
                        usvg::LineJoin::Round => LineJoin::Round,
                        usvg::LineJoin::Bevel => LineJoin::Bevel,
                    },
                    dash: None,
                };
                pm.stroke_path(shape, &paint(s.opacity().get()), &pen, tiny_skia::Transform::identity(), None);
            }
        };
        match p.paint_order() {
            usvg::PaintOrder::FillAndStroke => {
                fill(pm);
                stroke(pm);
            }
            usvg::PaintOrder::StrokeAndFill => {
                stroke(pm);
                fill(pm);
            }
        }
    }
    true
}

/// Sichtbare Pfade unter `g` einsammeln; `false` bei allem, was nicht schlicht ist (Deckkraft,
/// Masken, Filter, Bilder, Verläufe).
fn collect<'a>(g: &'a usvg::Group, out: &mut Vec<&'a usvg::Path>) -> bool {
    if g.opacity() != usvg::Opacity::ONE
        || g.blend_mode() != usvg::BlendMode::Normal
        || g.clip_path().is_some()
        || g.mask().is_some()
        || !g.filters().is_empty()
    {
        return false;
    }
    for n in g.children() {
        match n {
            usvg::Node::Group(c) => {
                if !collect(c, out) {
                    return false;
                }
            }
            usvg::Node::Path(p) => {
                let solid = |paint: &usvg::Paint| matches!(paint, usvg::Paint::Color(_));
                if !(p.fill().is_none_or(|f| solid(f.paint())) && p.stroke().is_none_or(|s| solid(s.paint()))) {
                    return false;
                }
                if p.is_visible() {
                    out.push(p);
                }
            }
            _ => return false,
        }
    }
    true
}

/// Deckende Farbe mit `opacity` – die Farbe selbst zählt nicht, gerastert wird eine Maske.
fn paint(opacity: f32) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color_rgba8(0, 0, 0, (opacity.clamp(0.0, 1.0) * 255.0).round() as u8);
    p.anti_alias = true;
    p
}

/// `path` (in Pixeln) mit allen Ankerpunkten auf Pixelmitten. Die Kontrollpunkte einer Kurve
/// wandern so weit wie ihr Anker (der erste mit dem Start-, der zweite mit dem Endpunkt).
fn snapped(path: &tiny_skia::Path) -> Option<tiny_skia::Path> {
    let snap = |p: Point| Point::from_xy((p.x - 0.5).round() + 0.5, (p.y - 0.5).round() + 0.5);
    let mut b = PathBuilder::new();
    // Zuletzt gesetzter Punkt, wie weit er verschoben wurde, und dasselbe für den Anfang der Figur.
    let (mut last, mut moved) = (Point::zero(), Point::zero());
    let (mut start, mut start_moved) = (Point::zero(), Point::zero());
    for seg in path.segments() {
        match seg {
            PathSegment::MoveTo(p) => {
                let q = snap(p);
                (last, moved, start, start_moved) = (q, q - p, q, q - p);
                b.move_to(q.x, q.y);
            }
            PathSegment::LineTo(p) => {
                let mut q = snap(p);
                // Ein winziger Strich (Lucides Punkte: `h.01`) darf nicht auf null schrumpfen.
                if q == last && p != last - moved {
                    q = p + moved;
                }
                (last, moved) = (q, q - p);
                b.line_to(q.x, q.y);
            }
            PathSegment::QuadTo(c, p) => {
                let q = snap(p);
                let d = q - p;
                let c = c + Point::from_xy((moved.x + d.x) * 0.5, (moved.y + d.y) * 0.5);
                (last, moved) = (q, d);
                b.quad_to(c.x, c.y, q.x, q.y);
            }
            PathSegment::CubicTo(c1, c2, p) => {
                let q = snap(p);
                let d = q - p;
                let (c1, c2) = (c1 + moved, c2 + d);
                (last, moved) = (q, d);
                b.cubic_to(c1.x, c1.y, c2.x, c2.y, q.x, q.y);
            }
            PathSegment::Close => {
                b.close();
                (last, moved) = (start, start_moved);
            }
        }
    }
    b.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree(body: &str, stroke: f32) -> usvg::Tree {
        let src = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="{stroke}" stroke-linecap="round" stroke-linejoin="round">{body}</svg>"#
        );
        usvg::Tree::from_str(&src, &usvg::Options::default()).unwrap()
    }

    /// Alpha je Pixel, `n`×`n`, gehintet (`hint`) oder wie resvg.
    fn raster(t: &usvg::Tree, n: u32, hint: bool) -> (Vec<u8>, bool) {
        let mut pm = tiny_skia::Pixmap::new(n, n).unwrap();
        let view = tiny_skia::Transform::from_scale(n as f32 / 24.0, n as f32 / 24.0);
        let hinted = hint && render(t, view, &mut pm.as_mut());
        if !hinted {
            resvg::render(t, view, &mut pm.as_mut());
        }
        (pm.data().as_chunks::<4>().0.iter().map(|p| p[3]).collect(), hinted)
    }

    #[test]
    fn thin_strokes_land_on_whole_pixels() {
        // Lucides `panel-left`: bei 16 px liegen Rand und Trennstrich genau auf Pixelkanten.
        let t = tree(r#"<rect width="18" height="18" x="3" y="3" rx="2"/><path d="M9 3v18"/>"#, 1.5);
        let row = |a: &[u8]| a[8 * 16..9 * 16].to_vec();
        let (soft, _) = raster(&t, 16, false);
        let (sharp, hinted) = raster(&t, 16, true);
        assert!(hinted);
        // Ohne Hinting: jeder senkrechte Strich als zwei halbe Pixel.
        assert!(row(&soft).iter().all(|&a| a < 200), "{:?}", row(&soft));
        // Mit: drei volle Pixel (links, Trennstrich, rechts), daneben nichts.
        let full: Vec<usize> = row(&sharp).iter().enumerate().filter(|(_, a)| **a > 240).map(|(x, _)| x).collect();
        assert_eq!(full.len(), 3, "{:?}", row(&sharp));
        assert!(row(&sharp).iter().all(|&a| !(16..=240).contains(&a)), "{:?}", row(&sharp));
    }

    #[test]
    fn retina_and_thick_strokes_stay_with_resvg() {
        let t = tree(r#"<circle cx="12" cy="12" r="8"/>"#, 1.5);
        // 32 px: 2 px breite Striche – nichts zu tun.
        assert!(!raster(&t, 32, true).1);
        // Gestrichelt oder nur Flächen (Logos): ebenso.
        let dashed = tree(r#"<path d="M4 12h16" stroke-dasharray="2 2"/>"#, 1.5);
        assert!(!raster(&dashed, 16, true).1);
        let logo = tree(r#"<circle cx="12" cy="12" r="8" fill="currentColor" stroke="none"/>"#, 1.5);
        assert!(!raster(&logo, 16, true).1);
    }

    #[test]
    fn circles_stay_round_and_dots_stay_visible() {
        let t = tree(r#"<circle cx="12" cy="12" r="8"/>"#, 1.5);
        let (a, hinted) = raster(&t, 16, true);
        assert!(hinted);
        // Gleich breit wie hoch (höchstens 1 px Unterschied) und in der Mitte leer.
        let cols: Vec<usize> = (0..16).filter(|&x| (0..16).any(|y| a[y * 16 + x] > 64)).collect();
        let rows: Vec<usize> = (0..16).filter(|&y| (0..16).any(|x| a[y * 16 + x] > 64)).collect();
        assert!((cols.len() as i32 - rows.len() as i32).abs() <= 1, "{cols:?} {rows:?}");
        assert_eq!(a[8 * 16 + 8], 0);
        // Lucides Punkt (`h.01`) bleibt sichtbar.
        let dot = tree(r#"<path d="M12 16h.01"/>"#, 1.5);
        let (a, hinted) = raster(&dot, 16, true);
        assert!(hinted && a.iter().any(|&v| v > 128), "{a:?}");
    }
}
