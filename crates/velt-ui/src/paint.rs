//! Painter: Element-Baum → GPU-Szene (+ Hit-Regionen für Events).
//! Wendet Hover/Press/Fokus-Varianten an, simuliert Federn, Layout-Animationen,
//! Transforms, Clips, Scroll-Offsets und zeichnet Text über den Glyphen-Atlas.

use std::sync::Arc;
use std::time::{Duration, Instant};
use velt_core::{Color, Corners, FxHashMap, Point, Rect, Transform, hash_of};
use velt_render::{Clip, Fill, GlyphAtlas, GlyphBitmap, Scene, SceneStats};
use velt_text::cosmic_text::CacheKey;
use velt_text::{GlyphSprite, TextLayout, TextSystem};

use crate::element::{Element, InputSpec, Kind, Mark};
use crate::input::{HitRegion, InputInfo};
use crate::state::{StateStore, TransitionState};
use crate::style::{Background, Effect, HAIRLINE, Shimmer, Visual, sides};
use crate::theme::Theme;

/// Zeichenkontext für `canvas(|c| …)`. Koordinaten relativ zur Canvas-Fläche (pt).
pub struct CanvasCx<'a> {
    /// Fläche der Canvas auf dem Bildschirm (pt).
    pub rect: Rect,
    /// Sekunden seit App-Start (für zeitbasierte Animationen).
    pub time: f32,
    pub(crate) scene: &'a mut Scene,
    pub(crate) scale: f32,
    pub(crate) clip: Clip,
    pub(crate) opacity: f32,
    pub(crate) want_frame: bool,
    /// Für Vektorpfade (`fill_path`/`stroke_path`): Atlas, Element und laufende Nummer des Aufrufs.
    #[cfg(feature = "vector")]
    pub(crate) atlas: &'a mut GlyphAtlas,
    #[cfg(feature = "vector")]
    pub(crate) id: u64,
    #[cfg(feature = "vector")]
    pub(crate) calls: u32,
    /// Frame-Zeitpunkt (Atlas-Budget je Frame).
    #[cfg(feature = "vector")]
    pub(crate) now: Instant,
}

impl CanvasCx<'_> {
    /// Pixel pro Punkt (2.0 auf Retina) – für haarfeine Linien: `1.0 / c.scale()`.
    pub fn scale(&self) -> f32 {
        self.scale
    }
    fn px(&self, r: Rect) -> Rect {
        Rect::new(self.rect.x + r.x, self.rect.y + r.y, r.w, r.h).scale(self.scale)
    }
    pub fn width(&self) -> f32 {
        self.rect.w
    }
    pub fn height(&self) -> f32 {
        self.rect.h
    }
    pub fn fill(&mut self, r: Rect, radius: f32, color: Color) {
        let p = self.px(r);
        self.scene.rect(p, radius * self.scale, color.fade(self.opacity), self.clip);
    }
    pub fn squircle(&mut self, r: Rect, radius: f32, color: Color) {
        let p = self.px(r);
        self.scene.quad(
            p,
            Corners::all(radius * self.scale),
            1.0,
            Fill::Solid(color.fade(self.opacity)),
            0.0,
            Color::TRANSPARENT,
            self.clip,
        );
    }
    pub fn circle(&mut self, center: Point, radius: f32, color: Color) {
        self.fill(Rect::new(center.x - radius, center.y - radius, radius * 2.0, radius * 2.0), radius, color);
    }
    pub fn gradient(&mut self, r: Rect, radius: f32, angle: f32, from: Color, to: Color) {
        let p = self.px(r);
        let (a, b) = gradient_line(p, angle);
        let fill = Fill::Linear { from: a, to: b, start: from.fade(self.opacity), end: to.fade(self.opacity) };
        self.scene.quad(p, Corners::all(radius * self.scale), 0.0, fill, 0.0, Color::TRANSPARENT, self.clip);
    }
    pub fn stroke(&mut self, r: Rect, radius: f32, width: f32, color: Color) {
        let p = self.px(r);
        self.scene.quad(
            p,
            Corners::all(radius * self.scale),
            0.0,
            Fill::Solid(Color::TRANSPARENT),
            width * self.scale,
            color.fade(self.opacity),
            self.clip,
        );
    }
    pub fn shadow(&mut self, r: Rect, radius: f32, blur: f32, color: Color) {
        let p = self.px(r);
        self.scene.shadow(
            p,
            Corners::all(radius * self.scale),
            blur * 0.5 * self.scale,
            color.fade(self.opacity),
            None,
            false,
            self.clip,
        );
    }
    /// Anti-aliased Kapsel-Linie zwischen zwei Canvas-Punkten (pt).
    pub fn line(&mut self, a: Point, b: Point, width: f32, color: Color) {
        let pa = Point::new(self.rect.x + a.x, self.rect.y + a.y) * self.scale;
        let pb = Point::new(self.rect.x + b.x, self.rect.y + b.y) * self.scale;
        self.scene.line(pa, pb, width * self.scale, color.fade(self.opacity), self.clip);
    }
    /// Mehrteiliger Linienzug (pt).
    pub fn polyline(&mut self, pts: &[Point], width: f32, color: Color) {
        for w in pts.windows(2) {
            self.line(w[0], w[1], width, color);
        }
    }
    /// Weiche monotone Bézier-/Hermite-Kurve ohne Überschwinger.
    pub fn smooth_curve(&mut self, pts: &[Point], width: f32, color: Color) {
        let sampled = crate::charts::smooth_points(pts, 10);
        self.polyline(&sampled, width, color);
    }
    /// Weiche monotone Kurvenfläche bis `bottom_y` mit vertikalem Farbverlauf.
    pub fn smooth_area(&mut self, pts: &[Point], bottom_y: f32, top_color: Color, bottom_color: Color) {
        let sampled = crate::charts::smooth_points(pts, 10);
        if sampled.len() < 2 {
            return;
        }
        let min_y = sampled.iter().map(|p| p.y).fold(f32::INFINITY, f32::min);
        let top_px = (self.rect.y + min_y) * self.scale;
        let bot_px = (self.rect.y + bottom_y) * self.scale;
        let tc = top_color.fade(self.opacity);
        let bc = bottom_color.fade(self.opacity);
        for w in sampled.windows(2) {
            let pa = Point::new(self.rect.x + w[0].x, self.rect.y + w[0].y) * self.scale;
            let pb = Point::new(self.rect.x + w[1].x, self.rect.y + w[1].y) * self.scale;
            self.scene.area_strip(pa, pb, top_px, bot_px, tc, bc, self.clip);
        }
    }
    /// Anti-aliased Ringsegment / Donut-Stück / Gauge-Bogen (Winkel in Grad, -90° = 12 Uhr).
    #[allow(clippy::too_many_arguments)]
    pub fn arc(
        &mut self,
        center: Point,
        outer_r: f32,
        inner_r: f32,
        start_deg: f32,
        sweep_deg: f32,
        round_cap: bool,
        color: Color,
    ) {
        let c = Point::new(self.rect.x + center.x, self.rect.y + center.y) * self.scale;
        self.scene.arc(
            c,
            outer_r * self.scale,
            inner_r * self.scale,
            start_deg.to_radians(),
            sweep_deg.to_radians(),
            round_cap,
            color.fade(self.opacity),
            self.clip,
        );
    }
    /// Nächsten Frame anfordern (Dauer-Animation ohne Rebuild).
    pub fn request_frame(&mut self) {
        self.want_frame = true;
    }
}

pub(crate) fn gradient_line(r: Rect, angle: f32) -> (Point, Point) {
    let a = angle.to_radians();
    let dir = Point::new(a.sin(), -a.cos());
    let half = (r.w * dir.x.abs() + r.h * dir.y.abs()) * 0.5;
    let c = r.center();
    (c - dir * half, c + dir * half)
}

pub(crate) struct PaintCx<'a> {
    pub scene: &'a mut Scene,
    pub atlas: &'a mut GlyphAtlas,
    pub text: &'a mut TextSystem,
    pub store: &'a mut StateStore,
    pub regions: &'a mut Vec<HitRegion>,
    pub key_handlers: &'a mut Vec<crate::element::KeyFn>,
    pub portal_anchors: &'a mut FxHashMap<u64, Rect>,
    /// Sichtbares Bildschirm-Rechteck (inkl. Scroll/Transform, geschnitten mit dem Clip)
    /// aller Elemente mit `.test_id(…)` – für `click-id`, `--dump-tree` und Agents.
    /// Mit `capture_all` (Screenreader aktiv) für jedes gezeichnete Element.
    pub painted: &'a mut FxHashMap<u64, Rect>,
    pub capture_all: bool,
    pub hovered: &'a [u64],
    pub pressed: Option<u64>,
    pub focused: Option<u64>,
    pub scale: f32,
    pub dt: f32,
    pub snap_layout: bool,
    pub animating: bool,
    pub wakeup: Option<Instant>,
    pub now: Instant,
    pub time: f32,
    pub debug_bounds: bool,
    pub theme: Theme,
    /// `.autofocus()`-Elemente dieses Frames: (Element, erste fokussierbare Region darin).
    pub autofocus: &'a mut Vec<(u64, Option<u64>)>,
    /// Exit-Geist zeichnen: nur Bild, keine Hit-Regionen, keine Tastenhändler, keine A11y-Rechtecke.
    pub ghost: bool,
    /// Zusätzliche Exit-Animation am Wurzelelement: (Deckkraft, Skalierung, Versatz).
    pub ghost_visual: Option<(f32, f32, Point)>,
    /// Kontext (Transform/Clip/Deckkraft) aller sichtbaren Elemente mit `.exit(..)` – für den Geist.
    pub exit_env: &'a mut FxHashMap<u64, Ctx>,
    /// Automatische Paint-Replay-Grenzen (unveränderte, rein darstellende Teilbäume).
    pub cache: &'a mut crate::paint_cache::PaintCache,
}

impl PaintCx<'_> {
    fn wake_at(&mut self, t: Instant) {
        self.wakeup = Some(self.wakeup.map_or(t, |w| w.min(t)));
    }

    /// Gerasterte Dauer-Animation (Schritte von `step` Sekunden auf der App-Uhr `time`): statt
    /// jedes Bildschirmbild zu zeichnen, zum nächsten Schritt wecken.
    pub(crate) fn wake_next_step(&mut self, step: f32) {
        let step = step.max(1.0 / 240.0);
        let next = ((self.time / step).floor() + 1.0) * step;
        let wait = (next - self.time).max(0.001);
        self.wake_at(self.now + Duration::from_secs_f32(wait));
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Ctx {
    pub xf: Transform,
    pub clip: Rect,
    pub clip_radius: f32,
    pub opacity: f32,
    pub text_color: Color,
    pub parent_region: Option<usize>,
    pub parent_origin: Point,
    pub group_hovered: bool,
    /// Glanzband eines Vorfahren (`.shimmer()` am Container): gilt für allen Text darin.
    pub shimmer: Option<ShimmerSpan>,
}

/// Wo ein Glanzband läuft: Bildschirm-x des linken Rands und Breite (pt).
#[derive(Clone, Copy)]
pub(crate) struct ShimmerSpan {
    pub fx: Shimmer,
    pub left: f32,
    pub width: f32,
}

impl Ctx {
    pub fn root(text_color: Color) -> Self {
        Ctx {
            xf: Transform::IDENTITY,
            clip: Rect::EVERYTHING,
            clip_radius: 0.0,
            opacity: 1.0,
            text_color,
            parent_region: None,
            parent_origin: Point::ZERO,
            group_hovered: false,
            shimmer: None,
        }
    }
}

fn phys_clip(ctx: &Ctx, s: f32) -> Clip {
    if ctx.clip == Rect::EVERYTHING {
        Clip::NONE
    } else {
        Clip { rect: ctx.clip.scale(s), radius: ctx.clip_radius * s }
    }
}

/// Gehovert: das Element selbst oder seine `.hover_group(..)`.
fn is_hovered(hovered: &[u64], id: u64, ex: &crate::element::ElementExtra) -> bool {
    hovered.contains(&id) || ex.hover_group.is_some_and(|g| hovered.contains(&g))
}

pub(crate) fn paint(el: &Element, cx: &mut PaintCx, ctx: Ctx) {
    if el.layout.hidden || el.is_portal() {
        return;
    }
    // Automatische Paint-Replay-Grenze: unveränderter, rein darstellender Teilbaum?
    let record = if !cx.ghost && el.sorted & crate::paint_cache::ROOT_BIT != 0 {
        if let Some(hash) = cx.cache.root_hash(el.id)
            && let Some(key) = crate::paint_cache::PaintKey::new(&ctx, cx)
        {
            if cx.cache.replay(el.id, hash, &key, cx.scene) {
                cx.cache.hits += 1;
                return;
            }
            Some((el.id, hash, key))
        } else {
            None
        }
    } else {
        None
    };
    let base_instances = cx.scene.instances.len();
    let base_backdrops = cx.scene.backdrops.len();
    let stats0 = cx.scene.stats;
    paint_inner(el, cx, ctx);
    if let Some((id, hash, key)) = record {
        let stats = SceneStats {
            quads: cx.scene.stats.quads - stats0.quads,
            shadows: cx.scene.stats.shadows - stats0.shadows,
            glyphs: cx.scene.stats.glyphs - stats0.glyphs,
            backdrops: cx.scene.stats.backdrops - stats0.backdrops,
        };
        cx.cache.store(
            id,
            hash,
            key,
            &cx.scene.instances[base_instances..],
            &cx.scene.backdrops[base_backdrops..],
            stats,
            base_instances as u32,
        );
    }
}

fn paint_inner(el: &Element, cx: &mut PaintCx, ctx: Ctx) {
    let id = el.id;
    let rare = el.rare();
    if !cx.ghost && rare.exit.is_some() {
        cx.exit_env.insert(id, Ctx { parent_region: None, ..ctx });
    }
    let mut v: Visual = el.full_visual();
    let ex = el.extra.as_deref();
    if el.disabled {
        if let Some(f) = ex.and_then(|e| e.disabled_style.as_ref()) {
            v = f(v);
        } else {
            v.opacity *= 0.5;
        }
    } else if let Some(ex) = ex {
        if let Some(f) = &ex.hover
            && is_hovered(cx.hovered, id, ex)
        {
            v = f(v);
        }
        if let Some(f) = &ex.group_hover
            && ctx.group_hovered
        {
            v = f(v);
        }
        if let Some(f) = &ex.active
            && cx.pressed == Some(id)
        {
            v = f(v);
        }
        if let Some(f) = &ex.focus
            && cx.focused == Some(id)
        {
            v = f(v);
        }
    }
    // Dauer-Effekte halten die App erst im Zeichnen, wenn das Element wirklich sichtbar ist (nach
    // dem Culling unten) – ein Lade-Symbol außerhalb des Bildes zeichnet nicht im Dauerlauf.
    let pulse = matches!(rare.effect, Some(Effect::Pulse)) && !crate::ui::window_metrics().reduce_motion;
    if pulse {
        v.opacity *= pulse_wave(cx.time);
    }

    // --- Federn & Layout-Animation --------------------------------------------
    let mut rect = el.rect;
    if let Some(spring) = rare.transition
        && !crate::ui::window_metrics().reduce_motion
    {
        let rel = Rect::new(el.rect.x - ctx.parent_origin.x, el.rect.y - ctx.parent_origin.y, el.rect.w, el.rect.h);
        let animate_layout = rare.layout_anim && !cx.snap_layout;
        let (dt, now) = (cx.dt, cx.now);
        let st = cx.store.get(id);
        let hold = (rare.enter_delay > 0.0).then(|| now + Duration::from_secs_f32(rare.enter_delay));
        let ts = st.transition.get_or_insert_with(|| TransitionState::new(&v, rel, spring, rare.enter, hold));
        ts.set_spring(spring);
        let moving = ts.update(&v, rel, animate_layout, dt, now);
        ts.apply(&mut v);
        let r = ts.rel.value();
        let held = ts.hold_until;
        rect = Rect::new(ctx.parent_origin.x + r.x, ctx.parent_origin.y + r.y, r.w, r.h);
        if moving {
            cx.animating = true;
        }
        if let Some(t) = held {
            cx.wake_at(t);
        }
    }

    if let Some((go, gs, gp)) = cx.ghost_visual {
        v.opacity *= go;
        v.scale *= gs;
        v.offset += gp;
    }

    let opacity = ctx.opacity * v.opacity;
    if opacity <= 0.002 {
        return;
    }

    let d = Point::new(rect.x - el.rect.x + v.offset.x, rect.y - el.rect.y + v.offset.y);
    let mut local = Transform::translate(d);
    if (v.scale - 1.0).abs() > 1e-4 {
        let c = Point::new(rect.x + rect.w * 0.5 + v.offset.x, rect.y + rect.h * 0.5 + v.offset.y);
        local = local.then(&Transform::scale_about(c, v.scale));
    }
    let xf = local.then(&ctx.xf);
    let box_rect = Rect::new(el.rect.x, el.rect.y, rect.w, rect.h);
    let screen = xf.apply_rect(&box_rect);

    if !screen.is_empty() && ctx.clip != Rect::EVERYTHING && screen.intersect(&ctx.clip).is_empty() {
        return;
    }
    if pulse {
        cx.animating = true;
    }

    let s = cx.scale;
    let k = xf.scale * s;
    let pr = screen.scale(s).snap();
    let radii = v.radius.scale(k);
    let clip = phys_clip(&ctx, s);

    if !cx.ghost && el.has_portal {
        cx.portal_anchors.insert(id, screen);
    }
    if !cx.ghost && (cx.capture_all || ex.is_some_and(|e| e.test_id.is_some())) {
        let vis = if ctx.clip == Rect::EVERYTHING { screen } else { screen.intersect(&ctx.clip) };
        cx.painted.insert(id, vis);
    }

    let regions_from = cx.regions.len();
    // --- Hit-Region (vor den Kindern → Kinder liegen „oben“) ---------------------
    let ex_interactive = ex.is_some_and(|e| {
        e.handlers.any()
            || e.hover.is_some()
            || e.active.is_some()
            || e.focus.is_some()
            || e.tooltip.is_some()
            || e.input_handler.is_some()
            || e.key_context.is_some()
            || e.hover_group.is_some()
    });
    let interactive = !cx.ghost
        && !el.disabled
        && (ex_interactive
            || el.group
            || el.focusable
            || el.cursor.is_some()
            || el.opaque
            || el.drag_window
            || matches!(el.kind, Kind::Scroll { .. } | Kind::VirtualList { .. } | Kind::TextInput(_)));
    let mut region = ctx.parent_region;
    if interactive {
        let handlers = ex.map(|e| e.handlers.clone()).unwrap_or_default();
        let tooltip = ex.and_then(|e| e.tooltip.clone());
        let key_context = ex.and_then(|e| e.key_context.clone());
        let custom_input = ex.and_then(|e| e.input_handler.clone());
        let has_key = handlers.key.clone();
        cx.regions.push(HitRegion {
            id,
            rect: screen,
            clip: ctx.clip,
            parent: ctx.parent_region,
            handlers,
            cursor: el.cursor,
            scroll: matches!(el.kind, Kind::Scroll { .. } | Kind::VirtualList { .. }),
            scroll_x: matches!(el.kind, Kind::Scroll { x: true }),
            scroll_virtual: matches!(el.kind, Kind::VirtualList { .. }),
            drag_window: el.drag_window,
            opaque: el.opaque,
            focusable: el.focusable,
            tooltip,
            input: None,
            key_context,
            custom_input,
            hover_group: ex.and_then(|e| e.hover_group),
        });
        region = Some(cx.regions.len() - 1);
        if let Some(h) = has_key {
            cx.key_handlers.push(h);
        }
    }

    // --- Schatten, Glas, Ring, Fläche, Rahmen ------------------------------------
    let translucent = v.glass.is_some() || matches!(v.bg, Some(Background::Solid(c)) if c.a < 0.995);
    for sh in v.shadows.iter().flatten() {
        let c = sh.color.fade(opacity);
        if c.a <= 0.001 {
            continue;
        }
        let shape = Rect::new(screen.x + sh.offset.x * xf.scale, screen.y + sh.offset.y * xf.scale, screen.w, screen.h)
            .outset(sh.spread * xf.scale)
            .scale(s);
        let sp = sh.spread * k;
        let sr = Corners::new(
            (radii.tl + sp).max(0.0),
            (radii.tr + sp).max(0.0),
            (radii.br + sp).max(0.0),
            (radii.bl + sp).max(0.0),
        );
        cx.scene.shadow(shape, sr, sh.blur * 0.5 * k, c, Some(pr), translucent, clip);
    }
    if v.ring_width > 0.0 && v.ring_color.a > 0.001 {
        let rw = (v.ring_width * k).max(1.0);
        let ring_rect = pr.outset(rw);
        let ring_radii = Corners::new(radii.tl + rw, radii.tr + rw, radii.br + rw, radii.bl + rw);
        cx.scene.quad(
            ring_rect,
            ring_radii,
            v.smoothing,
            Fill::Solid(Color::TRANSPARENT),
            rw,
            v.ring_color.fade(opacity),
            clip,
        );
    }
    if let Some(g) = v.glass {
        cx.scene.backdrop(pr, radii, v.smoothing, g.tint, g.saturation, opacity, clip);
    }
    let border_w = if v.border_width == HAIRLINE { 1.0 } else { v.border_width * k };
    let all_sides = v.border_sides == sides::ALL;
    if v.bg.is_some() || (all_sides && border_w > 0.0 && v.border_color.a > 0.0) {
        let fill = match v.bg {
            Some(Background::Solid(c)) => Fill::Solid(c.fade(opacity)),
            Some(Background::Linear { angle, from, to }) => {
                let (a, b) = gradient_line(pr, angle);
                Fill::Linear { from: a, to: b, start: from.fade(opacity), end: to.fade(opacity) }
            }
            None => Fill::Solid(Color::TRANSPARENT),
        };
        let bw = if all_sides { border_w.max(0.0) } else { 0.0 };
        cx.scene.quad(pr, radii, v.smoothing, fill, bw, v.border_color.fade(opacity), clip);
    }
    if !all_sides && border_w > 0.0 && v.border_color.a > 0.001 {
        let bc = v.border_color.fade(opacity);
        let bw = border_w.max(1.0);
        if v.border_sides & sides::TOP != 0 {
            cx.scene.rect(Rect::new(pr.x, pr.y, pr.w, bw), 0.0, bc, clip);
        }
        if v.border_sides & sides::BOTTOM != 0 {
            cx.scene.rect(Rect::new(pr.x, pr.bottom() - bw, pr.w, bw), 0.0, bc, clip);
        }
        if v.border_sides & sides::LEFT != 0 {
            cx.scene.rect(Rect::new(pr.x, pr.y, bw, pr.h), 0.0, bc, clip);
        }
        if v.border_sides & sides::RIGHT != 0 {
            cx.scene.rect(Rect::new(pr.right() - bw, pr.y, bw, pr.h), 0.0, bc, clip);
        }
    }

    // --- Inhalt -------------------------------------------------------------------
    let text_color = v.text_color.unwrap_or(ctx.text_color);
    let inner = box_rect.inset(el.layout.padding);
    match &el.kind {
        Kind::Text(spec) => {
            if let Some(layout) = &el.text_layout {
                let color = spec.color.unwrap_or(text_color).fade(opacity);
                crate::find::paint_marks(cx, id, layout, inner.origin(), &xf, opacity, clip);
                // Eigenes Glanzband (über die Breite des Texts) oder das eines Vorfahren.
                let span = match rare.effect {
                    Some(Effect::Shimmer(fx)) => {
                        let o = xf.apply(inner.origin());
                        Some(ShimmerSpan { fx, left: o.x, width: layout.size.w * xf.scale })
                    }
                    _ => ctx.shimmer,
                };
                match span {
                    Some(sp) if !crate::ui::window_metrics().reduce_motion => {
                        let peak = shimmer_peak(&sp.fx, color, opacity, &cx.theme);
                        let mid = sp.left + sp.fx.center(cx.time, sp.width);
                        let shade = |x: f32| color.mix(peak, sp.fx.profile(x - mid));
                        draw_text_shaded(cx, layout, inner.origin(), &xf, color, clip, Some(&shade));
                        // Erst hier (sichtbar, nach dem Culling): zum nächsten Schritt wecken.
                        cx.wake_next_step(sp.fx.step_secs());
                    }
                    _ => draw_text(cx, layout, inner.origin(), &xf, color, clip),
                }
            }
        }
        Kind::TextInput(spec) => {
            let focused = cx.focused == Some(id);
            paint_input(cx, id, spec, &xf, inner, opacity, text_color, clip, region, focused);
        }
        Kind::Icon(spec) => {
            let color = spec.color.unwrap_or(text_color).fade(opacity);
            let spin = matches!(el.rare().effect, Some(Effect::Spin)) || spec.icon == crate::icons::Icon::Loader;
            if spin {
                // SVG-Icons drehen in festen Schritten (`svg::SPIN_STEPS`): zum nächsten wecken.
                #[cfg(feature = "svg")]
                if matches!(spec.icon, crate::icons::Icon::Svg(_)) {
                    cx.wake_next_step(crate::svg::SPIN_STEP);
                } else {
                    cx.animating = true;
                }
                #[cfg(not(feature = "svg"))]
                {
                    cx.animating = true;
                }
            }
            let r = content_px(&xf, inner, s);
            match &spec.icon {
                #[cfg(feature = "svg")]
                crate::icons::Icon::Svg(svg) => crate::svg::paint_icon(cx, svg, spec, r, color, spin, v.rotate, clip),
                _ => crate::icons::paint_icon(cx.scene, spec, r, color, cx.time, spin, v.rotate, clip),
            }
        }
        Kind::Image(spec) => {
            let p = crate::image::ImagePaint {
                id,
                spec,
                xf: &xf,
                inner,
                pr,
                radii,
                smoothing: v.smoothing,
                clip,
                opacity,
                text_color,
            };
            crate::image::paint_image(cx, p);
        }
        Kind::Canvas(f) => {
            let mut c = CanvasCx {
                rect: xf.apply_rect(&inner),
                time: cx.time,
                scene: cx.scene,
                scale: s,
                clip,
                opacity,
                want_frame: false,
                #[cfg(feature = "vector")]
                atlas: cx.atlas,
                #[cfg(feature = "vector")]
                id,
                #[cfg(feature = "vector")]
                calls: 0,
                #[cfg(feature = "vector")]
                now: cx.now,
            };
            f(&mut c);
            if c.want_frame {
                cx.animating = true;
            }
        }
        _ => {}
    }

    if cx.debug_bounds {
        let c = if cx.hovered.first() == Some(&id) {
            Color::rgba(1.0, 0.35, 0.6, 0.9)
        } else {
            Color::rgba(0.2, 0.85, 1.0, 0.35)
        };
        cx.scene.quad(pr, Corners::ZERO, 0.0, Fill::Solid(Color::TRANSPARENT), 1.0, c, Clip::NONE);
    }

    // --- Kinder ---------------------------------------------------------------------
    let is_scroll = matches!(el.kind, Kind::Scroll { .. });
    let horizontal = matches!(el.kind, Kind::Scroll { x: true });
    let is_list = matches!(el.kind, Kind::VirtualList { .. });
    let has_memo = matches!(el.kind, Kind::Memo(_));
    if !el.children.is_empty() || has_memo {
        let mut cctx = ctx;
        cctx.opacity = opacity;
        cctx.text_color = text_color;
        cctx.parent_region = region;
        cctx.parent_origin = el.rect.origin();
        cctx.xf = xf;
        if let Some(Effect::Shimmer(fx)) = rare.effect
            && !matches!(el.kind, Kind::Text(_))
        {
            cctx.shimmer = Some(ShimmerSpan { fx, left: screen.x, width: screen.w });
        }
        if el.group {
            cctx.group_hovered = ex.map_or(cx.hovered.contains(&id), |ex| is_hovered(cx.hovered, id, ex));
        }
        if el.clip || is_scroll || is_list {
            cctx.clip = if ctx.clip == Rect::EVERYTHING { screen } else { ctx.clip.intersect(&screen) };
            cctx.clip_radius = v.radius.max().min(screen.w.min(screen.h) * 0.5) * xf.scale;
        }
        if is_scroll {
            let off = cx.store.peek(id).and_then(|e| e.scroll.as_ref()).map(|s| s.offset).unwrap_or(0.0) as f32;
            let shift = if horizontal { Point::new(-off, 0.0) } else { Point::new(0.0, -off) };
            cctx.xf = Transform::translate(shift).then(&xf);
        }
        if let Kind::Memo(cell) = &el.kind {
            let c = cell.borrow();
            paint(&c.child, cx, cctx);
        }
        let (from, to) = visible_children(el, &cctx);
        for c in &el.children[from..to] {
            paint(c, cx, cctx);
        }
    }

    if is_scroll || is_list {
        paint_scrollbar(cx, id, screen, horizontal, opacity, clip);
    }
    if !cx.ghost && ex.is_some_and(|e| e.autofocus) {
        let target = cx.regions[regions_from..].iter().find(|r| r.focusable || r.input.is_some()).map(|r| r.id);
        cx.autofocus.push((id, target));
    }
}

/// Spielraum der Binärsuche: Versatz und Skalierung aus dem Visual (bis 16 pt, `layout::sort_axis`)
/// plus Hover-, Aktiv- und Fokus-Effekte bis 48 pt – solche Kinder werden noch gezeichnet.
const CULL_MARGIN: f32 = 64.0;

/// Lange, geordnete Kinderlisten (Spalte, Zeile, Raster): nur die Kinder, die den Clip berühren
/// können – per Binärsuche, statt jedes der 2.000 Kinder einer Liste einzeln zu verwerfen. Was
/// geordnet ist, entscheidet das Layout (`Element::sorted`); die genaue Prüfung macht `paint`.
fn visible_children(el: &Element, cctx: &Ctx) -> (usize, usize) {
    let n = el.children.len();
    let sorted = el.sorted & 0x03;
    if sorted == 0 || cctx.clip == Rect::EVERYTHING || cctx.xf.scale <= 0.0 {
        return (0, n);
    }
    let (xf, clip, y) = (cctx.xf, cctx.clip, sorted == crate::layout::SORTED_Y);
    let (lo, hi) = if y {
        (clip.y - CULL_MARGIN, clip.bottom() + CULL_MARGIN)
    } else {
        (clip.x - CULL_MARGIN, clip.right() + CULL_MARGIN)
    };
    let span = |c: &Element| {
        let r = xf.apply_rect(&c.rect);
        if y { (r.y, r.bottom()) } else { (r.x, r.right()) }
    };
    let from = el.children.partition_point(|c| span(c).1 < lo);
    let to = from + el.children[from..].partition_point(|c| span(c).0 <= hi);
    (from, to)
}

fn paint_scrollbar(cx: &mut PaintCx, id: u64, screen: Rect, horizontal: bool, opacity: f32, clip: Clip) {
    let Some(st) = cx.store.touch(id).and_then(|e| e.scroll.as_ref()) else { return };
    let a = st.bar.value();
    if a <= 0.01 {
        return;
    }
    let Some((track, thumb)) = st.bar_rects(screen, horizontal) else { return };
    // Breit (Zeiger darüber oder Daumen gezogen): Leiste dahinter und kräftigerer Daumen.
    let wide = st.wide.value().clamp(0.0, 1.0);
    let alpha = 0.34 + 0.18 * wide + if st.bar_drag { 0.12 } else { 0.0 };
    let s = cx.scale;
    let radius = (if horizontal { thumb.h } else { thumb.w }) * 0.5 * s;
    if wide > 0.01 {
        let c = cx.theme.foreground.fade(0.07 * wide * a * opacity);
        cx.scene.rect(track.scale(s), radius, c, clip);
    }
    let c = cx.theme.foreground.fade(alpha * a * opacity);
    cx.scene.rect(thumb.scale(s), radius, c, clip);
}

/// Bis zu dieser Abweichung von 1 (Drücken 0.88–0.97, Einblenden 0.95, Hover 1.04) bleiben Schrift
/// und Icons in voller Größe; erst ab [`CONTENT_FOLLOWS`] skalieren sie ganz mit.
const CONTENT_CRISP: f32 = 0.12;
const CONTENT_FOLLOWS: f32 = 0.24;

/// Maßstab für Schrift und Icons unter der Element-Skalierung `scale`.
///
/// Gestauchte Glyphen-Bitmaps und Icons auf halben Pixeln wirken bei 100 % Bildschirmskalierung
/// verwaschen und zittern in jedem Frame der Drück-Animation. Bei kleinen Skalierungen bleibt der
/// Inhalt deshalb in Originalgröße (nur seine Mitte wandert mit und liegt auf ganzen Pixeln);
/// dazwischen geht es stufenlos über, damit z. B. ein Häkchen von 0.45 auf 1 nicht springt.
pub(crate) fn content_scale(scale: f32) -> f32 {
    let d = (1.0 - scale).abs();
    if d <= CONTENT_CRISP {
        1.0
    } else if d >= CONTENT_FOLLOWS {
        scale
    } else {
        1.0 + (scale - 1.0) * (d - CONTENT_CRISP) / (CONTENT_FOLLOWS - CONTENT_CRISP)
    }
}

/// Inhalt `r` (Punkte, vor `xf`) auf dem Bildschirm: Mitte folgt `xf`, Größe nach [`content_scale`].
/// Gibt das Rechteck (Punkte) und den verwendeten Maßstab zurück.
fn content_rect(xf: &Transform, r: Rect) -> (Rect, f32) {
    let g = content_scale(xf.scale);
    let c = xf.apply(r.center());
    let (w, h) = (r.w * g, r.h * g);
    (Rect::new(c.x - w * 0.5, c.y - h * 0.5, w, h), g)
}

/// Wie [`content_rect`], in Pixeln; in voller Größe auf ganze Pixel gelegt.
fn content_px(xf: &Transform, r: Rect, s: f32) -> Rect {
    let (r, g) = content_rect(xf, r);
    if (g - 1.0).abs() > 1e-4 {
        return r.scale(s);
    }
    Rect::new((r.x * s).round(), (r.y * s).round(), r.w * s, r.h * s)
}

/// Zeichnet gesetzten Text. In voller Größe (auch beim Drücken, siehe [`content_scale`]) pixelgenau
/// gerastert; skaliert die Schrift mit, werden die vorhandenen Glyphen nur gestreckt (kein Re-Raster).
pub(crate) fn draw_text(
    cx: &mut PaintCx,
    layout: &TextLayout,
    origin: Point,
    xf: &Transform,
    color: Color,
    clip: Clip,
) {
    draw_text_shaded(cx, layout, origin, xf, color, clip, None);
}

/// Farbe in der Bandmitte: die gewünschte, sonst `foreground` – oder, wenn der Text schon (fast)
/// so hell bzw. dunkel ist, die Grundfarbe halb zum Hintergrund hin.
fn shimmer_peak(fx: &Shimmer, base: Color, opacity: f32, th: &Theme) -> Color {
    if let Some(p) = fx.peak {
        return p.fade(opacity);
    }
    let lightness = |c: Color| c.to_premul_oklab()[0] / c.a.max(1e-3);
    let fg = th.foreground;
    if (lightness(fg) - lightness(base)).abs() < 0.12 {
        base.mix(th.background.fade(base.a), 0.5)
    } else {
        fg.fade(opacity)
    }
}

/// [`draw_text`] mit Farbe je Glyphe: `shade(x)` bekommt die Bildschirm-x-Mitte der Glyphe (pt).
pub(crate) fn draw_text_shaded(
    cx: &mut PaintCx,
    layout: &TextLayout,
    origin: Point,
    xf: &Transform,
    color: Color,
    clip: Clip,
    shade: Option<&dyn Fn(f32) -> Color>,
) {
    if color.a <= 0.001 {
        return;
    }
    let s = cx.scale;
    let (block, g) = content_rect(xf, Rect::new(origin.x, origin.y, layout.size.w, layout.size.h));
    let o = block.origin();
    let scaled = (g - 1.0).abs() > 1e-4;
    let (ox, oy) = if scaled { (0.0, 0.0) } else { ((o.x * s).round(), (o.y * s).round()) };
    // Das Layout merkt sich die Atlas-Einträge je Glyphe und Subpixel-Lage; gültig, solange der
    // Atlas dieselbe Generation hat (nicht geleert, nichts abgewiesen).
    let generation = cx.atlas.generation();
    let (atlas, text, scene) = (&mut *cx.atlas, &mut *cx.text, &mut *cx.scene);
    let resolve = |key: CacheKey| {
        let e = atlas.get_or_insert(hash_of(&key), || {
            text.rasterize(key).map(|r| GlyphBitmap {
                left: r.left,
                top: r.top,
                width: r.width,
                height: r.height,
                color: r.color,
                data: r.data,
            })
        })?;
        Some(GlyphSprite { uv: e.uv, left: e.left, top: e.top, width: e.width, height: e.height, color: e.color })
    };
    layout.draw_glyphs((ox, oy), s, generation, resolve, |x, y, e| {
        let mut r = Rect::new(x as f32, y as f32, e.width as f32, e.height as f32);
        if scaled {
            let rel = r.scale(1.0 / s);
            r = Rect::new(o.x + rel.x * g, o.y + rel.y * g, rel.w * g, rel.h * g).scale(s);
        }
        let c = match shade {
            Some(f) => f((r.x + r.w * 0.5) / s),
            None => color,
        };
        scene.glyph(r, e.uv, c, e.color, clip);
    });
}

#[allow(clippy::too_many_arguments)]
fn paint_input(
    cx: &mut PaintCx,
    id: u64,
    spec: &InputSpec,
    xf: &Transform,
    inner: Rect,
    opacity: f32,
    text_color: Color,
    clip: Clip,
    region: Option<usize>,
    focused: bool,
) {
    // Wert nur leihen statt kopieren: ein Frame ohne Eingabe bleibt allokationsfrei.
    spec.value
        .with(|value| paint_input_value(cx, id, spec, value, xf, inner, opacity, text_color, clip, region, focused));
}

#[allow(clippy::too_many_arguments)]
fn paint_input_value(
    cx: &mut PaintCx,
    id: u64,
    spec: &InputSpec,
    value: &str,
    xf: &Transform,
    inner: Rect,
    opacity: f32,
    text_color: Color,
    clip: Clip,
    region: Option<usize>,
    focused: bool,
) {
    let preedit = if focused { cx.store.input(id).preedit.clone() } else { String::new() };
    let empty = value.is_empty() && preedit.is_empty();
    // IME-Vorschau (noch nicht bestätigt) wird an der Cursorposition eingeblendet.
    let (cursor0, _) = {
        let st = cx.store.input(id);
        (st.cursor.min(value.len()), st.anchor)
    };
    let cursor0 = if value.is_char_boundary(cursor0) { cursor0 } else { value.len() };
    let with_preedit;
    let base: &str = if preedit.is_empty() {
        value
    } else {
        with_preedit = format!("{}{}{}", &value[..cursor0], preedit, &value[cursor0..]);
        &with_preedit
    };
    let masked;
    let shown: &str = if empty {
        &spec.placeholder
    } else if spec.secure {
        masked = crate::input::MASK.to_string().repeat(base.chars().count());
        &masked
    } else {
        base
    };
    let ml = spec.multiline;
    let wrap = if ml { Some((inner.w - 2.0).max(1.0)) } else { None };
    // Bei Passwortfeldern zeigt das Layout die Maske: Klartext-Indizes umrechnen.
    let shift = |i: usize| if !preedit.is_empty() && i >= cursor0 { i + preedit.len() } else { i };
    // Markierungen fett, mit Symbol: dieselben Bereiche wie beim Messen (`InputSpec::spans`), um die
    // IME-Vorschau verschoben; eine, in der gerade komponiert wird, bleibt schlicht.
    let composing_in = |m: &Mark| !preedit.is_empty() && m.range.start < cursor0 && cursor0 < m.range.end;
    let mut spans: Vec<velt_text::TextSpan> = Vec::new();
    if !empty && !spec.secure {
        for m in spec.marks.iter().filter(|m| !composing_in(m)) {
            spec.mark_spans(m, value, &mut spans);
        }
        for t in &mut spans {
            t.range = shift(t.range.start)..shift(t.range.end);
        }
    }
    let layout: Arc<TextLayout> = cx.text.layout_spans(shown, &spec.style, wrap, &spans);
    let to_shown = |i: usize| {
        let i = shift(i);
        if spec.secure { crate::input::value_to_mask(base, i) } else { i }
    };
    let (cursor, anchor, scroll_x, scroll_y, blink_start) = {
        let st = cx.store.input(id);
        let len = value.len();
        if st.cursor == usize::MAX || st.cursor > len || !value.is_char_boundary(st.cursor) {
            st.cursor = len;
            st.anchor = len;
        }
        if st.anchor > len || !value.is_char_boundary(st.anchor) {
            st.anchor = st.cursor;
        }
        if ml {
            // Die Ansicht folgt dem Cursor, sobald er sich bewegt oder der Text sich ändert – nicht
            // in jedem Bild, sonst schöbe sie zurück, was das Mausrad gerade verschoben hat.
            let key = (st.cursor, len);
            if st.followed != key {
                st.followed = key;
                let (_, top, h) = if empty { (0.0, 0.0, layout.size.h) } else { layout.caret(to_shown(st.cursor)) };
                if top - st.scroll_y < 0.0 {
                    st.scroll_y = top;
                }
                if top + h - st.scroll_y > inner.h {
                    st.scroll_y = top + h - inner.h;
                }
            }
            st.scroll_max = (layout.size.h - inner.h).max(0.0);
            st.scroll_y = st.scroll_y.clamp(0.0, st.scroll_max);
            st.scroll_x = 0.0;
        } else {
            let caret_x = if empty { 0.0 } else { layout.caret_x(to_shown(st.cursor)) };
            let w = (inner.w - 2.0).max(1.0);
            if caret_x - st.scroll_x > w {
                st.scroll_x = caret_x - w;
            }
            if caret_x < st.scroll_x {
                st.scroll_x = caret_x;
            }
            if layout.size.w <= w {
                st.scroll_x = 0.0;
            }
        }
        (st.cursor, st.anchor, st.scroll_x, st.scroll_y, st.blink_start)
    };
    let s = cx.scale;
    let origin = if ml {
        Point::new(inner.x, inner.y - scroll_y)
    } else {
        Point::new(inner.x - scroll_x, inner.y + (inner.h - layout.size.h) * 0.5)
    };
    let text_clip = Clip { rect: xf.apply_rect(&inner.outset(1.0)).scale(s).intersect(&clip.rect), radius: 0.0 };
    let sel_color = cx.theme.primary.fade(0.32 * opacity);

    // Markierungen (`marks`) hinter dem Text; ihre Flächen merkt sich die Region für Klicks, ihre
    // Symbole kommen nach dem Text.
    let mut mark_rects = Vec::new();
    let mut mark_icons: Vec<(crate::icons::Icon, Rect)> = Vec::new();
    if !empty && !spec.secure {
        let icon_size = (spec.style.size * crate::element::MARK_ICON_SCALE).round();
        for (i, mark) in spec.marks.iter().enumerate() {
            let color = mark.fill;
            let (a0, b0) = (mark.range.start, mark.range.end.min(value.len()));
            if a0 >= b0 || !value.is_char_boundary(a0) || !value.is_char_boundary(b0) {
                continue;
            }
            let plain = composing_in(mark);
            let icon = mark.icon.filter(|_| !plain);
            let last = value[a0..b0].chars().next_back().map_or(0, char::len_utf8);
            // Ohne gezeichnetes letztes Zeichen endet die Fläche kurz hinter dessen Anfang.
            let end_at = (mark.hide_end && !plain).then(|| to_shown(b0 - last));
            let (a, b) = (to_shown(a0), to_shown(b0));
            let mut pill = |x0: f32, x1: f32, top: f32, h: f32, first: bool| {
                let inset = ((h - spec.style.size * 1.35) * 0.5).clamp(0.0, 4.0);
                // Mit Symbol beginnt die Fläche am Zeichen selbst (der Platz dafür liegt dahinter) –
                // sonst rückte sie dem Wort davor zu nahe.
                let left = if first && icon.is_some() { 1.0 } else { 3.0 };
                let r = Rect::new(origin.x + x0 - left, origin.y + top + inset, x1 - x0 + left + 3.0, h - 2.0 * inset);
                let screen = xf.apply_rect(&r);
                cx.scene.rect(screen.scale(s), 4.0 * s, color.fade(opacity), text_clip);
                mark_rects.push((i, screen));
                if first && let Some(ic) = icon {
                    let y = origin.y + top + (h - icon_size) * 0.5;
                    mark_icons.push((ic, Rect::new(origin.x + x0 + 3.0, y, icon_size, icon_size)));
                }
            };
            if ml {
                for (li, l) in layout.lines.iter().enumerate() {
                    let (sa, sb) = (a.max(l.start), b.min(l.end));
                    if sa < sb {
                        let x1 = match end_at {
                            Some(e) if sb == b && e >= sa => layout.x_in_line(li, e) + 1.0,
                            _ => layout.x_in_line(li, sb),
                        };
                        pill(layout.x_in_line(li, sa), x1, l.top, l.height, sa == a);
                    }
                }
            } else {
                let x1 = end_at.map_or_else(|| layout.caret_x(b), |e| layout.caret_x(e) + 1.0);
                pill(layout.caret_x(a), x1, 0.0, layout.size.h, true);
            }
        }
    }

    if focused && !empty && cursor != anchor {
        let (a, b) = (to_shown(cursor.min(anchor)), to_shown(cursor.max(anchor)));
        if ml {
            for (li, l) in layout.lines.iter().enumerate() {
                let (sa, sb) = (a.max(l.start), b.min(l.end));
                let spans_break = a <= l.end && b > l.end;
                if sa > sb || (sa == sb && !spans_break) {
                    continue;
                }
                let x0 = layout.x_in_line(li, sa);
                let x1 = layout.x_in_line(li, sb) + if spans_break { 5.0 } else { 0.0 };
                let r =
                    xf.apply_rect(&Rect::new(origin.x + x0, origin.y + l.top, (x1 - x0).max(2.0), l.height)).scale(s);
                cx.scene.rect(r, 2.0 * s, sel_color, text_clip);
            }
        } else {
            let (x0, x1) = (layout.caret_x(a), layout.caret_x(b));
            let sel = xf.apply_rect(&Rect::new(origin.x + x0, origin.y, x1 - x0, layout.size.h)).scale(s);
            cx.scene.rect(sel, 3.0 * s, sel_color, text_clip);
        }
    }
    let color = if empty { cx.theme.muted_foreground } else { text_color };
    draw_text(cx, &layout, origin, xf, color.fade(opacity), text_clip);
    for (ic, r) in mark_icons {
        let spec = crate::icons::IconSpec { icon: ic, size: r.w, stroke: 1.75, color: None };
        let r = xf.apply_rect(&r).scale(s);
        let c = text_color.fade(opacity);
        match &ic {
            #[cfg(feature = "svg")]
            crate::icons::Icon::Svg(svg) => crate::svg::paint_icon(cx, svg, &spec, r, c, false, 0.0, text_clip),
            _ => crate::icons::paint_icon(cx.scene, &spec, r, c, cx.time, false, 0.0, text_clip),
        }
    }

    // IME-Vorschau unterstreichen.
    if !preedit.is_empty() && !spec.secure {
        let (pa, pb) = (cursor0, cursor0 + preedit.len());
        let li = layout.line_of(pa);
        if let Some(l) = layout.lines.get(li) {
            let (x0, x1) = (layout.x_in_line(li, pa), layout.x_in_line(li, pb.min(l.end)));
            let y = if ml { l.top + l.height - 2.0 } else { layout.size.h - 1.0 };
            let r = xf.apply_rect(&Rect::new(origin.x + x0, origin.y + y, (x1 - x0).max(1.0), 1.25)).scale(s);
            cx.scene.rect(r, 0.0, text_color.fade(opacity * 0.85), text_clip);
        }
    }

    if focused {
        let elapsed = cx.now.duration_since(blink_start).as_millis() as u64;
        let phase = elapsed / 530;
        if phase.is_multiple_of(2) {
            let ci = to_shown(cursor) + if spec.secure { 0 } else { preedit.len() };
            let (x, top, h) = if empty {
                (0.0, 0.0, layout.size.h.min(spec.style.size * spec.style.line_height + 2.0))
            } else if ml {
                layout.caret(ci)
            } else {
                (layout.caret_x(ci), 0.0, layout.size.h)
            };
            let caret = xf.apply_rect(&Rect::new(origin.x + x - 0.75, origin.y + top + 1.5, 1.5, h - 3.0)).scale(s);
            cx.scene.rect(caret, 0.75 * s, cx.theme.primary.fade(opacity), text_clip);
        }
        cx.wake_at(blink_start + Duration::from_millis((phase + 1) * 530));
    }

    if let Some(ri) = region
        && cx.regions[ri].id == id
    {
        let o = xf.apply(origin);
        cx.regions[ri].input = Some(InputInfo {
            value: spec.value,
            layout,
            text_origin_x: o.x,
            text_origin_y: o.y,
            multiline: ml,
            submit_on_enter: spec.submit_on_enter,
            empty: value.is_empty(),
            on_submit: spec.on_submit.clone(),
            on_change: spec.on_change.clone(),
            on_blur: spec.on_blur.clone(),
            pass_arrows: spec.pass_arrows,
            on_paste: spec.on_paste.clone(),
            secure: spec.secure,
            marks: mark_rects,
            on_mark_click: spec.on_mark_click.clone(),
        });
    }
}

/// Deckkraft eines pulsierenden Lade-Platzhalters zur Zeit `t` (s): eine weiche Welle zwischen
/// 100 % und 55 % in 2,4 s, wie T3 Code. Der Betrag eines Sinus (vorher, ~1 s) hatte am Tiefpunkt
/// einen Knick und wirkte hektisch. Alle Platzhalter teilen die Uhr, also pulsieren sie gemeinsam.
pub(crate) fn pulse_wave(t: f32) -> f32 {
    const PERIOD: f32 = 2.4;
    const LOW: f32 = 0.55;
    let phase = (t / PERIOD).fract() * std::f32::consts::TAU;
    LOW + (1.0 - LOW) * (0.5 + 0.5 * phase.cos())
}

#[cfg(test)]
mod pulse_tests {
    use super::pulse_wave;

    #[test]
    fn pulse_is_a_slow_soft_wave() {
        assert!((pulse_wave(0.0) - 1.0).abs() < 1e-5, "starts full");
        assert!((pulse_wave(1.2) - 0.55).abs() < 1e-4, "lowest at half the period");
        assert!((pulse_wave(2.4) - 1.0).abs() < 1e-4, "back after 2.4 s");
        // No kink: the change between neighbouring frames stays small everywhere.
        let mut prev = pulse_wave(0.0);
        for i in 1..=240 {
            let v = pulse_wave(i as f32 / 100.0);
            assert!((v - prev).abs() < 0.02, "jump at {i}");
            prev = v;
        }
    }
}
