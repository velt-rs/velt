//! Die Szene: eine flache Liste von GPU-Instanzen in Zeichenreihenfolge.
//!
//! Alles – Flächen, Rahmen, Verläufe, Schatten, Glyphen, Glas – ist dieselbe
//! 160-Byte-Instanz. Ein einziger instanzierter Draw-Call zeichnet die ganze UI
//! (Glas-Flächen teilen den Pass, weil darunter erst geblurt werden muss).
//! Koordinaten hier sind PHYSISCHE Pixel.

use bytemuck::{Pod, Zeroable};
use velt_core::{Color, Corners, Point, Rect};

pub const KIND_QUAD: u32 = 0;
pub const KIND_SHADOW: u32 = 1;
pub const KIND_GLYPH: u32 = 2;
pub const KIND_COLOR_GLYPH: u32 = 3;
pub const KIND_BACKDROP: u32 = 4;
pub const KIND_LINE: u32 = 5;
pub const KIND_AREA: u32 = 6;
pub const KIND_ARC: u32 = 7;

pub const FLAG_GRADIENT: u32 = 1;
/// Schatten unter halbtransparenter Fläche: dort ausstanzen.
pub const FLAG_CUTOUT: u32 = 2;
/// Schatten unter deckender Fläche: Inneres überspringen (spart die Gauß-Integration).
pub const FLAG_OCCLUDED: u32 = 4;
/// Instanz ist beschnitten (sonst entfällt die Clip-Berechnung pro Pixel).
pub const FLAG_CLIP: u32 = 8;

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Instance {
    /// Zu rasternde Fläche (x, y, w, h).
    pub bounds: [f32; 4],
    /// SDF-Form (x, y, w, h) – bei Glyphen: UV-Rechteck im Atlas.
    pub shape: [f32; 4],
    /// Radien oben-links, oben-rechts, unten-rechts, unten-links.
    pub radii: [f32; 4],
    /// Füllfarbe (sRGB, gerades Alpha) bzw. Verlaufsstart (OKLab, vormultipliziert).
    pub color: [f32; 4],
    /// Verlaufsende (OKLab, vormultipliziert).
    pub color2: [f32; 4],
    /// Rahmenfarbe.
    pub border: [f32; 4],
    /// Verlaufslinie: Start (x, y), Ende (x, y) – bei Schatten: Original-Rechteck.
    pub grad: [f32; 4],
    /// Clip-Rechteck.
    pub clip: [f32; 4],
    /// x: Rahmenbreite, y: Squircle-Glättung, z: Schatten-Sigma / Sättigung, w: Clip-Radius.
    pub params: [f32; 4],
    /// x: Art, y: Flags.
    pub kind: [u32; 4],
}

/// Beschneidung (z. B. ScrollView, Karte mit runden Ecken).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clip {
    pub rect: Rect,
    pub radius: f32,
}

impl Clip {
    pub const NONE: Clip = Clip { rect: Rect::EVERYTHING, radius: 0.0 };

    #[inline]
    fn pack(&self) -> ([f32; 4], f32) {
        ([self.rect.x, self.rect.y, self.rect.w, self.rect.h], self.radius)
    }

    #[inline]
    fn flag(&self) -> u32 {
        if self.rect == Rect::EVERYTHING { 0 } else { FLAG_CLIP }
    }

    pub fn intersect(&self, other: &Clip) -> Clip {
        Clip { rect: self.rect.intersect(&other.rect), radius: self.radius.max(other.radius) }
    }
}

impl Default for Clip {
    fn default() -> Self {
        Clip::NONE
    }
}

/// Füllung einer Fläche.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fill {
    Solid(Color),
    /// Linearer Verlauf zwischen zwei Punkten (physische Pixel), in OKLab gemischt.
    Linear {
        from: Point,
        to: Point,
        start: Color,
        end: Color,
    },
}

impl From<Color> for Fill {
    fn from(c: Color) -> Self {
        Fill::Solid(c)
    }
}

/// Squircle: Radius & Exponent so wählen, dass es wie Apples „continuous corners“ wirkt.
/// Bei Pillen (Radius = halbe Höhe) läuft die Glättung sanft gegen einen echten Kreis.
fn squircle_params(rect: &Rect, radii: Corners, smoothing: f32) -> (Corners, f32) {
    let half = (rect.w.min(rect.h) * 0.5).max(0.0);
    let r = radii.max();
    if smoothing <= 0.0 || r <= 0.0 || half <= 0.0 {
        return (radii.clamp_to(rect.w, rect.h), 0.0);
    }
    let s_max = ((half / r - 1.0) / 0.6).max(0.0);
    let s = smoothing.min(s_max).clamp(0.0, 1.0);
    let k = 1.0 + 0.6 * s;
    (radii.scale(k).clamp_to(rect.w, rect.h), s)
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SceneStats {
    pub quads: u32,
    pub shadows: u32,
    pub glyphs: u32,
    pub backdrops: u32,
}

#[derive(Default)]
pub struct Scene {
    pub instances: Vec<Instance>,
    /// Indizes der Glas-Instanzen (davor wird geblurt).
    pub backdrops: Vec<u32>,
    pub clear_color: Color,
    pub stats: SceneStats,
    /// Neu bei jedem `reset`, über alle Szenen des Prozesses eindeutig (mehrere Fenster teilen
    /// sich einen Renderer) – der Renderer lädt nur geänderte Szenen hoch.
    pub version: u64,
}

/// Quelle für [`Scene::version`]: eindeutig über alle Szenen, damit zwei Fenster nie denselben
/// Stand melden.
static NEXT_VERSION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

impl Scene {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn reset(&mut self, clear: Color) {
        self.instances.clear();
        self.backdrops.clear();
        self.clear_color = clear;
        self.stats = SceneStats::default();
        self.version = NEXT_VERSION.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.instances.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.instances.is_empty()
    }

    /// Fläche mit optionalem Verlauf, Rahmen und Squircle-Ecken.
    #[allow(clippy::too_many_arguments)]
    pub fn quad(
        &mut self,
        rect: Rect,
        radii: Corners,
        smoothing: f32,
        fill: Fill,
        border_width: f32,
        border: Color,
        clip: Clip,
    ) {
        if rect.is_empty() {
            return;
        }
        let (radii, s) = squircle_params(&rect, radii, smoothing);
        let (clip_r, clip_rad) = clip.pack();
        let (color, color2, grad, flags) = match fill {
            Fill::Solid(c) => (c.to_array(), [0.0; 4], [0.0; 4], 0),
            Fill::Linear { from, to, start, end } => {
                (start.to_premul_oklab(), end.to_premul_oklab(), [from.x, from.y, to.x, to.y], FLAG_GRADIENT)
            }
        };
        let transparent_fill = matches!(fill, Fill::Solid(c) if c.a <= 0.0);
        if transparent_fill && (border_width <= 0.0 || border.a <= 0.0) {
            return;
        }
        self.stats.quads += 1;
        self.instances.push(Instance {
            bounds: [rect.x, rect.y, rect.w, rect.h],
            shape: [rect.x, rect.y, rect.w, rect.h],
            radii: radii.to_array(),
            color,
            color2,
            border: border.to_array(),
            grad,
            clip: clip_r,
            params: [border_width, s, 0.0, clip_rad],
            kind: [KIND_QUAD, flags | clip.flag(), 0, 0],
        });
    }

    /// Bereits gerenderte Instanzen (z. B. ein unveränderter UI-Teilbaum) wieder anhängen.
    /// `backdrops` sind Indizes relativ zum Anfang von `instances`.
    pub fn replay(&mut self, instances: &[Instance], backdrops: &[u32], stats: SceneStats) {
        if instances.is_empty() {
            return;
        }
        let base = self.instances.len() as u32;
        self.instances.extend_from_slice(instances);
        self.backdrops.extend(backdrops.iter().map(|&b| b + base));
        self.stats.quads += stats.quads;
        self.stats.shadows += stats.shadows;
        self.stats.glyphs += stats.glyphs;
        self.stats.backdrops += stats.backdrops;
    }

    /// Einfarbige Fläche – Kurzform.
    pub fn rect(&mut self, rect: Rect, radius: f32, color: Color, clip: Clip) {
        self.quad(rect, Corners::all(radius), 0.0, Fill::Solid(color), 0.0, Color::TRANSPARENT, clip);
    }

    /// Analytischer Gauß-Schatten einer abgerundeten Box (O(1), kein Blur-Pass).
    /// `sigma` = Standardabweichung in px (CSS-Blur ≈ 2·sigma).
    /// `occluder`: die Fläche, die den Schatten wirft. Deckend → ihr Inneres wird
    /// übersprungen; halbtransparent (`translucent`) → dort wird ausgestanzt.
    #[allow(clippy::too_many_arguments)]
    pub fn shadow(
        &mut self,
        shape: Rect,
        radii: Corners,
        sigma: f32,
        color: Color,
        occluder: Option<Rect>,
        translucent: bool,
        clip: Clip,
    ) {
        if color.a <= 0.0 || shape.is_empty() {
            return;
        }
        let pad = sigma * 3.0 + 1.0;
        let bounds = shape.outset(pad);
        let (clip_r, clip_rad) = clip.pack();
        let radii = radii.clamp_to(shape.w, shape.h);
        let (grad, flags) = match occluder {
            Some(c) => ([c.x, c.y, c.w, c.h], if translucent { FLAG_CUTOUT } else { FLAG_OCCLUDED }),
            None => ([0.0; 4], 0),
        };
        self.stats.shadows += 1;
        self.instances.push(Instance {
            bounds: [bounds.x, bounds.y, bounds.w, bounds.h],
            shape: [shape.x, shape.y, shape.w, shape.h],
            radii: radii.to_array(),
            color: color.to_array(),
            color2: [0.0; 4],
            border: [0.0; 4],
            grad,
            clip: clip_r,
            params: [0.0, 0.0, sigma, clip_rad],
            kind: [KIND_SHADOW, flags | clip.flag(), 0, 0],
        });
    }

    /// Glyphe aus dem Atlas. `uv` normiert (x, y, w, h).
    pub fn glyph(&mut self, rect: Rect, uv: [f32; 4], color: Color, colored: bool, clip: Clip) {
        let (clip_r, clip_rad) = clip.pack();
        self.stats.glyphs += 1;
        self.instances.push(Instance {
            bounds: [rect.x, rect.y, rect.w, rect.h],
            shape: uv,
            radii: [0.0; 4],
            color: color.to_array(),
            color2: [0.0; 4],
            border: [0.0; 4],
            grad: [0.0; 4],
            clip: clip_r,
            params: [0.0, 0.0, 0.0, clip_rad],
            kind: [if colored { KIND_COLOR_GLYPH } else { KIND_GLYPH }, clip.flag(), 0, 0],
        });
    }

    /// Milchglas: zeigt den geblurten Hintergrund, eingefärbt mit `tint`.
    #[allow(clippy::too_many_arguments)]
    pub fn backdrop(
        &mut self,
        rect: Rect,
        radii: Corners,
        smoothing: f32,
        tint: Color,
        saturation: f32,
        opacity: f32,
        clip: Clip,
    ) {
        if rect.is_empty() {
            return;
        }
        let (radii, s) = squircle_params(&rect, radii, smoothing);
        let (clip_r, clip_rad) = clip.pack();
        self.stats.backdrops += 1;
        self.backdrops.push(self.instances.len() as u32);
        self.instances.push(Instance {
            bounds: [rect.x, rect.y, rect.w, rect.h],
            shape: [rect.x, rect.y, rect.w, rect.h],
            radii: radii.to_array(),
            color: tint.to_array(),
            color2: [0.0; 4],
            border: [0.0; 4],
            grad: [0.0; 4],
            clip: clip_r,
            params: [opacity, s, saturation, clip_rad],
            kind: [KIND_BACKDROP, clip.flag(), 0, 0],
        });
    }

    /// Anti-aliased Kapsel-Linie von `a` nach `b` in Breite `width` px.
    pub fn line(&mut self, a: Point, b: Point, width: f32, color: Color, clip: Clip) {
        if color.a <= 0.001 || width <= 0.0 {
            return;
        }
        let half_w = width * 0.5;
        let pad = half_w + 1.5;
        let x0 = a.x.min(b.x) - pad;
        let y0 = a.y.min(b.y) - pad;
        let x1 = a.x.max(b.x) + pad;
        let y1 = a.y.max(b.y) + pad;
        let (clip_r, clip_rad) = clip.pack();
        self.instances.push(Instance {
            bounds: [x0, y0, (x1 - x0).max(1.0), (y1 - y0).max(1.0)],
            shape: [a.x, a.y, b.x, b.y],
            radii: [0.0; 4],
            color: color.to_array(),
            color2: [0.0; 4],
            border: [0.0; 4],
            grad: [0.0; 4],
            clip: clip_r,
            params: [half_w, 0.0, 0.0, clip_rad],
            kind: [KIND_LINE, clip.flag(), 0, 0],
        });
    }

    /// Gefüllter Flächen-Streifen unter der Kante `a..b` bis `bottom_y` mit vertikalem Verlauf.
    #[allow(clippy::too_many_arguments)]
    pub fn area_strip(
        &mut self,
        mut a: Point,
        mut b: Point,
        top_y: f32,
        bottom_y: f32,
        top_color: Color,
        bottom_color: Color,
        clip: Clip,
    ) {
        if b.x < a.x {
            std::mem::swap(&mut a, &mut b);
        }
        let dx = b.x - a.x;
        let min_y = a.y.min(b.y) - 1.5;
        if dx < 0.01 || bottom_y <= min_y {
            return;
        }
        let (clip_r, clip_rad) = clip.pack();
        self.instances.push(Instance {
            bounds: [a.x, min_y, dx, (bottom_y - min_y + 1.5).max(1.0)],
            shape: [a.x, a.y, b.x, b.y],
            radii: [0.0; 4],
            color: top_color.to_array(),
            color2: bottom_color.to_array(),
            border: [0.0; 4],
            grad: [top_y, bottom_y, 0.0, 0.0],
            clip: clip_r,
            params: [0.0, 0.0, 0.0, clip_rad],
            kind: [KIND_AREA, clip.flag(), 0, 0],
        });
    }

    /// Anti-aliased Ringsegment / Donut-Stück / Gauge-Bogen (Winkel im Bogenmaß, 0 = 3 Uhr).
    #[allow(clippy::too_many_arguments)]
    pub fn arc(
        &mut self,
        center: Point,
        outer_r: f32,
        inner_r: f32,
        mut start_rad: f32,
        mut sweep_rad: f32,
        round_cap: bool,
        color: Color,
        clip: Clip,
    ) {
        if color.a <= 0.001 || outer_r <= 0.0 || sweep_rad.abs() <= 1e-4 {
            return;
        }
        if sweep_rad < 0.0 {
            start_rad += sweep_rad;
            sweep_rad = -sweep_rad;
        }
        let tau = std::f32::consts::TAU;
        sweep_rad = sweep_rad.min(tau);
        start_rad = start_rad.rem_euclid(tau);
        let pad = outer_r + 1.5;
        let (clip_r, clip_rad) = clip.pack();
        self.instances.push(Instance {
            bounds: [center.x - pad, center.y - pad, pad * 2.0, pad * 2.0],
            shape: [center.x, center.y, outer_r, inner_r.clamp(0.0, outer_r)],
            radii: [0.0; 4],
            color: color.to_array(),
            color2: [0.0; 4],
            border: [0.0; 4],
            grad: [start_rad, sweep_rad, if round_cap { 1.0 } else { 0.0 }, 0.0],
            clip: clip_r,
            params: [0.0, 0.0, 0.0, clip_rad],
            kind: [KIND_ARC, clip.flag(), 0, 0],
        });
    }
}
