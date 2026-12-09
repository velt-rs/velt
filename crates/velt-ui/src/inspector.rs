//! Eingebauter Inspector (⌘⇧I / F12) – selbst mit Velt gebaut (Dogfooding).

use std::collections::VecDeque;
use velt_core::{Color, Rect};

use crate::element::*;
use crate::input::WindowMetrics;
use crate::theme::theme;
use crate::ui::FrameStats;
use crate::widgets::kbd;

pub(crate) fn view(s: &FrameStats, history: &VecDeque<f32>, win: WindowMetrics) -> Element {
    let t = theme();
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
        .child(row().justify_between().child(text("Velt Inspector").font_size(12.5).semibold()).child(kbd("⌘⇧I")))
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
                            text(format!("≈ {:.0} fps möglich", max_fps))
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
        .child(text("CPU pro Frame · Linie = 120-Hz-Budget (8,33 ms)").font_size(10.5).color(t.muted_foreground))
        .child(div().h(0.5).w_full().bg(t.input))
        .child(kv("Build (View neu)", if s.rebuilt { format!("{} µs", s.build_us) } else { "– (gecacht)".into() }))
        .child(kv("Layout", if s.layout_us > 0 { format!("{} µs", s.layout_us) } else { "– (gecacht)".into() }))
        .child(kv("Paint", format!("{} µs", s.paint_us)))
        .child(kv("GPU-Submit", format!("{} µs", s.render_us)))
        .child(div().h(0.5).w_full().bg(t.input))
        .child(kv("Elemente", s.elements.to_string()))
        .child(kv("GPU-Instanzen", s.instances.to_string()))
        .child(kv("Draw-Calls / Passes", format!("{} / {}", s.draw_calls, s.passes)))
        .child(kv("Glyphen im Atlas", s.atlas_glyphs.to_string()))
        .child(kv("Text-Cache", s.text_cached.to_string()))
        .child(kv("Schriften", format!("{} ({:.1} ms)", s.fonts, s.font_ms)))
        .child(kv("Kaltstart bis 1. Frame", format!("{:.0} ms", s.startup_ms)))
        .child(div().h(0.5).w_full().bg(t.border))
        .child(kv(
            "Ampeln (Controls)",
            if win.window_controls.w > 0.5 {
                format!(
                    "{:.0},{:.0} · {:.0}×{:.0} pt",
                    win.window_controls.x, win.window_controls.y, win.window_controls.w, win.window_controls.h
                )
            } else {
                "ausgeblendet".into()
            },
        ))
        .child(kv("Eckenradius / SafeTop", format!("{:.0} pt / {:.0} pt", win.corner_radius, win.safe_area.top)))
        .child(kv(
            "Fenster",
            format!(
                "{} · {}",
                if win.fullscreen { "Vollbild" } else { "Fenster" },
                if win.focused { "Fokus" } else { "Inaktiv" }
            ),
        ))
        .child(text("⌘⇧B: Layout-Rahmen · ^⌘F: Vollbild").font_size(10.5).color(t.muted_foreground));
    stack().full().child(panel)
}
