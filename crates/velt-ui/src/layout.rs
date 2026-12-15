//! Eigenes Layout: Flex (Spalte/Zeile, Umbruch), Z-Stack, Grid, Gap, Padding, Margin
//! (auch `auto`), Grow, Align, Justify, Prozente, Min/Max, Seitenverhältnis, absolute
//! Positionierung, Scroll-Inhalt, virtuelle Listen. Zwei Pässe (measure → arrange)
//! mit Measure-Cache je Knoten. Portale (Menüs, Dialoge) werden eingesammelt und
//! später über allem gelayoutet.

use velt_core::{Edges, FxHashMap, Rect, Size, combine};
use velt_text::{TextAlign, TextSystem};

use crate::element::{Element, Kind, TextSpec, resolve_node, resolve_text, resolve_text_node};
use crate::state::StateStore;
use crate::style::{Align, Direction, Justify, Length, TextProps, sides};

/// Verweis auf ein Portal im Baum (Index-Pfad ab der Wurzel).
#[derive(Clone, Debug)]
pub(crate) struct PortalRef {
    pub path: Vec<u32>,
    pub id: u64,
    pub anchor: u64,
}

pub(crate) struct LayoutCx<'a> {
    pub text: &'a mut TextSystem,
    pub store: &'a mut StateStore,
    pub count: usize,
    pub keep_rows: bool,
    pub rows_built: u32,
    pub path: Vec<u32>,
    pub portals: Vec<PortalRef>,
    /// Wiederverwendeter Puffer für die Kürzung mit „…“ (spart Allokationen je Suchschritt).
    pub trunc_buf: String,
    /// Das nächste gemessene Element wird so breit wie der Platz, den es bekommt (Stretch in
    /// Spalte oder Stapel, wachsend in einer Zeile) – auch ohne eigene Breite. `measure` nimmt
    /// den Wert gleich am Anfang zurück, er gilt also nur für genau dieses Element.
    pub fills_w: bool,
}

impl<'a> LayoutCx<'a> {
    pub fn new(text: &'a mut TextSystem, store: &'a mut StateStore) -> Self {
        // Ohne Vorab-Kapazität: der Frame legt den Kontext auch an, wenn gar nicht gelayoutet wird.
        Self {
            text,
            store,
            count: 0,
            keep_rows: false,
            rows_built: 0,
            path: Vec::new(),
            portals: Vec::new(),
            trunc_buf: String::new(),
            fills_w: false,
        }
    }
}

const KEY_SALT: u64 = 0x9e37_79b9_7f4a_7c15;

fn resolve(len: Length, avail: f32) -> Option<f32> {
    match len {
        Length::Px(v) => Some(v),
        Length::Fill => avail.is_finite().then_some(avail),
        Length::Percent(p) => avail.is_finite().then_some(avail * p),
        Length::Auto => None,
    }
}

fn clamp_size(el: &Element, s: Size) -> Size {
    let r = el.layout.rare();
    Size::new(s.w.min(r.max_w).max(r.min_w), s.h.min(r.max_h).max(r.min_h))
}

fn text_layout(spec: &TextSpec, avail_w: f32, cx: &mut LayoutCx) -> std::sync::Arc<velt_text::TextLayout> {
    let free = cx.text.layout(&spec.text, &spec.style, None);
    if spec.truncate {
        if avail_w.is_finite() && free.size.w > avail_w + 0.5 {
            return truncated(spec, avail_w, cx);
        }
        return free;
    }
    let needs_width = spec.style.align != TextAlign::Start;
    if !avail_w.is_finite() || (!needs_width && (!spec.wrap || free.size.w <= avail_w + 0.5)) {
        return free;
    }
    if !spec.wrap {
        return free;
    }
    cx.text.layout(&spec.text, &spec.style, Some(avail_w.max(1.0)))
}

/// Längster Anfang, der mit „…“ in `avail_w` passt (binäre Suche, Layouts sind gecacht).
fn truncated(spec: &TextSpec, avail_w: f32, cx: &mut LayoutCx) -> std::sync::Arc<velt_text::TextLayout> {
    let bounds: Vec<usize> = spec.text.char_indices().map(|(i, _)| i).chain(std::iter::once(spec.text.len())).collect();
    let (mut lo, mut hi) = (0usize, bounds.len() - 1);
    let LayoutCx { text, trunc_buf, .. } = cx;
    let mut best = text.layout("…", &spec.style, None);
    while lo <= hi {
        let mid = (lo + hi) / 2;
        trunc_buf.clear();
        trunc_buf.push_str(spec.text[..bounds[mid]].trim_end());
        trunc_buf.push('…');
        let l = text.layout(trunc_buf, &spec.style, None);
        if l.size.w <= avail_w + 0.5 {
            best = l;
            lo = mid + 1;
        } else {
            if mid == 0 {
                break;
            }
            hi = mid - 1;
        }
    }
    best
}

#[inline]
fn assign_ids(el: &mut Element) {
    let id = el.id;
    for (i, c) in el.children.iter_mut().enumerate() {
        let nid = match c.key {
            Some(k) => combine(id, k ^ KEY_SALT),
            None => combine(id, i as u64),
        };
        // Übernommene Rechtecke und Ids gelten nur, solange der Pfad derselbe bleibt.
        if c.id != nid {
            c.reused = false;
        }
        c.id = nid;
    }
}

/// Gewünschte Größe bei verfügbarem Platz `avail` (kann unendlich sein). Ohne Margins.
pub(crate) fn measure(el: &mut Element, avail: Size, cx: &mut LayoutCx) -> Size {
    let fills = std::mem::take(&mut cx.fills_w);
    if el.layout.hidden || el.is_portal() {
        return Size::ZERO;
    }
    // `reveal`: natürliche Höhe (ohne Höhenbeschränkung gemessen), davon nur der Anteil.
    if let Some(f) = el.layout.rare().reveal {
        let s = measure_inner(el, Size::new(avail.w, f32::INFINITY), fills, cx);
        return Size::new(s.w, s.h * f);
    }
    measure_inner(el, avail, fills, cx)
}

fn measure_inner(el: &mut Element, avail: Size, fills: bool, cx: &mut LayoutCx) -> Size {
    let l = &el.layout;
    let (padding, aspect, max_w, max_h) = (l.padding, l.rare().aspect, l.rare().max_w, l.rare().max_h);
    let mut fw = resolve(l.width, avail.w);
    let mut fh = resolve(l.height, avail.h);
    if let Some(a) = aspect.filter(|a| *a > 0.0) {
        match (fw, fh) {
            (Some(w), None) => fh = Some(w / a),
            (None, Some(h)) => fw = Some(h * a),
            _ => {}
        }
    }
    if let (Some(w), Some(h)) = (fw, fh)
        && el.children.is_empty()
        && matches!(el.kind, Kind::Container)
    {
        return clamp_size(el, Size::new(w, h));
    }
    if let Some(r) = el.measure_cache.as_ref().and_then(|c| c.get(avail)) {
        return r;
    }
    let size = if let (Some(w), Some(h)) = (fw, fh) {
        Size::new(w, h)
    } else {
        let inner = Size::new(
            (fw.unwrap_or(avail.w).min(max_w) - padding.horizontal()).max(0.0),
            (fh.unwrap_or(avail.h).min(max_h) - padding.vertical()).max(0.0),
        );
        // Steht die Breite fest, misst ein mehrzeiliges Feld seine Höhe mit genau dieser Breite.
        let c = measure_content(el, inner, fw.is_some() || fills, cx);
        let w = fw.unwrap_or(c.w + padding.horizontal());
        let h = fh.unwrap_or_else(|| match aspect {
            Some(a) if a > 0.0 => w / a,
            _ => c.h + padding.vertical(),
        });
        Size::new(w, h)
    };
    let size = clamp_size(el, size);
    el.measure_cache.get_or_insert_default().put(avail, size);
    size
}

/// `fills`: das Element wird so breit wie `avail` (eigene Breite oder Stretch), nicht nur so
/// breit, wie es von selbst wäre.
fn measure_content(el: &mut Element, avail: Size, fills: bool, cx: &mut LayoutCx) -> Size {
    match &el.kind {
        Kind::Text(spec) => {
            let t = text_layout(spec, avail.w, cx);
            let s = t.size;
            el.text_layout = Some(t);
            s
        }
        Kind::TextInput(spec) => {
            let lh = (spec.style.size * spec.style.line_height).round();
            let w = if avail.w.is_finite() { avail.w.min(if spec.multiline { 480.0 } else { 260.0 }) } else { 260.0 };
            if spec.multiline {
                // Wächst mit dem umbrochenen Text, mindestens `rows` Zeilen. Umbrochen wird bei der
                // Breite, die das Feld wirklich bekommt – sonst wäre ein breites Feld zu hoch.
                let v = spec.value.get();
                let shown = if v.is_empty() { spec.placeholder.as_str() } else { v.as_str() };
                let wrap = if fills && avail.w.is_finite() { avail.w } else { w };
                // Gesetzt wie beim Zeichnen: fette und verbreiterte Markierungen brechen anders um.
                let spans = if v.is_empty() { Vec::new() } else { spec.spans(&v) };
                let t = cx.text.layout_spans(shown, &spec.style, Some((wrap - 2.0).max(1.0)), &spans);
                let min_h = lh * spec.rows as f32;
                Size::new(
                    w,
                    t.size.h.max(min_h).min(if avail.h.is_finite() { avail.h.max(min_h) } else { f32::INFINITY }),
                )
            } else {
                Size::new(w, lh)
            }
        }
        Kind::VirtualList { count, row_height, .. } => {
            let total = *count as f32 * row_height;
            Size::new(
                if avail.w.is_finite() { avail.w } else { 0.0 },
                if avail.h.is_finite() { avail.h.min(total) } else { total },
            )
        }
        Kind::Canvas(_) | Kind::Portal(_) => Size::ZERO,
        Kind::Icon(spec) => {
            let s = spec.size();
            Size::new(s, s)
        }
        Kind::Image(spec) => crate::image::intrinsic_size(spec, avail),
        Kind::Scroll { x: false } => {
            let c = measure_stack(el, Size::new(avail.w, f32::INFINITY), cx);
            Size::new(c.w, if avail.h.is_finite() { c.h.min(avail.h) } else { c.h })
        }
        Kind::Scroll { x: true } => {
            let c = measure_stack(el, Size::new(f32::INFINITY, avail.h), cx);
            Size::new(if avail.w.is_finite() { c.w.min(avail.w) } else { c.w }, c.h)
        }
        Kind::Memo(cell) => {
            let mut c = cell.borrow_mut();
            if c.last_avail == Some(avail) && !c.has_virtual {
                return c.last_measured;
            }
            cx.fills_w = fills;
            let m = measure(&mut c.child, avail, cx);
            c.last_avail = Some(avail);
            c.last_measured = m;
            m
        }
        Kind::Container => measure_stack(el, avail, cx),
    }
}

#[derive(Clone, Copy)]
struct FlexItem {
    /// Größe entlang der Hauptachse inkl. fester Margins.
    main: f32,
    /// Größe quer inkl. Margins.
    cross: f32,
}

/// Margins eines Kindes entlang (vorne, hinten) der Haupt- bzw. Querachse.
fn margins(c: &Element, row: bool) -> (f32, f32, f32, f32) {
    let m: Edges = c.layout.rare().margin;
    if row { (m.left, m.right, m.top, m.bottom) } else { (m.top, m.bottom, m.left, m.right) }
}

/// Zieht der Elternteil das Kind auf seine ganze Breite bzw. Höhe (`len` = Länge des Kindes auf
/// dieser Achse)? Dann steht dessen Größe dort fest, auch wenn es selbst keine angibt.
fn stretches(c: &Element, parent_align: Align, len: Length) -> bool {
    let align = if c.layout.align_self == Align::Auto { parent_align } else { c.layout.align_self };
    len == Length::Fill || (align == Align::Stretch && len == Length::Auto)
}

fn auto_main(c: &Element, row: bool) -> (bool, bool) {
    let a = c.layout.rare().margin_auto;
    if row { (a & sides::LEFT != 0, a & sides::RIGHT != 0) } else { (a & sides::TOP != 0, a & sides::BOTTOM != 0) }
}

fn auto_cross(c: &Element, row: bool) -> (bool, bool) {
    let a = c.layout.rare().margin_auto;
    if row { (a & sides::TOP != 0, a & sides::BOTTOM != 0) } else { (a & sides::LEFT != 0, a & sides::RIGHT != 0) }
}

/// Größen der Flow-Kinder entlang Haupt- und Querachse – inklusive Verteilung des
/// freien Platzes an `grow`-Kinder. Wichtig: Kinder mit Umbruch (Text) werden mit
/// ihrer endgültigen Breite neu gemessen, damit ihre Höhe stimmt.
fn flex_sizes(el: &mut Element, inner: Size, cx: &mut LayoutCx) -> (Vec<FlexItem>, usize, bool) {
    let row = el.layout.direction == Direction::Row;
    let parent_align = el.layout.align.resolve(el.layout.direction);
    let inner_main = if row { inner.w } else { inner.h };
    let gap = el.layout.gap;
    let mut items = Vec::with_capacity(el.children.len());
    let (mut fixed, mut grow_total, mut n) = (0.0f32, 0.0f32, 0usize);
    for c in el.children.iter_mut() {
        if c.out_of_flow() {
            items.push(FlexItem { main: 0.0, cross: 0.0 });
            continue;
        }
        n += 1;
        let (mb, ma, cb, ca) = margins(c, row);
        let avail = if row {
            Size::new((inner.w - mb - ma).max(0.0), (inner.h - cb - ca).max(0.0))
        } else {
            Size::new((inner.w - cb - ca).max(0.0), (inner.h - mb - ma).max(0.0))
        };
        let g = effective_grow(c, row);
        // Breite steht fest, wenn das Kind in der Zeile wächst oder in der Spalte gestreckt wird.
        cx.fills_w = if row {
            g > 0.0
        } else {
            let (cauto_b, cauto_a) = auto_cross(c, false);
            !cauto_b && !cauto_a && stretches(c, parent_align, c.layout.width)
        };
        let m = measure(c, avail, cx);
        let (mm, mc) = if row { (m.w, m.h) } else { (m.h, m.w) };
        if g > 0.0 {
            grow_total += g;
            fixed += mb + ma;
        } else {
            fixed += mm + mb + ma;
        }
        items.push(FlexItem { main: mm + mb + ma, cross: mc + cb + ca });
    }
    if grow_total > 0.0 && inner_main.is_finite() {
        let gaps = gap * n.saturating_sub(1) as f32;
        let free = (inner_main - fixed - gaps).max(0.0);
        for (i, c) in el.children.iter_mut().enumerate() {
            if c.out_of_flow() {
                continue;
            }
            // Zweite Abfrage statt einer eigenen `grows`-Liste: spart eine Allokation je
            // Flex-Container und Layout-Pass.
            let g = effective_grow(c, row);
            if g <= 0.0 {
                continue;
            }
            let (mb, ma, cb, ca) = margins(c, row);
            let r = c.layout.rare();
            let (lo, hi) = if row { (r.min_w, r.max_w) } else { (r.min_h, r.max_h) };
            let main = (free * g / grow_total).min(hi).max(lo);
            let a = if row {
                Size::new(main, (inner.h - cb - ca).max(0.0))
            } else {
                Size::new((inner.w - cb - ca).max(0.0), main)
            };
            cx.fills_w = row || {
                let (cauto_b, cauto_a) = auto_cross(c, false);
                !cauto_b && !cauto_a && stretches(c, parent_align, c.layout.width)
            };
            let m = measure(c, a, cx);
            items[i] = FlexItem { main: main + mb + ma, cross: (if row { m.h } else { m.w }) + cb + ca };
        }
    }
    (items, n, grow_total > 0.0)
}

fn measure_stack(el: &mut Element, avail: Size, cx: &mut LayoutCx) -> Size {
    match el.layout.direction {
        Direction::Stack => {
            let (mut w, mut h) = (0.0f32, 0.0f32);
            let parent_align = el.layout.align.resolve(Direction::Stack);
            for c in el.children.iter_mut() {
                if c.out_of_flow() {
                    continue;
                }
                let m = c.layout.rare().margin;
                cx.fills_w = stretches(c, parent_align, c.layout.width);
                let s =
                    measure(c, Size::new((avail.w - m.horizontal()).max(0.0), (avail.h - m.vertical()).max(0.0)), cx);
                w = w.max(s.w + m.horizontal());
                h = h.max(s.h + m.vertical());
            }
            Size::new(w, h)
        }
        Direction::Grid => measure_grid(el, avail, cx),
        Direction::Row if el.layout.wrap => measure_wrap(el, avail, cx),
        dir => {
            let row = dir == Direction::Row;
            let (items, n, has_grow) = flex_sizes(el, avail, cx);
            let mut main = items.iter().map(|i| i.main).sum::<f32>() + el.layout.gap * n.saturating_sub(1) as f32;
            let main_avail = if row { avail.w } else { avail.h };
            if has_grow && main_avail.is_finite() {
                main = main.max(main_avail);
            }
            let cross = items.iter().map(|i| i.cross).fold(0.0f32, f32::max);
            if row { Size::new(main, cross) } else { Size::new(cross, main) }
        }
    }
}

/// Wurzel: füllt das Fenster.
pub(crate) fn layout_root(root: &mut Element, size: Size, id: u64, cx: &mut LayoutCx) {
    if root.id != id {
        root.reused = false;
    }
    root.id = id;
    cx.path.clear();
    arrange(root, Rect::new(0.0, 0.0, size.w, size.h), cx);
}

pub(crate) fn arrange(el: &mut Element, rect: Rect, cx: &mut LayoutCx) {
    // Unverändert übernommen, gleiche Id, gleiches Rechteck: die übernommenen Rechtecke des ganzen
    // Teilbaums stimmen schon – nichts zu tun.
    if el.reused && el.rect == rect {
        cx.count += el.subtree as usize;
        return;
    }
    let was_reused = std::mem::replace(&mut el.reused, false);
    let before = cx.count;
    el.rect = rect;
    if el.layout.hidden {
        el.subtree = 0;
        return;
    }
    cx.count += 1;
    assign_ids(el);
    let mut inner = rect.inset(el.layout.padding);
    if el.layout.rare().reveal.is_some() {
        // Kinder in voller (natürlicher) Höhe legen; was über `rect` hinausragt, schneidet der Clip ab.
        let natural = measure_inner(el, Size::new(rect.w, f32::INFINITY), true, cx);
        inner.h = (natural.h - el.layout.padding.vertical()).max(0.0);
    }
    match &el.kind {
        Kind::Text(spec) => {
            let current = el.text_layout.as_ref().map(|t| t.size.w).unwrap_or(f32::INFINITY);
            // Übernommenes mehrzeiliges oder gekürztes Layout gilt nur für die alte Breite.
            let stale = was_reused && (spec.truncate || el.text_layout.as_ref().is_some_and(|t| t.lines.len() > 1));
            if stale || current > inner.w + 0.5 || spec.style.align != TextAlign::Start || el.text_layout.is_none() {
                el.text_layout = Some(text_layout(spec, inner.w, cx));
            }
        }
        Kind::Scroll { x } => arrange_scroll(el, inner, *x, cx),
        Kind::VirtualList { .. } => arrange_virtual(el, inner, cx),
        Kind::Container => match el.layout.direction {
            Direction::Grid => arrange_grid(el, inner, cx),
            Direction::Row if el.layout.wrap => arrange_wrap(el, inner, cx),
            _ => arrange_children(el, inner, cx),
        },
        Kind::Memo(cell) => {
            let mut c = cell.borrow_mut();
            let child_id = combine(el.id, 0x4D45_4D4F);
            if c.child.id != child_id {
                c.child.id = child_id;
                c.last_rect = None;
            }
            if c.last_rect == Some(inner) && !c.has_portal && !c.has_virtual {
                cx.count += c.last_count;
            } else {
                let before = cx.count;
                cx.path.push(0);
                arrange(&mut c.child, inner, cx);
                cx.path.pop();
                c.last_count = cx.count - before;
                c.last_rect = Some(inner);
            }
        }
        Kind::TextInput(_) | Kind::Canvas(_) | Kind::Icon(_) | Kind::Image(_) | Kind::Portal(_) => {}
    }
    arrange_absolute(el, rect, cx);
    collect_portals(el, cx);
    el.subtree = (cx.count - before) as u32;
    el.sorted = sort_axis(el);
}

/// Kinder entlang y geordnet (Spalte, Raster).
pub(crate) const SORTED_Y: u8 = 1;
/// Kinder entlang x geordnet (Zeile ohne Umbruch).
pub(crate) const SORTED_X: u8 = 2;
/// Ab so vielen Kindern lohnt die Binärsuche beim Zeichnen.
const SORTED_MIN: usize = 32;

/// Liegen die Kinder ohne Überholen hintereinander und zeichnen sie (bis auf kleine Hover-Effekte)
/// dort, wo das Layout sie hingelegt hat? Dann darf `paint` die sichtbaren per Binärsuche finden.
/// Kinder mit Feder (Layout-Animation), eigener Position oder mehr als 16 pt Versatz bzw.
/// Skalierung schließen das aus – sie werden auch außerhalb des Sichtbereichs weiter animiert bzw.
/// woanders gezeichnet. Effekte (`pulse`, `spin`, `shimmer`) nicht: sie hängen nur an der Uhr und
/// laufen ohnehin nur, solange das Element sichtbar ist. Hängt am Visual: nach jedem Rebuild neu bestimmen, auch ohne Layout.
pub(crate) fn sort_axis(el: &Element) -> u8 {
    if el.children.len() < SORTED_MIN {
        return 0;
    }
    let axis = match el.layout.direction {
        Direction::Column | Direction::Grid => SORTED_Y,
        Direction::Row if !el.layout.wrap => SORTED_X,
        _ => return 0,
    };
    let mut prev = (f32::NEG_INFINITY, f32::NEG_INFINITY);
    for c in &el.children {
        let r = c.rare();
        let reach = r.offset.x.abs().max(r.offset.y.abs()) + (r.scale - 1.0).abs() * 0.5 * c.rect.w.max(c.rect.h);
        if c.out_of_flow() || r.transition.is_some() || c.rect.is_empty() || reach.is_nan() || reach > 16.0 {
            return 0;
        }
        let span = if axis == SORTED_Y { (c.rect.y, c.rect.bottom()) } else { (c.rect.x, c.rect.right()) };
        if span.0 < prev.0 || span.1 < prev.1 {
            return 0;
        }
        prev = span;
    }
    axis
}

#[inline]
fn arrange_child(el: &mut Element, i: usize, r: Rect, cx: &mut LayoutCx) {
    cx.path.push(i as u32);
    arrange(&mut el.children[i], r, cx);
    cx.path.pop();
}

fn collect_portals(el: &mut Element, cx: &mut LayoutCx) {
    el.has_portal = false;
    if let Kind::Memo(cell) = &el.kind {
        let c = cell.borrow();
        if c.child.is_portal() && !c.child.layout.hidden {
            el.has_portal = true;
            let mut path = cx.path.clone();
            path.push(0);
            cx.portals.push(PortalRef { path, id: c.child.id, anchor: el.id });
        }
    }
    for (i, c) in el.children.iter().enumerate() {
        if c.is_portal() && !c.layout.hidden {
            el.has_portal = true;
            let mut path = cx.path.clone();
            path.push(i as u32);
            cx.portals.push(PortalRef { path, id: c.id, anchor: el.id });
        }
    }
}

fn effective_grow(c: &Element, row: bool) -> f32 {
    let main = if row { c.layout.width } else { c.layout.height };
    if c.layout.grow > 0.0 {
        c.layout.grow
    } else if main == Length::Fill {
        1.0
    } else {
        0.0
    }
}

fn arrange_children(el: &mut Element, inner: Rect, cx: &mut LayoutCx) {
    let dir = el.layout.direction;
    if dir == Direction::Stack {
        arrange_stack(el, inner, cx);
        return;
    }
    let row = dir == Direction::Row;
    let (inner_main, inner_cross) = if row { (inner.w, inner.h) } else { (inner.h, inner.w) };
    let parent_align = el.layout.align.resolve(dir);
    let gap = el.layout.gap;
    let (items, n, _) = flex_sizes(el, inner.size(), cx);
    if n == 0 {
        return;
    }
    let used: f32 = items.iter().map(|s| s.main).sum::<f32>() + gap * (n - 1) as f32;
    let remaining = (inner_main - used).max(0.0);
    // Auto-Margins schlucken den freien Platz (wie CSS) – dann greift justify nicht.
    let auto_count: usize = el
        .children
        .iter()
        .filter(|c| !c.out_of_flow())
        .map(|c| {
            let (a, b) = auto_main(c, row);
            a as usize + b as usize
        })
        .sum();
    let auto_share = if auto_count > 0 { remaining / auto_count as f32 } else { 0.0 };
    let (mut pos, spacing) = if auto_count > 0 {
        (0.0, gap)
    } else {
        match el.layout.justify {
            Justify::Start => (0.0, gap),
            Justify::Center => (remaining * 0.5, gap),
            Justify::End => (remaining, gap),
            Justify::SpaceBetween if n > 1 => (0.0, gap + remaining / (n - 1) as f32),
            Justify::SpaceBetween => (0.0, gap),
            Justify::SpaceAround => {
                let s = remaining / n as f32;
                (s * 0.5, gap + s)
            }
            Justify::SpaceEvenly => {
                let s = remaining / (n + 1) as f32;
                (s, gap + s)
            }
        }
    };
    #[allow(clippy::needless_range_loop)] // `i` indiziert children und items zugleich
    for i in 0..el.children.len() {
        let c = &el.children[i];
        if c.out_of_flow() {
            continue;
        }
        let (mb, ma, cb, ca) = margins(c, row);
        let (auto_b, auto_a) = auto_main(c, row);
        let (cauto_b, cauto_a) = auto_cross(c, row);
        let mm = items[i].main - mb - ma;
        let mut mc = items[i].cross - cb - ca;
        let cross_space = (inner_cross - cb - ca).max(0.0);
        let align = if c.layout.align_self == Align::Auto { parent_align } else { c.layout.align_self };
        let cross_len = if row { c.layout.height } else { c.layout.width };
        let stretch =
            cross_len == Length::Fill || (align == Align::Stretch && cross_len == Length::Auto && !cauto_b && !cauto_a);
        if stretch {
            mc = cross_space;
        }
        let r = c.layout.rare();
        mc = if row { mc.min(r.max_h).max(r.min_h) } else { mc.min(r.max_w).max(r.min_w) };
        let cross_pos = cb
            + match (cauto_b, cauto_a) {
                (true, true) => (cross_space - mc) * 0.5,
                (true, false) => cross_space - mc,
                (false, true) => 0.0,
                _ => match align {
                    Align::Center => (cross_space - mc) * 0.5,
                    Align::End => cross_space - mc,
                    _ => 0.0,
                },
            };
        if auto_b {
            pos += auto_share;
        }
        pos += mb;
        let r = if row {
            Rect::new(inner.x + pos, inner.y + cross_pos, mm, mc)
        } else {
            Rect::new(inner.x + cross_pos, inner.y + pos, mc, mm)
        };
        arrange_child(el, i, r, cx);
        pos += mm + ma + spacing;
        if auto_a {
            pos += auto_share;
        }
    }
}

fn arrange_stack(el: &mut Element, inner: Rect, cx: &mut LayoutCx) {
    let parent_align = el.layout.align.resolve(Direction::Stack);
    for i in 0..el.children.len() {
        let c = &mut el.children[i];
        if c.out_of_flow() {
            continue;
        }
        let m = c.layout.rare().margin;
        let space = Rect::new(
            inner.x + m.left,
            inner.y + m.top,
            (inner.w - m.horizontal()).max(0.0),
            (inner.h - m.vertical()).max(0.0),
        );
        cx.fills_w = stretches(c, parent_align, c.layout.width);
        let ms = measure(c, space.size(), cx);
        let align = if c.layout.align_self == Align::Auto { parent_align } else { c.layout.align_self };
        let axis = |len: Length, measured: f32, space: f32| -> (f32, f32) {
            if len == Length::Fill || (align == Align::Stretch && len == Length::Auto) {
                (space, 0.0)
            } else {
                let off = match align {
                    Align::Start => 0.0,
                    Align::End => space - measured,
                    _ => (space - measured) * 0.5,
                };
                (measured, off)
            }
        };
        let (w, x) = axis(c.layout.width, ms.w, space.w);
        let (h, y) = axis(c.layout.height, ms.h, space.h);
        arrange_child(el, i, Rect::new(space.x + x, space.y + y, w, h), cx);
    }
}

fn arrange_absolute(el: &mut Element, rect: Rect, cx: &mut LayoutCx) {
    for i in 0..el.children.len() {
        let c = &mut el.children[i];
        let Some(ins) = c.layout.rare().absolute else { continue };
        if c.layout.hidden {
            continue;
        }
        let m = measure(c, rect.size(), cx);
        let w = match (ins.left, ins.right) {
            (Some(l), Some(r)) if c.layout.width == Length::Auto => (rect.w - l - r).max(0.0),
            _ => resolve(c.layout.width, rect.w).unwrap_or(m.w),
        };
        let h = match (ins.top, ins.bottom) {
            (Some(t), Some(b)) if c.layout.height == Length::Auto => (rect.h - t - b).max(0.0),
            _ => resolve(c.layout.height, rect.h).unwrap_or(m.h),
        };
        let x = match (ins.left, ins.right) {
            (Some(l), _) => rect.x + l,
            (None, Some(r)) => rect.right() - r - w,
            _ => rect.x + (rect.w - w) * 0.5,
        };
        let y = match (ins.top, ins.bottom) {
            (Some(t), _) => rect.y + t,
            (None, Some(b)) => rect.bottom() - b - h,
            _ => rect.y + (rect.h - h) * 0.5,
        };
        arrange_child(el, i, Rect::new(x, y, w, h), cx);
    }
}

// ------------------------------------------------------------------ Umbruch (flex-wrap)

/// Zeilen bilden: `(Zeilen: (Start, Ende, Breite, Höhe), alle Kindgrößen)`.
/// Umbruchzeilen (Start, Ende, Breite, Höhe) und die gemessenen Kindgrößen.
type WrappedLines = (Vec<(usize, usize, f32, f32)>, Vec<Size>);

fn wrap_lines(el: &mut Element, avail_w: f32, cx: &mut LayoutCx) -> WrappedLines {
    let gap = el.layout.gap;
    let mut lines = Vec::new();
    let mut sizes = Vec::with_capacity(el.children.len());
    let mut start = 0;
    let (mut w, mut h) = (0.0f32, 0.0f32);
    let mut count = 0;
    for i in 0..el.children.len() {
        let c = &mut el.children[i];
        if c.out_of_flow() {
            sizes.push(Size::ZERO);
            continue;
        }
        let m = c.layout.rare().margin;
        let s = measure(c, Size::new(avail_w, f32::INFINITY), cx);
        let outer = Size::new(s.w + m.horizontal(), s.h + m.vertical());
        let add = if count == 0 { outer.w } else { gap + outer.w };
        if count > 0 && avail_w.is_finite() && w + add > avail_w + 0.5 {
            lines.push((start, i, w, h));
            start = i;
            w = outer.w;
            h = outer.h;
            count = 1;
        } else {
            w += add;
            h = h.max(outer.h);
            count += 1;
        }
        sizes.push(s);
    }
    lines.push((start, el.children.len(), w, h));
    (lines, sizes)
}

fn measure_wrap(el: &mut Element, avail: Size, cx: &mut LayoutCx) -> Size {
    let row_gap = el.layout.rare().row_gap.unwrap_or(el.layout.gap);
    let (lines, _) = wrap_lines(el, avail.w, cx);
    let w = lines.iter().map(|l| l.2).fold(0.0f32, f32::max);
    let h = lines.iter().map(|l| l.3).sum::<f32>() + row_gap * lines.len().saturating_sub(1) as f32;
    Size::new(w, h)
}

fn arrange_wrap(el: &mut Element, inner: Rect, cx: &mut LayoutCx) {
    let gap = el.layout.gap;
    let row_gap = el.layout.rare().row_gap.unwrap_or(gap);
    let align = el.layout.align.resolve(Direction::Row);
    let justify = el.layout.justify;
    let (lines, sizes) = wrap_lines(el, inner.w, cx);
    let mut y = inner.y;
    for (start, end, line_w, line_h) in lines {
        let n = (start..end).filter(|&i| !el.children[i].out_of_flow()).count();
        let remaining = (inner.w - line_w).max(0.0);
        let (mut x, spacing) = match justify {
            Justify::Center => (remaining * 0.5, gap),
            Justify::End => (remaining, gap),
            Justify::SpaceBetween if n > 1 => (0.0, gap + remaining / (n - 1) as f32),
            _ => (0.0, gap),
        };
        #[allow(clippy::needless_range_loop)] // `i` geht auch an arrange_child
        for i in start..end {
            if el.children[i].out_of_flow() {
                continue;
            }
            let s = sizes[i];
            let m = el.children[i].layout.rare().margin;
            let h = if align == Align::Stretch { line_h - m.vertical() } else { s.h };
            let dy = match align {
                Align::Center => (line_h - m.vertical() - h) * 0.5,
                Align::End => line_h - m.vertical() - h,
                _ => 0.0,
            };
            arrange_child(el, i, Rect::new(inner.x + x + m.left, y + m.top + dy, s.w, h), cx);
            x += s.w + m.horizontal() + spacing;
        }
        y += line_h + row_gap;
    }
}

// ------------------------------------------------------------------ Grid

fn grid_cells(el: &Element) -> Vec<(usize, u16, u16)> {
    // (Kind-Index, Zeile, Startspalte)
    let cols = el.layout.rare().grid_cols.max(1);
    let mut out = Vec::new();
    let (mut r, mut c) = (0u16, 0u16);
    for (i, ch) in el.children.iter().enumerate() {
        if ch.out_of_flow() {
            continue;
        }
        let span = ch.layout.rare().col_span.clamp(1, cols);
        if c + span > cols {
            r += 1;
            c = 0;
        }
        out.push((i, r, c));
        c += span;
        if c >= cols {
            r += 1;
            c = 0;
        }
    }
    out
}

fn grid_col_width(el: &Element, inner_w: f32) -> f32 {
    let cols = el.layout.rare().grid_cols.max(1) as f32;
    ((inner_w - el.layout.gap * (cols - 1.0)) / cols).max(0.0)
}

fn measure_grid(el: &mut Element, avail: Size, cx: &mut LayoutCx) -> Size {
    let cells = grid_cells(el);
    let gap = el.layout.gap;
    let row_gap = el.layout.rare().row_gap.unwrap_or(gap);
    let cols = el.layout.rare().grid_cols.max(1) as f32;
    let col_w = if avail.w.is_finite() {
        grid_col_width(el, avail.w)
    } else {
        cells
            .iter()
            .map(|&(i, _, _)| measure(&mut el.children[i], Size::new(f32::INFINITY, f32::INFINITY), cx).w)
            .fold(0.0, f32::max)
    };
    let rows = cells.iter().map(|c| c.1 as usize + 1).max().unwrap_or(0);
    let mut heights = vec![0.0f32; rows];
    for &(i, r, _) in &cells {
        let span = el.children[i].layout.rare().col_span.clamp(1, cols as u16) as f32;
        let w = col_w * span + gap * (span - 1.0);
        let s = measure(&mut el.children[i], Size::new(w, f32::INFINITY), cx);
        heights[r as usize] = heights[r as usize].max(s.h);
    }
    let h = heights.iter().sum::<f32>() + row_gap * rows.saturating_sub(1) as f32;
    Size::new(col_w * cols + gap * (cols - 1.0), h)
}

fn arrange_grid(el: &mut Element, inner: Rect, cx: &mut LayoutCx) {
    let cells = grid_cells(el);
    let gap = el.layout.gap;
    let row_gap = el.layout.rare().row_gap.unwrap_or(gap);
    let cols = el.layout.rare().grid_cols.max(1);
    let col_w = grid_col_width(el, inner.w);
    let rows = cells.iter().map(|c| c.1 as usize + 1).max().unwrap_or(0);
    let mut heights = vec![0.0f32; rows];
    let mut widths = Vec::with_capacity(cells.len());
    for &(i, r, _) in &cells {
        let span = el.children[i].layout.rare().col_span.clamp(1, cols) as f32;
        let w = col_w * span + gap * (span - 1.0);
        let s = measure(&mut el.children[i], Size::new(w, f32::INFINITY), cx);
        heights[r as usize] = heights[r as usize].max(s.h);
        widths.push(w);
    }
    let mut ys = Vec::with_capacity(rows);
    let mut y = inner.y;
    for h in &heights {
        ys.push(y);
        y += h + row_gap;
    }
    let align = el.layout.align.resolve(Direction::Grid);
    for (k, &(i, r, c)) in cells.iter().enumerate() {
        let x = inner.x + c as f32 * (col_w + gap);
        let row_h = heights[r as usize];
        let h = if align == Align::Stretch || el.children[i].layout.height == Length::Fill {
            row_h
        } else {
            measure(&mut el.children[i], Size::new(widths[k], f32::INFINITY), cx).h
        };
        let dy = match align {
            Align::Center => (row_h - h) * 0.5,
            Align::End => row_h - h,
            _ => 0.0,
        };
        arrange_child(el, i, Rect::new(x, ys[r as usize] + dy, widths[k], h), cx);
    }
}

// ------------------------------------------------------------------ Scroll & Listen

/// Neue Maße einer Scroll-Fläche übernehmen. Was gerade läuft, bleibt dabei stehen: am Ende
/// festgehalten (`stick_to_end`) wandert die Position samt Gummiband, Abprall und Mausrad-Feder
/// mit dem Ende; ein Zurückfedern über das Ende hinaus behält seinen Abstand zum Ende, auch wenn
/// der Inhalt schrumpft. Nur ohne beides springt eine Position hinter dem Ende auf das Ende.
fn settle_scroll(
    st: &mut crate::state::ScrollState,
    max: f64,
    viewport: f32,
    content: f32,
    stick: bool,
    handle: Option<crate::scroll_handle::ScrollHandle>,
) {
    let old = st.max;
    st.max = max;
    st.viewport = viewport;
    st.content = content;
    st.handle = handle;
    if st.max <= 0.5 {
        st.offset = 0.0;
        st.target = None;
        st.velocity = 0.0;
        // Passt alles hinein, steht man am Ende: wächst der Inhalt, geht es mit.
        st.stuck = true;
        return;
    }
    if stick && st.stuck {
        let shift = st.max - if old > 0.5 { old } else { 0.0 };
        st.offset += shift;
        if let Some(t) = st.target.as_mut() {
            *t += shift;
        }
    } else if st.offset > st.max {
        let over = if old > 0.5 { (st.offset - old).max(0.0) } else { 0.0 };
        st.offset = st.max + over;
    }
    let limit = st.band_limit();
    st.offset = st.offset.clamp(-limit, st.max + limit);
    if let Some(t) = st.target.as_mut() {
        *t = t.clamp(0.0, st.max);
    }
}

/// `horizontal`: Inhalt darf breiter sein als der Bereich (statt höher).
fn arrange_scroll(el: &mut Element, inner: Rect, horizontal: bool, cx: &mut LayoutCx) {
    let (content, area) = if horizontal {
        let c = measure_stack(el, Size::new(f32::INFINITY, inner.h), cx);
        el.extra_mut().content = Size::new(c.w, inner.h);
        (c, Rect::new(inner.x, inner.y, c.w.max(inner.w), inner.h))
    } else {
        let c = measure_stack(el, Size::new(inner.w, f32::INFINITY), cx);
        el.extra_mut().content = Size::new(inner.w, c.h);
        (c, Rect::new(inner.x, inner.y, inner.w, c.h.max(inner.h)))
    };
    let mut saved = el.layout.direction;
    if saved == Direction::Stack {
        saved = if horizontal { Direction::Row } else { Direction::Column };
    }
    let dir = std::mem::replace(&mut el.layout.direction, saved);
    match saved {
        Direction::Grid => arrange_grid(el, area, cx),
        Direction::Row if el.layout.wrap => arrange_wrap(el, area, cx),
        _ => arrange_children(el, area, cx),
    }
    el.layout.direction = dir;
    let handle = el.extra.as_ref().and_then(|e| e.scroll_handle);
    let stick = el.extra.as_ref().is_some_and(|e| e.stick_end);
    let st = cx.store.scroll(el.id);
    st.is_virtual = false;
    let (content, viewport) = if horizontal { (content.w, inner.w) } else { (content.h, inner.h) };
    settle_scroll(st, (content - viewport).max(0.0) as f64, viewport, content, stick, handle);
    // Suche im Text und „zu Element mit test_id scrollen“ brauchen die fertigen Rechtecke.
    let top = if horizontal { area.x } else { area.y };
    if let Some(f) = el.extra.as_ref().and_then(|e| e.find) {
        crate::find::update(f, el, top, st);
    }
    if let Some(h) = handle {
        if let Some((id, margin)) = crate::scroll_handle::take_id_request(h) {
            let y = el.children.iter().find_map(|c| crate::find::test_id_top(c, &id, top));
            if let Some(y) = y {
                crate::scroll_handle::set_offset_request(h, (y - margin).max(0.0));
            }
        }
        crate::scroll_handle::sync(h, el.id, st, None);
    }
}

fn arrange_virtual(el: &mut Element, inner: Rect, cx: &mut LayoutCx) {
    let (count, row_h, measured, builder) = match &el.kind {
        Kind::VirtualList { count, row_height, measured, builder } => (*count, *row_height, *measured, builder.clone()),
        _ => return,
    };
    if measured {
        arrange_virtual_measured(el, inner, count, row_h, builder, cx);
        return;
    }
    let total = count as f64 * row_h as f64;
    let handle = el.extra.as_ref().and_then(|e| e.scroll_handle);
    let stick = el.extra.as_ref().is_some_and(|e| e.stick_end);
    let st = cx.store.scroll(el.id);
    st.is_virtual = true;
    settle_scroll(st, (total - inner.h as f64).max(0.0), inner.h, total as f32, stick, handle);
    if let Some(h) = handle {
        crate::scroll_handle::sync(h, el.id, st, Some(row_h));
    }
    let offset = st.offset;
    let first = ((offset / row_h as f64).floor() as i64 - 2).max(0) as usize;
    let last = (((offset + inner.h as f64) / row_h as f64).ceil() as usize + 2).min(count);
    // Beim Scrollen bleibt der Builder derselbe. Nur die beiden Ränder ändern sich.
    // Nach jedem View-Build müssen dagegen auch die Hooks der Zeilen erneut laufen.
    if cx.keep_rows {
        el.children.retain(|r| r.key.is_some_and(|k| (first..last).contains(&(k as usize))));
    } else {
        el.children.clear();
    }
    let inherited = el.text_props;
    let list_id = el.id;
    fill_virtual_rows(el, list_id, first, last, &builder, &inherited, cx);
    assign_ids(el);
    for k in 0..el.children.len() {
        let i = first + k;
        // Position relativ zum Scroll-Offset in f64 berechnen → keine Präzisionsverluste.
        let y = (i as f64 * row_h as f64 - offset) as f32;
        arrange_child(el, k, Rect::new(inner.x, inner.y + y, inner.w, row_h), cx);
    }
    el.extra_mut().content = Size::new(inner.w, total as f32);
}

/// Fehlende Zeilen im Bereich `first..last` bauen und die vorhandenen (nach Schlüssel
/// fortbestehenden) in Reihenfolge `first..last` einsortieren.
fn fill_virtual_rows(
    el: &mut Element,
    list_id: u64,
    first: usize,
    last: usize,
    builder: &crate::element::RowFn,
    inherited: &TextProps,
    cx: &mut LayoutCx,
) {
    let kept_start = el.children.first().and_then(|r| r.key).map_or(first, |k| k as usize);
    let kept = el.children.len();
    // Zeilen entstehen hier statt im View-Build – für die Lecksuche (`Signal::new`) zählen sie als Build.
    velt_core::signal::build_scope(|| {
        for i in (first..kept_start).chain(kept_start + kept..last) {
            cx.rows_built += 1;
            let mut r = crate::component::with_key((list_id, i as u64), || builder(i));
            r.key = Some(i as u64);
            resolve_text(&mut r, inherited);
            el.children.push(r);
        }
    });
    if kept_start > first && kept > 0 {
        let n = (kept + kept_start - first).min(el.children.len());
        el.children[..n].rotate_right(kept_start - first);
    }
}

/// Variable Höhen: sichtbare Zeilen bauen, messen und im Fensterbaum (`ListState`) merken.
/// Der Scroll-Anker (oberste sichtbare Zeile) bleibt beim Ändern von Höhen darüber stehen.
fn arrange_virtual_measured(
    el: &mut Element,
    inner: Rect,
    count: usize,
    estimate: f32,
    builder: crate::element::RowFn,
    cx: &mut LayoutCx,
) {
    let handle = el.extra.as_ref().and_then(|e| e.scroll_handle);
    let list_id = el.id;
    let total0 = cx.store.list(list_id, count, estimate).total();
    let max0 = (total0 - inner.h as f64).max(0.0);
    {
        let st = cx.store.scroll(list_id);
        st.is_virtual = true;
        st.max = max0;
        st.viewport = inner.h;
        st.content = total0 as f32;
        if st.max <= 0.5 {
            st.offset = 0.0;
            st.target = None;
            st.velocity = 0.0;
        } else {
            let over = crate::state::MAX_OVERSCROLL;
            st.offset = st.offset.clamp(-over, st.max + over);
            if !st.gesture && st.target.is_none() && st.offset > st.max {
                st.offset = st.max;
            }
            if let Some(t) = st.target.as_mut() {
                *t = t.clamp(0.0, st.max);
            }
        }
    }
    if let Some(h) = handle {
        if let Some(row) = crate::scroll_handle::take_row(h)
            && count > 0
        {
            let row = row.min(count - 1);
            let (top, height) = {
                let ls = cx.store.list(list_id, count, estimate);
                (ls.prefix(row), ls.height_at(row) as f64)
            };
            let st = cx.store.scroll(list_id);
            let off = st.offset.clamp(0.0, st.max.max(0.0));
            let next = if top < off {
                top
            } else if top + height > off + inner.h as f64 {
                (top + height - inner.h as f64).min(top)
            } else {
                off
            };
            st.offset = next.clamp(0.0, st.max.max(0.0));
            st.target = None;
            st.velocity = 0.0;
        }
        let st = cx.store.scroll(list_id);
        crate::scroll_handle::sync(h, list_id, st, Some(estimate));
    }
    let offset0 = cx.store.peek(list_id).and_then(|e| e.scroll.as_ref()).map(|s| s.offset).unwrap_or(0.0);
    let at_bottom = max0 > 0.5 && offset0 >= max0 - 0.5;
    let (anchor_idx, anchor_delta) = {
        let ls = cx.store.list(list_id, count, estimate);
        let ai = ls.index_at(offset0);
        (ai, offset0 - ls.prefix(ai))
    };
    let first = anchor_idx.saturating_sub(2);
    let mut last = if count == 0 {
        0
    } else {
        let ls = cx.store.list(list_id, count, estimate);
        (ls.index_at(offset0 + inner.h as f64) + 3).min(count)
    };
    if cx.keep_rows {
        el.children.retain(|r| r.key.is_some_and(|k| (first..last).contains(&(k as usize))));
    } else {
        el.children.clear();
    }
    let inherited = el.text_props;
    let mut guard_iters = 0;
    loop {
        fill_virtual_rows(el, list_id, first, last, &builder, &inherited, cx);
        for k in 0..el.children.len() {
            let i = first + k;
            let h = measure(&mut el.children[k], Size::new(inner.w, f32::INFINITY), cx).h;
            cx.store.list(list_id, count, estimate).set_height(i, h);
        }
        let (covered, avg) = {
            let ls = cx.store.list(list_id, count, estimate);
            let end = ls.prefix(last);
            let span = (last - first).max(1) as f64;
            (end, (end - ls.prefix(first)) / span)
        };
        let need = offset0 + inner.h as f64 + 2.0 * estimate as f64;
        guard_iters += 1;
        if last >= count || covered >= need || guard_iters >= 32 {
            break;
        }
        let extra = (((need - covered) / avg.max(1.0)).ceil() as usize).clamp(1, 128);
        last = (last + extra).min(count);
    }
    assign_ids(el);
    let (total, offset) = {
        let ls = cx.store.list(list_id, count, estimate);
        let total = ls.total();
        let max = (total - inner.h as f64).max(0.0);
        let off = if at_bottom {
            max
        } else if offset0 <= 0.001 {
            0.0
        } else {
            (ls.prefix(anchor_idx) + anchor_delta).clamp(0.0, max)
        };
        (total, off)
    };
    {
        let st = cx.store.scroll(list_id);
        let max = (total - inner.h as f64).max(0.0);
        st.max = max;
        st.viewport = inner.h;
        st.content = total as f32;
        st.offset = offset;
        if let Some(t) = st.target.as_mut() {
            *t = t.clamp(0.0, max);
        }
    }
    let offset = {
        let st = cx.store.scroll(list_id);
        st.offset
    };
    if let Some(h) = handle {
        let st = cx.store.scroll(list_id);
        crate::scroll_handle::sync(h, list_id, st, Some(estimate));
    }
    let offset = cx.store.peek(list_id).and_then(|e| e.scroll.as_ref()).map(|s| s.offset).unwrap_or(offset);
    for k in 0..el.children.len() {
        let i = first + k;
        let (y, h) = {
            let ls = cx.store.list(list_id, count, estimate);
            ((ls.prefix(i) - offset) as f32, ls.height_at(i))
        };
        arrange_child(el, k, Rect::new(inner.x, inner.y + y, inner.w, h), cx);
    }
    el.extra_mut().content = Size::new(inner.w, total as f32);
}

/// Portal-Inhalt (Kind 0 des Portals) für gegebene Größe layouten.
pub(crate) fn measure_free(el: &mut Element, avail: Size, cx: &mut LayoutCx) -> Size {
    measure(el, avail, cx)
}

/// Erst ab der ersten Verschiebung nötig. Einfügen und Entfernen am Anfang
/// oder in der Mitte brauchen dank gemeinsamem Ende meist keinen Index.
/// Nach einem Rebuild: Teilbäume, die für das Layout gleich geblieben sind (gleiche Art, gleicher
/// Layout-Stil, gleicher Text, gleiche Schlüssel und Kinder), übernehmen Messungen, Rechtecke und
/// Text-Layouts des alten Baums. Das Layout rechnet dann nur noch, was sich wirklich geändert hat –
/// Tippen in ein Suchfeld vermisst nicht mehr die ganze Liste daneben. Gibt zurück, ob der ganze
/// Teilbaum gleich ist. Räumt den alten Baum dabei ab: verglichene Kinder werden gleich freigegeben,
/// solange sie noch im Cache liegen, und Text-Layouts wandern ohne Referenzzählung herüber.
///
/// Kinder werden wie in React zugeordnet (`reuse_children`): nach `key`, ohne Schlüssel über
/// gleiche Enden – eine oben eingefügte oder herausgefilterte Zeile kostet nicht mehr die Messungen
/// aller Zeilen dahinter.
///
/// Löst im selben Durchgang die Text-Stile des neuen Baums auf (`resolve_text`) – vorher ein
/// eigener Lauf über den ganzen Baum. `inherited` sind die aufgelösten Eigenschaften des
/// Elternelements; `None`: der neue Baum ist schon aufgelöst.
pub(crate) fn reuse_layout(new: &mut Element, old: &mut Element, inherited: Option<&TextProps>) -> bool {
    if let Some(inherited) = inherited {
        resolve_node(new, inherited);
    }
    // Portal-Inhalt bekommt seine Id vom Portal, nicht vom Elternelement: gar nichts übernehmen.
    if matches!(new.kind, Kind::Portal(_)) {
        if inherited.is_some() {
            for c in &mut new.children {
                resolve_text(c, &new.text_props);
            }
        }
        return false;
    }
    let mut same = same_node(new, old);
    // Auch unter einem geänderten Element bleiben gleiche Teilbäume erhalten.
    same &= reuse_children(&mut new.children, &mut old.children, inherited.map(|_| &new.text_props));
    // Die Rekursion hat die Enkel schon freigegeben – jetzt die verglichenen Kinder, solange sie warm sind.
    drop(std::mem::take(&mut old.children));
    if same {
        new.measure_cache = old.measure_cache.take();
        new.text_layout = old.text_layout.take();
        new.rect = old.rect;
        new.id = old.id;
        if let Some(c) = old.extra.as_deref().map(|e| e.content)
            && c != Size::ZERO
        {
            new.extra_mut().content = c;
        }
        new.subtree = old.subtree;
        new.sorted = sort_axis(new);
        new.reused = true;
    } else if new.measure_cache.is_none()
        && let Some(mut cache) = old.measure_cache.take()
    {
        // Geändert: die Messungen gelten nicht mehr, die Box des alten Elements aber schon
        // (spart malloc beim Messen und free beim Abräumen).
        cache.clear();
        new.measure_cache = Some(cache);
    }
    same
}

/// Wie [`reuse_layout`], aber für einen frisch gebauten, noch nicht aufgelösten Baum: löst in
/// demselben Durchgang die Text-Vererbung auf und übernimmt unveränderte Teilbäume.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn reuse_layout_resolved(new: &mut Element, old: &mut Element) -> bool {
    reuse_layout(new, old, Some(&TextProps::default()))
}

/// Wie [`reuse_layout_resolved`], sammelt aber verschwundene Elemente mit `.exit(..)` in `exits`
/// (für die Exit-Animation).
pub(crate) fn reuse_layout_resolved_exits(new: &mut Element, old: &mut Element, exits: &mut Vec<Element>) -> bool {
    reuse_layout_collect(new, old, Some(&TextProps::default()), Some(exits))
}

/// Das Element selbst (ohne Kinder) ist für das Layout gleich: Art, Layout-Stil, Schlüssel, Text.
#[inline]
fn same_node(new: &Element, old: &Element) -> bool {
    new.layout == old.layout
        && new.key == old.key
        && match (&new.kind, &old.kind) {
            (Kind::Container, Kind::Container) | (Kind::Canvas(_), Kind::Canvas(_)) => true,
            (Kind::Icon(a), Kind::Icon(b)) => a == b,
            // Ohne altes Layout (neue Schriften eingemischt, ausgeblendet) gibt es nichts zu übernehmen.
            (Kind::Text(a), Kind::Text(b)) => {
                a.text == b.text
                    && a.style == b.style
                    && a.wrap == b.wrap
                    && a.truncate == b.truncate
                    && old.text_layout.is_some()
            }
            // Scroll-Container (Zustand im Store, den `arrange` pflegt), Eingabefeld (Signalwert),
            // Bild (Ladezustand), virtuelle Liste (Zeilen-Builder), Memo (eigener Cache) und Portal
            // hängen an Zustand außerhalb des Elements: selbst immer neu layouten – ihr Inhalt darf
            // übernommen werden.
            _ => false,
        }
}

/// Würde `reuse_layout` den ganzen Teilbaum übernehmen? Nur lesend, endet beim ersten Unterschied.
/// Erwartet einen aufgelösten neuen Teilbaum.
fn same_subtree(new: &Element, old: &Element) -> bool {
    same_node(new, old)
        && new.children.len() == old.children.len()
        && new.children.iter().zip(&old.children).all(|(n, o)| same_subtree(n, o))
}

/// Ordnet jedem neuen Kind höchstens ein altes zu und übernimmt paarweise (`reuse_layout`); neue
/// Kinder ohne Partner werden nur aufgelöst. `true` nur, wenn es gleich viele Kinder in derselben
/// Reihenfolge sind und jedes Paar gleich ist.
///
/// - Gleiche Anzahl und Schlüssel an gleicher Stelle (auch beide ohne): nach Index – der häufigste
///   Fall, genau wie vor dem Abgleich. Ab dem ersten anderen Schlüssel übernimmt `reuse_moved`.
/// - Sonst zuerst die gleichen Enden. Paare mit gleichem Schlüssel gehören immer zusammen; ohne
///   Schlüssel endet ein Ende am ersten ungleichen Paar und verbraucht dessen altes Kind. Deshalb
///   zuerst hinten (oben eingefügt oder entfernt), außer das erste Paar ist gleich (unten
///   angehängt oder entfernt) – sonst bliebe dort ein Kind ohne Partner.
/// - Dazwischen nach Schlüssel, Kinder ohne Schlüssel der Reihe nach.
///
/// Die Zuordnung entscheidet nur, wie viel übernommen wird, nie über das Ergebnis: `reuse_layout`
/// vergleicht jedes Paar vollständig. Ein verschobenes Kind behält Messungen und Text-Layouts; Lage
/// und (ohne Schlüssel) Id rechnet `arrange` neu.
#[inline]
fn reuse_children(new: &mut [Element], old: &mut [Element], inherited: Option<&TextProps>) -> bool {
    if new.len() != old.len() {
        reuse_moved(new, old, inherited);
        return false;
    }
    let mut same = true;
    for k in 0..new.len() {
        if new[k].key != old[k].key {
            reuse_moved(&mut new[k..], &mut old[k..], inherited);
            return false;
        }
        same &= reuse_layout(&mut new[k], &mut old[k], inherited);
    }
    same
}

/// `reuse_children` ab dem ersten Unterschied in Anzahl oder Schlüsseln: gleiche Enden, dann nach
/// Schlüssel bzw. der Reihe nach.
#[inline(never)]
fn reuse_moved(new: &mut [Element], old: &mut [Element], inherited: Option<&TextProps>) {
    let (n, m) = (new.len(), old.len());
    let mut i = 0;
    // Ab hier sind Kinder hinzugekommen, weggefallen oder umgeordnet: das Elternelement ist geändert.
    // Die Probe vergleicht aufgelöste Stile – das erste neue Kind dafür vorher auflösen.
    let mut first_resolved = false;
    let front_first = n != m && n > 0 && m > 0 && new[0].key.is_none() && {
        if let Some(p) = inherited {
            resolve_text(&mut new[0], p);
            first_resolved = true;
        }
        same_subtree(&new[0], &old[0])
    };
    let inherited_at = |k: usize| if k == 0 && first_resolved { None } else { inherited };
    let pair = |a: &mut Element, b: &mut Element, k: usize| reuse_layout(a, b, inherited_at(k));
    let (mut ne, mut oe) = (n, m);
    for pass in 0..2 {
        if (pass == 0) == front_first {
            while i < ne && i < oe && new[i].key == old[i].key {
                i += 1;
                if !pair(&mut new[i - 1], &mut old[i - 1], i - 1) && new[i - 1].key.is_none() {
                    break;
                }
            }
        } else {
            while ne > i && oe > i && new[ne - 1].key == old[oe - 1].key {
                ne -= 1;
                oe -= 1;
                if !pair(&mut new[ne], &mut old[oe], ne) && new[ne].key.is_none() {
                    break;
                }
            }
        }
    }
    let (lo, new, old) = (i, &mut new[i..ne], &mut old[i..oe]);
    let alone = |c: &mut Element, k: usize| {
        if let Some(p) = inherited_at(k) {
            resolve_text(c, p);
        }
    };
    if new.iter().all(|c| c.key.is_none()) && old.iter().all(|c| c.key.is_none()) {
        for (k, c) in new.iter_mut().enumerate() {
            match old.get_mut(k) {
                Some(o) => {
                    pair(c, o, lo + k);
                }
                None => alone(c, lo + k),
            }
        }
        return;
    }
    let mut keyed: velt_core::FxHashMap<u64, usize> = Default::default();
    keyed.reserve(old.len());
    let mut unkeyed = Vec::new();
    for (j, c) in old.iter().enumerate() {
        match c.key {
            Some(k) => {
                keyed.entry(k).or_insert(j);
            }
            None => unkeyed.push(j),
        }
    }
    let mut unkeyed = unkeyed.into_iter();
    for (k, c) in new.iter_mut().enumerate() {
        let j = match c.key {
            Some(key) => keyed.remove(&key),
            None => unkeyed.next(),
        };
        match j {
            Some(j) => {
                pair(c, &mut old[j], lo + k);
            }
            None => alone(c, lo + k),
        }
    }
}

fn reuse_moved_collect(
    new: &mut [Element],
    old: &mut [Element],
    inherited: Option<&TextProps>,
    mut exits: Option<&mut Vec<Element>>,
) {
    let mut old_matched = exits.as_ref().map(|_| vec![false; old.len()]);
    if new.is_empty() {
        if let Some(ex) = exits.as_deref_mut() {
            for o in old.iter_mut() {
                take_exits(o, ex);
            }
        }
        return;
    }
    if old.is_empty() {
        if let Some(inh) = inherited {
            for n in new {
                resolve_text(n, inh);
            }
        }
        return;
    }
    let mut matched = inherited.map(|_| vec![false; new.len()]);
    let mut end = 0;
    for (n, o) in new.iter_mut().rev().zip(old.iter_mut().rev()) {
        if n.key.is_none() || n.key != o.key {
            break;
        }
        reuse_layout_collect(n, o, inherited, exits.as_deref_mut());
        end += 1;
    }
    if let Some(m) = matched.as_mut() {
        for slot in &mut m[new.len() - end..] {
            *slot = true;
        }
    }
    if let Some(m) = old_matched.as_mut() {
        for slot in &mut m[old.len() - end..] {
            *slot = true;
        }
    }
    let limit = new.len() - end;
    let limit_old = old.len() - end;
    {
        let new_part = &mut new[..limit];
        let old_part = &mut old[..limit_old];
        let mut by_key = FxHashMap::default();
        by_key.reserve(old_part.len());
        for (i, o) in old_part.iter().enumerate() {
            if let Some(key) = o.key {
                by_key.insert(key, i);
            }
        }
        for (i, n) in new_part.iter_mut().enumerate() {
            let index = match n.key {
                Some(k) => by_key.remove(&k),
                None => old_part.get(i).filter(|o| o.key.is_none()).map(|_| i),
            };
            if let Some(j) = index {
                reuse_layout_collect(n, &mut old_part[j], inherited, exits.as_deref_mut());
                if let Some(m) = matched.as_mut() {
                    m[i] = true;
                }
                if let Some(m) = old_matched.as_mut() {
                    m[j] = true;
                }
            }
        }
    }
    if let (Some(inh), Some(m)) = (inherited, matched.as_ref()) {
        for (i, n) in new.iter_mut().enumerate() {
            if !m[i] {
                resolve_text(n, inh);
            }
        }
    }
    if let Some(ex) = exits
        && let Some(m) = old_matched
    {
        for (i, o) in old.iter_mut().enumerate() {
            if !m[i] {
                take_exits(o, ex);
            }
        }
    }
}

/// Alle Elemente mit `.exit(..)` aus einem entfernten Teilbaum herausnehmen (der Rest wird
/// normal abgeräumt). Das erste solche Element nimmt seinen ganzen Teilbaum mit.
pub(crate) fn take_exits(el: &mut Element, out: &mut Vec<Element>) {
    if el.rare().exit.is_some() {
        let taken = std::mem::replace(el, Element::new(Kind::Container));
        out.push(taken);
    } else {
        for c in &mut el.children {
            take_exits(c, out);
        }
    }
}

fn kind_variant_same(a: &Kind, b: &Kind) -> bool {
    matches!(
        (a, b),
        (Kind::Container, Kind::Container)
            | (Kind::Text(_), Kind::Text(_))
            | (Kind::Scroll { .. }, Kind::Scroll { .. })
            | (Kind::VirtualList { .. }, Kind::VirtualList { .. })
            | (Kind::TextInput(_), Kind::TextInput(_))
            | (Kind::Canvas(_), Kind::Canvas(_))
            | (Kind::Portal(_), Kind::Portal(_))
            | (Kind::Icon(_), Kind::Icon(_))
            | (Kind::Image(_), Kind::Image(_))
            | (Kind::Memo(_), Kind::Memo(_))
    )
}

fn reuse_layout_collect(
    new: &mut Element,
    old: &mut Element,
    inherited: Option<&TextProps>,
    mut exits: Option<&mut Vec<Element>>,
) -> bool {
    let inherited_children = inherited.map(|inh| resolve_text_node(new, inh));
    if matches!(new.kind, Kind::Portal(_)) {
        // Portal-Inhalt bekommt seine Id vom Portal: Layout nicht übernehmen, aber Text auflösen.
        if let Some(inh) = inherited_children.as_ref() {
            for c in &mut new.children {
                resolve_text(c, inh);
            }
        }
        return false;
    }
    if !kind_variant_same(&new.kind, &old.kind) {
        // Element durch eine andere Art ersetzt (z. B. bedingter Inhalt): der alte Teilbaum ist weg.
        if let Some(inh) = inherited_children.as_ref() {
            for c in &mut new.children {
                resolve_text(c, inh);
            }
        }
        if let Some(ex) = exits.as_deref_mut() {
            take_exits(old, ex);
        }
        return false;
    }
    // `child_if`/`child_opt` halten den Platz mit einem versteckten Platzhalter frei: Ein
    // verschwindendes Element mit `.exit(..)` blendet dort aus, statt sofort zu verschwinden.
    if old.rare().exit.is_some() && new.layout.hidden {
        if let Some(inh) = inherited_children.as_ref() {
            for c in &mut new.children {
                resolve_text(c, inh);
            }
        }
        if let Some(ex) = exits.as_deref_mut() {
            take_exits(old, ex);
        }
        return false;
    }
    let mut same = new.layout == old.layout && new.key == old.key && new.children.len() == old.children.len();
    match (&new.kind, &old.kind) {
        (Kind::Container, Kind::Container) | (Kind::Canvas(_), Kind::Canvas(_)) => {}
        (Kind::Icon(a), Kind::Icon(b)) => same &= a == b,
        (Kind::Text(a), Kind::Text(b)) => {
            // Ohne altes Layout (neue Schriften eingemischt, ausgeblendet) gibt es nichts zu übernehmen.
            same &= a.text == b.text
                && a.style == b.style
                && a.wrap == b.wrap
                && a.truncate == b.truncate
                && old.text_layout.is_some();
        }
        // Scroll-Container (Zustand im Store, den `arrange` pflegt), Eingabefeld (Signalwert), Bild
        // (Ladezustand), virtuelle Liste (Zeilen-Builder) und Memo (eigener Cache) hängen an Zustand
        // außerhalb des Elements: selbst immer neu layouten – ihr Inhalt darf übernommen werden.
        _ => same = false,
    }
    // Auch unter einem geänderten Element bleiben gleiche Teilbäume erhalten.
    let old_len = old.children.len();
    let mut moved = false;
    for (i, (n, o)) in new.children.iter_mut().zip(old.children.iter_mut()).enumerate() {
        if n.key != o.key {
            reuse_moved_collect(
                &mut new.children[i..],
                &mut old.children[i..],
                inherited_children.as_ref(),
                exits.as_deref_mut(),
            );
            same = false;
            moved = true;
            break;
        }
        same &= reuse_layout_collect(n, o, inherited_children.as_ref(), exits.as_deref_mut());
    }
    if !moved {
        // Kinder, die es im alten Baum nicht gab (neuer Baum länger) oder die nicht gepaart
        // wurden, brauchen ebenfalls ihre aufgelösten Text-Eigenschaften.
        if let Some(inh) = inherited_children.as_ref() {
            let start = old_len.min(new.children.len());
            for n in &mut new.children[start..] {
                resolve_text(n, inh);
            }
        }
        // Überzählige alte Kinder am Ende sind entfernt.
        if let Some(ex) = exits
            && old_len > new.children.len()
        {
            for o in &mut old.children[new.children.len()..] {
                take_exits(o, ex);
            }
        }
    }
    // Die Rekursion hat die Enkel schon freigegeben – jetzt die verglichenen Kinder, solange sie warm sind.
    drop(std::mem::take(&mut old.children));
    if same {
        new.measure_cache = old.measure_cache.take();
        new.text_layout = old.text_layout.take();
        new.rect = old.rect;
        new.id = old.id;
        if let Some(c) = old.extra.as_deref().map(|e| e.content)
            && c != Size::ZERO
        {
            new.extra_mut().content = c;
        }
        new.subtree = old.subtree;
        new.sorted = sort_axis(new);
        new.reused = true;
    } else if new.measure_cache.is_none()
        && let Some(mut cache) = old.measure_cache.take()
    {
        // Geändert: die Messungen gelten nicht mehr, die Box des alten Elements aber schon
        // (spart malloc beim Messen und free beim Abräumen).
        cache.clear();
        new.measure_cache = Some(cache);
    }
    same
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::element::{col, div, grid, row, stack, text};

    fn run(mut root: Element, w: f32, h: f32) -> Element {
        let mut text_system = TextSystem::new_fast();
        let mut store = StateStore::default();
        resolve_text(&mut root, &crate::style::TextProps::default());
        let mut cx = LayoutCx::new(&mut text_system, &mut store);
        layout_root(&mut root, Size::new(w, h), 1, &mut cx);
        root
    }

    fn rects(el: &Element, out: &mut Vec<Rect>) {
        out.push(el.rect);
        for c in &el.children {
            rects(c, out);
        }
    }

    #[test]
    fn verschobene_zeilen_behalten_messungen_und_ids() {
        let tree = |ids: &[u32]| {
            let mut root = col().children(ids.iter().map(|i| row().key(i).child(text(format!("Artikel {i}")))));
            resolve_text(&mut root, &crate::style::TextProps::default());
            root
        };
        let mut ts = TextSystem::new_fast();
        let mut store = StateStore::default();
        let mut old = tree(&[1, 2, 3]);
        let mut lay = |root: &mut Element, ts: &mut TextSystem| {
            layout_root(root, Size::new(400., 400.), 42, &mut LayoutCx::new(ts, &mut store));
            let mut out = vec![];
            rects(root, &mut out);
            out
        };
        lay(&mut old, &mut ts);
        let id = old.children[1].id;
        for ids in [&[0, 1, 2, 3][..], &[3, 2, 1, 0], &[2, 1], &[1, 2]] {
            let mut new = tree(ids);
            assert!(!reuse_layout(&mut new, &mut old, None));
            ts.reset_stats();
            let rects = lay(&mut new, &mut ts);
            if ids[0] != 0 {
                assert_eq!(ts.stats.hits + ts.stats.misses, 0);
            }
            assert_eq!(new.children[ids.iter().position(|i| *i == 2).unwrap()].id, id);
            assert_eq!(rects, lay(&mut tree(ids), &mut ts));
            old = new;
        }
    }

    #[test]
    fn rebuild_reuses_layout_of_unchanged_subtrees() {
        let mut ts = TextSystem::new_fast();
        let mut store = StateStore::default();
        let para = "Ein Absatz, der in der Spalte je nach Fensterbreite unterschiedlich oft umbricht.";
        let tree = |title: &str| {
            let mut root =
                col()
                    .p(8.0)
                    .gap(4.0)
                    .child(row().gap(6.0).child(text(title)).child(text("fest").text_center()))
                    .child(col().children((0..50).map(|i| {
                        row().gap(4.0).child(text(format!("Zeile {i}")).grow(1.0)).child(text("rechts").w(80.0))
                    })))
                    .child(col().w_full().child(text(para)));
            resolve_text(&mut root, &crate::style::TextProps::default());
            root
        };
        let mut lay = |root: &mut Element, ts: &mut TextSystem, w: f32| {
            let mut cx = LayoutCx::new(ts, &mut store);
            layout_root(root, Size::new(w, 2000.0), 1, &mut cx);
            let mut out = Vec::new();
            rects(root, &mut out);
            (out, cx.count)
        };
        let lines = |root: &Element| root.children[2].children[0].text_layout.as_ref().map(|l| l.lines.len());
        let mut old = tree("Titel");
        let first = lay(&mut old, &mut ts, 400.0);
        let old_lines = lines(&old);

        // Gleicher Baum neu gebaut: nichts wird neu gesetzt, Ergebnis identisch.
        let mut same = tree("Titel");
        assert!(reuse_layout(&mut same, &mut old, None));
        ts.reset_stats();
        assert_eq!(lay(&mut same, &mut ts, 400.0), first);
        assert_eq!(ts.stats.hits + ts.stats.misses, 0, "unveränderter Baum neu vermessen: {:?}", ts.stats);
        assert_eq!(lines(&same), old_lines);

        // Geänderter Titel: nur er wird neu gesetzt – und das Ergebnis gleicht einem frischen Layout.
        let mut changed = tree("Ein deutlich längerer Titel");
        assert!(!reuse_layout(&mut changed, &mut same, None));
        ts.reset_stats();
        let got = lay(&mut changed, &mut ts, 400.0);
        // 103 Texte im Baum: neu gesetzt wird nur der Titel, abgefragt nur seine Zeile.
        assert_eq!(ts.stats.misses, 1, "{:?}", ts.stats);
        assert!(ts.stats.hits <= 5, "zu viel neu vermessen: {:?}", ts.stats);
        assert_eq!(got, lay(&mut tree("Ein deutlich längerer Titel"), &mut ts, 400.0));

        // Andere Breite nach dem Rebuild: übernommene Umbrüche dürfen nicht stehen bleiben.
        let changed_lines = lines(&changed);
        let mut narrow = tree("Ein deutlich längerer Titel");
        assert!(reuse_layout(&mut narrow, &mut changed, None));
        let got = lay(&mut narrow, &mut ts, 220.0);
        let mut fresh = tree("Ein deutlich längerer Titel");
        assert_eq!(got, lay(&mut fresh, &mut ts, 220.0));
        assert_eq!(lines(&narrow), lines(&fresh));
        assert!(lines(&narrow) > changed_lines, "schmaler muss öfter umbrechen");

        // Neue Schriften eingemischt (`Ui::merge_fonts` leert Text-Layouts und Messungen): der
        // nächste Rebuild darf das Geleerte nicht übernehmen, sonst fehlt der Text.
        fn clear(el: &mut Element) {
            el.text_layout = None;
            el.measure_cache = None;
            el.children.iter_mut().for_each(clear);
        }
        clear(&mut narrow);
        let mut next = tree("Ein deutlich längerer Titel");
        assert!(!reuse_layout(&mut next, &mut narrow, None));
        assert_eq!(lay(&mut next, &mut ts, 220.0), got);
        assert_eq!(lines(&next), lines(&fresh));
        assert!(next.children[0].children[1].text_layout.is_some(), "Text nach Schriftwechsel ohne Layout");
    }

    /// Eingefügte, herausgefilterte und umgeordnete Kinder: übernommen wird nach Schlüssel bzw. über
    /// gleiche Enden, neu gesetzt nur, was wirklich neu ist – und Ids und Rechtecke gleichen immer
    /// einem frischen Layout, mit fester Zeilenhöhe wie mit Höhe aus dem Inhalt.
    #[test]
    fn reuse_follows_keys_and_shifted_ends() {
        fn ids_rects(el: &Element, out: &mut Vec<(u64, Rect)>) {
            out.push((el.id, el.rect));
            for c in &el.children {
                ids_rects(c, out);
            }
        }
        // Die Schriftgröße erbt jede Zeile von der Liste: ungelöste Stile ergäben andere Rechtecke.
        let tree = |rows: &[usize], keyed: bool, fixed: bool, resolve: bool| {
            let list = col().gap(1.0).font_size(12.0);
            let mut root = col().p(8.0).gap(2.0).child(text("Kopf")).child(list.children(rows.iter().map(|&i| {
                let r = row()
                    .gap(4.0)
                    .items_center()
                    .child(text(format!("Zeile {i}")).grow(1.0))
                    .child(text(format!("{} €", i * 7)).w(80.0));
                let r = if fixed { r.h(20.0) } else { r };
                if keyed { r.key(i) } else { r }
            })));
            if resolve {
                resolve_text(&mut root, &TextProps::default());
            }
            root
        };
        let mut ts = TextSystem::new_fast();
        let mut store = StateStore::default();
        let mut lay = |root: &mut Element, ts: &mut TextSystem| {
            let mut cx = LayoutCx::new(ts, &mut store);
            layout_root(root, Size::new(300.0, 4000.0), 1, &mut cx);
            let mut out = Vec::new();
            ids_rects(root, &mut out);
            (out, cx.count)
        };
        let all: Vec<usize> = (0..60).collect();
        let cat = |a: &[usize], b: &[usize]| [a, b].concat();
        let filtered: Vec<usize> = all.iter().copied().filter(|i| i % 3 != 0).collect();
        let reversed: Vec<usize> = all.iter().rev().copied().collect();
        let swapped: Vec<usize> = (0..60)
            .map(|i| {
                if i == 10 {
                    50
                } else if i == 50 {
                    10
                } else {
                    i
                }
            })
            .collect();
        // (vorher, nachher, Schlüssel, so viele Text-Layouts darf der Rebuild bei fester Zeilenhöhe
        // höchstens abfragen). Mit Höhe aus dem Inhalt misst jede Zeile ihre Texte neu, sobald sich
        // die Höhe der Liste ändert (der Mess-Cache hängt an der verfügbaren Höhe) – dort zählt nur
        // das Ergebnis.
        // Eine neue Zeile fragt drei Layouts ab (Text mit `grow` zweimal: frei und mit Anteil).
        const ROW: u32 = 3;
        let cases: [(&[usize], Vec<usize>, bool, u32); 12] = [
            (&all, cat(&[100], &all), false, ROW),
            (&all, cat(&all, &[100]), false, ROW),
            (&all, all[1..].to_vec(), false, 0),
            (&all, all[..59].to_vec(), false, 0),
            // Ohne Schlüssel in der Mitte eingefügt: das Ende hinten verbraucht dabei ein Kind mehr.
            (&all, cat(&all[..30], &cat(&[100], &all[30..])), false, 2 * ROW),
            (&all, cat(&[100], &all), true, ROW),
            (&all, cat(&all, &[100]), true, ROW),
            (&all, filtered.clone(), true, 0),
            (&filtered, all.clone(), true, 20 * ROW),
            (&all, reversed, true, 0),
            (&all, swapped, true, 0),
            (&all, cat(&[101, 100], &filtered), true, 2 * ROW),
        ];
        for (k, (before, after, keyed, max_queries)) in cases.into_iter().enumerate() {
            // Mit `fused` löst die Übernahme die Text-Stile selbst auf (wie im Frame), sonst vorher.
            for (fixed, fused) in [(true, false), (true, true), (false, false), (false, true)] {
                let mut old = tree(before, keyed, fixed, true);
                lay(&mut old, &mut ts);
                let mut new = tree(&after, keyed, fixed, !fused);
                let inherited = fused.then(TextProps::default);
                assert!(
                    !reuse_layout(&mut new, &mut old, inherited.as_ref()),
                    "Fall {k}: geänderter Baum gilt als gleich"
                );
                ts.reset_stats();
                let got = lay(&mut new, &mut ts);
                let queries = ts.stats.hits + ts.stats.misses;
                assert!(
                    !fixed || queries <= max_queries,
                    "Fall {k}: {queries} Text-Layouts abgefragt, erwartet ≤ {max_queries}"
                );
                let fresh = lay(&mut tree(&after, keyed, fixed, true), &mut ts);
                assert_eq!(got, fresh, "Fall {k} (feste Höhe: {fixed}, {fused}): anders als frisch gelayoutet");
            }
        }
    }

    #[test]
    fn resolved_reuse_follows_inherited_style_and_text_transforms() {
        let tree = |size: f32| {
            col()
                .font_size(size)
                .child(text("Hallo").uppercase())
                .child(col().child(text("geerbt")))
                .child(text("eigene größe").font_size(17.0))
        };
        let mut ts = TextSystem::new_fast();
        let mut store = StateStore::default();
        let mut old = tree(24.0);
        resolve_text(&mut old, &crate::style::TextProps::default());
        layout_root(&mut old, Size::new(400.0, 400.0), 1, &mut LayoutCx::new(&mut ts, &mut store));
        let mut new = tree(12.0);
        assert!(!reuse_layout_resolved(&mut new, &mut old));
        layout_root(&mut new, Size::new(400.0, 400.0), 1, &mut LayoutCx::new(&mut ts, &mut store));
        let mut fresh = tree(12.0);
        resolve_text(&mut fresh, &crate::style::TextProps::default());
        layout_root(&mut fresh, Size::new(400.0, 400.0), 1, &mut LayoutCx::new(&mut ts, &mut store));
        let (mut a, mut b) = (Vec::new(), Vec::new());
        rects(&new, &mut a);
        rects(&fresh, &mut b);
        assert_eq!(a, b);
        assert_eq!(new.children[0].text_props.size, Some(12.0));
        assert_eq!(new.children[1].children[0].text_props.size, Some(12.0));
        assert_eq!(new.children[2].text_props.size, Some(17.0));
        // Fusion löst Text genau einmal auf (keine doppelte Großschreibung/ kein leerer Text).
        if let Kind::Text(spec) = &new.children[0].kind {
            assert_eq!(spec.text, "HALLO");
            assert_eq!(spec.style.size, 12.0);
        } else {
            panic!("expected text");
        }
    }

    #[test]
    fn row_distributes_free_space_to_grow() {
        let r = run(row().gap(10.0).child(div().w(100.0)).child(div().grow(1.0)).child(div().w(50.0)), 500.0, 100.0);
        assert_eq!(r.children[0].rect.w, 100.0);
        assert_eq!(r.children[1].rect.w, 330.0);
        assert_eq!(r.children[2].rect.x, 450.0);
    }

    #[test]
    fn column_centers_and_stretches() {
        let r = run(col().justify_center().child(div().h(100.0)), 200.0, 400.0);
        assert_eq!(r.children[0].rect, Rect::new(0.0, 150.0, 200.0, 100.0));
    }

    #[test]
    fn absolute_right_bottom() {
        let r = run(stack().child(div().size(40.0, 20.0).absolute().right(10.0).bottom(5.0)), 300.0, 200.0);
        assert_eq!(r.children[0].rect, Rect::new(250.0, 175.0, 40.0, 20.0));
    }

    #[test]
    fn percent_width_and_padding() {
        let r = run(col().p(20.0).child(div().h(10.0).w_pct(0.25)), 440.0, 100.0);
        assert_eq!(r.children[0].rect, Rect::new(20.0, 20.0, 100.0, 10.0));
    }

    #[test]
    fn wrapped_text_in_grow_child_gets_its_height() {
        let long = "Ein ziemlich langer Absatz, der in einer schmalen Spalte auf mehrere Zeilen umbrechen muss.";
        let r = run(col().child(row().child(col().grow(1.0).child(text(long))).child(div().w(300.0))), 500.0, 800.0);
        let t = &r.children[0].children[0].children[0];
        let layout = t.text_layout.as_ref().expect("Text gesetzt");
        assert!(layout.lines.len() >= 2, "Text muss umbrechen");
        assert!(t.rect.w <= 200.5);
        assert!(r.children[0].rect.h + 0.5 >= layout.size.h, "Zeile muss mit dem Umbruch wachsen");
    }

    #[test]
    fn multiline_field_measures_its_height_at_its_real_width() {
        // Regression: ein breites mehrzeiliges Feld maß seine Höhe mit 480 pt Umbruch und war
        // dann höher als sein Text – beim Tippen wuchs es zu früh, unten blieb Platz.
        let one_line = "Ein Satz, der in ein breites Feld gut auf eine einzige Zeile passt, in eines mit 480 pt Breite aber nicht mehr.";
        let field =
            || crate::element::raw_input(velt_core::Signal::new(one_line.to_string()), String::new()).multiline(1);
        let lh = |el: &Element| match &el.kind {
            Kind::TextInput(spec) => (spec.style.size * spec.style.line_height).round(),
            _ => unreachable!(),
        };
        let probe = run(col().items_start().child(field().w(2000.0)), 2000.0, 800.0);
        let Kind::TextInput(spec) = &probe.children[0].kind else { unreachable!() };
        let wide = TextSystem::new_fast().layout(one_line, &spec.style, None).size.w;
        assert!(wide > 480.0 && wide < 880.0, "Testtext muss zwischen 480 und 880 pt breit sein: {wide}");
        // Gestreckt in der Spalte, mit voller Breite, wachsend in der Zeile: eine Zeile.
        for root in [
            col().child(field()),
            col().items_start().child(field().w_full()),
            col().child(row().child(field().grow(1.0)).child(div().w(40.0))),
        ] {
            let r = run(root, 1000.0, 800.0);
            let mut f = &r.children[0];
            if !matches!(f.kind, Kind::TextInput(_)) {
                f = &f.children[0];
            }
            assert!(f.rect.w > 900.0, "Feld muss breit sein: {:?}", f.rect);
            assert_eq!(f.rect.h, lh(f), "eine Zeile hoch, nicht mit 480 pt gemessen");
        }
        // Ohne Strecken bleibt es bei seiner natürlichen Breite – und bricht dort um.
        let r = run(col().items_start().child(field()), 1000.0, 800.0);
        let f = &r.children[0];
        assert_eq!(f.rect.w, 480.0);
        assert_eq!(f.rect.h, 2.0 * lh(f), "bei 480 pt zwei Zeilen");
    }

    #[test]
    fn max_width_is_respected_when_measuring_text() {
        // Regression: Text mit max_w maß sich einzeilig und überlappte dann Geschwister.
        let long = "Eigener GPU-Renderer, eigenes Layout, Federn auf jeder Eigenschaft. Kein WebView, kein JavaScript.";
        let r = run(col().child(text(long).max_w(200.0)).child(div().h(10.0)), 1000.0, 800.0);
        let t = &r.children[0];
        assert!(t.rect.w <= 200.0);
        assert!(r.children[1].rect.y + 0.5 >= t.rect.bottom(), "Nachfolger darf den Text nicht überlappen");
    }

    #[test]
    fn space_between() {
        let r =
            run(row().justify_between().child(div().w(50.0)).child(div().w(50.0)).child(div().w(50.0)), 350.0, 40.0);
        let xs: Vec<f32> = r.children.iter().map(|c| c.rect.x).collect();
        assert_eq!(xs, vec![0.0, 150.0, 300.0]);
    }

    #[test]
    fn margins_and_ml_auto() {
        let r = run(row().child(div().w(50.0).ml(10.0)).child(div().w(40.0).ml_auto()), 300.0, 40.0);
        assert_eq!(r.children[0].rect.x, 10.0);
        assert_eq!(r.children[1].rect.x, 260.0);
        let c = run(col().child(div().h(20.0).w(100.0).mx_auto()), 300.0, 100.0);
        assert_eq!(c.children[0].rect.x, 100.0);
    }

    #[test]
    fn grid_columns_and_span() {
        let r = run(
            grid(3)
                .gap(10.0)
                .child(div().h(20.0))
                .child(div().h(40.0))
                .child(div().h(10.0))
                .child(div().h(10.0).col_span(2)),
            320.0,
            400.0,
        );
        assert_eq!(r.children[0].rect, Rect::new(0.0, 0.0, 100.0, 40.0));
        assert_eq!(r.children[2].rect.x, 220.0);
        assert_eq!(r.children[3].rect, Rect::new(0.0, 50.0, 210.0, 10.0));
    }

    #[test]
    fn wrap_breaks_lines() {
        let r = run(row().wrap().gap(10.0).children((0..5).map(|_| div().size(60.0, 20.0))), 200.0, 200.0);
        assert_eq!(r.children[2].rect.y, 0.0);
        assert_eq!(r.children[3].rect, Rect::new(0.0, 30.0, 60.0, 20.0));
    }

    #[test]
    fn aspect_ratio_and_hidden() {
        let r = run(
            col().child(div().w(160.0).aspect(16.0 / 9.0)).child(div().h(10.0).hidden(true)).child(div().h(10.0)),
            400.0,
            400.0,
        );
        assert_eq!(r.children[0].rect.h, 90.0);
        assert_eq!(r.children[2].rect.y, 90.0);
    }

    #[test]
    fn inherited_font_size() {
        let r = run(col().font_size(20.0).child(text("A")).child(text("B").font_size(10.0)), 400.0, 400.0);
        match (&r.children[0].kind, &r.children[1].kind) {
            (Kind::Text(a), Kind::Text(b)) => {
                assert_eq!(a.style.size, 20.0);
                assert_eq!(b.style.size, 10.0);
            }
            _ => panic!(),
        }
    }

    #[test]
    fn truncate_adds_ellipsis() {
        let r =
            run(row().child(text("Ein sehr langer Dateiname für eine Tabelle.pdf").truncate().w(120.0)), 400.0, 40.0);
        let l = r.children[0].text_layout.as_ref().unwrap();
        assert!(l.size.w <= 120.5);
    }
}
