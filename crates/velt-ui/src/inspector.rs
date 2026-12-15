//! Eingebauter Inspector (⇧⌘I bzw. Strg+Umschalt+I / F12) – selbst mit Velt gebaut (Dogfooding).

use std::collections::VecDeque;
use velt_core::{Color, Rect};

use crate::element::*;
use crate::i18n::{fill, format_number, tr_or};
use crate::input::{KeyScheme, WindowMetrics};
use crate::theme::theme;
use crate::ui::FrameStats;
use crate::widgets::kbd;

pub(crate) fn view(s: &FrameStats, history: &VecDeque<f32>, win: WindowMetrics) -> Element {
    let t = theme();
    let keys = KeyScheme::current();
    let hist: Vec<f32> = history.iter().copied().collect();
    let budget = 1000.0 / 120.0;
    let max_fps = if s.cpu_ms > 0.0 { (1000.0 / s.cpu_ms).min(9999.0) } else { 0.0 };
    let kv = |k: &str, v: String| {
        row()
            .justify_between()
            .child(text(k).font_size(11.5).color(t.muted_foreground).nowrap())
            .child(text(v).font_size(11.5).medium().tabular().nowrap())
    };
    let (good, warn, bad) = (t.success, t.warning, t.destructive);
    let bar_hist = hist.clone();
    let panel = col()
        .absolute()
        .top(14.0)
        .right(14.0)
        .w(282.0)
        .p(14.0)
        .gap(9.0)
        .glass(t.glass)
        .squircle(16.0)
        .hairline(t.input)
        .shadows(t.shadow_lg())
        .opaque()
        .color(t.foreground)
        .child(
            row()
                .justify_between()
                .child(text("Velt Inspector").font_size(12.5).semibold())
                .child(kbd(&keys.shortcut_label(true, "I"))),
        )
        .child(
            row()
                .gap(6.0)
                .items_end()
                .child(text(format!("{:.0}", s.fps)).font_size(30.0).bold().tabular().tracking(-0.02))
                .child(text("fps").font_size(12.0).color(t.muted_foreground).pb(6.0))
                .child(spacer())
                .child(
                    col()
                        .items_end()
                        .child(text(format!("{:.2} ms", s.cpu_ms)).font_size(13.0).semibold().tabular())
                        .child(
                            text(fill(
                                &tr_or("inspector.fps_possible", "≈ {n} fps möglich"),
                                &[("n", format!("{max_fps:.0}"))],
                            ))
                            .font_size(10.5)
                            .color(t.muted_foreground)
                            .tabular(),
                        ),
                ),
        )
        .child(
            canvas(move |c| {
                let w = c.width();
                let h = c.height();
                c.fill(Rect::new(0.0, 0.0, w, h), 6.0, Color::rgba(0.0, 0.0, 0.0, 0.12));
                let scale_max = bar_hist.iter().copied().fold(budget * 1.2, f32::max);
                let y_budget = h - budget / scale_max * h;
                c.fill(Rect::new(0.0, y_budget, w, 1.0), 0.0, Color::rgba(1.0, 1.0, 1.0, 0.18));
                let n = 150.0;
                let bw = w / n;
                let start = n - bar_hist.len() as f32;
                for (i, v) in bar_hist.iter().enumerate() {
                    let bh = (v / scale_max * h).clamp(1.0, h);
                    let col = if *v < budget * 0.5 {
                        good
                    } else if *v < budget {
                        warn
                    } else {
                        bad
                    };
                    c.fill(Rect::new((start + i as f32) * bw, h - bh, (bw - 0.6).max(0.8), bh), 0.0, col.fade(0.9));
                }
            })
            .h(52.0)
            .w_full(),
        )
        .child(
            text(fill(
                &tr_or("inspector.cpu_caption", "CPU pro Frame · Linie = 120-Hz-Budget ({ms} ms)"),
                &[("ms", format_number(budget as f64, 2))],
            ))
            .font_size(10.5)
            .color(t.muted_foreground),
        )
        .child(div().h(0.5).w_full().bg(t.input))
        .child(kv(
            &tr_or("inspector.build", "Build (View neu)"),
            if s.rebuilt { format!("{} µs", s.build_us) } else { tr_or("inspector.cached", "– (gecacht)") },
        ))
        .child(kv(
            &tr_or("inspector.layout", "Layout"),
            if s.layout_us > 0 { format!("{} µs", s.layout_us) } else { tr_or("inspector.cached", "– (gecacht)") },
        ))
        .child(kv(&tr_or("inspector.paint", "Paint"), format!("{} µs", s.paint_us)))
        .child(kv(&tr_or("inspector.gpu_submit", "GPU-Submit"), format!("{} µs", s.render_us)))
        .child(div().h(0.5).w_full().bg(t.input))
        .child(kv(&tr_or("inspector.elements", "Elemente"), s.elements.to_string()))
        .child(kv(&tr_or("inspector.rows_built", "Neue virtuelle Zeilen"), s.rows_built.to_string()))
        .child(kv(&tr_or("inspector.gpu_instances", "GPU-Instanzen"), s.instances.to_string()))
        .child(kv(&tr_or("inspector.draw_calls", "Draw-Calls / Passes"), format!("{} / {}", s.draw_calls, s.passes)))
        .child(kv(&tr_or("inspector.glyphs", "Glyphen im Atlas"), s.atlas_glyphs.to_string()))
        .child(kv(&tr_or("inspector.text_cache", "Text-Cache"), s.text_cached.to_string()))
        .child(kv(&tr_or("inspector.fonts", "Schriften"), format!("{} ({:.1} ms)", s.fonts, s.font_ms)))
        .child(kv(&tr_or("inspector.cold_start", "Kaltstart bis 1. Frame"), format!("{:.0} ms", s.startup_ms)))
        .child(div().h(0.5).w_full().bg(t.border))
        .child(kv(
            &tr_or("inspector.traffic_lights", "Ampeln (Controls)"),
            if win.window_controls.w > 0.5 {
                format!(
                    "{:.0},{:.0} · {:.0}×{:.0} pt",
                    win.window_controls.x, win.window_controls.y, win.window_controls.w, win.window_controls.h
                )
            } else {
                tr_or("inspector.hidden", "ausgeblendet")
            },
        ))
        .child(kv(
            &tr_or("inspector.corner_safe", "Eckenradius / SafeTop"),
            format!("{:.0} pt / {:.0} pt", win.corner_radius, win.safe_area.top),
        ))
        .child(kv(
            &tr_or("inspector.window", "Fenster"),
            format!(
                "{} · {}",
                if win.fullscreen {
                    tr_or("inspector.fullscreen", "Vollbild")
                } else {
                    tr_or("inspector.windowed", "Fenster")
                },
                if win.focused { tr_or("inspector.focused", "Fokus") } else { tr_or("inspector.inactive", "Inaktiv") }
            ),
        ))
        .child(
            text(fill(
                &tr_or("inspector.hint", "{bounds}: Layout-Rahmen · {fullscreen}: Vollbild"),
                &[
                    ("bounds", keys.shortcut_label(true, "B")),
                    ("fullscreen", if keys == KeyScheme::Mac { "⌃⌘F" } else { "F11" }.to_string()),
                ],
            ))
            .font_size(10.5)
            .color(t.muted_foreground),
        );
    stack().full().child(panel)
}
