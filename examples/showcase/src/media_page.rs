//! Medien-Seite: SVG, Lucide-Icons, Bildformate (JPEG, WebP, GIF), Animationen, Fit-Modi,
//! Vektorpfade im Canvas, Laden im Hintergrund und rohe Pixel.
//!
//! Headless: `cargo run -p showcase -- --page media --screenshot media.png [--light]`.

use std::time::Duration;
use velt::prelude::*;

const DUSK: &[u8] = include_bytes!("../assets/dusk.jpg");
const LAKE: &[u8] = include_bytes!("../assets/lake.webp");
const BADGE: &[u8] = include_bytes!("../assets/badge.webp");
const ORBIT: &[u8] = include_bytes!("../assets/orbit.gif");
const EQUALIZER: &[u8] = include_bytes!("../assets/equalizer.webp");

/// Mehrfarbiges Logo mit Verlauf.
const LOGO: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="120" height="120" viewBox="0 0 120 120">
  <defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1">
    <stop offset="0" stop-color="#8b5cf6"/><stop offset="1" stop-color="#06b6d4"/>
  </linearGradient></defs>
  <rect x="6" y="6" width="108" height="108" rx="30" fill="url(#g)"/>
  <path d="M38 36 60 84 82 36" fill="none" stroke="#fff" stroke-width="12" stroke-linecap="round" stroke-linejoin="round"/>
</svg>"##;

/// Stern mit Verlauf und ausgesparter Mitte – zeigt, dass `.tint()` die Silhouette einfärbt.
const STAR: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 48 48">
  <defs><linearGradient id="s" x1="0" y1="0" x2="0" y2="1">
    <stop offset="0" stop-color="#fbbf24"/><stop offset="1" stop-color="#f43f5e"/>
  </linearGradient></defs>
  <path fill="url(#s)" fill-rule="evenodd" d="M24 3l6.2 13.6L45 18.3 34 28.6l3 14.7L24 35.9 11 43.3l3-14.7L3 18.3l14.8-1.7Zm0 12-3.2 7-7.6.9 5.6 5.3-1.5 7.5 6.7-3.8 6.7 3.8-1.5-7.5 5.6-5.3-7.6-.9Z"/>
</svg>"##;

/// Achsen und Trendlinie in `currentColor` (folgen dem Theme), Balken in festen Farben.
const CHART: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="110" viewBox="0 0 200 110">
  <path d="M12 8V96H190" fill="none" stroke="currentColor" stroke-opacity=".45" stroke-width="2" stroke-linecap="round"/>
  <rect x="30" y="58" width="22" height="38" rx="5" fill="#38bdf8"/>
  <rect x="66" y="38" width="22" height="58" rx="5" fill="#818cf8"/>
  <rect x="102" y="22" width="22" height="74" rx="5" fill="#c084fc"/>
  <rect x="138" y="48" width="22" height="48" rx="5" fill="#f472b6"/>
  <path d="M30 46C70 18 110 10 168 30" fill="none" stroke="currentColor" stroke-width="2.5" stroke-dasharray="6 5" stroke-linecap="round"/>
</svg>"##;

/// Eigenes, einfarbiges SVG-Icon.
const BOLT: Icon = Icon::svg(
    "bolt",
    r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="currentColor" d="M13.5 2 4 14h7l-1.5 8L20 10h-7z"/></svg>"#,
);

/// Lucide-Herz als SVG-Pfaddaten (für `VectorPath::from_svg`).
const HEART: &str = "M19 14c1.49-1.46 3-3.21 3-5.5A5.5 5.5 0 0 0 16.5 3c-1.76 0-3 .5-4.5 2-1.5-1.5-2.74-2-4.5-2A5.5 5.5 0 0 0 2 8.5c0 2.3 1.5 4.05 3 5.5l7 7Z";

fn demo_card(title_text: &str, description: &str) -> Element {
    card().child(card_header(title_text, description))
}

fn labeled(lbl: &str, content: Element) -> Element {
    col().gap(6.0).items_center().child(content).child(caption(lbl.to_string()))
}

pub fn media_page() -> Element {
    let playing = use_state(|| true);
    let reloads = use_state(|| 0u32);
    let seed = use_state(|| 3u32);

    col().gap(16.0).w_full().child(
        grid(3)
            .gap(16.0)
            .w_full()
            .child(icons_card())
            .child(svg_card())
            .child(formats_card())
            .child(animated_card(playing))
            .child(fit_card())
            .child(loading_card(reloads))
            .child(canvas_card().col_span(2))
            .child(pixels_card(seed)),
    )
}

// ---------------------------------------------------------------------- Icons

fn icons_card() -> Element {
    let t = theme();
    let set = [
        lucide::house(),
        lucide::search(),
        lucide::settings(),
        lucide::bell(),
        lucide::calendar(),
        lucide::camera(),
        lucide::cloud(),
        lucide::download(),
        lucide::heart(),
        lucide::image(),
        lucide::mail(),
        lucide::map_pin(),
        lucide::message_circle(),
        lucide::music(),
        lucide::rocket(),
        lucide::shield_check(),
        lucide::star(),
        lucide::trash_2(),
    ];
    let tiles = set.into_iter().fold(grid(6).gap(6.0).w_full(), |g, ic| {
        g.child(
            div()
                .h(36.0)
                .center()
                .radius(8.0)
                .bg(t.muted)
                .hover(move |v| v.bg(t.accent))
                .child(icon(ic).icon_size(18.0)),
        )
    });
    let sizes = [12.0, 16.0, 20.0, 24.0, 28.0]
        .into_iter()
        .fold(row().gap(8.0).items_end(), |r, s| r.child(icon(lucide::sparkles()).icon_size(s)));
    let strokes = [1.0, 1.5, 2.0, 2.5]
        .into_iter()
        .fold(row().gap(8.0).items_end(), |r, w| r.child(icon(lucide::activity()).icon_size(24.0).icon_stroke(w)));
    demo_card(&t!("media.icons"), &t!("media.icons_desc"))
        .child(tiles)
        .child(separator())
        .child(
            row()
                .gap(12.0)
                .items_end()
                .justify_between()
                .w_full()
                .child(labeled(&t!("media.sizes"), sizes))
                .child(labeled(&t!("media.strokes"), strokes)),
        )
        .child(
            row()
                .gap(12.0)
                .items_center()
                .child(icon(lucide::loader_circle()).icon_size(20.0).color(t.muted_foreground).spin())
                .child(icon(BOLT).icon_size(22.0).color(palette("amber", 500).unwrap_or(t.primary)))
                .child(caption(t!("media.custom_icon")).grow(1.0)),
        )
}

// ---------------------------------------------------------------------- SVG

fn svg_card() -> Element {
    let t = theme();
    demo_card(&t!("media.svg"), &t!("media.svg_desc"))
        .child(
            row()
                .gap(14.0)
                .items_end()
                .child(svg(LOGO).w(72.0).aria_hidden())
                .child(svg(LOGO).w(44.0).aria_hidden())
                .child(svg(LOGO).w(24.0).aria_hidden()),
        )
        .child(caption(t!("media.svg_sizes")))
        .child(
            row()
                .gap(14.0)
                .items_center()
                .child(svg(STAR).w(36.0).aria_hidden())
                .child(svg(STAR).w(36.0).tint(t.foreground).aria_hidden())
                .child(svg(STAR).w(36.0).tint(palette("sky", 400).unwrap_or(t.primary)).aria_hidden()),
        )
        .child(caption(t!("media.tinted")))
        .child(separator())
        .child(svg(CHART).w(220.0).aria_hidden())
        .child(caption(t!("media.current_color")))
}

// ---------------------------------------------------------------------- Formate

fn formats_card() -> Element {
    let t = theme();
    let thumb = |bytes: &'static [u8]| image_bytes(bytes).size(84.0, 58.0).radius(10.0).aria_hidden();
    demo_card(&t!("media.formats"), &t!("media.formats_desc"))
        .child(
            row()
                .gap(12.0)
                .items_start()
                .child(labeled("JPEG", thumb(DUSK)))
                .child(labeled("WebP", thumb(LAKE)))
                .child(labeled(
                    "WebP + Alpha",
                    div()
                        .size(84.0, 58.0)
                        .radius(10.0)
                        .bg(t.muted)
                        .center()
                        .child(image_bytes(BADGE).size(48.0, 48.0).aria_hidden()),
                )),
        )
        .child(image_bytes(DUSK).w_full().h(120.0).radius(12.0).aria_hidden())
}

// ---------------------------------------------------------------------- Animationen

fn animated_card(playing: Signal<bool>) -> Element {
    let on = playing.get();
    let frames = (0..6).fold(row().gap(6.0), |r, i| {
        r.child(image_bytes(ORBIT).size(40.0, 28.0).radius(6.0).image_frame(i * 6).aria_hidden())
    });
    demo_card(&t!("media.animated"), &t!("media.animated_desc"))
        .child(
            row()
                .gap(10.0)
                .items_center()
                .child(labeled("GIF", image_bytes(ORBIT).size(126.0, 90.0).radius(10.0).playing(on).aria_hidden()))
                .child(labeled(
                    "WebP",
                    image_bytes(EQUALIZER).size(126.0, 88.0).fit(ImageFit::Contain).playing(on).aria_hidden(),
                )),
        )
        .child(
            row()
                .gap(10.0)
                .items_center()
                .child(switch(playing).aria_label(t!("media.play")))
                .child(label(t!("media.play"))),
        )
        .child(separator())
        .child(labeled(&t!("media.frames"), frames))
}

// ---------------------------------------------------------------------- Fit

fn fit_card() -> Element {
    let t = theme();
    let boxed = |fit: ImageFit| {
        image_bytes(DUSK).size(80.0, 80.0).fit(fit).radius(12.0).border(1.0, t.border).bg(t.muted).aria_hidden()
    };
    demo_card(&t!("media.fit"), &t!("media.fit_desc")).child(
        row()
            .gap(12.0)
            .child(labeled(&t!("media.cover"), boxed(ImageFit::Cover)))
            .child(labeled(&t!("media.contain"), boxed(ImageFit::Contain)))
            .child(labeled(&t!("media.fill"), boxed(ImageFit::Fill))),
    )
}

// ---------------------------------------------------------------------- Laden

fn loading_card(reloads: Signal<u32>) -> Element {
    let n = reloads.get();
    // Simuliert einen langsamen Download: Platzhalter, dann Einblenden.
    let slow = image_loader(("showcase-slow", n), || {
        std::thread::sleep(Duration::from_millis(900));
        Ok(DUSK.to_vec())
    });
    let (count, bytes) = velt::ui::image_cache_usage();
    let mb = format_number(bytes as f64 / (1024.0 * 1024.0), 1);
    demo_card(&t!("media.loading"), &t!("media.loading_desc"))
        .child(slow.w_full().h(132.0).radius(12.0).aria_hidden())
        .child(
            row()
                .gap(10.0)
                .items_center()
                .w_full()
                .child(button_outline(&t!("media.reload")).on_click(move |_| reloads.update(|n| *n += 1)))
                .child(spacer())
                .child(caption(t!("media.cache", count = count, mb = mb))),
        )
}

// ---------------------------------------------------------------------- Canvas

fn canvas_card() -> Element {
    let t = theme();
    let (fg, muted, primary) = (t.foreground, t.muted, t.primary);
    let amber = palette("amber", 400).unwrap_or(primary);
    let (rose, violet) = (palette("rose", 500).unwrap_or(primary), palette("violet", 500).unwrap_or(primary));
    let heart = VectorPath::from_svg(HEART).unwrap_or_default().scale(3.4);
    demo_card(&t!("media.canvas"), &t!("media.canvas_desc")).child(
        canvas(move |c| {
            let (w, h) = (c.width(), c.height());
            // Welle: jeden Frame neue Form – überschreibt ihren Atlas-Platz.
            let wave = (0..=64).fold(VectorPath::new(), |p, i| {
                let x = 20.0 + i as f32 / 64.0 * (w - 40.0);
                p.line_to(Point::new(x, 36.0 + (x / w * 14.0 - c.time * 2.4).sin() * 14.0))
            });
            c.stroke_path(&wave, Stroke::new(2.5), primary);
            // Stern mit Even-odd-Füllung: die Mitte bleibt frei.
            let (sx, sy, r) = (60.0, 112.0, 46.0);
            let star: Vec<Point> = (0..5)
                .map(|i| {
                    let a = (i as f32 * 144.0 - 90.0).to_radians();
                    Point::new(sx + a.cos() * r, sy + a.sin() * r)
                })
                .collect();
            c.fill_path(&VectorPath::polygon(&star).even_odd(), amber);
            // Herz aus SVG-Pfaddaten mit Verlauf.
            c.fill_path_gradient(&heart.clone().translate(Point::new(130.0, 68.0)), 135.0, rose, violet);
            // Gestrichelte Bézierkurve mit Pfeilspitze.
            let (a, b) = (Point::new(240.0, 150.0), Point::new(372.0, 84.0));
            let curve = VectorPath::new().move_to(a).cubic_to(Point::new(280.0, 60.0), Point::new(330.0, 170.0), b);
            c.stroke_path(&curve, Stroke::new(2.0).dash(6.0, 5.0).cap(StrokeCap::Butt), fg);
            let tip = VectorPath::polygon(&[b, Point::new(b.x - 13.0, b.y - 1.0), Point::new(b.x - 6.0, b.y + 11.0)]);
            c.fill_path(&tip, fg);
            // Bogen-Anzeige: Spur + Fortschritt mit runden Enden.
            let center = Point::new((w - 70.0).max(440.0), 112.0);
            let track = VectorPath::new().arc(center, 44.0, 135.0, 270.0);
            c.stroke_path(&track, Stroke::new(9.0), muted);
            let value = 0.5 + 0.35 * (c.time * 0.8).sin();
            c.stroke_path(&VectorPath::new().arc(center, 44.0, 135.0, 270.0 * value), Stroke::new(9.0), primary);
            // Abgerundetes Rechteck mit spitzen Ecken (Miter) als Rahmen.
            let frame = VectorPath::rounded_rect(Rect::new(4.0, 4.0, w - 8.0, h - 8.0), 14.0);
            c.stroke_path(&frame, Stroke::new(1.0).join(StrokeJoin::Miter), fg.fade(0.12));
            c.request_frame();
        })
        .w_full()
        .h(176.0),
    )
}

// ---------------------------------------------------------------------- Pixel

/// Plasma aus Sinuswellen – jeder Klick auf „Mischen“ ergibt neue Pixel (und damit ein neues Bild).
fn plasma(w: u32, h: u32, seed: u32) -> Vec<u8> {
    let s = seed as f32 * 1.7;
    (0..w * h)
        .flat_map(|i| {
            let (x, y) = ((i % w) as f32 / w as f32, (i / w) as f32 / h as f32);
            let v = ((x * 9.0 + s).sin() + (y * 7.0 - s * 0.6).sin() + ((x + y) * 6.0 + s * 0.3).sin()) / 3.0;
            let c = Color::oklch(0.72 + 0.12 * v, 0.14, 220.0 + 120.0 * v + seed as f32 * 23.0).to_rgba8();
            [c[0], c[1], c[2], 255]
        })
        .collect()
}

fn pixels_card(seed: Signal<u32>) -> Element {
    let px = plasma(96, 64, seed.get());
    demo_card(&t!("media.pixels"), &t!("media.pixels_desc"))
        .child(image_rgba(96, 64, px).w_full().h(118.0).radius(12.0).aria_hidden())
        .child(button_outline(&t!("media.shuffle")).on_click(move |_| seed.update(|s| *s += 1)))
}
