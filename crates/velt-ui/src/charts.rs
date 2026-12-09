//! GPU-native Kurven, Charts & Diagramme (shadcn/Recharts-Stil, 1-Zeiler-API).
//!
//! - Monotone Fritsch-Carlson-Splines (keine hässlichen Überschwinger bei Plateaus)
//! - Echtes GPU-Area-Fill über `KIND_AREA` & anti-aliased Linien über `KIND_LINE`
//! - Anti-aliased Donut- & Ring-Gauges über `KIND_ARC`
//! - Interaktives Hover-Scrubbing mit Fadenkreuz & Wert-Anzeige

use velt_core::{Color, Point, Rect, Signal};

use crate::element::*;
use crate::style::*;
use crate::theme::theme;
use crate::widgets::{badge_outline, caption};

/// Abtastung einer monotonen kubischen Hermite-Spline (Fritsch-Carlson).
/// Garantiert, dass Zwischenpunkte niemals über `max(y)` oder unter `min(y)` überschießen.
pub fn smooth_points(pts: &[Point], subdivisions: usize) -> Vec<Point> {
    if pts.len() < 2 {
        return pts.to_vec();
    }
    if pts.len() == 2 || subdivisions <= 1 {
        return pts.to_vec();
    }
    let n = pts.len();
    let mut dx = vec![0.0f32; n - 1];
    let mut sec = vec![0.0f32; n - 1];
    for i in 0..n - 1 {
        let d = (pts[i + 1].x - pts[i].x).max(1e-4);
        dx[i] = d;
        sec[i] = (pts[i + 1].y - pts[i].y) / d;
    }
    let mut tangents = vec![0.0f32; n];
    tangents[0] = sec[0];
    tangents[n - 1] = sec[n - 2];
    for i in 1..n - 1 {
        if sec[i - 1] * sec[i] <= 0.0 {
            tangents[i] = 0.0;
        } else {
            tangents[i] = 0.5 * (sec[i - 1] + sec[i]);
        }
    }
    // Fritsch-Carlson Monotonie-Begrenzung (verhindert Schwingungen an Plateaus).
    for i in 0..n - 1 {
        if sec[i].abs() < 1e-6 {
            tangents[i] = 0.0;
            tangents[i + 1] = 0.0;
        } else {
            let a = tangents[i] / sec[i];
            let b = tangents[i + 1] / sec[i];
            let s = a * a + b * b;
            if s > 9.0 {
                let scale = 3.0 / s.sqrt();
                tangents[i] = scale * a * sec[i];
                tangents[i + 1] = scale * b * sec[i];
            }
        }
    }

    let mut out = Vec::with_capacity((n - 1) * subdivisions + 1);
    out.push(pts[0]);
    for i in 0..n - 1 {
        let h = dx[i];
        let p0 = pts[i];
        let p1 = pts[i + 1];
        let m0 = tangents[i];
        let m1 = tangents[i + 1];
        for s in 1..=subdivisions {
            let t = s as f32 / subdivisions as f32;
            let t2 = t * t;
            let t3 = t2 * t;
            let h00 = 2.0 * t3 - 3.0 * t2 + 1.0;
            let h10 = t3 - 2.0 * t2 + t;
            let h01 = -2.0 * t3 + 3.0 * t2;
            let h11 = t3 - t2;
            let x = p0.x + h * t;
            let y_raw = h00 * p0.y + h10 * h * m0 + h01 * p1.y + h11 * h * m1;
            let (lo, hi) = (p0.y.min(p1.y), p0.y.max(p1.y));
            out.push(Point::new(x, y_raw.clamp(lo, hi)));
        }
    }
    out
}

fn format_num(v: f32) -> String {
    if v.abs() >= 100.0 || (v - v.round()).abs() < 0.05 {
        format!("{v:.0}")
    } else {
        format!("{v:.1}")
    }
}

fn chart_pts(vals: &[f32], w: f32, h: f32, max_v: f32, pad_x: f32, pad_top: f32, pad_bot: f32) -> Vec<Point> {
    let n = vals.len();
    let plot_w = (w - pad_x * 2.0).max(1.0);
    let plot_h = (h - pad_top - pad_bot).max(1.0);
    let step = if n > 1 { plot_w / (n - 1) as f32 } else { 0.0 };
    vals.iter()
        .enumerate()
        .map(|(i, &v)| {
            let x = pad_x + i as f32 * step;
            let y = pad_top + plot_h * (1.0 - (v / max_v).clamp(0.0, 1.0));
            Point::new(x, y)
        })
        .collect()
}

/// Glattes Liniendiagramm mit Area-Verlauf, Gitterlinien und interaktivem Hover-Scrubbing.
#[track_caller]
pub fn line_chart(data: &[(&str, f32)], height: f32) -> Element {
    let vals: Vec<f32> = data.iter().map(|(_, v)| *v).collect();
    let labels: Vec<String> = data.iter().map(|(l, _)| (*l).to_string()).collect();
    let owned: Vec<(&str, &[f32])> = vec![("Wert", &vals)];
    let lbl_refs: Vec<&str> = labels.iter().map(|s| s.as_str()).collect();
    let mut c = theme().chart[0];
    if c.a <= 0.0 {
        c = theme().primary;
    }
    let _ = c;
    area_chart(&owned, &lbl_refs, height)
}

/// Multi-Serien Spline Area-Chart (`theme().chart`) mit Legende & interaktivem Hover-Scrubbing.
#[track_caller]
pub fn area_chart(series: &[(&str, &[f32])], labels: &[&str], height: f32) -> Element {
    let hover_idx: Signal<Option<usize>> = crate::component::use_state(|| None);
    let t = theme();
    let max_len = series.iter().map(|(_, v)| v.len()).max().unwrap_or(0).max(labels.len());
    let max_val = series
        .iter()
        .flat_map(|(_, v)| v.iter().copied())
        .fold(1e-3f32, f32::max)
        * 1.08;
    let owned_series: Vec<(String, Vec<f32>, Color)> = series
        .iter()
        .enumerate()
        .map(|(i, (name, vals))| ((*name).to_string(), vals.to_vec(), t.chart[i % t.chart.len()]))
        .collect();
    let lbl_owned: Vec<String> = labels.iter().map(|s| (*s).to_string()).collect();
    let grid_c = t.border;
    let cursor_c = t.muted_foreground.fade(0.55);
    let dot_ring = t.card;
    let cur_hover = hover_idx.get();

    // Kopfzeile: Legende links + aktiver Wert rechts beim Hovern
    let mut legend = row().gap(10.0).items_center().wrap();
    for (name, vals, col) in &owned_series {
        let val_str = cur_hover
            .and_then(|idx| vals.get(idx).copied())
            .or_else(|| vals.last().copied())
            .map(format_num)
            .unwrap_or_else(|| "—".into());
        legend = legend.child(
            row()
                .gap(5.0)
                .items_center()
                .child(div().size(7.0, 7.0).rounded_full().bg(*col))
                .child(caption(format!("{name}: {val_str}"))),
        );
    }
    let hover_lbl = cur_hover
        .and_then(|idx| lbl_owned.get(idx))
        .cloned()
        .or_else(|| lbl_owned.last().cloned())
        .unwrap_or_default();

    let plot_series = owned_series.clone();
    let plot = canvas(move |c| {
        if plot_series.is_empty() || c.width() <= 4.0 || c.height() <= 4.0 {
            return;
        }
        let pad_x = 6.0;
        let pad_top = 8.0;
        let pad_bot = 6.0;
        let base_y = c.height() - pad_bot;
        for k in 0..=3 {
            let y = pad_top + (base_y - pad_top) * (k as f32 / 3.0);
            c.line(Point::new(pad_x, y), Point::new(c.width() - pad_x, y), 0.75, grid_c);
        }
        for (_, vals, color) in &plot_series {
            if vals.len() < 2 {
                continue;
            }
            let pts = chart_pts(vals, c.width(), c.height(), max_val, pad_x, pad_top, pad_bot);
            c.smooth_area(&pts, base_y, color.fade(0.28), color.fade(0.0));
            c.smooth_curve(&pts, 2.0, *color);
            if let Some(hi) = cur_hover
                && let Some(&pt) = pts.get(hi)
            {
                c.line(Point::new(pt.x, pad_top), Point::new(pt.x, base_y), 1.0, cursor_c);
                c.circle(pt, 5.5, dot_ring);
                c.circle(pt, 3.6, *color);
            } else if let Some(&last_pt) = pts.last() {
                c.circle(last_pt, 4.5, dot_ring);
                c.circle(last_pt, 2.8, *color);
            }
        }
    })
    .h(height)
    .w_full()
    .cursor(Cursor::Pointer)
    .on_pointer_move(move |e| {
        if max_len < 2 || e.rect.w <= 12.0 {
            return;
        }
        let rel = ((e.local.x - 6.0) / (e.rect.w - 12.0)).clamp(0.0, 1.0);
        let idx = (rel * (max_len - 1) as f32).round() as usize;
        if hover_idx.get() != Some(idx) {
            hover_idx.set(Some(idx));
        }
    })
    .on_hover(move |on| {
        if !on && hover_idx.get().is_some() {
            hover_idx.set(None);
        }
    });

    // Maximal ~6 gleichmäßig verteilte X-Achsen-Labels anzeigen, damit nichts gedrängt wird.
    let label_step = (lbl_owned.len() / 6).max(1);
    let shown_labels: Vec<String> = lbl_owned
        .iter()
        .enumerate()
        .filter(|(i, _)| i % label_step == 0 || *i + 1 == lbl_owned.len())
        .map(|(_, s)| s.clone())
        .collect();

    col()
        .w_full()
        .gap(6.0)
        .child(
            row()
                .w_full()
                .justify_between()
                .items_center()
                .gap(8.0)
                .child(legend.grow(1.0))
                .child_if(!hover_lbl.is_empty(), || badge_outline(&hover_lbl)),
        )
        .child(plot)
        .child_if(!shown_labels.is_empty(), || {
            row()
                .w_full()
                .justify_between()
                .px(4.0)
                .children(shown_labels.into_iter().map(|l| caption(l)))
        })
}

/// Weiche Mini-Sparkline mit Area-Fill (ideal für KPI-Karten).
pub fn sparkline_curve(values: &[f32], color: Color) -> Element {
    let vals = values.to_vec();
    canvas(move |c| {
        if vals.len() < 2 {
            return;
        }
        let max_v = vals.iter().copied().fold(1e-3f32, f32::max) * 1.1;
        let pts = chart_pts(&vals, c.width(), c.height(), max_v, 2.0, 3.0, 2.0);
        c.smooth_area(&pts, c.height() - 1.0, color.fade(0.24), color.fade(0.0));
        c.smooth_curve(&pts, 1.8, color);
    })
}

/// GPU Donut-Diagramm mit glatten Ringsegmenten (`theme().chart`), zentrierter Kennzahl & Legende.
pub fn donut_chart(slices: &[(&str, f32)], size: f32, center_label: &str, center_value: &str) -> Element {
    let t = theme();
    let total = slices.iter().map(|(_, v)| v.max(0.0)).sum::<f32>().max(1e-4);
    let ring_data: Vec<(String, f32, Color)> = slices
        .iter()
        .enumerate()
        .map(|(i, (lbl, v))| ((*lbl).to_string(), v.max(0.0), t.chart[i % t.chart.len()]))
        .collect();

    let draw_data = ring_data.clone();
    let track_c = t.muted;
    let donut = stack()
        .size(size, size)
        .center()
        .child(
            canvas(move |c| {
                let center = Point::new(c.width() * 0.5, c.height() * 0.5);
                let outer_r = c.width().min(c.height()) * 0.46;
                let inner_r = outer_r * 0.64;
                c.arc(center, outer_r, inner_r, -90.0, 360.0, false, track_c);
                let gap = if draw_data.len() > 1 { 3.2 } else { 0.0 };
                let mut angle = -90.0f32;
                for (_, val, color) in &draw_data {
                    let frac = *val / total;
                    let sweep = (frac * 360.0 - gap).max(1.5);
                    c.arc(center, outer_r, inner_r, angle, sweep, false, *color);
                    angle += frac * 360.0;
                }
            })
            .full(),
        )
        .child(
            col()
                .center()
                .gap(1.0)
                .child(text(center_value).font_size((size * 0.16).max(13.0)).bold().tabular().nowrap())
                .child_if(!center_label.is_empty(), || caption(center_label).nowrap()),
        );

    let legend = col().gap(6.0).grow(1.0).children(ring_data.into_iter().map(|(lbl, val, col)| {
        let pct = (val / total * 100.0).round();
        row()
            .w_full()
            .justify_between()
            .items_center()
            .gap(8.0)
            .child(
                row()
                    .gap(6.0)
                    .items_center()
                    .child(div().size(8.0, 8.0).rounded_full().bg(col))
                    .child(text(lbl).font_size(12.0).medium()),
            )
            .child(
                text(format!("{} ({pct:.0}%)", format_num(val)))
                    .mono()
                    .font_size(11.5)
                    .tabular()
                    .color(t.muted_foreground),
            )
    }));

    row().w_full().gap(16.0).items_center().child(donut).child(legend)
}

/// Einzelner Fortschritts-/Auslastungs-Ring mit Prozentzahl in der Mitte.
pub fn ring_gauge(fraction: f32, size: f32, label_text: &str, color: Color) -> Element {
    let t = theme();
    let f = fraction.clamp(0.0, 1.0);
    let track = t.muted;
    stack()
        .size(size, size)
        .center()
        .child(
            canvas(move |c| {
                let center = Point::new(c.width() * 0.5, c.height() * 0.5);
                let outer_r = c.width().min(c.height()) * 0.46;
                let inner_r = outer_r * 0.72;
                c.arc(center, outer_r, inner_r, -90.0, 360.0, false, track);
                if f > 0.005 {
                    c.arc(center, outer_r, inner_r, -90.0, 360.0 * f, true, color);
                }
            })
            .full(),
        )
        .child(
            col()
                .center()
                .child(text(format!("{:.0}%", f * 100.0)).font_size((size * 0.21).max(12.0)).bold().tabular().nowrap())
                .child_if(!label_text.is_empty(), || caption(label_text).nowrap()),
        )
}

/// Interaktives GPU-Balkendiagramm mit Hover-Markierung & Wert-Anzeige (`theme().chart`).
#[track_caller]
pub fn bar_chart(data: &[(&str, f32)], height: f32) -> Element {
    let hover_idx: Signal<Option<usize>> = crate::component::use_state(|| None);
    let t = theme();
    let n_items = data.len();
    let vals: Vec<f32> = data.iter().map(|(_, v)| *v).collect();
    let labels: Vec<String> = data.iter().map(|(l, _)| (*l).to_string()).collect();
    let palette_c = t.chart;
    let grid_c = t.border;
    let cur_hover = hover_idx.get();

    let bars = canvas(move |c| {
        if vals.is_empty() {
            return;
        }
        let max = vals.iter().copied().fold(1e-3, f32::max);
        let n = vals.len() as f32;
        let slot = c.width() / n;
        let bw = (slot * 0.58).max(8.0);
        for k in 1..=3 {
            let y = c.height() * (k as f32 / 4.0);
            c.line(Point::new(0.0, y), Point::new(c.width(), y), 0.75, grid_c);
        }
        for (i, v) in vals.iter().enumerate() {
            let h = (v / max * (c.height() - 6.0)).max(3.0);
            let x = i as f32 * slot + (slot - bw) * 0.5;
            let base = palette_c[i % palette_c.len()];
            let col = match cur_hover {
                Some(hi) if hi != i => base.fade(0.45),
                _ => base,
            };
            c.fill(Rect::new(x, c.height() - h, bw, h), 5.0, col);
        }
    })
    .h(height)
    .w_full()
    .cursor(Cursor::Pointer)
    .on_pointer_move(move |e| {
        if n_items == 0 || e.rect.w <= 1.0 {
            return;
        }
        let idx = ((e.local.x / e.rect.w).clamp(0.0, 0.999) * n_items as f32) as usize;
        if hover_idx.get() != Some(idx) {
            hover_idx.set(Some(idx));
        }
    })
    .on_hover(move |on| {
        if !on && hover_idx.get().is_some() {
            hover_idx.set(None);
        }
    });

    col()
        .w_full()
        .gap(6.0)
        .child(bars)
        .child(
            row()
                .w_full()
                .children(labels.into_iter().enumerate().map(|(i, l)| {
                    let lbl = if cur_hover == Some(i) {
                        format!("{l}: {}", format_num(data[i].1))
                    } else {
                        l
                    };
                    row().grow(1.0).justify_center().child(caption(lbl))
                })),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smooth_points_are_monotone_without_overshoot() {
        let pts = vec![
            Point::new(0.0, 100.0),
            Point::new(50.0, 20.0),
            Point::new(100.0, 20.0),
            Point::new(150.0, 80.0),
        ];
        let out = smooth_points(&pts, 8);
        assert_eq!(out.len(), 3 * 8 + 1);
        for p in &out {
            assert!(p.y >= 20.0 - 1e-4 && p.y <= 100.0 + 1e-4, "overshoot y={}", p.y);
        }
    }
}
