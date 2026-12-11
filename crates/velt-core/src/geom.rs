//! Geometrie in logischen Punkten (pt). Physische Pixel = pt × scale_factor.

use std::ops::{Add, AddAssign, Mul, Sub, SubAssign};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

impl Point {
    pub const ZERO: Point = Point { x: 0.0, y: 0.0 };

    #[inline]
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    #[inline]
    pub fn length(self) -> f32 {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    #[inline]
    pub fn lerp(self, other: Point, t: f32) -> Point {
        Point::new(self.x + (other.x - self.x) * t, self.y + (other.y - self.y) * t)
    }
}

impl Add for Point {
    type Output = Point;
    #[inline]
    fn add(self, o: Point) -> Point {
        Point::new(self.x + o.x, self.y + o.y)
    }
}
impl Sub for Point {
    type Output = Point;
    #[inline]
    fn sub(self, o: Point) -> Point {
        Point::new(self.x - o.x, self.y - o.y)
    }
}
impl AddAssign for Point {
    #[inline]
    fn add_assign(&mut self, o: Point) {
        self.x += o.x;
        self.y += o.y;
    }
}
impl SubAssign for Point {
    #[inline]
    fn sub_assign(&mut self, o: Point) {
        self.x -= o.x;
        self.y -= o.y;
    }
}
impl Mul<f32> for Point {
    type Output = Point;
    #[inline]
    fn mul(self, s: f32) -> Point {
        Point::new(self.x * s, self.y * s)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Size {
    pub w: f32,
    pub h: f32,
}

impl Size {
    pub const ZERO: Size = Size { w: 0.0, h: 0.0 };

    #[inline]
    pub const fn new(w: f32, h: f32) -> Self {
        Self { w, h }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const ZERO: Rect = Rect { x: 0.0, y: 0.0, w: 0.0, h: 0.0 };
    /// „Unendliche“ Fläche – Standard-Clip ohne Beschneidung.
    pub const EVERYTHING: Rect = Rect { x: -1.0e7, y: -1.0e7, w: 2.0e7, h: 2.0e7 };

    #[inline]
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    #[inline]
    pub fn from_origin_size(o: Point, s: Size) -> Self {
        Self::new(o.x, o.y, s.w, s.h)
    }

    #[inline]
    pub fn origin(&self) -> Point {
        Point::new(self.x, self.y)
    }

    #[inline]
    pub fn size(&self) -> Size {
        Size::new(self.w, self.h)
    }

    #[inline]
    pub fn right(&self) -> f32 {
        self.x + self.w
    }

    #[inline]
    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }

    #[inline]
    pub fn center(&self) -> Point {
        Point::new(self.x + self.w * 0.5, self.y + self.h * 0.5)
    }

    #[inline]
    pub fn contains(&self, p: Point) -> bool {
        p.x >= self.x && p.y >= self.y && p.x < self.right() && p.y < self.bottom()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.w <= 0.0 || self.h <= 0.0
    }

    #[inline]
    pub fn inset(&self, e: Edges) -> Rect {
        Rect::new(
            self.x + e.left,
            self.y + e.top,
            (self.w - e.left - e.right).max(0.0),
            (self.h - e.top - e.bottom).max(0.0),
        )
    }

    #[inline]
    pub fn outset(&self, d: f32) -> Rect {
        Rect::new(self.x - d, self.y - d, self.w + 2.0 * d, self.h + 2.0 * d)
    }

    #[inline]
    pub fn translate(&self, d: Point) -> Rect {
        Rect::new(self.x + d.x, self.y + d.y, self.w, self.h)
    }

    pub fn intersect(&self, o: &Rect) -> Rect {
        let x0 = self.x.max(o.x);
        let y0 = self.y.max(o.y);
        let x1 = self.right().min(o.right());
        let y1 = self.bottom().min(o.bottom());
        Rect::new(x0, y0, (x1 - x0).max(0.0), (y1 - y0).max(0.0))
    }

    pub fn union(&self, o: &Rect) -> Rect {
        let x0 = self.x.min(o.x);
        let y0 = self.y.min(o.y);
        let x1 = self.right().max(o.right());
        let y1 = self.bottom().max(o.bottom());
        Rect::new(x0, y0, x1 - x0, y1 - y0)
    }

    #[inline]
    pub fn scale(&self, s: f32) -> Rect {
        Rect::new(self.x * s, self.y * s, self.w * s, self.h * s)
    }

    /// Rundet auf ganze (physische) Pixel – scharfe Kanten & Haarlinien. Was breiter bzw. höher
    /// als 0 ist, bleibt mindestens ein Pixel groß: Eine 0,5-pt-Linie bei 100 % Skalierung auf
    /// einer halben Pixelposition fiele sonst auf 0 Pixel und verschwände.
    #[inline]
    pub fn snap(&self) -> Rect {
        let (x0, x1) = snap_span(self.x, self.w);
        let (y0, y1) = snap_span(self.y, self.h);
        Rect::new(x0, y0, x1 - x0, y1 - y0)
    }

    pub fn lerp(&self, o: &Rect, t: f32) -> Rect {
        Rect::new(
            self.x + (o.x - self.x) * t,
            self.y + (o.y - self.y) * t,
            self.w + (o.w - self.w) * t,
            self.h + (o.h - self.h) * t,
        )
    }
}

/// Innenabstände (Padding) oder Ränder.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Edges {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

impl Edges {
    pub const ZERO: Edges = Edges { top: 0.0, right: 0.0, bottom: 0.0, left: 0.0 };

    #[inline]
    pub const fn all(v: f32) -> Self {
        Self { top: v, right: v, bottom: v, left: v }
    }

    #[inline]
    pub const fn xy(x: f32, y: f32) -> Self {
        Self { top: y, right: x, bottom: y, left: x }
    }

    #[inline]
    pub const fn new(top: f32, right: f32, bottom: f32, left: f32) -> Self {
        Self { top, right, bottom, left }
    }

    #[inline]
    pub fn horizontal(&self) -> f32 {
        self.left + self.right
    }

    #[inline]
    pub fn vertical(&self) -> f32 {
        self.top + self.bottom
    }
}

impl From<f32> for Edges {
    fn from(v: f32) -> Self {
        Edges::all(v)
    }
}

/// Eckenradien: oben-links, oben-rechts, unten-rechts, unten-links.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Corners {
    pub tl: f32,
    pub tr: f32,
    pub br: f32,
    pub bl: f32,
}

impl Corners {
    pub const ZERO: Corners = Corners { tl: 0.0, tr: 0.0, br: 0.0, bl: 0.0 };

    #[inline]
    pub const fn all(v: f32) -> Self {
        Self { tl: v, tr: v, br: v, bl: v }
    }

    #[inline]
    pub const fn new(tl: f32, tr: f32, br: f32, bl: f32) -> Self {
        Self { tl, tr, br, bl }
    }

    #[inline]
    pub fn max(&self) -> f32 {
        self.tl.max(self.tr).max(self.br).max(self.bl)
    }

    #[inline]
    pub fn scale(&self, s: f32) -> Corners {
        Corners::new(self.tl * s, self.tr * s, self.br * s, self.bl * s)
    }

    /// Begrenzt alle Radien auf die halbe kürzere Seite.
    #[inline]
    pub fn clamp_to(&self, w: f32, h: f32) -> Corners {
        let m = (w.min(h) * 0.5).max(0.0);
        Corners::new(self.tl.min(m), self.tr.min(m), self.br.min(m), self.bl.min(m))
    }

    #[inline]
    pub fn to_array(&self) -> [f32; 4] {
        [self.tl, self.tr, self.br, self.bl]
    }
}

impl From<f32> for Corners {
    fn from(v: f32) -> Self {
        Corners::all(v)
    }
}

/// 2D-Transformation aus Skalierung + Verschiebung (achsenparallel → SDFs bleiben exakt).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform {
    pub scale: f32,
    pub tx: f32,
    pub ty: f32,
}

impl Default for Transform {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl Transform {
    pub const IDENTITY: Transform = Transform { scale: 1.0, tx: 0.0, ty: 0.0 };

    #[inline]
    pub fn translate(d: Point) -> Self {
        Transform { scale: 1.0, tx: d.x, ty: d.y }
    }

    /// Skalierung um einen Mittelpunkt.
    #[inline]
    pub fn scale_about(c: Point, s: f32) -> Self {
        Transform { scale: s, tx: c.x * (1.0 - s), ty: c.y * (1.0 - s) }
    }

    /// Erst `self`, dann `outer` anwenden.
    #[inline]
    pub fn then(&self, outer: &Transform) -> Transform {
        Transform {
            scale: self.scale * outer.scale,
            tx: self.tx * outer.scale + outer.tx,
            ty: self.ty * outer.scale + outer.ty,
        }
    }

    #[inline]
    pub fn apply(&self, p: Point) -> Point {
        Point::new(p.x * self.scale + self.tx, p.y * self.scale + self.ty)
    }

    #[inline]
    pub fn apply_rect(&self, r: &Rect) -> Rect {
        Rect::new(r.x * self.scale + self.tx, r.y * self.scale + self.ty, r.w * self.scale, r.h * self.scale)
    }

    #[inline]
    pub fn invert(&self, p: Point) -> Point {
        let s = if self.scale.abs() < 1e-6 { 1e-6 } else { self.scale };
        Point::new((p.x - self.tx) / s, (p.y - self.ty) / s)
    }

    #[inline]
    pub fn is_identity(&self) -> bool {
        *self == Self::IDENTITY
    }
}

/// Eine Achse auf ganze Pixel runden, mindestens ein Pixel für Spannen > 0 (das Pixel, in dem die
/// Mitte liegt).
#[inline]
fn snap_span(a: f32, len: f32) -> (f32, f32) {
    let (a0, a1) = (a.round(), (a + len).round());
    if len > 0.0 && a1 <= a0 {
        let p = (a + len * 0.5).floor();
        return (p, p + 1.0);
    }
    (a0, a1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snap_keeps_thin_lines_visible() {
        // 0,5-pt-Trenner bei Skalierung 1: auf ganzer und auf halber Pixelposition je 1 px hoch.
        assert_eq!(Rect::new(0.0, 254.0, 100.0, 0.5).snap(), Rect::new(0.0, 254.0, 100.0, 1.0));
        assert_eq!(Rect::new(0.0, 526.5, 100.0, 0.5).snap(), Rect::new(0.0, 526.0, 100.0, 1.0));
        assert_eq!(Rect::new(10.4, 0.0, 0.2, 5.0).snap(), Rect::new(10.0, 0.0, 1.0, 5.0));
        // Normale Kanten: wie bisher gerundet; leer bleibt leer.
        assert_eq!(Rect::new(0.4, 0.6, 10.2, 9.8).snap(), Rect::new(0.0, 1.0, 11.0, 9.0));
        assert_eq!(Rect::new(3.5, 3.5, 0.0, 0.0).snap().w, 0.0);
    }
}
