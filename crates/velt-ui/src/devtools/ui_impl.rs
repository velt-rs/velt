//! Devtools-Zugriff auf die UI-Laufzeit: semantischer Baum, Element-Suche, Inspektion,
//! Zustandsabbild, Performance-Zahlen und Fehlerberichte mit Element-Pfad.
//!
//! Kind-Modul von `ui` (liest die privaten Felder von [`Ui`]); per `#[path]` eingebunden,
//! damit alle Devtools-Dateien unter `src/devtools/` liegen.

use std::collections::HashSet;
use std::fmt::Write as _;
use velt_core::{Color, Edges, FxHashMap, Point, Rect};

use super::{ERROR_HOOK, ERROR_SHOW, ERRORS, Ui, request_frame, with_path};
use crate::a11y::Role;
use crate::devtools::{
    self, Caught, DevNode, DevTree, Found, Json, Level, NotFound, Selector, json, log, short_id, similar, state,
};
use crate::element::{Element, Kind};
use crate::input::HitRegion;
use crate::style::{Background, LayoutStyle, Length, Visual};

const MASK: &str = "<hidden>";

// ====================================================================== Fehlerberichte

/// Vom Panic-Hook gerufen. `true` = zusätzlich die Standardausgabe von Rust zeigen.
///
/// Mit `VELT_LOG=json` bleibt stderr reines JSON: abgefangene Panics meldet `guard` selbst (mit
/// Element und Hinweis), alle anderen (Thread bzw. App endet) werden hier als JSON-Zeile gemeldet.
pub(super) fn on_panic(info: &std::panic::PanicHookInfo<'_>) -> bool {
    if !log::json_output() {
        return true;
    }
    if devtools::in_guard() {
        return false;
    }
    let payload = info.payload();
    let msg = payload
        .downcast_ref::<&str>()
        .map(|s| s.to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "unknown error".into());
    let mut fields = Vec::new();
    if let Some(loc) = info.location() {
        fields.push(("location".to_string(), Json::from(format!("{}:{}", loc.file(), loc.line()))));
    }
    fields.push(("thread".to_string(), Json::from(std::thread::current().name().unwrap_or("?"))));
    fields.push((
        "hint".to_string(),
        Json::from(
            "A panic outside a Velt handler ends the thread (on the UI thread: the app). \
             Set RUST_BACKTRACE=1 for the backtrace.",
        ),
    ));
    log::log_with(Level::Error, "panic", &msg, fields);
    std::env::var_os("RUST_BACKTRACE").is_some()
}

/// Von `guard` nach einem abgefangenen Panic gerufen: sofort melden oder – wenn ein Element
/// dazugehört – im nächsten Frame mit Element-Pfad (der Baum steht dann noch unverändert).
pub(super) fn caught(what: &str, msg: String, at: Option<String>, text: String, target: Option<u64>) {
    if target.is_some() || matches!(what, "on_change" | "on_submit" | "on_paste") {
        devtools::defer(Caught { what: what.to_string(), msg, at, element: target, text });
        request_frame();
    } else {
        report(what, &msg, at.as_deref(), &text, None);
    }
}

/// Zu Beginn jedes Frames (vor dem Neubau): aufgeschobene Fehler mit Element-Pfad melden.
pub(super) fn before_frame(ui: &Ui) {
    if !devtools::has_pending() {
        return;
    }
    let pending = devtools::take_pending();
    let tree = ui.devtools_tree("");
    for c in pending {
        let id = c.element.or(if matches!(c.what.as_str(), "on_change" | "on_submit" | "on_paste") {
            ui.focused
        } else {
            None
        });
        let path = id.and_then(|id| node_path(&tree, id));
        report(&c.what, &c.msg, c.at.as_deref(), &c.text, path.as_ref());
    }
}

/// Fehler melden: Log (mit Feldern), Hinweis im Fenster, eigener Fehler-Hook (mit Element + Hinweis).
fn report(what: &str, msg: &str, at: Option<&str>, text: &str, path: Option<&(String, String)>) {
    let hint = devtools::hint_for(what, msg, at);
    let mut fields = vec![("handler".to_string(), Json::from(what)), ("panic".to_string(), Json::from(msg))];
    if let Some(at) = at {
        fields.push(("location".to_string(), Json::from(at)));
    }
    if let Some((full, _)) = path {
        fields.push(("element".to_string(), Json::from(full.as_str())));
    }
    fields.push(("hint".to_string(), Json::from(hint.as_str())));
    log::log_with(Level::Error, "panic", text, fields);

    let banner = match path {
        Some((_, last)) => format!("{text} · {last}"),
        None => text.to_string(),
    };
    let mut hook_text = text.to_string();
    if let Some((full, _)) = path {
        let _ = write!(hook_text, "\n  Element: {full}");
    }
    let _ = write!(hook_text, "\n  Hint: {hint}");
    ERRORS.with(|e| {
        let mut e = e.borrow_mut();
        e.push((banner, velt_core::clock::now()));
        let n = e.len();
        if n > 3 {
            e.drain(..n - 3);
        }
    });
    if let Some(h) = ERROR_HOOK.with(|h| h.borrow().clone()) {
        h(&hook_text);
    }
    request_frame();
}

fn clip(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut t: String = s.chars().take(max).collect();
        t.push('…');
        t
    }
}

/// `button "Speichern" #save`
fn describe_node(n: &DevNode) -> String {
    let mut s = n.role.to_string();
    if !n.name.is_empty() {
        s.push(' ');
        json::escape_into(&clip(&n.name, 40), &mut s);
    }
    if let Some(t) = &n.test_id {
        let _ = write!(s, " #{t}");
    }
    s
}

/// (ganzer Pfad `group #sidebar › button "Speichern"`, nur das Element) – `None`, wenn nicht im Baum.
fn node_path(tree: &DevTree, id: u64) -> Option<(String, String)> {
    fn go<'a>(nodes: &'a [DevNode], id: u64, path: &mut Vec<&'a DevNode>) -> bool {
        for n in nodes {
            path.push(n);
            if n.node == id || go(&n.children, id, path) {
                return true;
            }
            path.pop();
        }
        false
    }
    let mut path = Vec::new();
    if !go(&tree.nodes, id, &mut path) {
        return None;
    }
    let mut parts: Vec<String> = path.iter().map(|n| describe_node(n)).collect();
    let last = parts.last().cloned()?;
    if parts.len() > 6 {
        let tail = parts.split_off(parts.len() - 4);
        parts.truncate(1);
        parts.push("…".into());
        parts.extend(tail);
    }
    Some((parts.join(" › "), last))
}

// ====================================================================== Baum

/// Rollen, deren Name aus dem Text der Kinder entsteht (wie im Screenreader-Baum).
fn is_leaf_control(r: Role) -> bool {
    matches!(
        r,
        Role::Button
            | Role::Link
            | Role::CheckBox
            | Role::Switch
            | Role::RadioButton
            | Role::Tab
            | Role::MenuItem
            | Role::TreeItem
            | Role::Slider
            | Role::ProgressBar
            | Role::Label
            | Role::Heading
    )
}

fn push_word(out: &mut String, s: &str) {
    let s = s.trim();
    if s.is_empty() {
        return;
    }
    if !out.is_empty() {
        out.push(' ');
    }
    out.push_str(s);
}

/// Text aller sichtbaren Nachfahren (Name von Schaltflächen).
fn collect_text(el: &Element, out: &mut String) {
    if el.layout.hidden {
        return;
    }
    if let Some(spec) = el.extra.as_deref().and_then(|e| e.a11y.as_deref()) {
        if spec.hidden {
            return;
        }
        if let Some(l) = &spec.label {
            push_word(out, l);
            return;
        }
    }
    match &el.kind {
        Kind::Text(t) => push_word(out, &t.text),
        Kind::Memo(cell) => collect_text(&cell.borrow().child, out),
        Kind::Portal(_) => return,
        _ => {}
    }
    for c in &el.children {
        collect_text(c, out);
    }
}

fn has_interactive(el: &Element) -> bool {
    if el.layout.hidden {
        return false;
    }
    if matches!(el.kind, Kind::TextInput(_))
        || el.extra.as_deref().is_some_and(|e| e.handlers.click.is_some() || e.handlers.press.is_some())
    {
        return true;
    }
    if let Kind::Memo(cell) = &el.kind {
        return has_interactive(&cell.borrow().child);
    }
    el.children.iter().any(has_interactive)
}

struct Walk<'a> {
    ui: &'a Ui,
    regions: FxHashMap<u64, &'a HitRegion>,
}

impl<'a> Walk<'a> {
    fn new(ui: &'a Ui) -> Walk<'a> {
        let mut regions = FxHashMap::default();
        for r in &ui.regions {
            regions.insert(r.id, r);
        }
        Walk { ui, regions }
    }

    fn painted(&self, id: u64) -> Option<Rect> {
        self.ui.painted.get(&id).copied().filter(|r| !r.is_empty())
    }

    fn walk(&self, el: &Element, out: &mut Vec<DevNode>) {
        if el.layout.hidden {
            return;
        }
        let ex = el.extra.as_deref();
        let spec = ex.and_then(|e| e.a11y.as_deref());
        if spec.is_some_and(|s| s.hidden) {
            return;
        }
        match &el.kind {
            Kind::Memo(cell) => {
                self.walk(&cell.borrow().child, out);
                return;
            }
            Kind::Portal(_) => return,
            _ => {}
        }
        let tid = ex.and_then(|e| e.test_id.as_deref());
        let clickable = ex.is_some_and(|e| e.handlers.click.is_some() || e.handlers.press.is_some());
        let other_handler = ex.is_some_and(|e| e.handlers.drag.is_some() || e.handlers.context.is_some());
        let inferred = match &el.kind {
            Kind::TextInput(s) if s.secure => Some(Role::PasswordInput),
            Kind::TextInput(s) if s.multiline => Some(Role::MultilineTextInput),
            Kind::TextInput(_) => Some(Role::TextInput),
            Kind::Text(_) => Some(Role::Label),
            Kind::Image(_) => Some(Role::Image),
            Kind::Scroll { .. } | Kind::VirtualList { .. } => Some(Role::ScrollView),
            _ if clickable && el.children.iter().any(has_interactive) => Some(Role::Group),
            _ if clickable => Some(Role::Button),
            // Nur Drag/Kontextmenü oder eine test_id: für Agents trotzdem sichtbar machen.
            _ if other_handler || tid.is_some() => Some(Role::Group),
            _ => None,
        };
        let Some(role) = spec.and_then(|s| s.role).or(inferred) else {
            for c in &el.children {
                self.walk(c, out);
            }
            return;
        };
        // Nicht gezeichnet (weggescrollt/abgeschnitten) → nicht sichtbar, auch nicht die Kinder.
        let Some(bounds) = self.painted(el.id) else { return };

        let region = self.regions.get(&el.id).copied();
        let mut n = DevNode { node: el.id, role: role.as_str(), bounds, ..Default::default() };
        n.test_id = tid.map(str::to_string);
        n.clickable = clickable || region.is_some_and(|r| r.clickable() && r.input.is_none());
        n.focusable = el.focusable;
        n.disabled = el.disabled;
        n.focused = self.ui.focused == Some(el.id);
        if let Some(s) = spec {
            n.checked = s.checked;
            n.selected = s.selected;
            n.expanded = s.expanded;
            n.range = s.range;
            n.description = s.description.as_deref().map(str::to_string);
            n.value = s.value.as_deref().map(str::to_string);
            n.modal = role == Role::Dialog;
        }
        match &el.kind {
            Kind::TextInput(s) => {
                n.name = spec.and_then(|s| s.label.as_deref()).unwrap_or(&s.placeholder).to_string();
                n.placeholder = Some(s.placeholder.clone()).filter(|p| !p.is_empty());
                if s.secure {
                    // Weder Wert noch Länge – nur, ob etwas drinsteht.
                    n.secure = true;
                    n.filled = Some(s.value.with(|v| !v.is_empty()));
                    n.value = None;
                } else {
                    n.value = Some(s.value.with(|v| clip(v, 4000)));
                }
                n.focusable = true;
            }
            Kind::Text(t) => {
                n.name = spec.and_then(|s| s.label.as_deref()).unwrap_or(&t.text).to_string();
            }
            _ => {}
        }

        if is_leaf_control(role) || matches!(el.kind, Kind::TextInput(_) | Kind::Text(_)) {
            if n.name.is_empty() {
                if let Some(l) = spec.and_then(|s| s.label.as_deref()) {
                    n.name = l.to_string();
                } else {
                    let mut s = String::new();
                    for c in &el.children {
                        collect_text(c, &mut s);
                    }
                    if s.is_empty()
                        && let Some(tip) = ex.and_then(|e| e.tooltip.as_deref())
                    {
                        s = tip.to_string();
                    }
                    n.name = s;
                }
            }
            if role == Role::Label && n.name.trim().is_empty() && n.test_id.is_none() {
                return;
            }
            // `test_id`s im Inneren (sonst im Namen aufgegangen) bleiben ansprechbar.
            for c in &el.children {
                self.tagged(c, &mut n.children);
            }
        } else {
            if let Some(l) = spec.and_then(|s| s.label.as_deref()) {
                n.name = l.to_string();
            } else if let Some(tip) = ex.and_then(|e| e.tooltip.as_deref()) {
                n.name = tip.to_string();
            }
            for c in &el.children {
                self.walk(c, &mut n.children);
            }
        }
        out.push(n);
    }

    /// Elemente mit `test_id` innerhalb eines Bedienelements.
    fn tagged(&self, el: &Element, out: &mut Vec<DevNode>) {
        if el.layout.hidden {
            return;
        }
        match &el.kind {
            Kind::Memo(cell) => {
                self.tagged(&cell.borrow().child, out);
                return;
            }
            Kind::Portal(_) => return,
            _ => {}
        }
        let tid = el.extra.as_deref().and_then(|e| e.test_id.as_deref());
        match (tid, self.painted(el.id)) {
            (Some(tid), Some(bounds)) => {
                let mut name = String::new();
                collect_text(el, &mut name);
                let role = match &el.kind {
                    Kind::Text(_) => "label",
                    Kind::Image(_) | Kind::Icon(_) => "image",
                    _ => "group",
                };
                let mut n =
                    DevNode { node: el.id, role, name, test_id: Some(tid.to_string()), bounds, ..Default::default() };
                for c in &el.children {
                    self.tagged(c, &mut n.children);
                }
                out.push(n);
            }
            _ => {
                for c in &el.children {
                    self.tagged(c, out);
                }
            }
        }
    }
}

/// Sucht das Element mit `id` (auch in Portalen und `memo`-Teilbäumen).
fn find_element(el: &Element, id: u64, f: &mut dyn FnMut(&Element)) -> bool {
    if let Kind::Memo(cell) = &el.kind {
        return find_element(&cell.borrow().child, id, f);
    }
    if el.id == id {
        f(el);
        return true;
    }
    el.children.iter().any(|c| find_element(c, id, f))
}

fn collect_secure(el: &Element, out: &mut HashSet<u32>) {
    match &el.kind {
        Kind::TextInput(s) if s.secure => {
            out.insert(s.value.debug_index());
        }
        Kind::Memo(cell) => collect_secure(&cell.borrow().child, out),
        _ => {}
    }
    for c in &el.children {
        collect_secure(c, out);
    }
}

// ====================================================================== Inspektion

fn r1(v: f32) -> f64 {
    (f64::from(v) * 10.0).round() / 10.0
}

fn hex(c: Color) -> String {
    let [r, g, b, a] = c.to_rgba8();
    if a == 255 { format!("#{r:02x}{g:02x}{b:02x}") } else { format!("#{r:02x}{g:02x}{b:02x}{a:02x}") }
}

fn lower(d: impl std::fmt::Debug) -> String {
    format!("{d:?}").to_lowercase()
}

fn edges(e: Edges) -> Json {
    Json::Arr(vec![r1(e.top).into(), r1(e.right).into(), r1(e.bottom).into(), r1(e.left).into()])
}

fn length(l: Length) -> Json {
    match l {
        Length::Auto => "auto".into(),
        Length::Px(v) => r1(v).into(),
        Length::Fill => "fill".into(),
        Length::Percent(p) => format!("{}%", r1(p * 100.0)).into(),
    }
}

fn kind_name(k: &Kind) -> &'static str {
    match k {
        Kind::Container => "container",
        Kind::Text(_) => "text",
        Kind::Scroll { .. } => "scroll",
        Kind::VirtualList { .. } => "virtual_list",
        Kind::TextInput(_) => "input",
        Kind::Canvas(_) => "canvas",
        Kind::Portal(_) => "portal",
        Kind::Icon(_) => "icon",
        Kind::Image(_) => "image",
        Kind::Memo(_) => "memo",
    }
}

/// Layout-Werte, die vom Standard abweichen (plus Richtung).
fn layout_json(l: &LayoutStyle) -> Json {
    let d = LayoutStyle::default();
    let (r, dr) = (l.rare(), crate::style::LayoutRare::DEFAULT);
    let mut o = Json::obj().with("direction", lower(l.direction));
    if l.width != d.width {
        o.set("width", length(l.width));
    }
    if l.height != d.height {
        o.set("height", length(l.height));
    }
    for (k, v, dv) in [("min_w", r.min_w, dr.min_w), ("max_w", r.max_w, dr.max_w), ("min_h", r.min_h, dr.min_h)] {
        if v != dv && v.is_finite() {
            o.set(k, r1(v));
        }
    }
    if r.max_h != dr.max_h && r.max_h.is_finite() {
        o.set("max_h", r1(r.max_h));
    }
    if l.padding != d.padding {
        o.set("padding", edges(l.padding));
    }
    if r.margin != dr.margin {
        o.set("margin", edges(r.margin));
    }
    if r.margin_auto != dr.margin_auto {
        o.set("margin_auto", r.margin_auto);
    }
    if l.gap != d.gap {
        o.set("gap", r1(l.gap));
    }
    if let Some(g) = r.row_gap {
        o.set("row_gap", r1(g));
    }
    if l.grow != d.grow {
        o.set("grow", r1(l.grow));
    }
    if l.align != d.align {
        o.set("align", lower(l.align));
    }
    if l.justify != d.justify {
        o.set("justify", lower(l.justify));
    }
    if l.align_self != d.align_self {
        o.set("align_self", lower(l.align_self));
    }
    if let Some(i) = r.absolute {
        let side = |v: Option<f32>| v.map(|v| Json::from(r1(v))).unwrap_or(Json::Null);
        o.set("absolute", Json::Arr(vec![side(i.top), side(i.right), side(i.bottom), side(i.left)]));
    }
    if let Some(a) = r.aspect {
        o.set("aspect", r1(a));
    }
    if l.wrap {
        o.set("wrap", true);
    }
    if r.grid_cols != dr.grid_cols {
        o.set("grid_cols", r.grid_cols);
    }
    if r.col_span != dr.col_span {
        o.set("col_span", r.col_span);
    }
    o
}

/// Stil-Werte, die vom Standard abweichen.
fn visual_json(v: &Visual) -> Json {
    let d = Visual::default();
    let mut o = Json::obj();
    match v.bg {
        Some(Background::Solid(c)) => o.set("bg", hex(c)),
        Some(Background::Linear { angle, from, to }) => {
            o.set("bg", format!("linear-gradient({}deg, {}, {})", r1(angle), hex(from), hex(to)))
        }
        None => {}
    }
    if v.border_width != d.border_width {
        o.set("border", format!("{}pt {}", r1(v.border_width), hex(v.border_color)));
    }
    if v.radius != d.radius {
        let c = v.radius;
        o.set("radius", Json::Arr(vec![r1(c.tl).into(), r1(c.tr).into(), r1(c.br).into(), r1(c.bl).into()]));
    }
    if v.smoothing != d.smoothing {
        o.set("squircle", r1(v.smoothing));
    }
    let shadows = v.shadows.iter().flatten().count();
    if shadows > 0 {
        o.set("shadows", shadows);
    }
    if v.ring_width != d.ring_width {
        o.set("ring", format!("{}pt {}", r1(v.ring_width), hex(v.ring_color)));
    }
    if v.opacity != d.opacity {
        o.set("opacity", r1(v.opacity));
    }
    if v.scale != d.scale {
        o.set("scale", r1(v.scale));
    }
    if v.offset != d.offset {
        o.set("offset", Json::Arr(vec![r1(v.offset.x).into(), r1(v.offset.y).into()]));
    }
    if let Some(c) = v.text_color {
        o.set("text_color", hex(c));
    }
    if let Some(g) = v.glass {
        o.set("glass", format!("{} sat {}", hex(g.tint), r1(g.saturation)));
    }
    o
}

fn element_json(ui: &Ui, el: &Element) -> Json {
    let ex = el.extra.as_deref();
    let mut o = Json::obj().with("node", short_id(el.id)).with("kind", kind_name(&el.kind));
    if let Some(n) = ex.and_then(|e| e.name) {
        o.set("component", n);
    }
    if let Some(t) = ex.and_then(|e| e.test_id.as_deref()) {
        o.set("id", t);
    }
    o.set("layout_rect", json::rect(el.rect));
    if let Some(r) = ui.painted.get(&el.id) {
        o.set("visible_rect", json::rect(*r));
    }
    let content = ex.map_or(velt_core::Size::ZERO, |e| e.content);
    o.set("content_size", Json::Arr(vec![r1(content.w).into(), r1(content.h).into()]));
    o.set("layout", layout_json(&el.layout));
    let style = visual_json(&el.full_visual());
    if style != Json::obj() {
        o.set("style", style);
    }
    let font = |st: &velt_text::TextStyle| {
        Json::obj()
            .with("size", r1(st.size))
            .with("weight", st.weight)
            .with("family", lower(st.family))
            .with("line_height", r1(st.line_height))
    };
    match &el.kind {
        Kind::Text(t) => {
            o.set("text", clip(&t.text, 500));
            o.set("font", font(&t.style));
            if let Some(c) = t.color {
                o.set("color", hex(c));
            }
            if t.truncate {
                o.set("truncate", true);
            }
            if !t.wrap {
                o.set("nowrap", true);
            }
        }
        Kind::TextInput(s) => {
            o.set("placeholder", s.placeholder.as_str());
            if s.secure {
                o.set("secure", true);
                o.set("filled", s.value.with(|v| !v.is_empty()));
            } else {
                o.set("value", s.value.with(|v| clip(v, 2000)));
            }
            if s.multiline {
                o.set("multiline", true);
                o.set("rows", s.rows);
            }
            o.set("font", font(&s.style));
            o.set("callbacks", {
                let mut cb = Vec::new();
                if s.on_change.is_some() {
                    cb.push(Json::from("on_change"));
                }
                if s.on_submit.is_some() {
                    cb.push(Json::from("on_submit"));
                }
                if s.on_paste.is_some() {
                    cb.push(Json::from("on_paste"));
                }
                Json::Arr(cb)
            });
        }
        Kind::VirtualList { count, row_height, .. } => {
            o.set("rows", *count);
            o.set("row_height", r1(*row_height));
        }
        _ => {}
    }
    if let Some(e) = ex {
        let h = &e.handlers;
        let mut list = Vec::new();
        for (name, on) in [
            ("click", h.click.is_some()),
            ("press", h.press.is_some()),
            ("drag", h.drag.is_some()),
            ("hover", h.hover.is_some()),
            ("pointer_move", h.pointer_move.is_some()),
            ("key", h.key.is_some()),
            ("context_menu", h.context.is_some()),
        ] {
            if on {
                list.push(Json::from(name));
            }
        }
        if !list.is_empty() {
            o.set("handlers", Json::Arr(list));
        }
        if let Some(t) = e.tooltip.as_deref() {
            o.set("tooltip", t);
        }
        if let Some(a) = e.a11y.as_deref() {
            let mut s = Json::obj();
            if let Some(r) = a.role {
                s.set("role", r.as_str());
            }
            if let Some(l) = &a.label {
                s.set("label", l.as_ref());
            }
            if let Some(d) = &a.description {
                s.set("description", d.as_ref());
            }
            if let Some(v) = &a.value {
                s.set("value", v.as_ref());
            }
            for (k, v) in [("checked", a.checked), ("selected", a.selected), ("expanded", a.expanded)] {
                if let Some(v) = v {
                    s.set(k, v);
                }
            }
            if a.hidden {
                s.set("hidden", true);
            }
            o.set("a11y", s);
        }
    }
    let mut states = Vec::new();
    for (name, on) in [
        ("focused", ui.focused == Some(el.id)),
        ("hovered", ui.hovered.contains(&el.id)),
        ("pressed", ui.pressed.as_ref().is_some_and(|p| p.id == el.id)),
        ("disabled", el.disabled),
        ("focusable", el.focusable),
        ("clip", el.clip),
        ("opaque", el.opaque),
    ] {
        if on {
            states.push(Json::from(name));
        }
    }
    if !states.is_empty() {
        o.set("states", Json::Arr(states));
    }
    o.set("children", el.children.len());
    o
}

// ====================================================================== Ui-API

impl Ui {
    /// Semantischer Baum für Devtools und KI-Agents: wie der Screenreader-Baum (Rollen, Namen,
    /// Zustände), zusätzlich mit `#test_id`, Drag-/Kontextmenü-Flächen und Element-IDs (`node`).
    /// Passwortfelder ohne Wert. Bei offenem Dialog nur der Dialog (und was darüber liegt).
    ///
    /// Vollständig ist der Baum nur, wenn Rechtecke aller Elemente mitgeschrieben werden
    /// ([`devtools::set_capture`](crate::devtools::set_capture) bzw. aktiver Screenreader).
    pub fn devtools_tree(&self, title: &str) -> DevTree {
        self.tree_impl(title, false)
    }

    /// Mit `background`: auch alles hinter einem offenen Dialog (sichtbar, aber nicht bedienbar).
    fn tree_impl(&self, title: &str, background: bool) -> DevTree {
        let w = Walk::new(self);
        let mut nodes = Vec::new();
        let modal = self.modal_id.filter(|_| !background);
        if let Some(root) = &self.root {
            if modal.is_none() {
                w.walk(root, &mut nodes);
            }
            let first = modal.and_then(|m| self.painted_portals.iter().position(|p| p.id == m)).unwrap_or(0);
            for pref in &self.painted_portals[first..] {
                with_path(root, &pref.path, &mut |portal_el| {
                    if let Some(content) = portal_el.children.first() {
                        w.walk(content, &mut nodes);
                    }
                });
            }
        }
        let now = velt_core::clock::now();
        let errors = ERRORS.with(|e| {
            e.borrow().iter().filter(|(_, at)| now.duration_since(*at) < ERROR_SHOW).map(|(m, _)| m.clone()).collect()
        });
        DevTree {
            title: title.to_string(),
            viewport: self.viewport,
            scale: self.scale,
            focus: self.focused,
            modal: modal.is_some(),
            nodes,
            errors,
        }
    }

    /// Findet das passendste sichtbare Element. Bewertung: exakter Text vor Groß-/Kleinschreibung
    /// egal vor „enthält“; bei Gleichstand gewinnt das oberste (zuletzt gezeichnete). Mit
    /// `interactive` gehen bedienbare Elemente reinem Text vor (für Klicks).
    pub fn devtools_find(&self, sel: &Selector, interactive: bool) -> Result<Found, NotFound> {
        self.find_in(&self.tree_impl("", false), sel, interactive)
    }

    /// Wie [`devtools_find`](Self::devtools_find), zählt aber auch Elemente hinter einem offenen
    /// Dialog (sichtbar, nur nicht bedienbar) – für Prüfungen wie `assert-text` und `wait`.
    pub fn devtools_find_visible(&self, sel: &Selector) -> Result<Found, NotFound> {
        let front = self.tree_impl("", false);
        match self.find_in(&front, sel, false) {
            Ok(f) => Ok(f),
            Err(e) if front.modal => self.find_in(&self.tree_impl("", true), sel, false).map_err(|_| e),
            Err(e) => Err(e),
        }
    }

    fn find_in(&self, tree: &DevTree, sel: &Selector, interactive: bool) -> Result<Found, NotFound> {
        let flat = tree.flatten();
        let mut best: Option<(u8, usize)> = None;
        let mut ties = 0usize;
        for (i, n) in flat.iter().enumerate() {
            let Some(score) = sel.score(n) else { continue };
            let rank = score * 2 + u8::from(interactive && !(n.clickable || n.focusable));
            match best {
                Some((r, _)) if rank > r => {}
                Some((r, _)) if rank == r => {
                    best = Some((rank, i));
                    ties += 1;
                }
                _ => {
                    best = Some((rank, i));
                    ties = 0;
                }
            }
        }
        let point_only = sel.point.is_some() && sel.id.is_none() && sel.text.is_none() && sel.role.is_none();
        if let Some((_, i)) = best {
            let n = flat[i];
            return Ok(Found {
                rect: n.bounds,
                point: sel.point.unwrap_or_else(|| n.bounds.center()),
                node: Some(n.node),
                role: Some(n.role),
                name: Some(n.name.clone()).filter(|s| !s.is_empty()),
                test_id: n.test_id.clone(),
                // Punkt-Suche: verschachtelte Treffer sind normal, keine Mehrdeutigkeit.
                others: if point_only { 0 } else { ties },
            });
        }
        if point_only && sel.node.is_none() {
            let p = sel.point.unwrap_or(Point::ZERO);
            return Ok(Found {
                rect: Rect::new(p.x, p.y, 0.0, 0.0),
                point: p,
                node: None,
                role: None,
                name: None,
                test_id: None,
                others: 0,
            });
        }
        // Rückfall: Elemente außerhalb des semantischen Baums (z. B. `aria_hidden`) – nie hinter
        // einem offenen Dialog, dort ist nichts bedienbar.
        let fallback = match (&sel.id, &sel.text, &sel.role, sel.node, sel.point) {
            _ if tree.modal => None,
            (Some(id), None, None, None, None) => self.find_by_test_id(id),
            (None, Some(t), None, None, None) => self.find_by_text(t),
            _ => None,
        };
        if let Some(rect) = fallback {
            return Ok(Found {
                rect,
                point: rect.center(),
                node: None,
                role: None,
                name: None,
                test_id: sel.id.clone(),
                others: 0,
            });
        }
        let mut suggestions: Vec<String> = Vec::new();
        if let Some(id) = &sel.id {
            suggestions = similar(id, flat.iter().filter_map(|n| n.test_id.as_deref()), 5)
                .into_iter()
                .map(|s| format!("#{s}"))
                .collect();
        }
        if suggestions.is_empty()
            && let Some(t) = &sel.text
        {
            suggestions = similar(t, flat.iter().map(|n| n.name.as_str()), 5)
                .into_iter()
                .map(|s| {
                    let mut q = String::new();
                    json::escape_into(&clip(&s, 60), &mut q);
                    q
                })
                .collect();
        }
        if let Some(r) = &sel.role
            && !flat.iter().any(|n| n.role == r.as_str())
        {
            let mut roles: Vec<&str> = flat.iter().map(|n| n.role).collect();
            roles.sort_unstable();
            roles.dedup();
            suggestions.push(format!("Roles in the tree: {}", roles.join(", ")));
        }
        Err(NotFound::new(sel, suggestions, tree.modal))
    }

    /// Liegt an `p` etwas anderes über dem Element `node` (Toast, Overlay …)? Liefert dann, was.
    pub fn devtools_occluded(&self, node: u64, p: Point) -> Option<String> {
        // Nur Elemente mit eigener Hit-Region können verdeckt sein.
        if !self.regions.iter().any(|r| r.id == node) {
            return None;
        }
        let top = self.hit(p)?;
        if self.chain(Some(top)).iter().any(|&i| self.regions[i].id == node) {
            return None;
        }
        let id = self.regions[top].id;
        let tree = self.devtools_tree("");
        Some(node_path(&tree, id).map(|(_, last)| last).unwrap_or_else(|| format!("node={}", short_id(id))))
    }

    /// Element-Pfad für Meldungen: `group #sidebar › button "Speichern"`.
    pub fn devtools_element_path(&self, node: u64) -> Option<String> {
        node_path(&self.devtools_tree(""), node).map(|(full, _)| full)
    }

    /// Fokus auf ein Element setzen (Textfeld, Schaltfläche …). `false`, wenn es nicht fokussierbar
    /// ist oder außerhalb des offenen Dialogs liegt.
    pub fn devtools_focus(&mut self, node: u64) -> bool {
        let Some(r) = self.region_by_id(node) else { return false };
        if !(r.focusable || r.input.is_some()) || !self.in_focus_scope(node) {
            return false;
        }
        self.focused = Some(node);
        self.needs_paint = true;
        true
    }

    /// Details zu einem Element: Pfad, Rechtecke, abweichende Layout- und Stilwerte, Handler, Zustände.
    pub fn devtools_inspect(&self, sel: &Selector) -> Result<Json, NotFound> {
        let found = self.devtools_find(sel, false)?;
        let Some(id) = found.node else {
            return Ok(Json::obj()
                .with("found", found.to_json())
                .with("note", "found only by the fallback search (not in the semantic tree) – no details"));
        };
        let mut out = None;
        if let Some(root) = &self.root {
            find_element(root, id, &mut |el| out = Some(element_json(self, el)));
        }
        let mut j = out.unwrap_or_else(|| Json::obj().with("node", short_id(id)));
        if let Some(role) = found.role {
            j.set("role", role);
        }
        if let Some(name) = &found.name {
            j.set("name", clip(name, 200));
        }
        if let Some(path) = self.devtools_element_path(id) {
            j.set("path", path);
        }
        if found.others > 0 {
            j.set("ambiguous", found.others);
        }
        Ok(j)
    }

    /// Zustandsabbild: benannte Signals ([`devtools::expose`](crate::devtools::expose)),
    /// `use_state`-Hooks mit Aufrufstelle und übrige darstellbare Signals (höchstens `limit`).
    /// An Passwortfelder gebundene Werte und Namen wie `password`/`token` bleiben verborgen.
    pub fn devtools_state(&self, limit: usize) -> Json {
        // Weitere Fenster: deren Hook-Zustand zeigen.
        let _hooks = self.hooks.as_ref().map(crate::component::Parked::enter);
        let mut secure = HashSet::new();
        if let Some(root) = &self.root {
            collect_secure(root, &mut secure);
        }
        let is_secure = |i: u32| secure.contains(&i);
        let exposed = state::exposed_snapshot(&is_secure);
        let hooks = state::hooks_snapshot(&is_secure);
        let mut known: HashSet<u32> = exposed.iter().map(|e| e.1).chain(hooks.iter().map(|h| h.1)).collect();
        let mut others = Vec::new();
        let (mut opaque, mut omitted, mut total) = (0usize, 0usize, 0usize);
        velt_core::signal::debug_each_signal(&mut |idx, v| {
            total += 1;
            if !known.insert(idx) {
                return;
            }
            match devtools::describe_value(v) {
                Some((ty, val)) if others.len() < limit => others.push(
                    Json::obj()
                        .with("signal", idx)
                        .with("type", ty)
                        .with("value", if is_secure(idx) { MASK.to_string() } else { val }),
                ),
                Some(_) => omitted += 1,
                None => opaque += 1,
            }
        });
        let exposed: Vec<Json> = exposed
            .into_iter()
            .map(|(name, idx, ty, val)| {
                Json::obj().with("name", name).with("signal", idx).with("type", ty).with("value", val)
            })
            .collect();
        let hooks: Vec<Json> = hooks
            .into_iter()
            .take(limit)
            .map(|(site, idx, ty, val)| {
                Json::obj()
                    .with("site", site)
                    .with("signal", idx)
                    .with("type", ty)
                    .with("value", val.unwrap_or_else(|| "<not displayable>".into()))
            })
            .collect();
        let mut o = Json::obj()
            .with("exposed", Json::Arr(exposed))
            .with("hooks", Json::Arr(hooks))
            .with("signals", Json::Arr(others))
            .with("total_signals", total)
            .with("opaque", opaque);
        if omitted > 0 {
            o.set("omitted", omitted);
        }
        o.set(
            "hint",
            "Name your own values with velt::ui::devtools::expose(\"name\", signal); hooks show up once the \
             devtools are running. Types without a representation are counted under `opaque`.",
        );
        o
    }

    /// Performance: letzter Frame, Verteilung der CPU-Zeit, Zähler seit Start/Reset.
    pub fn devtools_perf(&self) -> Json {
        let _hooks = self.hooks.as_ref().map(crate::component::Parked::enter);
        let s = &self.stats;
        let c = devtools::counters();
        let mut hist: Vec<f32> = self.history.iter().copied().collect();
        hist.sort_by(f32::total_cmp);
        let q = |p: f64| hist.get(((hist.len().saturating_sub(1)) as f64 * p).round() as usize).copied().unwrap_or(0.0);
        let secs = c.since.elapsed().as_secs_f64();
        let mut o = Json::obj()
            .with("frame", s.frame)
            .with("fps", r1(s.fps))
            .with("idle", !self.needs_frame())
            .with(
                "last_frame",
                Json::obj()
                    .with("cpu_ms", (s.cpu_ms as f64 * 100.0).round() / 100.0)
                    .with("build_us", s.build_us)
                    .with("layout_us", s.layout_us)
                    .with("paint_us", s.paint_us)
                    .with("render_us", s.render_us)
                    .with("rebuilt", s.rebuilt),
            )
            .with(
                "cpu_ms",
                Json::obj()
                    .with("p50", (q(0.5) as f64 * 100.0).round() / 100.0)
                    .with("p95", (q(0.95) as f64 * 100.0).round() / 100.0)
                    .with("max", (q(1.0) as f64 * 100.0).round() / 100.0)
                    .with("samples", hist.len()),
            )
            .with(
                "counters",
                Json::obj()
                    .with("frames", c.frames)
                    .with("rebuilds", c.rebuilds)
                    .with("relayouts", c.relayouts)
                    .with("seconds", (secs * 10.0).round() / 10.0),
            )
            .with("elements", s.elements)
            .with("regions", s.regions)
            .with("gpu_instances", s.instances)
            .with("draw_calls", s.draw_calls)
            .with("passes", s.passes)
            .with("glyphs", s.atlas_glyphs)
            .with("text_cached", s.text_cached)
            .with("component_states", crate::component::state_count())
            .with("startup_ms", r1(s.startup_ms))
            .with("debug_build", cfg!(debug_assertions));
        let mut hints = Vec::new();
        if cfg!(debug_assertions) {
            hints.push(Json::from(
                "Debug build: times are often 5–20× higher than in release – measure performance with --release.",
            ));
        }
        if secs >= 1.0 && c.frames as f64 / secs > 20.0 && c.rebuilds * 2 > c.frames {
            hints.push(Json::from(
                "Almost every frame rebuilds the view: a signal changes constantly (timer/animation driven by state?). \
                 Run animations through springs/transition instead.",
            ));
        }
        if q(0.95) > 16.0 {
            hints.push(Json::from(
                "p95 above 16 ms: shield expensive subtrees with memo(..), use virtual_list for long lists.",
            ));
        }
        if !hints.is_empty() {
            o.set("hints", Json::Arr(hints));
        }
        o
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::widgets::{Dialog, button_primary, input};
    use crate::{Cx, MouseButton, col, row, text};
    use std::cell::RefCell;
    use std::rc::Rc;
    use velt_core::{Signal, Size};
    use velt_render::{GlyphAtlas, Scene};
    use velt_text::TextSystem;

    fn ui() -> (Ui, Scene, GlyphAtlas) {
        devtools::set_capture(true);
        let mut ui = Ui::new(TextSystem::new_fast());
        ui.fixed_dt = Some(1.0 / 60.0);
        ui.set_viewport(Size::new(640.0, 480.0), 2.0);
        ui.set_a11y_active(false);
        (ui, Scene::new(), GlyphAtlas::new())
    }

    #[test]
    fn tree_find_and_masking() {
        let (mut ui, mut scene, mut atlas) = ui();
        let n = Signal::new(0i32);
        let name = Signal::new(String::from("Ada"));
        let pw = Signal::new(String::from("streng-geheim"));
        let mut view = move |_cx: &mut Cx| {
            col()
                .child(text(format!("Zähler: {}", n.get())).test_id("count"))
                .child(row().test_id("toolbar").child(button_primary("Erhöhen").test_id("inc").on_click(n.inc())))
                .child(input(name, "Name"))
                .child(input(pw, "Passwort").secure())
        };
        ui.frame(&mut view, &mut scene, &mut atlas);
        let tree = ui.devtools_tree("Test");
        let flat = tree.flatten();
        assert!(flat.iter().any(|d| d.test_id.as_deref() == Some("toolbar") && d.role == "group"));
        assert!(flat.iter().any(|d| d.role == "button" && d.name == "Erhöhen" && d.test_id.as_deref() == Some("inc")));
        let all = tree.to_json().to_string() + &tree.to_text(500);
        assert!(!all.contains("streng-geheim"), "Passwort darf nie erscheinen: {all}");
        assert!(all.contains("Ada"));

        let hit = ui.devtools_find(&Selector::text("erhöhen"), true).unwrap();
        assert_eq!(hit.test_id.as_deref(), Some("inc"));
        ui.pointer_move(hit.point);
        ui.pointer_down(MouseButton::Left);
        ui.pointer_up(MouseButton::Left);
        ui.frame(&mut view, &mut scene, &mut atlas);
        assert_eq!(n.get(), 1);
        assert!(ui.devtools_find(&Selector::text("Zähler: 1"), false).is_ok());

        let miss = ui.devtools_find(&Selector::id("incc"), true).unwrap_err();
        assert!(miss.suggestions.iter().any(|s| s == "#inc"), "{miss:?}");
        assert!(miss.hint.contains("Similar"));

        let st = ui.devtools_state(50).to_string();
        assert!(!st.contains("streng-geheim"), "{st}");
        let insp = ui.devtools_inspect(&Selector::id("inc")).unwrap();
        assert_eq!(insp.get("kind").and_then(Json::as_str), Some("container"));
        assert!(insp.get("handlers").is_some());
        assert!(insp.get("path").and_then(Json::as_str).is_some_and(|p| p.contains("#inc")));
        let perf = ui.devtools_perf();
        assert!(perf.get("counters").is_some());
    }

    #[test]
    fn modal_hides_background_and_panics_name_the_element() {
        let (mut ui, mut scene, mut atlas) = ui();
        let open = Signal::new(true);
        let seen: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
        let s2 = seen.clone();
        crate::set_error_hook(move |m| s2.borrow_mut().push(m.to_string()));
        let mut view = move |_cx: &mut Cx| {
            col().child(button_primary("Hinten").test_id("back")).child(
                Dialog::new(open).title("Einstellungen").description("Test").child(col().child(
                    button_primary("Kaputt").test_id("boom").on_click(|_| {
                        let v: Vec<i32> = Vec::new();
                        let _ = v[3];
                    }),
                )),
            )
        };
        for _ in 0..3 {
            ui.frame(&mut view, &mut scene, &mut atlas);
        }
        let tree = ui.devtools_tree("T");
        assert!(tree.modal);
        let flat = tree.flatten();
        assert!(flat.iter().all(|d| d.test_id.as_deref() != Some("back")), "Hintergrund verborgen");
        let err = ui.devtools_find(&Selector::id("back"), true).unwrap_err();
        assert!(err.hint.contains("modal dialog"), "{err:?}");
        assert!(ui.devtools_find_visible(&Selector::id("back")).is_ok(), "sichtbar, nur nicht bedienbar");

        let hit = ui.devtools_find(&Selector::id("boom"), true).unwrap();
        ui.pointer_move(hit.point);
        ui.pointer_down(MouseButton::Left);
        ui.pointer_up(MouseButton::Left);
        ui.frame(&mut view, &mut scene, &mut atlas);
        let msgs = seen.borrow();
        let m = msgs.iter().find(|m| m.contains("index out of bounds")).expect("Hook gerufen");
        assert!(m.contains("Element:") && m.contains("#boom"), "{m}");
        assert!(m.contains("Hint:") && m.contains(".get(i)"), "{m}");
        let tree = ui.devtools_tree("T");
        assert!(tree.errors.iter().any(|e| e.contains("#boom")), "{:?}", tree.errors);
        ERRORS.with(|e| e.borrow_mut().clear());
        ERROR_HOOK.with(|h| *h.borrow_mut() = None);
    }
}
