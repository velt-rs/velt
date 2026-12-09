//! Die UI-Laufzeit: baut (nur wenn nötig) neu, layoutet, zeichnet und verteilt Events.
//!
//! Frame-Pipeline:  Timer → Theme/Scroll-Physik → Build (nur bei Änderung) → Layout →
//! Paint (Federn, Hit-Regionen) → Hover-Abgleich. Kein Event + keine Animation = kein Frame.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;
use std::time::{Duration, Instant};
use velt_core::{Edges, FxHashMap, Point, Rect, Size};
use velt_render::{GlyphAtlas, RenderStats, Scene};
use velt_text::TextSystem;

use crate::clipboard;
use crate::component;
use crate::element::{Element, Kind, resolve_text};
use crate::input::*;
use crate::inspector;
use crate::layout::{LayoutCx, PortalRef, arrange, layout_root, measure_free};
use crate::overlay::{Anchor, place_portal};
use crate::paint::{Ctx, PaintCx, paint};
use crate::state::StateStore;
use crate::style::{Cursor, TextProps};
use crate::theme::{self, Theme};

const ROOT_ID: u64 = 0x5645_4c54; // "VELT"
const OVERLAY_ID: u64 = 0x494e_5350; // "INSP"

/// Zahlen für den Inspector (und für eigene Anzeigen).
#[derive(Clone, Copy, Debug, Default)]
pub struct FrameStats {
    pub fps: f32,
    /// CPU-Zeit des letzten Frames: Build + Layout + Paint + GPU-Submit.
    pub cpu_ms: f32,
    pub build_us: u32,
    pub layout_us: u32,
    pub paint_us: u32,
    pub render_us: u32,
    pub rebuilt: bool,
    pub elements: u32,
    pub regions: u32,
    pub instances: u32,
    pub draw_calls: u32,
    pub passes: u32,
    pub atlas_glyphs: u32,
    pub text_cached: u32,
    pub fonts: u32,
    pub font_ms: f32,
    pub startup_ms: f32,
    pub frame: u64,
    pub idle: bool,
}

/// Kontext für die View-Funktion.
pub struct Cx<'a> {
    stats: &'a FrameStats,
    viewport: Size,
    window: WindowMetrics,
    time: f32,
}

impl Cx<'_> {
    pub fn stats(&self) -> &FrameStats {
        self.stats
    }
    pub fn viewport(&self) -> Size {
        self.viewport
    }
    /// Echtzeit-Geometrie & Status des nativen Fensters (SafeArea, Traffic-Lights, Eckenradius …).
    pub fn window(&self) -> WindowMetrics {
        self.window
    }
    /// Sichere Ränder (Titelleiste/Ampeln, Notch, OS-Insets).
    pub fn safe_area(&self) -> Edges {
        self.window.safe_area
    }
    /// Exakte Position & Größe der Fenster-Buttons (macOS: Rot/Gelb/Grün).
    pub fn window_controls(&self) -> Rect {
        self.window.window_controls
    }
    /// Nativer Fenster-Eckenradius in pt (0 im Vollbild).
    pub fn corner_radius(&self) -> f32 {
        self.window.corner_radius
    }
    pub fn is_fullscreen(&self) -> bool {
        self.window.fullscreen
    }
    pub fn is_focused(&self) -> bool {
        self.window.focused
    }
    pub fn system_dark(&self) -> bool {
        self.window.system_dark
    }
    /// Sekunden seit Start.
    pub fn time(&self) -> f32 {
        self.time
    }
    pub fn theme(&self) -> Theme {
        theme::theme()
    }
}

type Timer = (Instant, Box<dyn FnOnce()>);

thread_local! {
    static TIMERS: RefCell<Vec<Timer>> = const { RefCell::new(Vec::new()) };
    static WANT_FRAME: Cell<bool> = const { Cell::new(false) };
    static ACTIONS: RefCell<Vec<WindowAction>> = const { RefCell::new(Vec::new()) };
    static TOGGLE_INSPECTOR: Cell<bool> = const { Cell::new(false) };
    static WINDOW_METRICS: Cell<WindowMetrics> = Cell::new(WindowMetrics::default());
}

/// Aktuelle Fenster-Metriken (SafeArea, Traffic-Lights, Eckenradius, Fokus, Vollbild).
pub fn window_metrics() -> WindowMetrics {
    WINDOW_METRICS.with(|m| m.get())
}

/// Inspector ein-/ausblenden (wie ⌘⇧I).
pub fn toggle_inspector() {
    TOGGLE_INSPECTOR.with(|t| t.set(true));
    request_frame();
}

/// Funktion nach `after` auf dem UI-Thread ausführen.
pub fn set_timeout(after: Duration, f: impl FnOnce() + 'static) {
    TIMERS.with(|t| t.borrow_mut().push((Instant::now() + after, Box::new(f))));
}

/// Nächsten Frame anfordern (ohne Rebuild).
pub fn request_frame() {
    WANT_FRAME.with(|w| w.set(true));
}

/// View im nächsten Frame neu bauen (für Dauer-Animationen, die vom Build abhängen).
pub fn request_rebuild() {
    velt_core::mark_dirty();
}

/// Fenster-Aktion auslösen (z. B. aus einem Button).
pub fn window_action(a: WindowAction) {
    ACTIONS.with(|q| q.borrow_mut().push(a));
}

struct Pressed {
    id: u64,
    region: HitRegion,
    start: Point,
    last: Point,
    clicks: u32,
}

pub struct Ui {
    pub text: TextSystem,
    store: StateStore,
    root: Option<Element>,
    overlay: Option<Element>,
    portals: Vec<PortalRef>,
    portal_anchors: FxHashMap<u64, Rect>,
    regions: Vec<HitRegion>,
    key_handlers: Vec<crate::element::KeyFn>,
    hovered: Vec<u64>,
    hover_tip: Option<(u64, Rc<str>, Rect, Instant)>,
    pointer: Option<Point>,
    pressed: Option<Pressed>,
    focused: Option<u64>,
    modifiers: Modifiers,
    cursor: Cursor,
    viewport: Size,
    scale: f32,
    window: WindowMetrics,
    last_frame: Option<Instant>,
    animating: bool,
    needs_paint: bool,
    needs_layout: bool,
    resized: bool,
    wakeup: Option<Instant>,
    start: Instant,
    /// Inspector-Overlay (⌘⇧I / F12).
    pub inspector: bool,
    /// Layout-Rahmen aller Elemente (⌘⇧B).
    pub debug_bounds: bool,
    /// Feste Zeitschritte (Headless/Tests: deterministische Animationen).
    pub fixed_dt: Option<f32>,
    stats: FrameStats,
    history: VecDeque<f32>,
    stamps: VecDeque<Instant>,
    last_click: Option<(Instant, u64, u32)>,
    actions: Vec<WindowAction>,
    hot_gen: u64,
}

impl Ui {
    pub fn new(text: TextSystem) -> Self {
        let mut stats = FrameStats { fonts: text.font_count() as u32, font_ms: text.load_ms, ..Default::default() };
        stats.idle = true;
        Self {
            text,
            store: StateStore::default(),
            root: None,
            overlay: None,
            portals: Vec::new(),
            portal_anchors: FxHashMap::default(),
            regions: Vec::new(),
            key_handlers: Vec::new(),
            hovered: Vec::new(),
            hover_tip: None,
            pointer: None,
            pressed: None,
            focused: None,
            modifiers: Modifiers::default(),
            cursor: Cursor::Default,
            viewport: Size::new(800.0, 600.0),
            scale: 1.0,
            window: WindowMetrics::default(),
            last_frame: None,
            animating: false,
            needs_paint: true,
            needs_layout: true,
            resized: false,
            wakeup: None,
            start: Instant::now(),
            inspector: false,
            debug_bounds: false,
            fixed_dt: None,
            stats,
            history: VecDeque::with_capacity(160),
            stamps: VecDeque::with_capacity(256),
            last_click: None,
            actions: Vec::new(),
            hot_gen: velt_core::hot::generation(),
        }
    }

    // ------------------------------------------------------------------ Zustand

    pub fn set_viewport(&mut self, size: Size, scale: f32) {
        if size != self.viewport || scale != self.scale {
            self.resized = true;
            self.needs_paint = true;
            self.needs_layout = true;
            velt_core::mark_dirty();
        }
        self.viewport = size;
        self.scale = scale;
    }

    /// Aktualisiert Echtzeit-Fenstermetriken (SafeArea, Traffic-Lights, Eckenradius, Fokus, Vollbild).
    pub fn set_window_metrics(&mut self, m: WindowMetrics) {
        if m != self.window {
            self.window = m;
            WINDOW_METRICS.with(|w| w.set(m));
            self.needs_layout = true;
            self.needs_paint = true;
            velt_core::mark_dirty();
        }
    }

    pub fn window_metrics(&self) -> WindowMetrics {
        self.window
    }

    pub fn viewport(&self) -> Size {
        self.viewport
    }

    pub fn scale(&self) -> f32 {
        self.scale
    }

    /// Muss ein Frame gezeichnet werden?
    pub fn needs_frame(&self) -> bool {
        self.needs_paint
            || self.animating
            || self.root.is_none()
            || velt_core::is_dirty()
            || velt_core::hot::generation() != self.hot_gen
            || WANT_FRAME.with(|w| w.get())
            || ACTIONS.with(|a| !a.borrow().is_empty())
    }

    /// Wann soll die Shell spätestens wieder aufwachen (Cursor-Blinken, Timer, Scrollbar)?
    pub fn next_wakeup(&self) -> Option<Instant> {
        let timer = TIMERS.with(|t| t.borrow().iter().map(|(at, _)| *at).min());
        match (self.wakeup, timer) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        }
    }

    pub fn cursor(&self) -> Cursor {
        self.cursor
    }

    pub fn stats(&self) -> &FrameStats {
        &self.stats
    }

    pub fn take_actions(&mut self) -> Vec<WindowAction> {
        let mut out = std::mem::take(&mut self.actions);
        ACTIONS.with(|q| out.append(&mut q.borrow_mut()));
        out
    }

    pub fn set_startup_ms(&mut self, ms: f32) {
        self.stats.startup_ms = ms;
    }

    /// Fallback-Schriften aus dem Hintergrund-Thread einmischen (Atlas bleibt gültig).
    pub fn merge_fonts(&mut self, db: velt_text::cosmic_text::fontdb::Database) {
        self.text.merge_fonts(db);
        self.stats.fonts = self.text.font_count() as u32;
        if let Some(root) = &mut self.root {
            clear_text(root);
        }
        self.needs_layout = true;
        self.needs_paint = true;
    }

    // ------------------------------------------------------------------ Frame

    /// Ein kompletter Frame in `scene`.
    pub fn frame(&mut self, view: &mut dyn FnMut(&mut Cx) -> Element, scene: &mut Scene, atlas: &mut GlyphAtlas) {
        let now = Instant::now();
        let dt = match (self.fixed_dt, self.last_frame) {
            (Some(dt), _) => dt,
            (None, Some(t)) if self.animating => now.duration_since(t).as_secs_f32().clamp(1.0 / 500.0, 1.0 / 24.0),
            _ => 1.0 / 120.0,
        };
        self.last_frame = Some(now);
        self.needs_paint = false;
        WANT_FRAME.with(|w| w.set(false));
        if TOGGLE_INSPECTOR.with(|t| t.replace(false)) {
            self.inspector = !self.inspector;
        }
        self.run_timers(now);

        let theme_wake = theme::poll_theme_file(now);
        let theme_anim = theme::step_theme(dt);
        let (scroll_anim, virtual_scroll_anim, scroll_wake) = self.store.step_scrolls(dt, now);
        let time = now.duration_since(self.start).as_secs_f32();

        // 1) Build – nur wenn sich Zustand, Theme oder Live-Hot-Patch geändert hat.
        let cur_hot_gen = velt_core::hot::generation();
        let hot_changed = cur_hot_gen != self.hot_gen;
        self.hot_gen = cur_hot_gen;
        let rebuild = velt_core::take_dirty() || self.root.is_none() || theme_anim || hot_changed;
        self.stats.rebuilt = rebuild;
        if rebuild {
            let t = Instant::now();
            component::begin_build();
            WINDOW_METRICS.with(|w| w.set(self.window));
            let mut cx = Cx { stats: &self.stats, viewport: self.viewport, window: self.window, time };
            let mut el = view(&mut cx);
            resolve_text(&mut el, &TextProps::default());
            self.root = Some(el);
            self.stats.build_us = t.elapsed().as_micros() as u32;
        } else {
            self.stats.build_us = 0;
        }

        // 2) Layout – nur wenn Baum neu gebaut, Größe geändert oder eine virtuelle Liste scrollt.
        let t = Instant::now();
        self.store.frame += 1;
        let run_layout = rebuild || self.resized || virtual_scroll_anim || self.needs_layout;
        self.needs_layout = false;
        let mut lcx = LayoutCx::new(&mut self.text, &mut self.store);
        if run_layout {
            if let Some(root) = &mut self.root {
                layout_root(root, self.viewport, ROOT_ID, &mut lcx);
            }
            self.portals = std::mem::take(&mut lcx.portals);
            self.stats.elements = lcx.count as u32;
        }
        self.overlay = if self.inspector {
            let mut o = inspector::view(&self.stats, &self.history, self.window);
            resolve_text(&mut o, &TextProps::default());
            layout_root(&mut o, self.viewport, OVERLAY_ID, &mut lcx);
            Some(o)
        } else {
            None
        };
        self.stats.layout_us = if run_layout || self.inspector { t.elapsed().as_micros() as u32 } else { 0 };

        // 3) Paint
        let t = Instant::now();
        let th = theme::theme();
        scene.reset(th.background);
        self.regions.clear();
        self.key_handlers.clear();
        self.portal_anchors.clear();
        let mut pcx = PaintCx {
            scene,
            atlas,
            text: &mut self.text,
            store: &mut self.store,
            regions: &mut self.regions,
            key_handlers: &mut self.key_handlers,
            portal_anchors: &mut self.portal_anchors,
            hovered: &self.hovered,
            pressed: self.pressed.as_ref().map(|p| p.id),
            focused: self.focused,
            scale: self.scale,
            dt,
            snap_layout: self.resized,
            animating: false,
            wakeup: None,
            now,
            time,
            debug_bounds: self.debug_bounds,
            theme: th,
        };
        if let Some(root) = &self.root {
            paint(root, &mut pcx, Ctx::root(th.foreground));
        }
        let mut paint_anim = pcx.animating;
        let mut paint_wake = pcx.wakeup;

        // 3b) Portale (Popover, Dropdown, Dialog, Command-Palette) oben drüber layouten & zeichnen.
        if !self.portals.is_empty()
            && let Some(mut root_el) = self.root.take()
        {
            let portals = std::mem::take(&mut self.portals);
            for pref in &portals {
                let anchor_rect = self.portal_anchors.get(&pref.anchor).copied().unwrap_or(Rect::ZERO);
                with_path_mut(&mut root_el, &pref.path, &mut |portal_el| {
                    let spec = match &portal_el.kind {
                        Kind::Portal(s) => **s,
                        _ => return,
                    };
                    if let Some(content) = portal_el.children.first_mut() {
                        content.id = pref.id;
                        let mut plcx = LayoutCx::new(&mut self.text, &mut self.store);
                        let avail = match spec.anchor {
                            Anchor::Viewport => self.viewport,
                            _ => Size::new(self.viewport.w - 16.0, self.viewport.h - 16.0),
                        };
                        let measured = match spec.anchor {
                            Anchor::Viewport => self.viewport,
                            _ => measure_free(content, avail, &mut plcx),
                        };
                        let placed = place_portal(&spec, anchor_rect, measured, self.viewport);
                        arrange(content, placed, &mut plcx);
                    }
                    if let Some(content) = portal_el.children.first() {
                        let mut ppcx = PaintCx {
                            scene,
                            atlas,
                            text: &mut self.text,
                            store: &mut self.store,
                            regions: &mut self.regions,
                            key_handlers: &mut self.key_handlers,
                            portal_anchors: &mut self.portal_anchors,
                            hovered: &self.hovered,
                            pressed: self.pressed.as_ref().map(|p| p.id),
                            focused: self.focused,
                            scale: self.scale,
                            dt,
                            snap_layout: self.resized,
                            animating: false,
                            wakeup: None,
                            now,
                            time,
                            debug_bounds: self.debug_bounds,
                            theme: th,
                        };
                        paint(content, &mut ppcx, Ctx::root(th.foreground));
                        paint_anim |= ppcx.animating;
                        if let Some(w) = ppcx.wakeup {
                            paint_wake = Some(paint_wake.map_or(w, |a| a.min(w)));
                        }
                    }
                });
            }
            self.portals = portals;
            self.root = Some(root_el);
        }

        // 3c) Tooltip bei kurzem Hover-Stillstand.
        if let Some((_, ref tip_text, anchor, since)) = self.hover_tip {
            let show_at = since + Duration::from_millis(420);
            if now >= show_at {
                let mut tip = tooltip_element(tip_text, th);
                resolve_text(&mut tip, &TextProps::default());
                let mut tlcx = LayoutCx::new(&mut self.text, &mut self.store);
                let sz = measure_free(&mut tip, Size::new(280.0, 120.0), &mut tlcx);
                let placed = place_portal(
                    &crate::overlay::PortalSpec {
                        anchor: Anchor::Parent,
                        placement: crate::overlay::Placement::TopCenter,
                        offset: 6.0,
                        modal: false,
                    },
                    anchor,
                    sz,
                    self.viewport,
                );
                tip.id = 0x5449_5000;
                arrange(&mut tip, placed, &mut tlcx);
                let mut tpcx = PaintCx {
                    scene,
                    atlas,
                    text: &mut self.text,
                    store: &mut self.store,
                    regions: &mut self.regions,
                    key_handlers: &mut self.key_handlers,
                    portal_anchors: &mut self.portal_anchors,
                    hovered: &self.hovered,
                    pressed: None,
                    focused: None,
                    scale: self.scale,
                    dt,
                    snap_layout: true,
                    animating: false,
                    wakeup: None,
                    now,
                    time,
                    debug_bounds: false,
                    theme: th,
                };
                paint(&tip, &mut tpcx, Ctx::root(th.foreground));
            } else {
                paint_wake = Some(paint_wake.map_or(show_at, |a| a.min(show_at)));
            }
        }

        if let Some(o) = &self.overlay {
            let mut opcx = PaintCx {
                scene,
                atlas,
                text: &mut self.text,
                store: &mut self.store,
                regions: &mut self.regions,
                key_handlers: &mut self.key_handlers,
                portal_anchors: &mut self.portal_anchors,
                hovered: &self.hovered,
                pressed: self.pressed.as_ref().map(|p| p.id),
                focused: self.focused,
                scale: self.scale,
                dt,
                snap_layout: self.resized,
                animating: false,
                wakeup: None,
                now,
                time,
                debug_bounds: self.debug_bounds,
                theme: th,
            };
            paint(o, &mut opcx, Ctx::root(th.foreground));
            paint_anim |= opcx.animating;
            if let Some(w) = opcx.wakeup {
                paint_wake = Some(paint_wake.map_or(w, |a| a.min(w)));
            }
        }
        self.stats.paint_us = t.elapsed().as_micros() as u32;
        self.stats.regions = self.regions.len() as u32;
        self.resized = false;

        // 4) Hover mit den neuen Regionen abgleichen (Inhalt kann unter der Maus wegscrollen).
        let hover_changed = self.update_hover();

        self.store.gc();
        self.text.end_frame();
        self.stats.text_cached = self.text.stats.cached as u32;
        self.stats.atlas_glyphs = atlas_count(atlas);

        let want = WANT_FRAME.with(|w| w.replace(false));
        self.animating = theme_anim || scroll_anim || paint_anim || want || hover_changed;
        self.wakeup = [paint_wake, scroll_wake, theme_wake].into_iter().flatten().min();
        if self.inspector {
            let refresh = now + Duration::from_millis(500);
            self.wakeup = Some(self.wakeup.map_or(refresh, |w| w.min(refresh)));
        }

        // FPS über die letzte Sekunde.
        self.stamps.push_back(now);
        while self.stamps.front().is_some_and(|t| now.duration_since(*t) > Duration::from_secs(1)) {
            self.stamps.pop_front();
        }
        self.stats.fps = self.stamps.len() as f32;
        self.stats.frame += 1;
        self.stats.idle = false;
    }

    /// Von der Shell nach dem GPU-Submit gemeldet.
    pub fn report_render(&mut self, r: RenderStats, render_us: u32) {
        self.stats.render_us = render_us;
        self.stats.instances = r.instances;
        self.stats.draw_calls = r.draw_calls;
        self.stats.passes = r.passes;
        let s = &self.stats;
        let cpu = (s.build_us + s.layout_us + s.paint_us + s.render_us) as f32 / 1000.0;
        self.stats.cpu_ms = cpu;
        if self.history.len() >= 150 {
            self.history.pop_front();
        }
        self.history.push_back(cpu);
    }

    fn run_timers(&mut self, now: Instant) {
        let due: Vec<Timer> = TIMERS.with(|t| {
            let mut t = t.borrow_mut();
            let (due, rest): (Vec<_>, Vec<_>) = t.drain(..).partition(|(at, _)| *at <= now);
            *t = rest;
            due
        });
        for (_, f) in due {
            f();
        }
    }

    // ------------------------------------------------------------------ Hit-Test

    fn hit(&self, p: Point) -> Option<usize> {
        self.regions.iter().rposition(|r| r.rect.contains(p) && r.clip.contains(p))
    }

    fn chain(&self, top: Option<usize>) -> Vec<usize> {
        let mut v = Vec::with_capacity(8);
        let mut c = top;
        while let Some(i) = c {
            v.push(i);
            c = self.regions[i].parent;
        }
        v
    }

    fn region_by_id(&self, id: u64) -> Option<&HitRegion> {
        self.regions.iter().rev().find(|r| r.id == id)
    }

    fn update_hover(&mut self) -> bool {
        let chain = match self.pointer {
            Some(p) => self.chain(self.hit(p)),
            None => Vec::new(),
        };
        let ids: Vec<u64> = chain.iter().map(|&i| self.regions[i].id).collect();
        self.cursor = chain.iter().find_map(|&i| self.regions[i].cursor).unwrap_or(Cursor::Default);
        if let Some(p) = &self.pressed
            && p.region.handlers.drag.is_some() {
                self.cursor = p.region.cursor.unwrap_or(self.cursor);
            }
        let tip_hit = chain.iter().find_map(|&i| {
            let r = &self.regions[i];
            r.tooltip.as_ref().map(|t| (r.id, t.clone(), r.rect))
        });
        match (&self.hover_tip, tip_hit) {
            (Some((old_id, _, _, _)), Some((new_id, txt, rect))) if *old_id == new_id => {
                if let Some(ht) = &mut self.hover_tip {
                    ht.1 = txt;
                    ht.2 = rect;
                }
            }
            (_, Some((new_id, txt, rect))) => {
                self.hover_tip = Some((new_id, txt, rect, Instant::now()));
            }
            (_, None) => {
                self.hover_tip = None;
            }
        }
        if ids == self.hovered {
            return false;
        }
        let mut calls: Vec<(crate::element::HoverFn, bool)> = Vec::new();
        for id in &self.hovered {
            if !ids.contains(id)
                && let Some(h) = self.region_by_id(*id).and_then(|r| r.handlers.hover.clone()) {
                    calls.push((h, false));
                }
        }
        for &i in &chain {
            let r = &self.regions[i];
            if !self.hovered.contains(&r.id)
                && let Some(h) = r.handlers.hover.clone() {
                    calls.push((h, true));
                }
        }
        self.hovered = ids;
        for (h, on) in calls {
            h(on);
        }
        true
    }

    fn event(&self, region: &HitRegion, pos: Point, delta: Point, total: Point, phase: DragPhase, clicks: u32) -> EventCx {
        EventCx {
            pos,
            local: Point::new(pos.x - region.rect.x, pos.y - region.rect.y),
            rect: region.rect,
            delta,
            total,
            phase,
            modifiers: self.modifiers,
            click_count: clicks,
        }
    }

    // ------------------------------------------------------------------ Events

    pub fn modifiers_changed(&mut self, m: Modifiers) {
        self.modifiers = m;
    }

    pub fn pointer_move(&mut self, p: Point) {
        self.pointer = Some(p);
        if let Some(pr) = &self.pressed {
            let region = pr.region.clone();
            let (start, last, clicks, id) = (pr.start, pr.last, pr.clicks, pr.id);
            if let Some(info) = &region.input {
                let idx = if info.empty { 0 } else { info.layout.hit_index(p.x - info.text_origin_x) };
                let st = self.store.input(id);
                st.cursor = idx;
                st.blink_start = Instant::now();
            }
            if let Some(d) = region.handlers.drag.clone() {
                let ev = self.event(&region, p, p - last, p - start, DragPhase::Move, clicks);
                d(&ev);
            }
            if let Some(pr) = &mut self.pressed {
                pr.last = p;
            }
            self.needs_paint = true;
        }
        if self.update_hover() {
            self.needs_paint = true;
        }
        // Mausbewegung an Regionen mit `on_pointer_move` zustellen (z. B. interaktives Chart-Scrubbing).
        let chain = self.chain(self.hit(p));
        for i in chain {
            let r = &self.regions[i];
            if let Some(f) = r.handlers.pointer_move.clone() {
                let ev = self.event(r, p, Point::ZERO, Point::ZERO, DragPhase::Move, 0);
                f(&ev);
                self.needs_paint = true;
                break;
            }
            if r.opaque {
                break;
            }
        }
    }

    pub fn pointer_leave(&mut self) {
        if self.pressed.is_none() {
            self.pointer = None;
            if self.update_hover() {
                self.needs_paint = true;
            }
        }
    }

    pub fn pointer_down(&mut self, button: MouseButton) {
        let Some(p) = self.pointer else { return };
        self.hover_tip = None;
        if button == MouseButton::Right {
            let chain = self.chain(self.hit(p));
            for &i in &chain {
                let r = &self.regions[i];
                if let Some(f) = r.handlers.context.clone() {
                    let ev = self.event(r, p, Point::ZERO, Point::ZERO, DragPhase::Start, 1);
                    f(&ev);
                    self.needs_paint = true;
                    return;
                }
                if r.opaque {
                    return;
                }
            }
            return;
        }
        if button != MouseButton::Left {
            return;
        }
        let chain = self.chain(self.hit(p));
        let mut target = None;
        for &i in &chain {
            let r = &self.regions[i];
            if r.clickable() {
                target = Some(i);
                break;
            }
            if r.opaque {
                break;
            }
        }
        let new_focus = target.and_then(|i| self.regions[i].input.as_ref().map(|_| self.regions[i].id));
        if new_focus != self.focused {
            self.focused = new_focus;
        }
        self.needs_paint = true;
        let Some(i) = target else { return };
        let region = self.regions[i].clone();
        let now = Instant::now();
        let clicks = match self.last_click {
            Some((t, id, n)) if id == region.id && now.duration_since(t) < Duration::from_millis(400) => n + 1,
            _ => 1,
        };
        self.last_click = Some((now, region.id, clicks));
        if region.drag_window {
            self.actions.push(if clicks == 2 { WindowAction::ToggleMaximize } else { WindowAction::Drag });
            return;
        }
        if let Some(info) = &region.input {
            let len = info.value.with(|v| v.len());
            let idx = if info.empty { 0 } else { info.layout.hit_index(p.x - info.text_origin_x) };
            let shift = self.modifiers.shift;
            let st = self.store.input(region.id);
            if clicks >= 2 {
                st.anchor = 0;
                st.cursor = len;
            } else {
                st.cursor = idx;
                if !shift {
                    st.anchor = idx;
                }
            }
            st.blink_start = now;
        }
        let ev = self.event(&region, p, Point::ZERO, Point::ZERO, DragPhase::Start, clicks);
        if let Some(f) = region.handlers.press.clone() {
            f(&ev);
        }
        if let Some(f) = region.handlers.drag.clone() {
            f(&ev);
        }
        self.pressed = Some(Pressed { id: region.id, region, start: p, last: p, clicks });
    }

    pub fn pointer_up(&mut self, button: MouseButton) {
        if button != MouseButton::Left {
            return;
        }
        let Some(pr) = self.pressed.take() else { return };
        let p = self.pointer.unwrap_or(pr.last);
        let ev = self.event(&pr.region, p, p - pr.last, p - pr.start, DragPhase::End, pr.clicks);
        if let Some(f) = pr.region.handlers.drag.clone() {
            f(&ev);
        }
        let inside = self.region_by_id(pr.id).is_some_and(|r| r.rect.contains(p) && r.clip.contains(p));
        if inside
            && let Some(f) = pr.region.handlers.click.clone() {
                f(&ev);
            }
        self.needs_paint = true;
        self.update_hover();
    }

    /// `delta` wie vom System geliefert (positiv = Inhalt nach unten/rechts).
    pub fn scroll(&mut self, delta: Point, precise: bool, phase: ScrollPhase) {
        let Some(p) = self.pointer else { return };
        let chain = self.chain(self.hit(p));
        for i in chain {
            if self.regions[i].scroll {
                let id = self.regions[i].id;
                let virt = self.regions[i].scroll_virtual;
                self.store.scroll(id).input(-delta.y, precise, phase, Instant::now());
                if virt {
                    self.needs_layout = true;
                }
                self.needs_paint = true;
                return;
            }
            if self.regions[i].opaque {
                return;
            }
        }
    }

    /// Tastatur. Rückgabe: verarbeitet?
    pub fn key(&mut self, ev: KeyEvent) -> bool {
        let m = ev.modifiers;
        if (m.primary() && m.shift && ev.is_char("i")) || ev.key == Key::F(12) {
            self.inspector = !self.inspector;
            self.needs_paint = true;
            return true;
        }
        if m.primary() && m.shift && ev.is_char("b") {
            self.debug_bounds = !self.debug_bounds;
            self.needs_paint = true;
            return true;
        }
        if let Some(fid) = self.focused
            && self.edit_input(fid, &ev)
        {
            return true;
        }
        if ev.key == Key::Tab {
            let focusables: Vec<u64> = self.regions.iter().filter(|r| r.focusable).map(|r| r.id).collect();
            if !focusables.is_empty() {
                let next = match self.focused.and_then(|f| focusables.iter().position(|id| *id == f)) {
                    Some(i) if m.shift => focusables[(i + focusables.len() - 1) % focusables.len()],
                    Some(i) => focusables[(i + 1) % focusables.len()],
                    None if m.shift => *focusables.last().unwrap(),
                    None => focusables[0],
                };
                self.focused = Some(next);
                self.needs_paint = true;
                return true;
            }
        }
        if matches!(ev.key, Key::Enter | Key::Space)
            && let Some(fid) = self.focused
            && let Some(r) = self.region_by_id(fid).cloned()
            && r.input.is_none()
            && let Some(click) = r.handlers.click.clone()
        {
            let ev_cx = self.event(&r, r.rect.center(), Point::ZERO, Point::ZERO, DragPhase::End, 1);
            click(&ev_cx);
            self.needs_paint = true;
            return true;
        }
        let handlers = self.key_handlers.clone();
        for h in handlers.iter().rev() {
            if h(&ev) {
                self.needs_paint = true;
                return true;
            }
        }
        false
    }

    fn edit_input(&mut self, id: u64, ev: &KeyEvent) -> bool {
        let Some(info) = self.region_by_id(id).and_then(|r| r.input.clone()) else {
            self.focused = None;
            return false;
        };
        let m = ev.modifiers;
        let mut text = info.value.get();
        let len = text.len();
        let st = self.store.input(id);
        let mut cur = st.cursor.min(len);
        let mut anc = st.anchor.min(len);
        let (a, b) = (cur.min(anc), cur.max(anc));
        let has_sel = a != b;
        let prev = |s: &str, i: usize| s[..i].char_indices().next_back().map(|(j, _)| j).unwrap_or(0);
        let next = |s: &str, i: usize| s[i..].chars().next().map(|c| i + c.len_utf8()).unwrap_or(s.len());
        let word_start = |s: &str, i: usize| {
            let t = s[..i].trim_end();
            t.rfind(|c: char| c.is_whitespace()).map(|j| j + 1).unwrap_or(0)
        };
        let word_end = |s: &str, i: usize| {
            let rest = &s[i..];
            let skip = rest.len() - rest.trim_start().len();
            rest[skip..].find(|c: char| c.is_whitespace()).map(|j| i + skip + j).unwrap_or(s.len())
        };
        let mut changed = false;
        let mut handled = true;
        match &ev.key {
            Key::Escape => {
                self.focused = None;
                self.needs_paint = true;
                return true;
            }
            Key::Enter => {
                if let Some(f) = &info.on_submit {
                    f(&text);
                }
                return true;
            }
            Key::Tab => return false,
            Key::Backspace => {
                if has_sel {
                    text.replace_range(a..b, "");
                    cur = a;
                } else if m.primary() {
                    text.replace_range(..cur, "");
                    cur = 0;
                } else if m.alt {
                    let w = word_start(&text, cur);
                    text.replace_range(w..cur, "");
                    cur = w;
                } else if cur > 0 {
                    let p = prev(&text, cur);
                    text.replace_range(p..cur, "");
                    cur = p;
                }
                anc = cur;
                changed = true;
            }
            Key::Delete => {
                if has_sel {
                    text.replace_range(a..b, "");
                    cur = a;
                } else if cur < len {
                    let n = next(&text, cur);
                    text.replace_range(cur..n, "");
                }
                anc = cur;
                changed = true;
            }
            Key::Left => {
                cur = if has_sel && !m.shift {
                    a
                } else if m.primary() {
                    0
                } else if m.alt {
                    word_start(&text, cur)
                } else {
                    prev(&text, cur)
                };
                if !m.shift {
                    anc = cur;
                }
            }
            Key::Right => {
                cur = if has_sel && !m.shift {
                    b
                } else if m.primary() {
                    len
                } else if m.alt {
                    word_end(&text, cur)
                } else {
                    next(&text, cur)
                };
                if !m.shift {
                    anc = cur;
                }
            }
            Key::Home | Key::Up => {
                cur = 0;
                if !m.shift {
                    anc = cur;
                }
            }
            Key::End | Key::Down => {
                cur = len;
                if !m.shift {
                    anc = cur;
                }
            }
            Key::Char(c) if m.primary() => match c.to_lowercase().as_str() {
                "a" => {
                    anc = 0;
                    cur = len;
                }
                "c" => {
                    if has_sel {
                        clipboard::set(&text[a..b]);
                    }
                }
                "x" => {
                    if has_sel {
                        clipboard::set(&text[a..b]);
                        text.replace_range(a..b, "");
                        cur = a;
                        anc = a;
                        changed = true;
                    }
                }
                "v" => {
                    if let Some(p) = clipboard::get() {
                        let p = p.replace(['\n', '\r'], " ");
                        text.replace_range(a..b, &p);
                        cur = a + p.len();
                        anc = cur;
                        changed = true;
                    }
                }
                _ => handled = false,
            },
            _ => match &ev.text {
                Some(t) if !t.is_empty() && !m.primary() && !m.ctrl && t.chars().all(|c| !c.is_control()) => {
                    text.replace_range(a..b, t);
                    cur = a + t.len();
                    anc = cur;
                    changed = true;
                }
                _ => handled = false,
            },
        }
        st.cursor = cur;
        st.anchor = anc;
        st.blink_start = Instant::now();
        if changed {
            if let Some(f) = &info.on_change {
                f(&text);
            }
            info.value.set(text);
        }
        self.needs_paint = true;
        handled
    }

    /// Wird ein Textfeld bearbeitet? (Shell aktiviert dann IME.)
    pub fn has_focus(&self) -> bool {
        self.focused.is_some()
    }

    /// Text aus der IME (z. B. Japanisch) einfügen.
    pub fn ime_commit(&mut self, s: &str) {
        if let Some(id) = self.focused {
            let ev = KeyEvent { key: Key::Other, text: Some(s.to_string()), modifiers: Modifiers::default(), repeat: false };
            self.edit_input(id, &ev);
        }
    }

    /// Deterministischer JSON-Dump des gesamten sichtbaren UI-Baums (inkl. offener Portale/Modals)
    /// für KI-Agents & automatisierte Tests (`--dump-tree`).
    pub fn dump_tree_json(&self) -> String {
        let mut out = String::from("{\"viewport\":[");
        out.push_str(&format!("{:.1},{:.1}],\"focused\":", self.viewport.w, self.viewport.h));
        match self.focused {
            Some(id) => out.push_str(&id.to_string()),
            None => out.push_str("null"),
        }
        out.push_str(",\"root\":");
        match &self.root {
            Some(root) => dump_node_json(root, self.focused, &mut out),
            None => out.push_str("null"),
        }
        out.push('}');
        out
    }

    /// Findet das oberste sichtbare Element mit passender `.test_id("…")` und liefert sein Bildschirm-Rechteck (pt).
    pub fn find_by_test_id(&self, tid: &str) -> Option<Rect> {
        let root = self.root.as_ref()?;
        let mut found = None;
        visit_visible(root, &mut |el| {
            if el.extra.as_deref().and_then(|e| e.test_id.as_deref()) == Some(tid) && !el.rect.is_empty() {
                found = Some(el.rect);
            }
        });
        found
    }

    /// Findet das oberste sichtbare Element, dessen Text (oder Placeholder) `needle` enthält.
    pub fn find_by_text(&self, needle: &str) -> Option<Rect> {
        let root = self.root.as_ref()?;
        let mut found = None;
        visit_visible(root, &mut |el| {
            let matches = match &el.kind {
                Kind::Text(s) => s.text.contains(needle),
                Kind::TextInput(s) => s.value.with(|v| v.contains(needle)) || s.placeholder.contains(needle),
                _ => false,
            };
            if matches && !el.rect.is_empty() {
                found = Some(el.rect);
            }
        });
        found
    }
}

fn visit_visible(el: &Element, f: &mut impl FnMut(&Element)) {
    if el.layout.hidden {
        return;
    }
    if let Kind::Memo(cell) = &el.kind {
        visit_visible(&cell.borrow().child, f);
    } else {
        f(el);
    }
    for c in &el.children {
        visit_visible(c, f);
    }
}

fn json_escape(s: &str, out: &mut String) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

fn dump_node_json(el: &Element, focused: Option<u64>, out: &mut String) {
    if let Kind::Memo(cell) = &el.kind {
        dump_node_json(&cell.borrow().child, focused, out);
        return;
    }
    let kind = match &el.kind {
        Kind::Container => "container",
        Kind::Text(_) => "text",
        Kind::Scroll => "scroll",
        Kind::VirtualList { .. } => "virtual_list",
        Kind::TextInput(_) => "input",
        Kind::Canvas(_) => "canvas",
        Kind::Portal(_) => "portal",
        Kind::Icon(_) => "icon",
        Kind::Image(_) => "image",
        Kind::Memo(_) => "memo",
    };
    let tid = el.extra.as_deref().and_then(|e| e.test_id.as_deref());
    let clickable = el.extra.as_deref().is_some_and(|e| e.handlers.click.is_some() || e.handlers.drag.is_some());
    out.push_str(&format!(
        "{{\"id\":{},\"kind\":\"{kind}\",\"rect\":[{:.1},{:.1},{:.1},{:.1}],\"clickable\":{clickable},\"focused\":{}",
        el.id,
        el.rect.x,
        el.rect.y,
        el.rect.w,
        el.rect.h,
        focused == Some(el.id)
    ));
    if let Some(t) = tid {
        out.push_str(",\"test_id\":");
        json_escape(t, out);
    }
    if let Some(n) = el.name {
        out.push_str(",\"name\":");
        json_escape(n, out);
    }
    match &el.kind {
        Kind::Text(s) => {
            out.push_str(",\"text\":");
            json_escape(&s.text, out);
        }
        Kind::TextInput(s) => {
            out.push_str(",\"text\":");
            s.value.with(|v| json_escape(if v.is_empty() { &s.placeholder } else { v }, out));
        }
        _ => {}
    }
    let vis_children: Vec<&Element> = el.children.iter().filter(|c| !c.layout.hidden).collect();
    if !vis_children.is_empty() {
        out.push_str(",\"children\":[");
        for (i, c) in vis_children.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            dump_node_json(c, focused, out);
        }
        out.push(']');
    }
    out.push('}');
}

fn with_path_mut(el: &mut Element, path: &[u32], f: &mut dyn FnMut(&mut Element)) {
    let Some((&first, rest)) = path.split_first() else {
        f(el);
        return;
    };
    if let Kind::Memo(cell) = &el.kind
        && first == 0
    {
        with_path_mut(&mut cell.borrow_mut().child, rest, f);
        return;
    }
    if let Some(child) = el.children.get_mut(first as usize) {
        with_path_mut(child, rest, f);
    }
}

fn tooltip_element(msg: &str, t: Theme) -> Element {
    crate::element::row()
        .px(10.0)
        .py(5.0)
        .squircle(t.radius_sm().max(6.0))
        .bg(t.primary)
        .color(t.primary_foreground)
        .shadows(t.shadow_md())
        .child(crate::element::text(msg).font_size(12.0).medium().nowrap())
}

fn clear_text(el: &mut Element) {
    el.text_layout = None;
    el.measure_cache.clear();
    if let Kind::Memo(cell) = &el.kind {
        let mut c = cell.borrow_mut();
        c.resolved = false;
        c.last_avail = None;
        c.last_rect = None;
        clear_text(&mut c.child);
    }
    for c in &mut el.children {
        clear_text(c);
    }
}

fn atlas_count(atlas: &GlyphAtlas) -> u32 {
    atlas.glyph_count() as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::rc::Rc;
    use std::sync::Mutex;
    use std::time::Instant;
    use velt_core::{Signal, hot};
    use crate::component::{memo, use_state};
    use crate::element::{col, div, grid, row, text};
    use crate::widgets::{button_outline, button_primary, dialog, input, progress};

    static HOT_TEST_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn ergonomic_macros_and_signal_helpers() {
        let n = Signal::new(10i32);
        let open = Signal::new(false);
        assert_eq!(format!("{n}"), "10");

        let dummy_ev = EventCx {
            pos: Point::ZERO,
            local: Point::ZERO,
            rect: Rect::ZERO,
            delta: Point::ZERO,
            total: Point::ZERO,
            phase: crate::input::DragPhase::End,
            modifiers: Modifiers::default(),
            click_count: 1,
        };
        (n.inc())(&dummy_ev);
        assert_eq!(n.get(), 11);
        (n.dec())(&dummy_ev);
        assert_eq!(n.get(), 10);
        (n.add(5))(&dummy_ev);
        assert_eq!(n.get(), 15);
        (n.set_to(0))(&dummy_ev);
        assert_eq!(n.get(), 0);
        (open.toggler())(&dummy_ev);
        assert!(open.get());

        let tree = crate::vstack![
            crate::hstack![text(n), button_primary("OK")],
            crate::zstack![div().size(20.0, 20.0)],
            crate::card_box![text("Card")],
        ];
        assert_eq!(tree.children.len(), 3);
    }

    #[test]
    fn hot_patch_dialog_preserves_open_state_input_and_focus() {
        let _guard = HOT_TEST_LOCK.lock().unwrap();
        hot::clear_patches();
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.fixed_dt = Some(1.0 / 20.0);
        ui.set_viewport(Size::new(900.0, 700.0), 2.0);
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();

        let dialog_open = Signal::new(true);
        let name = Signal::new(String::new());
        let email = Signal::new(String::from("ada@velt.rs"));

        let gap_line_cell = Rc::new(Cell::new(0u32));
        let btn_line_cell = Rc::new(Cell::new(0u32));
        let gap_l = gap_line_cell.clone();
        let btn_l = btn_line_cell.clone();

        let mut view = move |_cx: &mut Cx| {
            gap_l.set(line!() + 2);
            let footer_row = row()
                .gap(8.0)
                .w_full()
                .justify_end()
                .child(button_outline("Abbrechen").test_id("btn-cancel"))
                .child({
                    btn_l.set(line!() + 1);
                    button_primary("Speichern").test_id("btn-save")
                });
            col().full().child(dialog(
                dialog_open,
                "Test-Dialog",
                "Beschreibung",
                col()
                    .gap(8.0)
                    .child(input(name, "Name eingeben").test_id("dlg-name"))
                    .child(input(email, "E-Mail").test_id("dlg-email")),
                footer_row,
            ))
        };

        for _ in 0..8 {
            ui.frame(&mut view, &mut scene, &mut atlas);
        }

        // Fokus ins erste Textfeld setzen & Text tippen
        let inp_rect = ui.find_by_test_id("dlg-name").expect("dlg-name sichtbar");
        ui.pointer_move(inp_rect.center());
        ui.frame(&mut view, &mut scene, &mut atlas);
        ui.pointer_down(MouseButton::Left);
        ui.frame(&mut view, &mut scene, &mut atlas);
        ui.pointer_up(MouseButton::Left);
        ui.frame(&mut view, &mut scene, &mut atlas);
        let focused_before = ui.focused.expect("Textfeld fokussiert");

        for ch in "Hallo Velt".chars() {
            let s = ch.to_string();
            ui.key(KeyEvent { key: Key::Char(s.clone()), text: Some(s), modifiers: Modifiers::default(), repeat: false });
        }
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert_eq!(name.get(), "Hallo Velt");

        let c_before = ui.find_by_test_id("btn-cancel").expect("btn-cancel");
        let s_before = ui.find_by_test_id("btn-save").expect("btn-save");
        let gap_before = s_before.x - c_before.right();
        assert!((gap_before - 8.0).abs() < 1.0, "erwartete Gap ~8pt, war {gap_before}");

        // Echten Quelltext-Diff auf die echten Zeilen anwenden (wie `velt dev` beim Speichern):
        let gap_line = gap_line_cell.get();
        let btn_line = btn_line_cell.get();
        let prefix = "\n".repeat((gap_line - 1) as usize);
        let mid = "\n".repeat((btn_line - gap_line) as usize);
        let base_src = format!("{prefix}.gap(8.0){mid}button_primary(\"Speichern\")");
        let edit_src = format!("{prefix}.gap(28.0){mid}button_primary(\"Jetzt sichern\")");

        let hot_t0 = Instant::now();
        let diff = hot::diff_file(file!(), &base_src, &edit_src);
        let hot::DiffResult::Patched(entries) = diff else {
            panic!("erwartete Zero-Compile-Patch, bekam: {diff:?}");
        };
        hot::apply_patches(entries);

        // Nächster Frame mit aktivem Live-Patch (ohne Neustart!)
        ui.frame(&mut view, &mut scene, &mut atlas);
        let hot_ms = hot_t0.elapsed().as_secs_f32() * 1000.0;
        eprintln!("Hot-Patch Test: UI aktualisiert in {hot_ms:.2} ms bei offenem Dialog + Fokus");

        assert!(dialog_open.get(), "Dialog muss offen bleiben");
        assert_eq!(name.get(), "Hallo Velt", "Eingabe im Textfeld darf nicht verloren gehen");
        assert_eq!(ui.focused, Some(focused_before), "Tastaturfokus muss exakt erhalten bleiben");
        assert!(ui.find_by_text("Jetzt sichern").is_some(), "Button-Label muss live gepatcht sein");

        let c_after = ui.find_by_test_id("btn-cancel").expect("btn-cancel nach Patch");
        let s_after = ui.find_by_test_id("btn-save").expect("btn-save nach Patch");
        let gap_after = s_after.x - c_after.right();
        assert!((gap_after - 28.0).abs() < 1.0, "Abstand muss von 8 auf 28pt gesprungen sein (war {gap_after})");

        hot::clear_patches();
    }

    #[test]
    fn memo_skips_500_cards_on_search_typing_and_keeps_inner_state() {
        let _guard = HOT_TEST_LOCK.lock().unwrap();
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.fixed_dt = Some(1.0 / 120.0);
        ui.set_viewport(Size::new(1200.0, 900.0), 2.0);
        let mut scene = Scene::new();
        let mut atlas = GlyphAtlas::new();

        let search = Signal::new(String::new());
        let reload_cards = Signal::new(0u32);
        let memo_builds = Rc::new(Cell::new(0u32));
        let inner_counter: Rc<Cell<Option<Signal<i32>>>> = Rc::new(Cell::new(None));

        let builds_ref = memo_builds.clone();
        let inner_ref = inner_counter.clone();
        let mut view = move |_cx: &mut Cx| {
            let b = builds_ref.clone();
            let ir = inner_ref.clone();
            col()
                .full()
                .gap(12.0)
                .child(row().child(text(format!("Suche: {}", search.get()))))
                .child(memo("cards-500", move || {
                    b.set(b.get() + 1);
                    let _ver = reload_cards.get();
                    let local_cnt = use_state(|| 42i32);
                    ir.set(Some(local_cnt));
                    grid(3).w_full().gap(8.0).children((0..500).map(|i| {
                        col()
                            .p(8.0)
                            .gap(4.0)
                            .child(text(format!("Karte #{i}")))
                            .child(progress(((i % 90) + 10) as f32 / 100.0))
                    }))
                }))
        };

        // Frame 1: baut die 500 Karten genau 1x
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert_eq!(memo_builds.get(), 1);
        let init_build_us = ui.stats().build_us;
        let init_layout_us = ui.stats().layout_us;
        let inner_sig = inner_counter.get().expect("inner use_state existiert");
        assert_eq!(inner_sig.get(), 42);

        // 8 Tastendrücke ins Suchfeld → 500-Karten-Grid darf NICHT neu bauen!
        let mut sum_build_us = 0u64;
        let mut sum_layout_us = 0u64;
        for ch in "benchmark".chars().take(8) {
            search.update(|s| s.push(ch));
            ui.frame(&mut view, &mut scene, &mut atlas);
            sum_build_us += ui.stats().build_us as u64;
            sum_layout_us += ui.stats().layout_us as u64;
        }
        assert_eq!(memo_builds.get(), 1, "500-Karten-Memo darf beim Tippen im Suchfeld kein einziges Mal neu bauen");
        assert_eq!(inner_sig.get(), 42, "innerer use_state-Slot darf nicht durch GC verloren gehen");
        eprintln!(
            "Memo 500 Karten: Erstbuild {} µs / Layout {} µs → Suchfeld-Tastendruck Ø {} µs Build / {} µs Layout",
            init_build_us,
            init_layout_us,
            sum_build_us / 8,
            sum_layout_us / 8
        );

        // Ändert sich ein Signal INNERHALB des memo, baut es sofort genau 1x neu!
        reload_cards.update(|v| *v += 1);
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert_eq!(memo_builds.get(), 2);
    }
}
