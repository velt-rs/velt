//! Vektorpfade für `canvas(|c| …)` (Feature `vector`, in `svg` enthalten): Linien, Polylinien,
//! Bézierkurven, Bögen und Formen – gefüllt, nachgezogen (auch gestrichelt) oder mit Verlauf.
//!
//! ```ignore
//! canvas(|c| {
//!     let wave = VectorPath::new()
//!         .move_to(Point::new(0.0, 40.0))
//!         .cubic_to(Point::new(40.0, 0.0), Point::new(80.0, 80.0), Point::new(120.0, 40.0));
//!     c.stroke_path(&wave, Stroke::new(2.0).dash(6.0, 4.0), theme().primary);
//!     c.fill_path(&VectorPath::circle(Point::new(60.0, 40.0), 8.0), theme().foreground);
//! })
//! ```
//! tiny-skia rastert kantengeglättet in physischen Pixeln (scharf bei 1× und 2×); das Ergebnis
//! liegt als Maske im Atlas und wird beim Zeichnen eingefärbt. Dieselbe Form an derselben
//! Subpixel-Lage wird nicht neu gerastert – Farbe, Deckkraft und Verschieben um ganze Pixel
//! sind frei. Ändert sich die Form (Animation), überschreibt jeder Aufruf seinen eigenen
//! Atlas-Platz, statt neuen zu belegen.

use std::cell::RefCell;
use std::f32::consts::FRAC_PI_2;
use std::hash::{Hash, Hasher};

use tiny_skia as sk;
use velt_core::hash::FxHasher;
use velt_core::{Color, FxHashMap, Point, Rect, hash_of};
use velt_render::{COLOR_ATLAS_SIZE, GlyphBitmap, MASK_ATLAS_SIZE};

use crate::image::{atlas_fits, book_atlas, reserve_atlas};
use crate::paint::CanvasCx;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Verb {
    Move,
    Line,
    Quad,
    Cubic,
    Close,
}

/// Vektorpfad in Canvas-Koordinaten (pt) – aufgebaut wie in SVG und Canvas 2D:
///
/// ```ignore
/// let tri = VectorPath::new().move_to(a).line_to(b).line_to(c).close();
/// let ring = VectorPath::circle(center, 20.0);
/// let logo = VectorPath::from_svg("M4 12h16M12 4v16")?.scale(2.0); // Feature `svg`
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VectorPath {
    verbs: Vec<Verb>,
    pts: Vec<Point>,
    even_odd: bool,
}

/// Kreisbogen-Näherung durch kubische Béziers (Viertelkreis-Konstante).
const KAPPA: f32 = 0.552_284_8;

impl VectorPath {
    pub fn new() -> Self {
        Self::default()
    }

    /// Kein einziger Punkt?
    pub fn is_empty(&self) -> bool {
        self.verbs.is_empty()
    }

    /// Neuer Teilpfad ab `p`.
    pub fn move_to(mut self, p: Point) -> Self {
        self.verbs.push(Verb::Move);
        self.pts.push(p);
        self
    }

    /// Gerade bis `p` (am Anfang eines Pfads wie `move_to`).
    pub fn line_to(mut self, p: Point) -> Self {
        self.verbs.push(if self.verbs.is_empty() { Verb::Move } else { Verb::Line });
        self.pts.push(p);
        self
    }

    /// Quadratische Bézierkurve über den Kontrollpunkt `c` bis `p`.
    pub fn quad_to(mut self, c: Point, p: Point) -> Self {
        if self.verbs.is_empty() {
            self = self.move_to(c);
        }
        self.verbs.push(Verb::Quad);
        self.pts.extend([c, p]);
        self
    }

    /// Kubische Bézierkurve über die Kontrollpunkte `c1`, `c2` bis `p`.
    pub fn cubic_to(mut self, c1: Point, c2: Point, p: Point) -> Self {
        if self.verbs.is_empty() {
            self = self.move_to(c1);
        }
        self.verbs.push(Verb::Cubic);
        self.pts.extend([c1, c2, p]);
        self
    }

    /// Kreisbogen um `center`: Winkel in Grad, 0° = 3 Uhr, positiv = im Uhrzeigersinn
    /// (-90° = 12 Uhr, wie [`CanvasCx::arc`]). Vom aktuellen Punkt aus mit einer Geraden verbunden.
    pub fn arc(mut self, center: Point, radius: f32, start_deg: f32, sweep_deg: f32) -> Self {
        let sweep = sweep_deg.clamp(-360.0, 360.0).to_radians();
        let mut a = start_deg.to_radians();
        let at = |t: f32| Point::new(center.x + t.cos() * radius, center.y + t.sin() * radius);
        self = if self.verbs.is_empty() { self.move_to(at(a)) } else { self.line_to(at(a)) };
        let n = (sweep.abs() / FRAC_PI_2).ceil().max(1.0) as usize;
        let step = sweep / n as f32;
        let k = 4.0 / 3.0 * (step / 4.0).tan() * radius;
        for _ in 0..n {
            let b = a + step;
            let (ca, sa, cb, sb) = (a.cos(), a.sin(), b.cos(), b.sin());
            let c1 = Point::new(center.x + ca * radius - k * sa, center.y + sa * radius + k * ca);
            let c2 = Point::new(center.x + cb * radius + k * sb, center.y + sb * radius - k * cb);
            self = self.cubic_to(c1, c2, at(b));
            a = b;
        }
        self
    }

    /// Teilpfad schließen (Gerade zurück zum Anfang).
    pub fn close(mut self) -> Self {
        if !self.verbs.is_empty() {
            self.verbs.push(Verb::Close);
        }
        self
    }

    /// Füllregel „even-odd“ statt „nonzero“: Überlappende Teilpfade stanzen Löcher.
    pub fn even_odd(mut self) -> Self {
        self.even_odd = true;
        self
    }

    /// Alle Punkte verschieben.
    pub fn translate(mut self, d: Point) -> Self {
        for p in &mut self.pts {
            *p += d;
        }
        self
    }

    /// Alle Punkte um den Ursprung skalieren (z. B. ein 24er-Icon-Pfad auf 48 pt).
    pub fn scale(mut self, k: f32) -> Self {
        for p in &mut self.pts {
            *p = *p * k;
        }
        self
    }

    // --- Formen ---

    /// Offener Linienzug durch `points`.
    pub fn polyline(points: &[Point]) -> Self {
        points.iter().fold(Self::new(), |p, &q| p.line_to(q))
    }

    /// Geschlossenes Vieleck durch `points`.
    pub fn polygon(points: &[Point]) -> Self {
        Self::polyline(points).close()
    }

    pub fn rect(r: Rect) -> Self {
        Self::polygon(&[
            Point::new(r.x, r.y),
            Point::new(r.x + r.w, r.y),
            Point::new(r.x + r.w, r.y + r.h),
            Point::new(r.x, r.y + r.h),
        ])
    }

    /// Rechteck mit runden Ecken (Radius höchstens die halbe kürzere Seite).
    pub fn rounded_rect(r: Rect, radius: f32) -> Self {
        let rad = radius.min(r.w.min(r.h) * 0.5).max(0.0);
        if rad <= 0.0 {
            return Self::rect(r);
        }
        let (x0, y0, x1, y1) = (r.x + rad, r.y + rad, r.x + r.w - rad, r.y + r.h - rad);
        Self::new()
            .arc(Point::new(x1, y0), rad, -90.0, 90.0)
            .arc(Point::new(x1, y1), rad, 0.0, 90.0)
            .arc(Point::new(x0, y1), rad, 90.0, 90.0)
            .arc(Point::new(x0, y0), rad, 180.0, 90.0)
            .close()
    }

    pub fn circle(center: Point, radius: f32) -> Self {
        Self::ellipse(Rect::new(center.x - radius, center.y - radius, radius * 2.0, radius * 2.0))
    }

    /// Ellipse, die `r` ausfüllt.
    pub fn ellipse(r: Rect) -> Self {
        let (rx, ry) = (r.w * 0.5, r.h * 0.5);
        let (cx, cy) = (r.x + rx, r.y + ry);
        let (kx, ky) = (rx * KAPPA, ry * KAPPA);
        let p = Point::new;
        Self::new()
            .move_to(p(cx + rx, cy))
            .cubic_to(p(cx + rx, cy + ky), p(cx + kx, cy + ry), p(cx, cy + ry))
            .cubic_to(p(cx - kx, cy + ry), p(cx - rx, cy + ky), p(cx - rx, cy))
            .cubic_to(p(cx - rx, cy - ky), p(cx - kx, cy - ry), p(cx, cy - ry))
            .cubic_to(p(cx + kx, cy - ry), p(cx + rx, cy - ky), p(cx + rx, cy))
            .close()
    }

    /// Pfad aus SVG-Pfaddaten (`d`-Attribut, z. B. aus Figma oder einem Icon-Set), alle
    /// Befehle inkl. relativer Koordinaten und Bögen. Fehler nennen die Stelle.
    #[cfg(feature = "svg")]
    pub fn from_svg(d: &str) -> Result<Self, String> {
        use svgtypes::SimplePathSegment as S;
        let pt = |x: f64, y: f64| Point::new(x as f32, y as f32);
        let mut p = Self::new();
        for seg in svgtypes::SimplifyingPathParser::from(d) {
            p = match seg.map_err(|e| format!("SVG-Pfad: {e}"))? {
                S::MoveTo { x, y } => p.move_to(pt(x, y)),
                S::LineTo { x, y } => p.line_to(pt(x, y)),
                S::Quadratic { x1, y1, x, y } => p.quad_to(pt(x1, y1), pt(x, y)),
                S::CurveTo { x1, y1, x2, y2, x, y } => p.cubic_to(pt(x1, y1), pt(x2, y2), pt(x, y)),
                S::ClosePath => p.close(),
            };
        }
        Ok(p)
    }

    /// Umgebendes Rechteck aller Punkte (inkl. Kontrollpunkte; pt).
    pub fn bounds(&self) -> Rect {
        let Some(first) = self.pts.first() else { return Rect::ZERO };
        let (mut x0, mut y0, mut x1, mut y1) = (first.x, first.y, first.x, first.y);
        for p in &self.pts[1..] {
            (x0, y0, x1, y1) = (x0.min(p.x), y0.min(p.y), x1.max(p.x), y1.max(p.y));
        }
        Rect::new(x0, y0, x1 - x0, y1 - y0)
    }

    fn hash_into(&self, h: &mut impl Hasher) {
        self.even_odd.hash(h);
        self.verbs.hash(h);
        for p in &self.pts {
            h.write_u32(p.x.to_bits());
            h.write_u32(p.y.to_bits());
        }
    }

    /// Als tiny-skia-Pfad in Pixeln: `p · s + (dx, dy)`.
    fn to_skia(&self, s: f32, dx: f32, dy: f32) -> Option<sk::Path> {
        let mut b = sk::PathBuilder::with_capacity(self.verbs.len(), self.pts.len());
        let mut it = self.pts.iter().map(|p| (p.x * s + dx, p.y * s + dy));
        for v in &self.verbs {
            match v {
                Verb::Move => {
                    let (x, y) = it.next()?;
                    b.move_to(x, y);
                }
                Verb::Line => {
                    let (x, y) = it.next()?;
                    b.line_to(x, y);
                }
                Verb::Quad => {
                    let ((x1, y1), (x, y)) = (it.next()?, it.next()?);
                    b.quad_to(x1, y1, x, y);
                }
                Verb::Cubic => {
                    let ((x1, y1), (x2, y2), (x, y)) = (it.next()?, it.next()?, it.next()?);
                    b.cubic_to(x1, y1, x2, y2, x, y);
                }
                Verb::Close => b.close(),
            }
        }
        b.finish()
    }
}

/// Linienende eines Strichs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum StrokeCap {
    /// Endet genau am Endpunkt.
    Butt,
    /// Halbkreis über den Endpunkt hinaus (Vorgabe).
    #[default]
    Round,
    /// Quadrat über den Endpunkt hinaus.
    Square,
}

/// Ecke zwischen zwei Segmenten.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum StrokeJoin {
    /// Spitz (bei sehr spitzen Winkeln abgeschrägt).
    Miter,
    /// Rund (Vorgabe).
    #[default]
    Round,
    /// Abgeschrägt.
    Bevel,
}

/// Strich für [`CanvasCx::stroke_path`]: Breite in pt, Enden, Ecken, Strichelung.
/// Eine Zahl reicht: `c.stroke_path(&p, 2.0, color)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stroke {
    pub width: f32,
    pub cap: StrokeCap,
    pub join: StrokeJoin,
    /// Strich- und Lückenlänge in pt.
    pub dash: Option<(f32, f32)>,
}

impl Stroke {
    pub fn new(width: f32) -> Self {
        Stroke { width, cap: StrokeCap::default(), join: StrokeJoin::default(), dash: None }
    }

    pub fn cap(mut self, cap: StrokeCap) -> Self {
        self.cap = cap;
        self
    }

    pub fn join(mut self, join: StrokeJoin) -> Self {
        self.join = join;
        self
    }

    /// Gestrichelt: `on` pt Strich, `off` pt Lücke.
    pub fn dash(mut self, on: f32, off: f32) -> Self {
        self.dash = Some((on, off));
        self
    }

    fn hash_into(&self, h: &mut impl Hasher) {
        h.write_u32(self.width.to_bits());
        self.cap.hash(h);
        self.join.hash(h);
        if let Some((on, off)) = self.dash {
            h.write_u32(on.to_bits());
            h.write_u32(off.to_bits());
        }
    }

    /// Wie weit der Strich höchstens über die Punkte hinausreicht (pt).
    fn reach(&self) -> f32 {
        let miter = if self.join == StrokeJoin::Miter { MITER_LIMIT } else { 1.0 };
        self.width * 0.5 * miter.max(if self.cap == StrokeCap::Square { 1.5 } else { 1.0 })
    }
}

impl From<f32> for Stroke {
    fn from(width: f32) -> Self {
        Stroke::new(width)
    }
}

const MITER_LIMIT: f32 = 4.0;

// ------------------------------------------------------------------ Rastern

const TAG_SLOT: u64 = 0x5645_4353;
const TAG_ATLAS: u64 = 0x5645_4341;

/// Subpixel-Lage in Viertelpixeln: höchstens ⅛ px Versatz, wenig Varianten beim Scrollen.
const SUBPIXEL: f32 = 4.0;

/// Größte Rasterkante (beide Atlas-Seiten sind 2048²); darüber wird verkleinert gerastert.
const MAX_PX: f32 = 2040.0;

/// Gröber als so wird auch bei erschöpftem Atlas-Budget nicht gerastert.
const MAX_COARSEN: f32 = 8.0;

#[derive(Clone, Copy)]
enum Ink {
    Solid(Color),
    Linear { angle: f32, from: Color, to: Color },
}

/// Was im Atlas-Platz eines Aufrufs liegt.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Slot {
    geom: u64,
    atlas: u64,
    /// Rasterursprung relativ zur ganzzahligen Canvas-Ecke (px).
    x: f32,
    y: f32,
    /// Benutzte Pixel.
    w: u32,
    h: u32,
    /// Größe des Atlas-Platzes (aufgerundet, damit wachsende Formen ihn behalten).
    bw: u32,
    bh: u32,
    /// > 1: verkleinert gerastert (riesige Pfade oder erschöpftes Atlas-Budget).
    k: f32,
    /// Ohne Budgetnot: Faktor und Platzgröße – größer `k` heißt, später voll nachrastern.
    k0: f32,
    want: (u32, u32),
}

thread_local! {
    /// Atlas-Platz je (Canvas, n-ter Pfad-Aufruf).
    static SLOTS: RefCell<FxHashMap<u64, Slot>> = RefCell::new(FxHashMap::default());
}

/// Atlas-Platz aufrunden: kleine Formen fein, große grob (wachsende Formen ziehen selten um).
fn bucket(n: u32, max: u32) -> u32 {
    let step = match n {
        0..=64 => 8,
        65..=256 => 32,
        _ => 128,
    };
    n.div_ceil(step).saturating_mul(step).clamp(1, max)
}

/// Fläche, die tiny-skia füllt: der Pfad selbst oder der Umriss seines Strichs.
fn outline(path: &VectorPath, stroke: Option<Stroke>, s: f32, dx: f32, dy: f32) -> Option<(sk::Path, sk::FillRule)> {
    let p = path.to_skia(s, dx, dy)?;
    let Some(st) = stroke else {
        let b = p.bounds();
        // Nur Fläche füllen, die es gibt (tiny-skia warnt sonst ins Log).
        if b.width() < 1e-3 || b.height() < 1e-3 {
            return None;
        }
        return Some((p, if path.even_odd { sk::FillRule::EvenOdd } else { sk::FillRule::Winding }));
    };
    let p = match st.dash {
        Some((on, off)) if on > 0.0 && off > 0.0 => p.dash(&sk::StrokeDash::new(vec![on * s, off * s], 0.0)?, 1.0)?,
        _ => p,
    };
    let sk_stroke = sk::Stroke {
        width: st.width * s,
        miter_limit: MITER_LIMIT,
        line_cap: match st.cap {
            StrokeCap::Butt => sk::LineCap::Butt,
            StrokeCap::Round => sk::LineCap::Round,
            StrokeCap::Square => sk::LineCap::Square,
        },
        line_join: match st.join {
            StrokeJoin::Miter => sk::LineJoin::Miter,
            StrokeJoin::Round => sk::LineJoin::Round,
            StrokeJoin::Bevel => sk::LineJoin::Bevel,
        },
        dash: None,
    };
    Some((p.stroke(&sk_stroke, 1.0)?, sk::FillRule::Winding))
}

fn sk_color(c: Color) -> sk::Color {
    let [r, g, b, a] = c.to_rgba8();
    sk::Color::from_rgba8(r, g, b, a)
}

/// Rastert `shape` in einen Atlas-Platz `bw × bh`: Maske oder (Verlauf) RGBA.
fn render(shape: &(sk::Path, sk::FillRule), ink: Ink, st: &Slot) -> Option<Vec<u8>> {
    let ts = sk::Transform::from_translate(-st.x, -st.y).post_scale(1.0 / st.k, 1.0 / st.k);
    match ink {
        Ink::Solid(_) => {
            let mut m = sk::Mask::new(st.bw, st.bh)?;
            m.fill_path(&shape.0, shape.1, true, ts);
            Some(m.take())
        }
        Ink::Linear { angle, from, to } => {
            let b = shape.0.bounds();
            let (a, z) = crate::paint::gradient_line(Rect::new(b.left(), b.top(), b.width(), b.height()), angle);
            let shader = sk::LinearGradient::new(
                sk::Point::from_xy(a.x, a.y),
                sk::Point::from_xy(z.x, z.y),
                vec![sk::GradientStop::new(0.0, sk_color(from)), sk::GradientStop::new(1.0, sk_color(to))],
                sk::SpreadMode::Pad,
                sk::Transform::identity(),
            )?;
            let paint = sk::Paint { shader, anti_alias: true, ..Default::default() };
            let mut pm = sk::Pixmap::new(st.bw, st.bh)?;
            pm.fill_path(&shape.0, &paint, shape.1, ts, None);
            let mut px = pm.take_demultiplied();
            crate::decode::bleed(st.bw, st.bh, &mut px);
            Some(px)
        }
    }
}

impl CanvasCx<'_> {
    /// Fläche eines Pfads füllen (Regel „nonzero“, mit `.even_odd()` „even-odd“).
    pub fn fill_path(&mut self, path: &VectorPath, color: Color) {
        self.draw_path(path, None, Ink::Solid(color));
    }

    /// Pfad nachziehen – `2.0` oder `Stroke::new(2.0).dash(4.0, 3.0).cap(StrokeCap::Butt)`.
    pub fn stroke_path(&mut self, path: &VectorPath, stroke: impl Into<Stroke>, color: Color) {
        let stroke = stroke.into();
        if stroke.width > 0.0 {
            self.draw_path(path, Some(stroke), Ink::Solid(color));
        } else {
            self.calls += 1;
        }
    }

    /// Pfad mit linearem Farbverlauf füllen (Winkel wie [`gradient`](Self::gradient): 0° = nach oben,
    /// 90° = nach rechts) über die Fläche des Pfads.
    pub fn fill_path_gradient(&mut self, path: &VectorPath, angle: f32, from: Color, to: Color) {
        self.draw_path(path, None, Ink::Linear { angle, from, to });
    }

    fn draw_path(&mut self, path: &VectorPath, stroke: Option<Stroke>, ink: Ink) {
        // Jeder Aufruf hat seinen Atlas-Platz – auch übersprungene zählen, damit die Plätze stabil bleiben.
        let slot_id = hash_of(&(TAG_SLOT, self.id, self.calls));
        self.calls += 1;
        let alpha = match ink {
            Ink::Solid(c) => c.a,
            Ink::Linear { from, to, .. } => from.a.max(to.a),
        };
        if alpha * self.opacity <= 0.002 || path.is_empty() {
            return;
        }
        let s = self.scale;
        let (ox, oy) = (self.rect.x * s, self.rect.y * s);
        let (ix, iy) = (ox.floor(), oy.floor());
        let q = |f: f32| (f * SUBPIXEL).round() / SUBPIXEL;
        let (fx, fy) = (q(ox - ix), q(oy - iy));
        let colored = matches!(ink, Ink::Linear { .. });
        let atlas_px = if colored { COLOR_ATLAS_SIZE } else { MASK_ATLAS_SIZE };

        // Riesige Pfade nur im sichtbaren Teil rastern (sonst hinge das Raster vom Scrollen ab).
        let b = path.bounds();
        let pad = stroke.map_or(0.0, |st| st.reach()) * s + 2.0;
        let window = (b.w * s + 2.0 * pad > MAX_PX || b.h * s + 2.0 * pad > MAX_PX).then(|| {
            let canvas = Rect::new(fx, fy, self.rect.w * s, self.rect.h * s);
            let v = canvas.intersect(&self.clip.rect.translate(Point::new(-ix, -iy)));
            let (x0, y0) = (v.x.floor(), v.y.floor());
            Rect::new(x0, y0, (v.x + v.w).ceil() - x0, (v.y + v.h).ceil() - y0)
        });

        let mut h = FxHasher::default();
        path.hash_into(&mut h);
        h.write_u32(s.to_bits());
        h.write_u32(fx.to_bits());
        h.write_u32(fy.to_bits());
        if let Some(st) = &stroke {
            st.hash_into(&mut h);
        }
        if let Ink::Linear { angle, from, to } = ink {
            h.write_u32(angle.to_bits());
            from.to_rgba8().hash(&mut h);
            to.to_rgba8().hash(&mut h);
        }
        if let Some(w) = window {
            for v in [w.x, w.y, w.w, w.h] {
                h.write_u32(v.to_bits());
            }
        }
        let geom = h.finish();

        let cached = SLOTS.with(|m| m.borrow().get(&slot_id).copied()).filter(|st| st.geom == geom);
        // Wegen Budgetnot gröber gerastert: voll nachrastern, sobald wieder Platz ist.
        let cached = cached.filter(|st| st.k <= st.k0 || !atlas_fits(self.now, st.want.0, st.want.1, colored));
        let (st, entry) = if let Some(st) = cached {
            // Gleiche Form wie zuletzt: Atlas-Treffer (nach einem Atlas-Reset neu gerastert).
            book_atlas(self.now, st.bw, st.bh, colored);
            let e = self.atlas.get_or_insert(st.atlas, || {
                let shape = outline(path, stroke, s, fx, fy)?;
                let data = render(&shape, ink, &st)?;
                Some(GlyphBitmap { left: 0, top: 0, width: st.bw, height: st.bh, color: colored, data })
            });
            (st, e)
        } else {
            let Some(shape) = outline(path, stroke, s, fx, fy) else { return };
            let ob = shape.0.bounds();
            let (x0, y0) = (ob.left().floor() - 1.0, ob.top().floor() - 1.0);
            let mut r = Rect::new(x0, y0, ob.right().ceil() + 1.0 - x0, ob.bottom().ceil() + 1.0 - y0);
            if let Some(w) = window {
                r = r.intersect(&w);
                if r.w < 1.0 || r.h < 1.0 {
                    return;
                }
            }
            let k0 = (r.w.max(r.h) / MAX_PX).max(1.0);
            let size = |k: f32| {
                let (w, h) = ((r.w / k).ceil() as u32, (r.h / k).ceil() as u32);
                (w, h, bucket(w, atlas_px), bucket(h, atlas_px))
            };
            let want = size(k0);
            // Atlas-Budget des Frames erschöpft: gröber rastern und hochskaliert zeichnen.
            let mut k = k0;
            while k < k0 * MAX_COARSEN && !reserve_atlas(self.now, size(k).2, size(k).3, colored) {
                k *= 2.0;
            }
            let (w, h, bw, bh) = size(k);
            let atlas = hash_of(&(TAG_ATLAS, slot_id, bw, bh, colored));
            let st =
                Slot { geom, atlas, x: r.x, y: r.y, w: w.min(bw), h: h.min(bh), bw, bh, k, k0, want: (want.2, want.3) };
            let Some(data) = render(&shape, ink, &st) else { return };
            // Platz gibt es schon (Form geändert) → Pixel an Ort und Stelle ersetzen.
            let mut fresh = Some(data);
            let e = self.atlas.get_or_insert(atlas, || {
                fresh.take().map(|data| GlyphBitmap { left: 0, top: 0, width: bw, height: bh, color: colored, data })
            });
            if let Some(data) = fresh {
                self.atlas.update(atlas, data);
            }
            SLOTS.with(|m| {
                let mut m = m.borrow_mut();
                // Verschwundene Canvas-Elemente nicht ewig merken (danach einmal neu rastern).
                if m.len() > 4096 {
                    m.clear();
                }
                m.insert(slot_id, st);
            });
            (st, e)
        };
        let Some(e) = entry else { return };
        let uv = [e.uv[0], e.uv[1], e.uv[2] * st.w as f32 / st.bw as f32, e.uv[3] * st.h as f32 / st.bh as f32];
        let dst = Rect::new(ix + st.x, iy + st.y, st.w as f32 * st.k, st.h as f32 * st.k);
        let color = match ink {
            Ink::Solid(c) => c.fade(self.opacity),
            Ink::Linear { .. } => Color::WHITE.fade(self.opacity),
        };
        self.scene.glyph(dst, uv, color, colored, self.clip);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use velt_render::{Clip, GlyphAtlas, Scene};

    fn mask_of(path: &VectorPath, stroke: Option<Stroke>, s: f32) -> (Slot, Vec<u8>) {
        let shape = outline(path, stroke, s, 0.0, 0.0).unwrap();
        let b = shape.0.bounds();
        let (w, h) = (b.right().ceil() as u32 + 3, b.bottom().ceil() as u32 + 3);
        let st = Slot { geom: 0, atlas: 0, x: 0.0, y: 0.0, w, h, bw: w, bh: h, k: 1.0, k0: 1.0, want: (w, h) };
        let px = render(&shape, Ink::Solid(Color::BLACK), &st).unwrap();
        (st, px)
    }

    #[test]
    fn builds_shapes_and_bounds() {
        let r = VectorPath::rect(Rect::new(1.0, 2.0, 3.0, 4.0));
        assert_eq!(r.bounds(), Rect::new(1.0, 2.0, 3.0, 4.0));
        assert_eq!(r.verbs.last(), Some(&Verb::Close));
        let c = VectorPath::circle(Point::new(10.0, 10.0), 5.0);
        assert_eq!(c.bounds(), Rect::new(5.0, 5.0, 10.0, 10.0));
        // Viertelbogen von 3 Uhr nach 6 Uhr (y zeigt nach unten).
        let a = VectorPath::new().arc(Point::ZERO, 10.0, 0.0, 90.0);
        let end = *a.pts.last().unwrap();
        assert!((end.x).abs() < 1e-4 && (end.y - 10.0).abs() < 1e-4, "{end:?}");
        assert_eq!(a.verbs, vec![Verb::Move, Verb::Cubic]);
        assert_eq!(VectorPath::new().arc(Point::ZERO, 1.0, 0.0, 360.0).verbs.len(), 5);
        // line_to ohne move_to beginnt den Pfad; close auf leerem Pfad bleibt leer.
        assert_eq!(VectorPath::new().line_to(Point::ZERO).verbs, vec![Verb::Move]);
        assert!(VectorPath::new().close().is_empty());
        let moved = VectorPath::rect(Rect::new(0.0, 0.0, 1.0, 1.0)).scale(2.0).translate(Point::new(1.0, 1.0));
        assert_eq!(moved.bounds(), Rect::new(1.0, 1.0, 2.0, 2.0));
    }

    #[cfg(feature = "svg")]
    #[test]
    fn parses_svg_path_data() {
        let p = VectorPath::from_svg("M2 2 h10 v10 H2 z m4 4 q2 -2 4 0 a2 2 0 0 1 -4 0").unwrap();
        assert_eq!(p.verbs[..5], [Verb::Move, Verb::Line, Verb::Line, Verb::Line, Verb::Close]);
        assert!(p.verbs.contains(&Verb::Quad) && p.verbs.contains(&Verb::Cubic), "Bogen → Béziers");
        assert_eq!(p.bounds().x, 2.0);
        assert!(VectorPath::from_svg("M2 2 L").is_err() || VectorPath::from_svg("M2 2 L").unwrap().verbs.len() == 1);
        assert!(VectorPath::from_svg("Q 1").is_err());
    }

    #[test]
    fn fills_and_strokes_with_anti_aliasing() {
        // 4×4-pt-Quadrat bei 2× → 8×8 Pixel deckend.
        let (st, px) = mask_of(&VectorPath::rect(Rect::new(0.0, 0.0, 4.0, 4.0)), None, 2.0);
        assert_eq!(px[3 * st.bw as usize + 3], 255);
        assert_eq!(px[8 * st.bw as usize + 8], 0, "außerhalb");
        // Halbe Pixel → Kantenglättung.
        let (st, px) = mask_of(&VectorPath::rect(Rect::new(0.0, 0.0, 2.5, 2.0)), None, 1.0);
        assert!((100..160).contains(&px[st.bw as usize + 2]), "halb bedeckt: {}", px[st.bw as usize + 2]);
        // Strich 2 pt um y = 5: deckt y 4..6.
        let line = VectorPath::polyline(&[Point::new(2.0, 5.0), Point::new(18.0, 5.0)]);
        let (st, px) = mask_of(&line, Some(Stroke::new(2.0).cap(StrokeCap::Butt)), 1.0);
        let at = |x: usize, y: usize| px[y * st.bw as usize + x];
        assert_eq!((at(10, 4), at(10, 5), at(10, 7)), (255, 255, 0));
        // Gestrichelt: Lücke nach 4 pt.
        let (st, px) = mask_of(&line, Some(Stroke::new(2.0).cap(StrokeCap::Butt).dash(4.0, 4.0)), 1.0);
        let at = |x: usize, y: usize| px[y * st.bw as usize + x];
        assert_eq!((at(3, 4), at(8, 4), at(11, 4)), (255, 0, 255));
        // Even-odd stanzt das innere Quadrat aus.
        let mut nested = VectorPath::rect(Rect::new(0.0, 0.0, 10.0, 10.0));
        nested.verbs.extend(VectorPath::rect(Rect::new(3.0, 3.0, 4.0, 4.0)).verbs);
        nested.pts.extend(VectorPath::rect(Rect::new(3.0, 3.0, 4.0, 4.0)).pts);
        let (st, px) = mask_of(&nested.clone(), None, 1.0);
        assert_eq!(px[5 * st.bw as usize + 5], 255, "nonzero: gefüllt");
        let (st, px) = mask_of(&nested.even_odd(), None, 1.0);
        assert_eq!(px[5 * st.bw as usize + 5], 0, "even-odd: Loch");
        assert!(outline(&VectorPath::polyline(&[Point::ZERO, Point::new(5.0, 0.0)]), None, 1.0, 0.0, 0.0).is_none());
    }

    #[test]
    fn buckets_round_up_and_respect_the_atlas() {
        assert_eq!((bucket(1, 2048), bucket(8, 2048), bucket(9, 2048)), (8, 8, 16));
        assert_eq!((bucket(65, 2048), bucket(300, 2048)), (96, 384));
        assert_eq!(bucket(2040, 2048), 2048);
        assert_eq!(bucket(1010, 1024), 1024);
    }

    /// Zeichnet `path` in eine Canvas bei `origin` (pt) und meldet die Atlas-Einträge.
    fn draw(atlas: &mut GlyphAtlas, origin: Point, path: &VectorPath) -> (usize, Scene) {
        let mut scene = Scene::new();
        let mut c = CanvasCx {
            rect: Rect::new(origin.x, origin.y, 200.0, 100.0),
            time: 0.0,
            scene: &mut scene,
            scale: 2.0,
            clip: Clip::NONE,
            opacity: 1.0,
            want_frame: false,
            atlas,
            id: 0xC0FFEE,
            calls: 0,
            now: std::time::Instant::now(),
        };
        c.stroke_path(path, 1.5, Color::BLACK);
        c.fill_path(&VectorPath::circle(Point::new(50.0, 50.0), 10.0), Color::WHITE);
        let n = c.atlas.glyph_count();
        (n, scene)
    }

    #[test]
    fn caches_shapes_and_reuses_slots_while_animating() {
        let mut atlas = GlyphAtlas::new();
        let wave = |amp: f32| VectorPath::polyline(&[Point::new(0.0, 50.0), Point::new(50.0, 50.0 - amp)]);
        let (n0, scene) = draw(&mut atlas, Point::new(10.0, 10.0), &wave(20.0));
        assert_eq!((n0, scene.stats.glyphs), (2, 2));
        // Ganze Pixel verschoben (0,5 pt bei 2×): kein neues Raster, gleiche Einträge.
        let (n1, _) = draw(&mut atlas, Point::new(10.5, 11.0), &wave(20.0));
        assert_eq!(n1, n0);
        // Form ändert sich leicht (gleicher Eimer): Platz wird überschrieben, nicht neu belegt.
        let (n2, _) = draw(&mut atlas, Point::new(10.5, 11.0), &wave(21.0));
        assert_eq!(n2, n0);
        // Viertelpixel-Lage → neues Raster, aber im selben Platz.
        let (n3, _) = draw(&mut atlas, Point::new(10.625, 11.0), &wave(21.0));
        assert_eq!(n3, n0);
    }

    #[test]
    fn coarsens_when_the_frame_budget_is_spent_and_recovers() {
        use std::time::{Duration, Instant};
        const ID: u64 = 0xB0D6E7;
        // Rastert einen Kreis im Frame `now`; liefert den Verkleinerungsfaktor seines Platzes.
        fn circle_k(atlas: &mut GlyphAtlas, now: Instant) -> f32 {
            let mut scene = Scene::new();
            let mut c = CanvasCx {
                rect: Rect::new(0.0, 0.0, 100.0, 100.0),
                time: 0.0,
                scene: &mut scene,
                scale: 2.0,
                clip: Clip::NONE,
                opacity: 1.0,
                want_frame: false,
                atlas,
                id: ID,
                calls: 0,
                now,
            };
            c.fill_path(&VectorPath::circle(Point::new(50.0, 50.0), 40.0), Color::BLACK);
            assert_eq!(scene.stats.glyphs, 1, "gezeichnet wird in jedem Fall");
            SLOTS.with(|m| m.borrow().get(&hash_of(&(TAG_SLOT, ID, 0u32))).map(|s| s.k)).unwrap()
        }
        let mut atlas = GlyphAtlas::new();
        let t0 = Instant::now();
        // Bilder haben das Masken-Budget dieses Frames schon fast aufgebraucht.
        while reserve_atlas(t0, 100, 100, false) {}
        let k = circle_k(&mut atlas, t0);
        assert!(k > 1.0 && k <= MAX_COARSEN, "gröber gerastert statt Atlas sprengen: {k}");
        // Nächster Frame mit freiem Budget: dieselbe Form wieder in voller Auflösung.
        assert_eq!(circle_k(&mut atlas, t0 + Duration::from_millis(16)), 1.0);
    }
}
