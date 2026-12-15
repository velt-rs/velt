//! Automatische Paint-Replay-Grenzen: rein darstellende, unveränderte Teilbäume (Flächen, Text,
//! Karten …) werden einmal in Scene-Instanzen übersetzt und bei jedem weiteren Frame wieder in
//! die Szene kopiert, statt den Baum erneut zu durchlaufen und Glyphen neu aufzulösen.
//!
//! Aktiv nur für Teilbäume ohne Interaktion, Animation, Effekt, Portal, Eingabe, Scrollen, Bild
//! oder Canvas. Der Cache-Schlüssel enthält den Hash des Teilbaums (Geometrie, Text, Farben,
//! Schatten …) sowie Transform, Clip, Deckkraft, Textfarbe, Bildschirmmaßstab und Atlas-
//! Generation der Zeichenumgebung. Layout- oder Inhaltsänderungen invalidiert den Eintrag;
//! `merge_fonts`/`invalidate` leeren den Cache.

use velt_core::{Color, Edges, FxHashMap, Point, Rect, Transform};
use velt_render::{Instance, Scene, SceneStats};
use velt_text::{FontFamily, TextAlign, TextStyle};

use crate::element::{Element, Kind};
use crate::paint::{Ctx, PaintCx};
use crate::style::{Background, Glass, Shadow};

/// Obergrenze zwischengespeicherter Instanzen (160 Byte je Instanz → etwa 32 MiB).
const MAX_CACHED_INSTANCES: usize = 200_000;
/// Obergrenze der Einträge (viele kleine Text-Blöcke).
const MAX_ENTRIES: usize = 4096;
/// Bit in `Element::sorted`: dieser Knoten ist Wurzel eines Cache-Teilbaums (nur nach `prepare`).
pub(crate) const ROOT_BIT: u8 = 0x80;
/// Kleine Teilbäume lohnen den Cache-Eintrag nicht (der umgebende Container übernimmt sie, wenn
/// er cachefähig ist; sonst zeichnen einzelne Texte schneller als ein Map-Lookup).
const MIN_ROOT_ELEMENTS: u32 = 8;

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct PaintKey {
    xf: Transform,
    clip: Rect,
    clip_radius: f32,
    opacity: f32,
    text_color: Color,
    parent_origin: Point,
    group_hovered: bool,
    scale: f32,
    atlas_gen: u64,
}

impl PaintKey {
    pub fn new(ctx: &Ctx, cx: &PaintCx) -> Option<Self> {
        if cx.ghost || cx.debug_bounds || cx.capture_all {
            return None;
        }
        Some(Self {
            xf: ctx.xf,
            clip: ctx.clip,
            clip_radius: ctx.clip_radius,
            opacity: ctx.opacity,
            text_color: ctx.text_color,
            parent_origin: ctx.parent_origin,
            group_hovered: ctx.group_hovered,
            scale: cx.scale,
            atlas_gen: cx.atlas.generation(),
        })
    }
}

struct Entry {
    hash: u64,
    key: PaintKey,
    instances: Vec<Instance>,
    backdrops: Vec<u32>,
    stats: SceneStats,
}

#[derive(Default)]
pub(crate) struct PaintCache {
    /// IDs der größten cachefähigen Teilbäume dieses Baums → Inhalts-Hash.
    roots: FxHashMap<u64, u64>,
    entries: FxHashMap<u64, Entry>,
    total_instances: usize,
    /// Wiederholte Teilbäume im aktuellen Frame.
    pub hits: u32,
}

impl PaintCache {
    /// Nach dem Layout: cachefähige Teilbaum-Wurzeln und Hashes bestimmen, veraltete Einträge
    /// verwerfen. Läuft nur, wenn sich Baum oder Layout geändert haben.
    pub fn prepare(&mut self, root: &mut Element) {
        self.roots.clear();
        let mut found: Vec<(u64, u64)> = Vec::new();
        analyze(root, &mut found, false);
        for (id, hash) in found {
            self.roots.insert(id, hash);
        }
        self.entries.retain(|id, e| self.roots.get(id).is_some_and(|h| *h == e.hash));
        self.total_instances = self.entries.values().map(|e| e.instances.len()).sum();
    }

    pub fn clear(&mut self) {
        self.roots.clear();
        self.entries.clear();
        self.total_instances = 0;
    }

    pub fn root_hash(&self, id: u64) -> Option<u64> {
        self.roots.get(&id).copied()
    }

    pub fn replay(&self, id: u64, hash: u64, key: &PaintKey, scene: &mut Scene) -> bool {
        let Some(e) = self.entries.get(&id) else { return false };
        if e.hash != hash || e.key != *key {
            return false;
        }
        scene.replay(&e.instances, &e.backdrops, e.stats);
        true
    }

    #[allow(clippy::too_many_arguments)]
    pub fn store(
        &mut self,
        id: u64,
        hash: u64,
        key: PaintKey,
        instances: &[Instance],
        backdrops: &[u32],
        stats: SceneStats,
        base_instances: u32,
    ) {
        if instances.is_empty() {
            return;
        }
        if self.entries.len() >= MAX_ENTRIES || self.total_instances + instances.len() > MAX_CACHED_INSTANCES {
            self.entries.clear();
            self.total_instances = 0;
        }
        let rel: Vec<u32> = backdrops.iter().map(|b| b.saturating_sub(base_instances)).collect();
        self.total_instances += instances.len();
        self.entries.insert(id, Entry { hash, key, instances: instances.to_vec(), backdrops: rel, stats });
    }
}

/// Cachefähige Wurzeln finden und `ROOT_BIT` in `Element::sorted` setzen.
/// Rückgabe: (ganzer Teilbaum cachefähig?, Hash, Elementanzahl). Nicht cachefähige Knoten werden
/// weder gehasht noch (wenn sie keine cachefähigen Wurzeln enthalten) weitergerechnet.
fn analyze(el: &mut Element, out: &mut Vec<(u64, u64)>, need_hash: bool) -> (bool, u64, u32) {
    if el.sorted & ROOT_BIT != 0 {
        el.sorted &= !ROOT_BIT;
    }
    if el.layout.hidden || el.is_portal() {
        return (false, 0, 0);
    }
    if !node_eligible(el) {
        if el.subtree != 0 && el.subtree < MIN_ROOT_ELEMENTS {
            // Winziger Teilbaum: kann keine Wurzel enthalten.
            return (false, 0, 0);
        }
        for c in &mut el.children {
            // Blätter sind kleiner als die Mindestgröße und können keine Wurzel enthalten.
            if c.children.is_empty() {
                if c.sorted & ROOT_BIT != 0 {
                    c.sorted &= !ROOT_BIT;
                }
                continue;
            }
            analyze(c, out, false);
        }
        return (false, 0, 0);
    }
    if matches!(el.kind, Kind::Text(_)) && el.children.is_empty() {
        if need_hash {
            let mut h = H::new();
            hash_node(el, &mut h);
            return (true, h.0, 1);
        }
        return (true, 0, 1);
    }
    if need_hash {
        let mut h = H::new();
        hash_node(el, &mut h);
        let start = out.len();
        let id = el.id;
        let mut safe = true;
        let mut count = 1u32;
        for c in &mut el.children {
            let (cs, ch, cc) = analyze(c, out, true);
            if cs {
                h.mix(ch);
                count += cc;
            } else {
                safe = false;
                h.mix(0xdead_beef_cafe_f00d);
            }
        }
        if safe {
            out.truncate(start);
            if count >= MIN_ROOT_ELEMENTS {
                el.sorted |= ROOT_BIT;
                out.push((id, h.0));
            }
        }
        return (safe, h.0, count);
    }
    let start = out.len();
    let mut safe = true;
    let mut count = 1u32;
    for c in &mut el.children {
        if matches!(c.kind, Kind::Text(_)) && c.children.is_empty() {
            if c.sorted & ROOT_BIT != 0 {
                c.sorted &= !ROOT_BIT;
            }
            count += 1;
            continue;
        }
        let (cs, _ch, cc) = analyze(c, out, false);
        if cs {
            count += cc;
        } else {
            safe = false;
        }
    }
    if safe {
        out.truncate(start);
        if count >= MIN_ROOT_ELEMENTS {
            let mut h = H::new();
            hash_subtree(el, &mut h);
            el.sorted |= ROOT_BIT;
            out.push((el.id, h.0));
        }
    }
    (safe, 0, count)
}

fn hash_subtree(el: &Element, h: &mut H) {
    hash_node(el, h);
    for c in &el.children {
        let mut ch = H::new();
        hash_subtree(c, &mut ch);
        h.mix(ch.0);
    }
}

fn node_eligible(el: &Element) -> bool {
    if !matches!(el.kind, Kind::Container | Kind::Text(_)) {
        return false;
    }
    if el.layout.hidden
        || el.has_portal
        || el.focusable
        || el.group
        || el.opaque
        || el.drag_window
        || el.cursor.is_some()
    {
        return false;
    }
    if let Some(ex) = &el.extra
        && (ex.hover.is_some()
            || ex.active.is_some()
            || ex.focus.is_some()
            || ex.group_hover.is_some()
            || ex.disabled_style.is_some()
            || ex.handlers.any()
            || ex.tooltip.is_some()
            || ex.test_id.is_some()
            || ex.autofocus
            || ex.input_handler.is_some()
            || ex.key_context.is_some())
    {
        return false;
    }
    let r = el.rare();
    !(r.transition.is_some() || r.layout_anim || r.enter.is_some() || r.exit.is_some() || r.effect.is_some())
}

struct H(u64);

impl H {
    fn new() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }
    fn mix(&mut self, v: u64) {
        self.0 ^= v;
        self.0 = self.0.wrapping_mul(0x1000_0000_01b3);
    }
    fn bool(&mut self, v: bool) {
        self.mix(v as u64);
    }
    fn f32(&mut self, v: f32) {
        self.mix(v.to_bits() as u64);
    }
    fn str(&mut self, s: &str) {
        self.mix(s.len() as u64);
        for chunk in s.as_bytes().chunks(8) {
            let mut b = [0u8; 8];
            b[..chunk.len()].copy_from_slice(chunk);
            self.mix(u64::from_le_bytes(b));
        }
    }
    fn color(&mut self, c: Color) {
        self.f32(c.r);
        self.f32(c.g);
        self.f32(c.b);
        self.f32(c.a);
    }
    fn opt_color(&mut self, c: Option<Color>) {
        match c {
            Some(c) => {
                self.mix(1);
                self.color(c);
            }
            None => self.mix(0),
        }
    }
    fn rect(&mut self, r: Rect) {
        self.f32(r.x);
        self.f32(r.y);
        self.f32(r.w);
        self.f32(r.h);
    }
    fn point(&mut self, p: Point) {
        self.f32(p.x);
        self.f32(p.y);
    }
    fn edges(&mut self, e: Edges) {
        self.f32(e.top);
        self.f32(e.right);
        self.f32(e.bottom);
        self.f32(e.left);
    }
}

fn hash_node(el: &Element, h: &mut H) {
    h.mix(el.id);
    h.bool(el.disabled);
    h.bool(el.clip);
    h.rect(el.rect);
    let v = &el.visual;
    match v.bg {
        Some(c) => {
            h.mix(1);
            h.color(c);
        }
        None => h.mix(0),
    }
    h.f32(v.border_width);
    h.color(v.border_color);
    h.mix(v.border_sides as u64);
    h.f32(v.radius.tl);
    h.f32(v.radius.tr);
    h.f32(v.radius.br);
    h.f32(v.radius.bl);
    h.f32(v.smoothing);
    h.f32(v.opacity);
    h.opt_color(v.text_color);
    let r = el.rare();
    match r.gradient {
        None => h.mix(0),
        Some(Background::Solid(c)) => {
            h.mix(1);
            h.color(c);
        }
        Some(Background::Linear { angle, from, to }) => {
            h.mix(2);
            h.f32(angle);
            h.color(from);
            h.color(to);
        }
    }
    for sh in r.shadows {
        hash_shadow(h, sh);
    }
    h.f32(r.ring_width);
    h.color(r.ring_color);
    h.f32(r.scale);
    h.point(r.offset);
    hash_glass(h, r.glass);
    match &el.kind {
        Kind::Container => h.mix(1),
        Kind::Text(t) => {
            h.mix(2);
            h.str(&t.text);
            hash_text_style(&t.style, h);
            h.opt_color(t.color);
            h.bool(t.wrap);
            h.bool(t.truncate);
            h.edges(el.layout.padding);
        }
        _ => h.mix(3),
    }
    h.mix(el.children.len() as u64);
}

fn hash_shadow(h: &mut H, s: Option<Shadow>) {
    match s {
        None => h.mix(0),
        Some(s) => {
            h.mix(1);
            h.color(s.color);
            h.point(s.offset);
            h.f32(s.blur);
            h.f32(s.spread);
        }
    }
}

fn hash_glass(h: &mut H, g: Option<Glass>) {
    match g {
        None => h.mix(0),
        Some(g) => {
            h.mix(1);
            h.color(g.tint);
            h.f32(g.saturation);
        }
    }
}

fn hash_text_style(s: &TextStyle, h: &mut H) {
    h.f32(s.size);
    h.mix(s.weight as u64);
    h.mix(match s.family {
        FontFamily::Sans => 0,
        FontFamily::Rounded => 1,
        FontFamily::Serif => 2,
        FontFamily::Mono => 3,
    });
    h.f32(s.line_height);
    h.bool(s.tabular);
    h.bool(s.italic);
    h.f32(s.tracking);
    h.mix(match s.align {
        TextAlign::Start => 0,
        TextAlign::Center => 1,
        TextAlign::End => 2,
    });
}
