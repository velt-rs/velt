//! Farbwähler: Fläche für Sättigung × Helligkeit, Farbton- und Alpha-Leiste, Eingabefeld für
//! jede CSS-Farbe (`#hex`, `rgb()`, `hsl()`, `oklch()`), OKLCH-Anzeige und Farbfelder.
//!
//! Die Helligkeits-Achse ist OKLab-gleichmäßig: Die GPU verläuft Farben in OKLab, und genau so
//! wird gerechnet – die Farbe unter dem Regler ist exakt die gewählte. Tastatur nach Klick oder
//! Tab: Fläche ←→ Sättigung, ↑↓ Helligkeit; Leisten ←→ (mit ⇧ in großen Schritten).
//!
//! ```ignore
//! let accent = use_state(|| Color::oklch(0.62, 0.19, 259.0));
//! color_picker(accent)          // Feld mit Popover
//! color_panel(accent)           // dieselbe Fläche direkt im Layout
//! ```

use velt_core::{Color, Point, Rect, Signal, Spring};

use super::{POP_IN, claim_keys, dismiss_layer, focus_ring, modal_anchored, owns_keys, surface};
use velt_ui::Placement;
use velt_ui::*;
use velt_ui::{Key, KeyEvent};
use velt_ui::{Theme, theme};
use velt_ui::{use_id, use_state};

const PANEL_W: f32 = 248.0;
const PAD: f32 = 12.0;
const AREA_W: f32 = PANEL_W - 2.0 * PAD;
const AREA_H: f32 = 150.0;
const BAR_H: f32 = 12.0;
const THUMB: f32 = 16.0;

/// Standard-Farbfelder: gleich helle OKLCH-Töne plus Neutrale.
fn default_swatches() -> Vec<Color> {
    let mut v: Vec<Color> = [25.0, 55.0, 85.0, 130.0, 160.0, 195.0, 240.0, 265.0, 300.0, 345.0]
        .iter()
        .map(|&h| Color::oklch(0.66, 0.19, h))
        .collect();
    v.extend([
        Color::WHITE,
        Color::oklch(0.87, 0.0, 0.0),
        Color::oklch(0.71, 0.0, 0.0),
        Color::oklch(0.55, 0.0, 0.0),
        Color::oklch(0.37, 0.0, 0.0),
        Color::oklch(0.21, 0.0, 0.0),
        Color::BLACK,
    ]);
    v
}

// ------------------------------------------------------------------ Farbmathe (rein)

fn to_lin(c: f32) -> f32 {
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

fn to_srgb(c: f32) -> f32 {
    let c = c.clamp(0.0, 1.0);
    if c <= 0.003_130_8 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 }
}

/// Reiner Farbton (HSV mit voller Sättigung und Helligkeit) als sRGB.
pub(crate) fn hue_rgb(h: f32) -> [f32; 3] {
    let h = h.rem_euclid(360.0) / 60.0;
    let x = 1.0 - (h % 2.0 - 1.0).abs();
    match h as u32 {
        0 => [1.0, x, 0.0],
        1 => [x, 1.0, 0.0],
        2 => [0.0, 1.0, x],
        3 => [0.0, x, 1.0],
        4 => [x, 0.0, 1.0],
        _ => [1.0, 0.0, x],
    }
}

/// Oberste Zeile der Fläche: von Weiß (s = 0) zum reinen Farbton (s = 1), sRGB.
fn top_rgb(h: f32, s: f32) -> [f32; 3] {
    hue_rgb(h).map(|c| 1.0 - s + s * c)
}

/// Farbton, Sättigung, Helligkeit (k: 1 = oben, 0 = schwarz; OKLab-gleichmäßig) → Farbe.
/// Linear-RGB = k³ · oberste Zeile – genau der OKLab-Verlauf, den die GPU zeichnet.
pub(crate) fn hsk_to_color(h: f32, s: f32, k: f32, alpha: f32) -> Color {
    let k3 = k.clamp(0.0, 1.0).powi(3);
    let [r, g, b] = top_rgb(h, s.clamp(0.0, 1.0)).map(|c| to_srgb(to_lin(c) * k3));
    Color::rgba(r, g, b, alpha.clamp(0.0, 1.0))
}

/// Umkehrung von [`hsk_to_color`]. Bei Grau/Schwarz bleiben Farbton bzw. Sättigung erhalten.
pub(crate) fn color_to_hsk(c: Color, prev_h: f32, prev_s: f32) -> (f32, f32, f32) {
    let lin = [c.r, c.g, c.b].map(|v| to_lin(v.clamp(0.0, 1.0)));
    let m = lin[0].max(lin[1]).max(lin[2]);
    if m <= 1e-7 {
        return (prev_h, prev_s, 0.0);
    }
    let k = m.cbrt();
    let top = lin.map(|v| to_srgb(v / m));
    let mn = top[0].min(top[1]).min(top[2]);
    let s = (1.0 - mn).clamp(0.0, 1.0);
    if s <= 1e-4 {
        return (prev_h, 0.0, k);
    }
    let hue = top.map(|v| ((v - mn) / s).clamp(0.0, 1.0));
    (rgb_hue(hue).unwrap_or(prev_h), s, k)
}

/// HSV-Farbton (0–360) eines sRGB-Tripels, `None` bei Grau.
fn rgb_hue([r, g, b]: [f32; 3]) -> Option<f32> {
    let (mx, mn) = (r.max(g).max(b), r.min(g).min(b));
    let d = mx - mn;
    if d <= 1e-6 {
        return None;
    }
    let h = if mx == r {
        60.0 * ((g - b) / d).rem_euclid(6.0)
    } else if mx == g {
        60.0 * ((b - r) / d + 2.0)
    } else {
        60.0 * ((r - g) / d + 4.0)
    };
    Some(h.rem_euclid(360.0))
}

/// `#rrggbb` bzw. `#rrggbbaa` (Kleinbuchstaben).
pub(crate) fn to_hex(c: Color) -> String {
    let [r, g, b, a] = c.to_rgba8();
    if a == 255 { format!("#{r:02x}{g:02x}{b:02x}") } else { format!("#{r:02x}{g:02x}{b:02x}{a:02x}") }
}

/// `oklch(62.3% 0.191 259.8)` (wie CSS Color 4).
pub(crate) fn to_oklch_css(c: Color) -> String {
    let [l, ch, h] = c.to_oklch();
    let alpha = if c.a < 0.999 { format!(" / {:.0}%", c.a * 100.0) } else { String::new() };
    format!("oklch({:.1}% {:.3} {:.1}{alpha})", l * 100.0, ch, if ch < 1e-4 { 0.0 } else { h })
}

// ------------------------------------------------------------------ Zeichnen

/// Deckt die Ecken außerhalb eines abgerundeten Rechtecks mit `bg` ab (Canvas clippt rechteckig).
fn mask_corners(c: &mut CanvasCx, w: f32, h: f32, r: f32, bg: Color) {
    let r = r.min(w * 0.5).min(h * 0.5);
    let outer = r * 1.5 + 1.0;
    for (center, start) in [
        (Point::new(r, r), 180.0),
        (Point::new(w - r, r), -90.0),
        (Point::new(w - r, h - r), 0.0),
        (Point::new(r, h - r), 90.0),
    ] {
        c.arc(center, outer, r, start, 90.0, false, bg);
    }
}

/// Schachbrett als Hintergrund für Transparenz.
/// `radius > 0`: Grundfläche gerundet, Eckzellen bleiben frei (kein Überstand über die Rundung).
fn checker(c: &mut CanvasCx, w: f32, h: f32, cell: f32, radius: f32, t: Theme) {
    let (a, b) = if t.dark {
        (Color::oklch(0.42, 0.0, 0.0), Color::oklch(0.32, 0.0, 0.0))
    } else {
        (Color::WHITE, Color::oklch(0.9, 0.0, 0.0))
    };
    c.fill(Rect::new(0.0, 0.0, w, h), radius, a);
    let (cols, rows) = ((w / cell).ceil() as i32, (h / cell).ceil() as i32);
    for y in 0..rows {
        for x in 0..cols {
            let corner = (x == 0 || x == cols - 1) && (y == 0 || y == rows - 1);
            if (x + y) % 2 == 1 && !(radius > 0.0 && corner) {
                let rx = x as f32 * cell;
                let ry = y as f32 * cell;
                c.fill(Rect::new(rx, ry, cell.min(w - rx), cell.min(h - ry)), 0.0, b);
            }
        }
    }
}

fn thumb(fill: Color, t: Theme) -> Element {
    div().square(THUMB).rounded_full().bg(fill.with_alpha(1.0)).border(2.5, Color::WHITE).shadows([
        Shadow::new(Color::rgba(0.0, 0.0, 0.0, 0.35), 0.0, 1.0, 3.0, 0.0),
        Shadow::new(t.foreground.fade(0.12), 0.0, 0.0, 0.0, 1.0),
    ])
}

// ------------------------------------------------------------------ Bausteine

/// Gemeinsamer Zustand eines Farbwählers.
#[derive(Clone, Copy)]
struct Picker {
    value: Signal<Color>,
    /// (Farbton, Sättigung, Helligkeit) – bleibt bei Grau/Schwarz erhalten.
    hsk: Signal<(f32, f32, f32)>,
    /// Farbe, zu der Text und hsk zuletzt passten (8 bit).
    synced: Signal<[u8; 4]>,
    text: Signal<String>,
    owner: u64,
}

impl Picker {
    #[track_caller]
    fn new(value: Signal<Color>) -> Self {
        let c0 = value.get();
        Picker {
            value,
            hsk: use_state(|| color_to_hsk(c0, 0.0, 0.0)),
            synced: use_state(|| c0.to_rgba8()),
            text: use_state(|| to_hex(c0)),
            owner: use_id(),
        }
    }

    /// Von außen geänderte Farbe übernehmen (Text und hsk nachziehen).
    fn sync(self) {
        let c = self.value.get();
        if c.to_rgba8() != self.synced.get() {
            let (h, s, _) = self.hsk.get();
            self.hsk.set(color_to_hsk(c, h, s));
            self.text.set(to_hex(c));
            self.synced.set(c.to_rgba8());
        }
    }

    fn set_hsk(self, h: f32, s: f32, k: f32) {
        let c = hsk_to_color(h, s, k, self.value.get().a);
        self.hsk.set((h, s, k));
        self.text.set(to_hex(c));
        self.synced.set(c.to_rgba8());
        self.value.set(c);
    }

    fn set_alpha(self, a: f32) {
        let c = self.value.get().with_alpha(a.clamp(0.0, 1.0));
        self.text.set(to_hex(c));
        self.synced.set(c.to_rgba8());
        self.value.set(c);
    }

    /// Ganze Farbe setzen (Feld, Farbfeld): hsk neu berechnen.
    fn set_color(self, c: Color) {
        let (h, s, _) = self.hsk.get();
        self.hsk.set(color_to_hsk(c, h, s));
        self.synced.set(c.to_rgba8());
        self.value.set(c);
    }
}

fn arrow_step(k: &KeyEvent, small: f32, big: f32) -> f32 {
    if k.modifiers.shift { big } else { small }
}

/// Sättigungs-/Helligkeitsfläche.
fn sv_area(p: Picker, t: Theme) -> Element {
    let (h, s, k) = p.hsk.get();
    let id = p.owner ^ 0x5356;
    let bg = t.popover;
    let border = t.foreground.fade(0.1);
    let pick = move |e: &EventCx| {
        claim_keys(id);
        let (h, _, _) = p.hsk.get();
        let x = (e.local.x / e.rect.w.max(1.0)).clamp(0.0, 1.0);
        let y = (e.local.y / e.rect.h.max(1.0)).clamp(0.0, 1.0);
        p.set_hsk(h, x, 1.0 - y);
    };
    let pick2 = pick;
    let field = canvas(move |c| {
        let (w, hh) = (c.width(), c.height());
        let n = 56;
        for i in 0..n {
            let x0 = (i as f32 / n as f32 * w).floor();
            let x1 = ((i + 1) as f32 / n as f32 * w).ceil() + 0.5;
            let sv = i as f32 / (n - 1) as f32;
            let [r, g, b] = top_rgb(h, sv);
            c.gradient(Rect::new(x0, 0.0, (x1 - x0).min(w - x0), hh), 0.0, 180.0, Color::rgb(r, g, b), Color::BLACK);
        }
        mask_corners(c, w, hh, 8.0, bg);
        c.stroke(Rect::new(0.0, 0.0, w, hh), 8.0, 1.0 / c.scale().max(1.0), border);
    })
    .size(AREA_W, AREA_H);
    let ring = t.ring.fade(0.45);
    stack()
        .size(AREA_W, AREA_H)
        .cursor(Cursor::Pointer)
        .name("ColorArea")
        .on_press(pick)
        .on_drag(pick2)
        .on_key(move |k| {
            if !owns_keys(id) {
                return false;
            }
            let (h, s, v) = p.hsk.get();
            let d = arrow_step(k, 0.01, 0.1);
            let (s2, v2) = match k.key {
                Key::Left => (s - d, v),
                Key::Right => (s + d, v),
                Key::Up => (s, v + d),
                Key::Down => (s, v - d),
                _ => return false,
            };
            p.set_hsk(h, s2.clamp(0.0, 1.0), v2.clamp(0.0, 1.0));
            true
        })
        .focusable()
        .focused(move |v| {
            claim_keys(id);
            v.ring(2.0, ring)
        })
        .squircle(8.0)
        .role(Role::Slider)
        .aria_range(s, 0.0, 1.0)
        .aria_label(crate::tr("kit.color_area"))
        .aria_value(format!(
            "{} {:.0} %, {} {:.0} %",
            crate::tr("kit.saturation"),
            s * 100.0,
            crate::tr("kit.brightness"),
            k * 100.0
        ))
        .child(field)
        .child(thumb(p.value.get(), t).absolute().left(s * AREA_W - THUMB * 0.5).top((1.0 - k) * AREA_H - THUMB * 0.5))
}

/// Waagerechte Leiste (Farbton oder Alpha) mit Daumen in Farbe `fill`.
#[allow(clippy::too_many_arguments)]
fn bar(
    fill: Color,
    id: u64,
    value: f32,
    label: String,
    aria: String,
    paint: impl Fn(&mut CanvasCx) + 'static,
    set: impl Fn(f32) + Clone + 'static,
    step: (f32, f32),
    t: Theme,
) -> Element {
    let ring = t.ring.fade(0.45);
    let set2 = set.clone();
    let set3 = set.clone();
    let x = value.clamp(0.0, 1.0) * AREA_W;
    stack()
        .size(AREA_W, BAR_H)
        .cursor(Cursor::Pointer)
        .on_press(move |e| {
            claim_keys(id);
            set((e.local.x / e.rect.w.max(1.0)).clamp(0.0, 1.0));
        })
        .on_drag(move |e| set2((e.local.x / e.rect.w.max(1.0)).clamp(0.0, 1.0)))
        .on_key(move |k| {
            if !owns_keys(id) {
                return false;
            }
            let d = arrow_step(k, step.0, step.1);
            let next = match k.key {
                Key::Left | Key::Down => value - d,
                Key::Right | Key::Up => value + d,
                Key::Home => 0.0,
                Key::End => 1.0,
                _ => return false,
            };
            set3(next.clamp(0.0, 1.0));
            true
        })
        .focusable()
        .focused(move |v| {
            claim_keys(id);
            v.ring(2.0, ring)
        })
        .rounded_full()
        .role(Role::Slider)
        .aria_range(value.clamp(0.0, 1.0), 0.0, 1.0)
        .aria_label(label)
        .aria_value(aria)
        .child(canvas(paint).size(AREA_W, BAR_H))
        .child(thumb(fill, t).absolute().left(x - THUMB * 0.5).top((BAR_H - THUMB) * 0.5))
}

fn hue_bar(p: Picker, t: Theme) -> Element {
    let (h, s, k) = p.hsk.get();
    let bg = t.popover;
    let paint = move |c: &mut CanvasCx| {
        let (w, hh) = (c.width(), c.height());
        let n = 36;
        for i in 0..n {
            let (a, b) = (i as f32 * 10.0, (i + 1) as f32 * 10.0);
            let x0 = (a / 360.0 * w).floor();
            let x1 = (b / 360.0 * w).ceil() + 0.5;
            let [r1, g1, b1] = hue_rgb(a);
            let [r2, g2, b2] = hue_rgb(b);
            c.gradient(
                Rect::new(x0, 0.0, (x1 - x0).min(w - x0), hh),
                0.0,
                90.0,
                Color::rgb(r1, g1, b1),
                Color::rgb(r2, g2, b2),
            );
        }
        mask_corners(c, w, hh, hh * 0.5, bg);
    };
    let set = move |x: f32| p.set_hsk(x * 360.0, s, k);
    // Daumen zeigt den reinen Farbton.
    bar(
        hsk_to_color(h, 1.0, 1.0, 1.0),
        p.owner ^ 0x4855,
        h / 360.0,
        crate::tr("kit.hue"),
        format!("{h:.0}°"),
        paint,
        set,
        (1.0 / 360.0, 15.0 / 360.0),
        t,
    )
}

fn alpha_bar(p: Picker, t: Theme) -> Element {
    let c0 = p.value.get();
    let bg = t.popover;
    let paint = move |c: &mut CanvasCx| {
        let (w, hh) = (c.width(), c.height());
        checker(c, w, hh, hh * 0.5, 0.0, t);
        c.gradient(Rect::new(0.0, 0.0, w, hh), 0.0, 90.0, c0.with_alpha(0.0), c0.with_alpha(1.0));
        mask_corners(c, w, hh, hh * 0.5, bg);
    };
    bar(
        c0,
        p.owner ^ 0x414c,
        c0.a,
        crate::tr("kit.alpha"),
        format!("{:.0} %", c0.a * 100.0),
        paint,
        move |x| p.set_alpha(x),
        (0.01, 0.1),
        t,
    )
}

/// Vorschau (bei Transparenz auf Schachbrett), gerundet ohne Masken – passt auf jeden Hintergrund.
fn preview(c0: Color, size: f32, t: Theme) -> Element {
    let border = t.foreground.fade(0.12);
    let r = (size * 0.22).clamp(3.0, 6.0);
    canvas(move |c| {
        let (w, h) = (c.width(), c.height());
        let rect = Rect::new(0.0, 0.0, w, h);
        if c0.a < 0.999 {
            checker(c, w, h, (size / 4.0).clamp(3.0, 6.0), r, t);
        }
        c.fill(rect, r, c0);
        c.stroke(rect, r, 1.0 / c.scale().max(1.0), border);
    })
    .square(size)
    .aria_hidden()
}

fn hex_field(p: Picker, t: Theme) -> Element {
    let bg = t.surface_input();
    let ring_col = t.ring;
    raw_input(p.text, "#000000".to_string())
        .h(30.0)
        .grow(1.0)
        .px(9.0)
        .squircle(t.radius_md().max(6.0))
        .bg(bg)
        .hairline(t.input)
        .font_size(12.5)
        .mono()
        .on_change(move |s| {
            if let Some(c) = parse_css_color(s) {
                p.set_color(c);
            }
        })
        .focused(move |v| v.border_color(ring_col).ring(2.5, ring_col.fade(0.32)))
        .aria_label(crate::tr("kit.color_value"))
}

/// Farbfelder: Klick setzt die Farbe, die aktuelle ist umrandet.
pub fn color_swatches(value: Signal<Color>, colors: &[Color]) -> Element {
    let t = theme();
    let cur = value.get().to_rgba8();
    let ring = t.ring;
    row().wrap().gap(6.0).name("ColorSwatches").children(colors.iter().map(|&c| {
        let on = c.to_rgba8() == cur;
        let el = stack()
            .square(18.0)
            .squircle(5.0)
            .bg(c)
            .hairline(t.foreground.fade(0.12))
            .when(on, |e| e.ring(2.0, ring))
            .transition(Spring::SNAPPY)
            .hover(|v| v.scale(1.1))
            .active(|v| v.scale(0.94))
            .tooltip(to_hex(c))
            .on_click(move |_| value.set(c))
            .role(Role::Button)
            .aria_label(to_hex(c))
            .aria_selected(on);
        focus_ring(el, t)
    }))
}

fn panel_body(p: Picker, swatches: &[Color], alpha: bool, t: Theme) -> Element {
    p.sync();
    let c = p.value.get();
    // Farbfelder setzen den Wert direkt; `sync` zieht Text und hsk im nächsten Aufbau nach.
    let sw = color_swatches(p.value, swatches);
    col()
        .w(PANEL_W)
        .p(PAD)
        .gap(12.0)
        .name("ColorPanel")
        .child(sv_area(p, t))
        .child(hue_bar(p, t))
        .child_if(alpha, || alpha_bar(p, t))
        .child(row().w_full().gap(8.0).items_center().child(preview(c, 30.0, t)).child(hex_field(p, t)))
        .child(text(to_oklch_css(c)).font_size(11.0).mono().color(t.muted_foreground).nowrap())
        .child_if(!swatches.is_empty(), || sw)
}

/// Farbfläche direkt im Layout (Karte mit Fläche, Leisten, Eingabefeld und Farbfeldern).
#[track_caller]
pub fn color_panel(value: Signal<Color>) -> Element {
    color_panel_with(value, &default_swatches(), true)
}

/// Wie [`color_panel`], mit eigenen Farbfeldern (leer = keine) und optional ohne Alpha.
#[track_caller]
pub fn color_panel_with(value: Signal<Color>, swatches: &[Color], alpha: bool) -> Element {
    let p = Picker::new(value);
    let t = theme();
    panel_body(p, swatches, alpha, t)
        .bg(t.popover)
        .color(t.popover_foreground)
        .squircle(t.radius_lg())
        .hairline(t.border)
        .shadows(t.shadow_xs())
}

/// Farbfeld mit Popover (shadcn-Stil): Vorschau + Hex-Wert, Klick öffnet den Farbwähler.
#[track_caller]
pub fn color_picker(value: Signal<Color>) -> Element {
    picker_with(value, false)
}

/// Kompakter Auslöser (26 pt, ohne Rahmen bis zum Überfahren) für Eigenschaftslisten.
#[track_caller]
pub(crate) fn color_picker_compact(value: Signal<Color>) -> Element {
    picker_with(value, true)
}

#[track_caller]
fn picker_with(value: Signal<Color>, compact: bool) -> Element {
    let open = use_state(|| false);
    let p = Picker::new(value);
    let t = theme();
    let c = value.get();
    let (hover, input_bg, border) = (t.accent, t.surface_input(), t.input);
    let base = row().gap(8.0).items_center().transition(Spring::SNAPPY).cursor(Cursor::Pointer);
    let base = if compact {
        base.h(26.0)
            .w_full()
            .px(5.0)
            .squircle(t.radius_sm().max(5.0))
            .bg(Color::TRANSPARENT)
            .border(HAIRLINE, Color::TRANSPARENT)
            .hover(move |v| v.bg(input_bg).border_color(border))
    } else {
        base.h(34.0)
            .w(176.0)
            .px(6.0)
            .squircle(t.radius_md().max(6.0))
            .bg(t.surface_control())
            .hairline(t.input)
            .shadows(t.shadow_2xs())
            .hover(move |v| v.bg(hover))
    };
    let trigger = base
        .name("ColorPicker")
        .on_click(move |_| open.toggle())
        .role(Role::ColorWell)
        .aria_label(crate::tr("kit.color"))
        .aria_value(to_hex(c))
        .aria_expanded(open.get())
        .child(preview(c, if compact { 16.0 } else { 22.0 }, t))
        .child(text(to_hex(c)).font_size(12.5).mono().color(t.foreground).nowrap().grow(1.0));
    let wrap = stack().items_start().when(compact, |w| w.w_full()).child(focus_ring(trigger, t));
    if !open.get() {
        return wrap;
    }
    let panel = surface(t)
        .p(0.0)
        .name("ColorPickerPopover")
        .enter(POP_IN)
        .on_key(move |k| {
            if k.key == Key::Escape {
                open.set(false);
                return true;
            }
            false
        })
        .child(panel_body(p, &default_swatches(), true, t));
    wrap.child(dismiss_layer(move |_| open.set(false), move |_| open.set(false))).child(modal_anchored(
        Placement::BottomStart,
        6.0,
        panel,
    ))
}

/// Eingabefeld für eine Farbe (jede CSS-Schreibweise) mit Vorschau davor.
#[track_caller]
pub fn color_input(value: Signal<Color>) -> Element {
    let p = Picker::new(value);
    let t = theme();
    p.sync();
    row()
        .h(34.0)
        .w(200.0)
        .gap(8.0)
        .items_center()
        .name("ColorInput")
        .child(preview(value.get(), 30.0, t))
        .child(hex_field(p, t).h(34.0))
}

/// Farbe als kleines Feld (z. B. in Tabellen oder Eigenschaftslisten).
pub fn color_swatch(c: Color, size: f32) -> Element {
    preview(c, size, theme())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: Color, b: Color) -> bool {
        let (x, y) = (a.to_rgba8(), b.to_rgba8());
        x.iter().zip(y.iter()).all(|(p, q)| (*p as i32 - *q as i32).abs() <= 1)
    }

    #[test]
    fn hue_circle_corners() {
        assert_eq!(hue_rgb(0.0), [1.0, 0.0, 0.0]);
        assert_eq!(hue_rgb(120.0), [0.0, 1.0, 0.0]);
        assert_eq!(hue_rgb(240.0), [0.0, 0.0, 1.0]);
        assert_eq!(hue_rgb(360.0), [1.0, 0.0, 0.0], "Umlauf");
        assert_eq!(rgb_hue([1.0, 1.0, 0.0]), Some(60.0));
        assert_eq!(rgb_hue([0.5, 0.5, 0.5]), None);
    }

    #[test]
    fn corners_of_the_area() {
        assert!(close(hsk_to_color(200.0, 0.0, 1.0, 1.0), Color::WHITE), "links oben weiß");
        assert!(close(hsk_to_color(0.0, 1.0, 1.0, 1.0), Color::hex(0xff0000)), "rechts oben reiner Farbton");
        assert!(close(hsk_to_color(90.0, 0.4, 0.0, 1.0), Color::BLACK), "unten schwarz");
    }

    #[test]
    fn roundtrip_through_hsk() {
        for c in [
            Color::hex(0x3b82f6),
            Color::hex(0xef4444),
            Color::hex(0x10b981),
            Color::hex(0x777777),
            Color::hex(0x0a0a0a),
            Color::oklch(0.7, 0.15, 300.0),
        ] {
            let (h, s, k) = color_to_hsk(c, 0.0, 0.0);
            assert!(close(hsk_to_color(h, s, k, 1.0), c), "{c:?} → ({h}, {s}, {k})");
        }
        // Grau und Schwarz behalten Farbton/Sättigung des Reglers.
        assert_eq!(color_to_hsk(Color::BLACK, 123.0, 0.4), (123.0, 0.4, 0.0));
        let (h, s, _) = color_to_hsk(Color::hex(0x808080), 77.0, 0.9);
        assert_eq!((h, s), (77.0, 0.0));
    }

    #[test]
    fn darkening_is_oklab_uniform() {
        // Halbe Helligkeit halbiert OKLab-L – genau wie der Verlauf auf der GPU.
        let top = hsk_to_color(30.0, 0.8, 1.0, 1.0).to_oklab();
        let mid = hsk_to_color(30.0, 0.8, 0.5, 1.0).to_oklab();
        assert!((mid[0] - top[0] * 0.5).abs() < 0.01, "{mid:?} vs {top:?}");
    }

    #[test]
    fn css_strings() {
        assert_eq!(to_hex(Color::hex(0x3b82f6)), "#3b82f6");
        assert_eq!(to_hex(Color::hexa(0x3b82f680)), "#3b82f680");
        assert!(to_oklch_css(Color::hex(0x3b82f6)).starts_with("oklch(62"));
        assert!(to_oklch_css(Color::WHITE.with_alpha(0.5)).ends_with("/ 50%)"));
    }
}
