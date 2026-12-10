//! Zusätzliche Vektor-Symbole im Lucide-Stil (24×24-Raster), direkt per Canvas gezeichnet.
//!
//! Ergänzen die eingebauten [`velt_ui::Icon`]s um alles, was das Kit braucht (Stern, Kalender,
//! Ordner, Datei, Papierkorb …). Farbe wird explizit übergeben (Canvas erbt keine Textfarbe).

use velt_core::{Color, Point, Rect};

use velt_ui::CanvasCx;
use velt_ui::{Element, canvas};
use velt_ui::{Icon, icon};

/// Kit-Symbol (ergänzt [`velt_ui::Icon`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Glyph {
    Star,
    Calendar,
    Folder,
    FolderOpen,
    File,
    CircleX,
    Trash,
    Inbox,
    Home,
    Pencil,
    User,
    Mail,
    ChevronsUpDown,
    Undo,
    Redo,
    ArrowUp,
    ArrowDown,
    ArrowUpDown,
    GripVertical,
    GripHorizontal,
    Clock,
    Upload,
    Download,
    PanelLeft,
    Filter,
    Columns,
    Bold,
    Italic,
    Underline,
    AlignLeft,
    AlignCenter,
    AlignRight,
}

/// Scharfes Kit-Symbol in `size` pt und Farbe `color`.
pub fn glyph(g: Glyph, size: f32, color: Color) -> Element {
    canvas(move |c| paint_glyph(c, g, color)).square(size).name("Glyph")
}

/// Symbol für Kit-Komponenten (Werkzeugleiste, Befehle, Sidebar …): eingebautes [`Icon`]
/// oder Kit-[`Glyph`]. Beide wandeln sich per `.into()`, die APIs nehmen `impl Into<Symbol>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Symbol {
    Icon(Icon),
    Glyph(Glyph),
}

impl From<Icon> for Symbol {
    fn from(i: Icon) -> Self {
        Symbol::Icon(i)
    }
}

impl From<Glyph> for Symbol {
    fn from(g: Glyph) -> Self {
        Symbol::Glyph(g)
    }
}

/// Symbol in `size` pt und Farbe `color`.
pub(crate) fn symbol(s: Symbol, size: f32, color: Color) -> Element {
    match s {
        Symbol::Icon(i) => icon(i).icon_size(size).color(color),
        Symbol::Glyph(g) => glyph(g, size, color),
    }
}

/// Stern für Bewertungen: `fill` 0…1 (halbe Sterne möglich), gefüllter / leerer Anteil in eigenen Farben.
pub fn star(size: f32, fill: f32, on: Color, off: Color) -> Element {
    let fill = fill.clamp(0.0, 1.0);
    canvas(move |c| {
        let s = c.width().min(c.height()) / 24.0;
        let pts = star_points(s);
        fill_polygon(c, &pts, 12.0 * s + (fill - 0.5) * 21.0 * s, on, off);
    })
    .square(size)
    .name("Star")
}

/// Fünfzackiger Stern im 24er-Raster, skaliert mit `s`.
fn star_points(s: f32) -> [Point; 10] {
    let (cx, cy, outer, inner) = (12.0, 12.6, 10.6, 4.55);
    std::array::from_fn(|k| {
        let a = (-90.0 + k as f32 * 36.0f32).to_radians();
        let r = if k % 2 == 0 { outer } else { inner };
        Point::new((cx + a.cos() * r) * s, (cy + a.sin() * r) * s)
    })
}

/// Polygon füllen (Even-Odd, Scanlines im Pixelraster). Links von `split_x` in `left`, rechts in `right`.
/// Die Zeilen überlappen leicht – mit deckenden Farben entstehen so keine Haarlinien-Säume.
fn fill_polygon(c: &mut CanvasCx, pts: &[Point], split_x: f32, left: Color, right: Color) {
    if pts.len() < 3 {
        return;
    }
    let scale = c.scale().max(1.0);
    let row = 1.0 / scale;
    let min_y = pts.iter().map(|p| p.y).fold(f32::INFINITY, f32::min);
    let max_y = pts.iter().map(|p| p.y).fold(f32::NEG_INFINITY, f32::max);
    // Zeilen am physischen Pixelraster ausrichten.
    let mut y = ((c.rect.y + min_y) * scale).floor() / scale - c.rect.y;
    let mut xs: Vec<f32> = Vec::with_capacity(8);
    while y < max_y {
        let yc = y + row * 0.5;
        xs.clear();
        for i in 0..pts.len() {
            let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
            if (a.y <= yc && b.y > yc) || (b.y <= yc && a.y > yc) {
                xs.push(a.x + (yc - a.y) / (b.y - a.y) * (b.x - a.x));
            }
        }
        xs.sort_by(|a, b| a.total_cmp(b));
        for pair in xs.as_chunks::<2>().0 {
            let (x0, x1) = (pair[0], pair[1]);
            let h = row * 1.6;
            if x0 < split_x {
                c.fill(Rect::new(x0, y, x1.min(split_x) - x0, h), 0.0, left);
            }
            if x1 > split_x {
                let sx = x0.max(split_x);
                c.fill(Rect::new(sx, y, x1 - sx, h), 0.0, right);
            }
        }
        y += row;
    }
}

fn paint_glyph(c: &mut CanvasCx, g: Glyph, color: Color) {
    let size = c.width().min(c.height());
    let s = size / 24.0;
    let ox = (c.width() - size) * 0.5;
    let oy = (c.height() - size) * 0.5;
    let sw = (1.75 * s).max(1.2 / c.scale().max(1.0));
    let p = |x: f32, y: f32| Point::new(ox + x * s, oy + y * s);
    let poly = |c: &mut CanvasCx, pts: &[(f32, f32)]| {
        let v: Vec<Point> = pts.iter().map(|&(x, y)| p(x, y)).collect();
        c.polyline(&v, sw, color);
    };
    let rect = |x: f32, y: f32, w: f32, h: f32| Rect::new(ox + x * s, oy + y * s, w * s, h * s);
    match g {
        Glyph::Star => {
            let mut pts = star_points(s).to_vec();
            for q in &mut pts {
                q.x += ox;
                q.y += oy;
            }
            pts.push(pts[0]);
            c.polyline(&pts, sw, color);
        }
        Glyph::Calendar => {
            c.stroke(rect(3.0, 4.5, 18.0, 17.0), 2.2 * s, sw, color);
            poly(c, &[(8.0, 2.5), (8.0, 6.5)]);
            poly(c, &[(16.0, 2.5), (16.0, 6.5)]);
            poly(c, &[(3.5, 10.0), (20.5, 10.0)]);
        }
        Glyph::Folder => {
            c.stroke(rect(2.5, 6.5, 19.0, 13.5), 2.0 * s, sw, color);
            poly(c, &[(3.0, 7.5), (3.0, 5.2), (4.4, 3.8), (8.6, 3.8), (10.6, 6.5)]);
        }
        Glyph::FolderOpen => {
            poly(
                c,
                &[
                    (5.0, 20.0),
                    (3.6, 19.2),
                    (2.8, 17.8),
                    (2.8, 5.2),
                    (4.2, 3.8),
                    (8.6, 3.8),
                    (10.6, 6.5),
                    (16.8, 6.5),
                    (18.4, 8.0),
                    (18.4, 10.2),
                ],
            );
            poly(
                c,
                &[
                    (5.0, 20.0),
                    (18.6, 20.0),
                    (20.0, 19.0),
                    (22.0, 11.8),
                    (21.0, 10.2),
                    (8.2, 10.2),
                    (6.8, 11.2),
                    (5.0, 20.0),
                ],
            );
        }
        Glyph::File => {
            poly(
                c,
                &[
                    (14.5, 2.5),
                    (6.4, 2.5),
                    (4.5, 4.4),
                    (4.5, 19.6),
                    (6.4, 21.5),
                    (17.6, 21.5),
                    (19.5, 19.6),
                    (19.5, 7.5),
                    (14.5, 2.5),
                ],
            );
            poly(c, &[(14.5, 2.8), (14.5, 7.5), (19.2, 7.5)]);
        }
        Glyph::CircleX => {
            let r = 9.0 * s;
            c.arc(p(12.0, 12.0), r + sw * 0.5, r - sw * 0.5, 0.0, 360.0, false, color);
            poly(c, &[(9.2, 9.2), (14.8, 14.8)]);
            poly(c, &[(14.8, 9.2), (9.2, 14.8)]);
        }
        Glyph::Trash => {
            poly(c, &[(3.5, 6.0), (20.5, 6.0)]);
            poly(c, &[(8.5, 6.0), (8.5, 4.2), (9.7, 3.0), (14.3, 3.0), (15.5, 4.2), (15.5, 6.0)]);
            poly(c, &[(5.5, 6.0), (6.4, 19.8), (7.8, 21.0), (16.2, 21.0), (17.6, 19.8), (18.5, 6.0)]);
            poly(c, &[(10.0, 10.5), (10.0, 16.5)]);
            poly(c, &[(14.0, 10.5), (14.0, 16.5)]);
        }
        Glyph::Inbox => {
            poly(c, &[(22.0, 12.0), (16.0, 12.0), (14.0, 15.0), (10.0, 15.0), (8.0, 12.0), (2.0, 12.0)]);
            poly(
                c,
                &[
                    (5.4, 5.1),
                    (2.0, 12.0),
                    (2.0, 18.0),
                    (4.0, 20.0),
                    (20.0, 20.0),
                    (22.0, 18.0),
                    (22.0, 12.0),
                    (18.6, 5.1),
                    (16.8, 4.0),
                    (7.2, 4.0),
                    (5.4, 5.1),
                ],
            );
        }
        Glyph::Home => {
            poly(
                c,
                &[
                    (3.0, 10.0),
                    (12.0, 3.0),
                    (21.0, 10.0),
                    (21.0, 19.5),
                    (19.5, 21.0),
                    (15.0, 21.0),
                    (15.0, 14.0),
                    (9.0, 14.0),
                    (9.0, 21.0),
                    (4.5, 21.0),
                    (3.0, 19.5),
                    (3.0, 10.0),
                ],
            );
        }
        Glyph::Pencil => {
            poly(c, &[(17.0, 3.0), (21.0, 7.0), (8.0, 20.0), (3.0, 21.0), (4.0, 16.0), (17.0, 3.0)]);
            poly(c, &[(15.0, 5.0), (19.0, 9.0)]);
        }
        Glyph::User => {
            let r = 4.2 * s;
            c.arc(p(12.0, 8.0), r + sw * 0.5, r - sw * 0.5, 0.0, 360.0, false, color);
            let r2 = 7.6 * s;
            c.arc(p(12.0, 21.0), r2 + sw * 0.5, r2 - sw * 0.5, 180.0, 180.0, true, color);
        }
        Glyph::Mail => {
            c.stroke(rect(2.5, 4.5, 19.0, 15.0), 2.2 * s, sw, color);
            poly(c, &[(3.0, 7.0), (12.0, 13.0), (21.0, 7.0)]);
        }
        Glyph::ChevronsUpDown => {
            poly(c, &[(7.5, 15.0), (12.0, 19.5), (16.5, 15.0)]);
            poly(c, &[(7.5, 9.0), (12.0, 4.5), (16.5, 9.0)]);
        }
        Glyph::Undo => {
            poly(c, &[(9.0, 14.0), (4.0, 9.0), (9.0, 4.0)]);
            // Bogen als Polylinie: Halbkreis um (14.5, 14.5), oben → rechts → unten.
            let mut pts = vec![p(4.0, 9.0)];
            pts.extend((0..=12).map(|i| {
                let a = (-90.0 + i as f32 * 15.0f32).to_radians();
                p(14.5 + a.cos() * 5.5, 14.5 + a.sin() * 5.5)
            }));
            pts.push(p(11.0, 20.0));
            c.polyline(&pts, sw, color);
        }
        Glyph::Redo => {
            poly(c, &[(15.0, 14.0), (20.0, 9.0), (15.0, 4.0)]);
            let mut pts = vec![p(20.0, 9.0)];
            pts.extend((0..=12).map(|i| {
                let a = (-90.0 - i as f32 * 15.0f32).to_radians();
                p(9.5 + a.cos() * 5.5, 14.5 + a.sin() * 5.5)
            }));
            pts.push(p(13.0, 20.0));
            c.polyline(&pts, sw, color);
        }
        Glyph::ArrowUp => {
            poly(c, &[(12.0, 19.0), (12.0, 5.0)]);
            poly(c, &[(5.0, 12.0), (12.0, 5.0), (19.0, 12.0)]);
        }
        Glyph::ArrowDown => {
            poly(c, &[(12.0, 5.0), (12.0, 19.0)]);
            poly(c, &[(19.0, 12.0), (12.0, 19.0), (5.0, 12.0)]);
        }
        Glyph::ArrowUpDown => {
            poly(c, &[(21.0, 16.0), (17.0, 20.0), (13.0, 16.0)]);
            poly(c, &[(17.0, 20.0), (17.0, 4.0)]);
            poly(c, &[(3.0, 8.0), (7.0, 4.0), (11.0, 8.0)]);
            poly(c, &[(7.0, 4.0), (7.0, 20.0)]);
        }
        Glyph::GripVertical | Glyph::GripHorizontal => {
            let r = 1.15 * s;
            for (a, b) in [(9.0, 5.0), (9.0, 12.0), (9.0, 19.0), (15.0, 5.0), (15.0, 12.0), (15.0, 19.0)] {
                let (x, y) = if g == Glyph::GripVertical { (a, b) } else { (b, a) };
                c.circle(p(x, y), r, color);
            }
        }
        Glyph::Clock => {
            let r = 9.5 * s;
            c.arc(p(12.0, 12.0), r + sw * 0.5, r - sw * 0.5, 0.0, 360.0, false, color);
            poly(c, &[(12.0, 6.5), (12.0, 12.0), (15.8, 14.0)]);
        }
        Glyph::Upload | Glyph::Download => {
            poly(c, &[(21.0, 15.0), (21.0, 19.0), (19.0, 21.0), (5.0, 21.0), (3.0, 19.0), (3.0, 15.0)]);
            if g == Glyph::Upload {
                poly(c, &[(17.0, 8.0), (12.0, 3.0), (7.0, 8.0)]);
            } else {
                poly(c, &[(7.0, 10.0), (12.0, 15.0), (17.0, 10.0)]);
            }
            poly(c, &[(12.0, 3.0), (12.0, 15.0)]);
        }
        Glyph::PanelLeft => {
            c.stroke(rect(3.0, 3.0, 18.0, 18.0), 2.2 * s, sw, color);
            poly(c, &[(9.0, 3.5), (9.0, 20.5)]);
        }
        Glyph::Filter => {
            poly(c, &[(22.0, 3.0), (2.0, 3.0), (10.0, 12.5), (10.0, 19.0), (14.0, 21.0), (14.0, 12.5), (22.0, 3.0)]);
        }
        Glyph::Columns => {
            c.stroke(rect(3.0, 3.0, 18.0, 18.0), 2.2 * s, sw, color);
            poly(c, &[(12.0, 3.5), (12.0, 20.5)]);
        }
        Glyph::Bold => {
            let mut pts = vec![p(7.0, 12.0), p(7.0, 4.0), p(13.5, 4.0)];
            pts.extend((0..=8).map(|i| {
                let a = (-90.0 + i as f32 * 22.5f32).to_radians();
                p(13.5 + a.cos() * 4.0, 8.0 + a.sin() * 4.0)
            }));
            pts.push(p(7.0, 12.0));
            pts.push(p(14.5, 12.0));
            pts.extend((0..=8).map(|i| {
                let a = (-90.0 + i as f32 * 22.5f32).to_radians();
                p(14.5 + a.cos() * 4.0, 16.0 + a.sin() * 4.0)
            }));
            pts.push(p(7.0, 20.0));
            pts.push(p(7.0, 12.0));
            c.polyline(&pts, sw * 1.15, color);
        }
        Glyph::Italic => {
            poly(c, &[(19.0, 4.0), (10.0, 4.0)]);
            poly(c, &[(14.0, 20.0), (5.0, 20.0)]);
            poly(c, &[(15.0, 4.0), (9.0, 20.0)]);
        }
        Glyph::Underline => {
            let mut pts = vec![p(6.0, 4.0), p(6.0, 10.0)];
            pts.extend((0..=12).map(|i| {
                let a = (180.0 - i as f32 * 15.0f32).to_radians();
                p(12.0 + a.cos() * 6.0, 10.0 + a.sin() * 6.0)
            }));
            pts.push(p(18.0, 4.0));
            c.polyline(&pts, sw, color);
            poly(c, &[(4.0, 20.5), (20.0, 20.5)]);
        }
        Glyph::AlignLeft | Glyph::AlignCenter | Glyph::AlignRight => {
            let rows: [(f32, f32); 3] = match g {
                Glyph::AlignLeft => [(3.0, 21.0), (3.0, 15.0), (3.0, 17.0)],
                Glyph::AlignCenter => [(3.0, 21.0), (7.0, 17.0), (5.0, 19.0)],
                _ => [(3.0, 21.0), (9.0, 21.0), (7.0, 21.0)],
            };
            for (k, (x0, x1)) in rows.into_iter().enumerate() {
                let y = 6.0 + k as f32 * 6.0;
                poly(c, &[(x0, y), (x1, y)]);
            }
        }
    }
}
