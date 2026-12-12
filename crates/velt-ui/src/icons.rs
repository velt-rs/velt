//! Eingebaute, scharfe Vektor-Icons im Lucide-/shadcn-Stil.
//!
//! Werden direkt als feine GPU-Primitive gezeichnet – null Font-Abhängigkeit,
//! bei jeder Größe und DPI gestochen scharf, übernehmen automatisch die Textfarbe.
//! Dazu kommen SVG-Icons ([`Icon::Svg`]): eigene über `Icon::svg` (Feature `svg`) und das
//! ganze Lucide-Set über `lucide::…` (Feature `icons`).

use velt_core::{Color, Corners, Point, Rect};
use velt_render::{Clip, Fill, Scene};

use crate::element::{Element, Kind};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Icon {
    Check,
    X,
    Plus,
    Minus,
    Search,
    ChevronRight,
    ChevronDown,
    ChevronUp,
    ChevronLeft,
    ArrowRight,
    ArrowUpRight,
    Sun,
    Moon,
    Settings,
    Command,
    Layers,
    Sparkles,
    List,
    Type,
    Sliders,
    Bell,
    Info,
    AlertTriangle,
    CheckCircle,
    Terminal,
    LayoutDashboard,
    Palette,
    Zap,
    Copy,
    ExternalLink,
    MoreHorizontal,
    Loader,
    /// SVG-Icon: eigenes über `Icon::svg(name, quelle)` (Feature `svg`) oder aus dem
    /// Lucide-Set über `lucide::house()` usw. (Feature `icons`).
    Svg(SvgIcon),
}

/// Quelle eines SVG-Icons (`'static`, einmal geparst, je Pixelgröße einmal gerastert).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SvgIcon {
    name: &'static str,
    src: &'static str,
    /// Nur der Inhalt eines Lucide-`<svg>` (24×24, Strich in `currentColor`, Breite aus `.icon_stroke`).
    lucide: bool,
}

impl SvgIcon {
    /// Name des Icons (z. B. `"house"`) – für Fehlermeldungen und Tests.
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// Lucide-Icon aus dem Inhalt seines `<svg>`-Elements (generiert in `lucide`).
    #[cfg(any(feature = "icons", all(test, feature = "svg")))]
    pub(crate) const fn lucide(name: &'static str, body: &'static str) -> Self {
        SvgIcon { name, src: body, lucide: true }
    }

    #[cfg_attr(not(feature = "svg"), allow(dead_code))]
    pub(crate) fn source(&self) -> (&'static str, bool) {
        (self.src, self.lucide)
    }
}

impl Icon {
    /// Eigenes SVG als Icon, z. B. `icon(Icon::svg("logo", include_str!("logo.svg")))`:
    /// quadratisch eingepasst, `currentColor` = Textfarbe. Einfarbige SVGs (nur `currentColor`)
    /// folgen Farbe, Hover und Theme ohne neues Rastern.
    #[cfg(feature = "svg")]
    pub const fn svg(name: &'static str, source: &'static str) -> Icon {
        Icon::Svg(SvgIcon { name, src: source, lucide: false })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IconSpec {
    pub icon: Icon,
    pub size: f32,
    pub stroke: f32,
    pub color: Option<Color>,
}

impl IconSpec {
    #[inline]
    pub fn size(&self) -> f32 {
        self.size
    }
}

/// Scharfes Lucide-artiges Icon (Standard: 16 pt, übernimmt Textfarbe).
pub fn icon(icon: Icon) -> Element {
    Element::new(Kind::Icon(IconSpec { icon, size: 16.0, stroke: 1.75, color: None }))
}

impl Element {
    /// Icon-Größe in pt (wirkt nur bei `icon(...)`).
    pub fn icon_size(mut self, px: f32) -> Self {
        if let Kind::Icon(s) = &mut self.kind {
            s.size = px;
        }
        self
    }

    /// Strichstärke eines Icons in pt.
    pub fn icon_stroke(mut self, px: f32) -> Self {
        if let Kind::Icon(s) = &mut self.kind {
            s.stroke = px;
        }
        self
    }
}

/// Zeichnet eine Linie mit abgerundeten Endkappen direkt über den GPU-Linienshader (1 Instanz statt vieler Dots).
fn stroke_seg(scene: &mut Scene, a: Point, b: Point, w: f32, color: Color, clip: Clip) {
    scene.line(a, b, w, color, clip);
}

fn ring(scene: &mut Scene, center: Point, radius: f32, stroke: f32, color: Color, clip: Clip) {
    let d = radius * 2.0;
    let r = Rect::new(center.x - radius, center.y - radius, d, d);
    scene.quad(r, Corners::all(radius), 0.0, Fill::Solid(Color::TRANSPARENT), stroke, color, clip);
}

fn box_stroke(scene: &mut Scene, r: Rect, radius: f32, stroke: f32, color: Color, clip: Clip) {
    scene.quad(r, Corners::all(radius), 0.0, Fill::Solid(Color::TRANSPARENT), stroke, color, clip);
}

fn dot(scene: &mut Scene, c: Point, radius: f32, color: Color, clip: Clip) {
    scene.rect(Rect::new(c.x - radius, c.y - radius, radius * 2.0, radius * 2.0), radius, color, clip);
}

/// Zeichnet ein Icon im 24×24-Koordinatenraum (wie Lucide), skaliert auf `rect` (physische Pixel),
/// um `rotate` Grad (im Uhrzeigersinn) um die Mitte gedreht.
#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_icon(
    scene: &mut Scene,
    spec: &IconSpec,
    rect: Rect,
    color: Color,
    time: f32,
    spin: bool,
    rotate: f32,
    clip: Clip,
) {
    if color.a <= 0.002 || rect.w <= 0.5 || rect.h <= 0.5 {
        return;
    }
    let s = rect.w.min(rect.h) / 24.0;
    let ox = rect.x + (rect.w - 24.0 * s) * 0.5;
    let oy = rect.y + (rect.h - 24.0 * s) * 0.5;
    let sw = (spec.stroke * s).max(1.25);
    let (sin, cos) = rotate.to_radians().sin_cos();
    let p = |x: f32, y: f32| {
        let (dx, dy) = (x - 12.0, y - 12.0);
        Point::new(ox + (12.0 + dx * cos - dy * sin) * s, oy + (12.0 + dx * sin + dy * cos) * s)
    };
    let seg =
        |sc: &mut Scene, x0: f32, y0: f32, x1: f32, y1: f32| stroke_seg(sc, p(x0, y0), p(x1, y1), sw, color, clip);
    // Kästchen bleiben achsparallel: Mitte dreht mit, bei Vierteldrehung tauschen Breite und Höhe.
    let quarter = (rotate / 90.0).round().rem_euclid(2.0) == 1.0;
    let bx = |x: f32, y: f32, w: f32, h: f32| {
        let c = p(x + w * 0.5, y + h * 0.5);
        let (w, h) = if quarter { (h * s, w * s) } else { (w * s, h * s) };
        Rect::new(c.x - w * 0.5, c.y - h * 0.5, w, h)
    };

    match spec.icon {
        Icon::Check => {
            seg(scene, 5.0, 12.5, 10.0, 17.5);
            seg(scene, 10.0, 17.5, 19.5, 7.0);
        }
        Icon::X => {
            seg(scene, 6.0, 6.0, 18.0, 18.0);
            seg(scene, 18.0, 6.0, 6.0, 18.0);
        }
        Icon::Plus => {
            seg(scene, 12.0, 5.0, 12.0, 19.0);
            seg(scene, 5.0, 12.0, 19.0, 12.0);
        }
        Icon::Minus => {
            seg(scene, 5.0, 12.0, 19.0, 12.0);
        }
        Icon::Search => {
            ring(scene, p(10.5, 10.5), 6.2 * s, sw, color, clip);
            seg(scene, 15.2, 15.2, 20.0, 20.0);
        }
        Icon::ChevronRight => {
            seg(scene, 9.0, 6.0, 15.0, 12.0);
            seg(scene, 15.0, 12.0, 9.0, 18.0);
        }
        Icon::ChevronLeft => {
            seg(scene, 15.0, 6.0, 9.0, 12.0);
            seg(scene, 9.0, 12.0, 15.0, 18.0);
        }
        Icon::ChevronDown => {
            seg(scene, 6.0, 9.0, 12.0, 15.0);
            seg(scene, 12.0, 15.0, 18.0, 9.0);
        }
        Icon::ChevronUp => {
            seg(scene, 6.0, 15.0, 12.0, 9.0);
            seg(scene, 12.0, 9.0, 18.0, 15.0);
        }
        Icon::ArrowRight => {
            seg(scene, 5.0, 12.0, 19.0, 12.0);
            seg(scene, 13.0, 6.0, 19.0, 12.0);
            seg(scene, 13.0, 18.0, 19.0, 12.0);
        }
        Icon::ArrowUpRight => {
            seg(scene, 7.0, 17.0, 17.0, 7.0);
            seg(scene, 9.0, 7.0, 17.0, 7.0);
            seg(scene, 17.0, 7.0, 17.0, 15.0);
        }
        Icon::Sun => {
            ring(scene, p(12.0, 12.0), 4.0 * s, sw, color, clip);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::FRAC_PI_4;
                let (ca, sa) = (a.cos(), a.sin());
                seg(scene, 12.0 + ca * 7.2, 12.0 + sa * 7.2, 12.0 + ca * 9.5, 12.0 + sa * 9.5);
            }
        }
        Icon::Moon => {
            // Saubere Mondsichel aus zwei Bögen (außen + innen)
            let outer = [
                (14.5, 4.5),
                (10.5, 5.2),
                (7.2, 7.6),
                (5.5, 11.2),
                (5.8, 15.0),
                (8.2, 18.2),
                (12.0, 19.6),
                (16.0, 19.0),
                (19.0, 16.5),
            ];
            for w in outer.windows(2) {
                seg(scene, w[0].0, w[0].1, w[1].0, w[1].1);
            }
            let inner = [(14.5, 4.5), (12.6, 8.0), (12.6, 11.8), (14.4, 14.8), (19.0, 16.5)];
            for w in inner.windows(2) {
                seg(scene, w[0].0, w[0].1, w[1].0, w[1].1);
            }
        }
        Icon::Settings => {
            ring(scene, p(12.0, 12.0), 3.4 * s, sw, color, clip);
            ring(scene, p(12.0, 12.0), 7.8 * s, sw * 0.95, color, clip);
        }
        Icon::Command => {
            box_stroke(scene, bx(9.0, 9.0, 6.0, 6.0), 0.5 * s, sw, color, clip);
            for (cx, cy) in [(6.5, 6.5), (17.5, 6.5), (6.5, 17.5), (17.5, 17.5)] {
                box_stroke(scene, bx(cx - 2.5, cy - 2.5, 5.0, 5.0), 2.5 * s, sw, color, clip);
            }
        }
        Icon::Layers => {
            seg(scene, 12.0, 3.5, 20.5, 8.0);
            seg(scene, 20.5, 8.0, 12.0, 12.5);
            seg(scene, 12.0, 12.5, 3.5, 8.0);
            seg(scene, 3.5, 8.0, 12.0, 3.5);
            seg(scene, 3.5, 12.5, 12.0, 17.0);
            seg(scene, 12.0, 17.0, 20.5, 12.5);
            seg(scene, 3.5, 16.5, 12.0, 21.0);
            seg(scene, 12.0, 21.0, 20.5, 16.5);
        }
        Icon::Sparkles => {
            seg(scene, 12.0, 3.5, 12.0, 20.5);
            seg(scene, 3.5, 12.0, 20.5, 12.0);
            seg(scene, 7.5, 7.5, 16.5, 16.5);
            seg(scene, 16.5, 7.5, 7.5, 16.5);
        }
        Icon::List => {
            for y in [6.5, 12.0, 17.5] {
                dot(scene, p(5.0, y), 1.15 * s, color, clip);
                seg(scene, 9.0, y, 20.0, y);
            }
        }
        Icon::Type => {
            seg(scene, 5.0, 6.0, 19.0, 6.0);
            seg(scene, 12.0, 6.0, 12.0, 19.0);
            seg(scene, 8.5, 19.0, 15.5, 19.0);
        }
        Icon::Sliders => {
            seg(scene, 4.0, 7.0, 20.0, 7.0);
            seg(scene, 4.0, 12.0, 20.0, 12.0);
            seg(scene, 4.0, 17.0, 20.0, 17.0);
            dot(scene, p(9.0, 7.0), 2.1 * s, color, clip);
            dot(scene, p(15.5, 12.0), 2.1 * s, color, clip);
            dot(scene, p(11.0, 17.0), 2.1 * s, color, clip);
        }
        Icon::Bell => {
            box_stroke(scene, bx(6.0, 5.0, 12.0, 11.0), 6.0 * s, sw, color, clip);
            seg(scene, 4.5, 16.5, 19.5, 16.5);
            dot(scene, p(12.0, 19.5), 1.3 * s, color, clip);
        }
        Icon::Info => {
            ring(scene, p(12.0, 12.0), 8.5 * s, sw, color, clip);
            dot(scene, p(12.0, 8.2), 1.1 * s, color, clip);
            seg(scene, 12.0, 11.5, 12.0, 16.5);
        }
        Icon::AlertTriangle => {
            seg(scene, 12.0, 4.0, 20.5, 19.0);
            seg(scene, 20.5, 19.0, 3.5, 19.0);
            seg(scene, 3.5, 19.0, 12.0, 4.0);
            seg(scene, 12.0, 9.5, 12.0, 13.5);
            dot(scene, p(12.0, 16.3), 1.0 * s, color, clip);
        }
        Icon::CheckCircle => {
            ring(scene, p(12.0, 12.0), 8.5 * s, sw, color, clip);
            seg(scene, 8.5, 12.2, 11.0, 14.8);
            seg(scene, 11.0, 14.8, 16.0, 9.5);
        }
        Icon::Terminal => {
            seg(scene, 5.0, 8.0, 10.5, 12.5);
            seg(scene, 10.5, 12.5, 5.0, 17.0);
            seg(scene, 12.5, 17.0, 19.5, 17.0);
        }
        Icon::LayoutDashboard => {
            box_stroke(scene, bx(3.5, 3.5, 7.2, 9.0), 1.8 * s, sw, color, clip);
            box_stroke(scene, bx(13.3, 3.5, 7.2, 5.5), 1.8 * s, sw, color, clip);
            box_stroke(scene, bx(13.3, 11.5, 7.2, 9.0), 1.8 * s, sw, color, clip);
            box_stroke(scene, bx(3.5, 15.0, 7.2, 5.5), 1.8 * s, sw, color, clip);
        }
        Icon::Palette => {
            ring(scene, p(12.0, 12.0), 8.5 * s, sw, color, clip);
            dot(scene, p(8.5, 10.0), 1.2 * s, color, clip);
            dot(scene, p(12.5, 8.0), 1.2 * s, color, clip);
            dot(scene, p(16.0, 10.5), 1.2 * s, color, clip);
            dot(scene, p(15.0, 15.0), 1.4 * s, color, clip);
        }
        Icon::Zap => {
            seg(scene, 13.5, 3.5, 5.5, 13.0);
            seg(scene, 5.5, 13.0, 12.0, 13.0);
            seg(scene, 12.0, 13.0, 10.5, 20.5);
            seg(scene, 10.5, 20.5, 18.5, 11.0);
            seg(scene, 18.5, 11.0, 12.0, 11.0);
        }
        Icon::Copy => {
            box_stroke(scene, bx(8.5, 8.5, 11.5, 11.5), 2.0 * s, sw, color, clip);
            seg(scene, 5.0, 15.0, 4.0, 15.0);
            seg(scene, 4.0, 15.0, 4.0, 4.5);
            seg(scene, 4.0, 4.5, 14.5, 4.5);
        }
        Icon::ExternalLink => {
            seg(scene, 14.0, 4.5, 19.5, 4.5);
            seg(scene, 19.5, 4.5, 19.5, 10.0);
            seg(scene, 10.5, 13.5, 19.5, 4.5);
            seg(scene, 18.0, 14.0, 18.0, 19.5);
            seg(scene, 18.0, 19.5, 4.5, 19.5);
            seg(scene, 4.5, 19.5, 4.5, 6.0);
            seg(scene, 4.5, 6.0, 10.0, 6.0);
        }
        Icon::MoreHorizontal => {
            dot(scene, p(6.0, 12.0), 1.5 * s, color, clip);
            dot(scene, p(12.0, 12.0), 1.5 * s, color, clip);
            dot(scene, p(18.0, 12.0), 1.5 * s, color, clip);
        }
        Icon::Loader => {
            let phase_base = if spin { time * 1.4 } else { 0.0 };
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::FRAC_PI_4;
                let ph = (phase_base - i as f32 / 8.0).rem_euclid(1.0);
                let alpha = 0.2 + 0.8 * (1.0 - ph).powf(2.0);
                let c = color.fade(alpha);
                let (ca, sa) = (a.cos(), a.sin());
                stroke_seg(
                    scene,
                    p(12.0 + ca * 5.2, 12.0 + sa * 5.2),
                    p(12.0 + ca * 8.8, 12.0 + sa * 8.8),
                    sw,
                    c,
                    clip,
                );
            }
        }
        // Über den Atlas gezeichnet (`svg::paint_icon`), nicht aus GPU-Primitiven.
        Icon::Svg(_) => {}
    }
}
