//! Navigation: [`breadcrumb`], [`pagination`], [`steps`] (Wizard-Fortschritt) und [`tree_view`].

use std::collections::HashSet;
use std::rc::Rc;
use velt_core::{Color, Signal, Spring};

use super::glyphs::{Glyph, glyph};
use super::{claim_keys, focus_ring, owns_keys};
use velt_ui::Key;
use velt_ui::*;
use velt_ui::{Icon, icon};
use velt_ui::{Theme, theme};
use velt_ui::{use_id, use_state};

// ------------------------------------------------------------------ Breadcrumb

/// Brotkrumen-Pfad. Mehr als 4 Einträge werden zu „Anfang › … › vorletzter › aktueller“ gekürzt.
/// `on_select(i)` bekommt den Index im Original-Array.
pub fn breadcrumb<R>(items: &[&str], on_select: impl Fn(usize) -> R + 'static) -> Element {
    let t = theme();
    let n = items.len();
    let f: Rc<dyn Fn(usize)> = Rc::new(move |i: usize| {
        on_select(i);
    });
    let shown: Vec<Option<usize>> =
        if n > 4 { vec![Some(0), None, Some(n - 2), Some(n - 1)] } else { (0..n).map(Some).collect() };
    let mut r = row().gap(6.0).items_center().name("Breadcrumb");
    for (k, slot) in shown.iter().enumerate() {
        if k > 0 {
            r = r.child(icon(Icon::ChevronRight).icon_size(13.0).color(t.muted_foreground.fade(0.75)));
        }
        r = r.child(match *slot {
            None => stack()
                .size(24.0, 20.0)
                .center()
                .tooltip(items[1..n - 2].join(" › "))
                .child(icon(Icon::MoreHorizontal).icon_size(15.0).color(t.muted_foreground)),
            Some(i) if i + 1 == n => text(items[i]).font_size(13.0).medium().color(t.foreground).nowrap(),
            Some(i) => {
                let f = f.clone();
                let hover = t.foreground;
                let link = row()
                    .squircle(4.0)
                    .color(t.muted_foreground)
                    .transition(Spring::SNAPPY)
                    .hover(move |v| v.color(hover))
                    .on_click(move |_| f(i))
                    .child(text(items[i]).font_size(13.0).nowrap());
                focus_ring(link, t)
            }
        });
    }
    r
}

// ------------------------------------------------------------------ Pagination

/// Eintrag einer Seitenleiste.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PageItem {
    Page(usize),
    Gap,
}

/// Immer gleich viele Plätze (max. 7): erste, letzte, aktuelle ±1 und Lücken (MUI-Logik).
pub(crate) fn page_items(current: usize, total: usize) -> Vec<PageItem> {
    let (p, n) = (current.clamp(1, total.max(1)) as i64, total as i64);
    if n <= 0 {
        return Vec::new();
    }
    let mut out = vec![PageItem::Page(1)];
    let end_first = (n).max(2);
    let s_start = (p - 1).min(n - 4).max(3);
    let s_end = (p + 1).max(5).min(end_first - 2);
    if s_start > 3 {
        out.push(PageItem::Gap);
    } else if 2 < n {
        out.push(PageItem::Page(2));
    }
    for k in s_start..=s_end {
        out.push(PageItem::Page(k as usize));
    }
    if s_end < n - 2 {
        out.push(PageItem::Gap);
    } else if n - 1 > 2.max(s_end) {
        out.push(PageItem::Page((n - 1) as usize));
    }
    if n > 1 {
        out.push(PageItem::Page(n as usize));
    }
    out.dedup();
    out
}

fn page_button(child: Element, current: bool, enabled: bool, t: Theme) -> Element {
    let (hover, fg) = (t.accent, t.accent_foreground);
    let b = row()
        .h(32.0)
        .min_w(32.0)
        .px(8.0)
        .gap(4.0)
        .center()
        .squircle(t.radius_md().max(6.0))
        .bg(if current { t.surface_control() } else { Color::TRANSPARENT })
        .border(if current { HAIRLINE } else { 0.0 }, if current { t.input } else { Color::TRANSPARENT })
        .shadows(if current { t.shadow_2xs() } else { [Shadow::NONE, Shadow::NONE] })
        .color(if current { t.foreground } else { t.muted_foreground })
        .transition(Spring::SNAPPY)
        .hover(move |v| v.bg(hover).color(fg))
        .active(|v| v.scale(0.95))
        .disabled(!enabled)
        .child(child);
    focus_ring(b, t)
}

/// Seitenleiste (shadcn Pagination). `page` ist 1-basiert.
pub fn pagination(page: Signal<usize>, total: usize) -> Element {
    let t = theme();
    let total = total.max(1);
    let cur = page.get().clamp(1, total);
    let prev = page_button(
        row()
            .gap(4.0)
            .items_center()
            .child(icon(Icon::ChevronLeft).icon_size(14.0))
            .child(text(crate::tr("kit.back")).font_size(13.0).medium()),
        false,
        cur > 1,
        t,
    )
    .pl(6.0)
    .pr(10.0)
    .on_click(move |_| page.set(cur.saturating_sub(1).max(1)));
    let next = page_button(
        row()
            .gap(4.0)
            .items_center()
            .child(text(crate::tr("kit.next")).font_size(13.0).medium())
            .child(icon(Icon::ChevronRight).icon_size(14.0)),
        false,
        cur < total,
        t,
    )
    .pl(10.0)
    .pr(6.0)
    .on_click(move |_| page.set((cur + 1).min(total)));
    row()
        .gap(4.0)
        .items_center()
        .name("Pagination")
        .child(prev)
        .children(page_items(cur, total).into_iter().map(|it| {
            match it {
                PageItem::Gap => stack()
                    .square(32.0)
                    .center()
                    .child(icon(Icon::MoreHorizontal).icon_size(15.0).color(t.muted_foreground)),
                PageItem::Page(p) => {
                    page_button(text(p.to_string()).font_size(13.0).medium().tabular(), p == cur, true, t)
                        .on_click(move |_| page.set(p))
                }
            }
        }))
        .child(next)
}

// ------------------------------------------------------------------ Steps

fn step_circle(i: usize, current: usize, t: Theme) -> Element {
    let done = i < current;
    let active = i == current;
    let c = stack().square(26.0).rounded_full().center().transition(Spring::SNAPPY).name("Step");
    if done {
        c.bg(t.primary)
            .border(HAIRLINE, t.primary)
            .child(icon(Icon::Check).icon_size(13.0).icon_stroke(2.4).color(t.primary_foreground))
    } else if active {
        c.bg(t.background)
            .border(1.5, t.primary)
            .ring(3.0, t.primary.fade(0.16))
            .child(text((i + 1).to_string()).font_size(12.0).semibold().tabular().color(t.primary))
    } else {
        c.bg(t.background)
            .border(HAIRLINE, t.input)
            .child(text((i + 1).to_string()).font_size(12.0).medium().tabular().color(t.muted_foreground))
    }
}

/// Wizard-Fortschritt mit Beschreibung je Schritt. `current` = aktiver Schritt (0-basiert);
/// `current >= len` zeigt alle als erledigt.
pub fn steps_detailed(items: &[(&str, &str)], current: usize) -> Element {
    let t = theme();
    let mut r = row().w_full().gap(10.0).items_center().name("Steps");
    for (i, (title_text, desc)) in items.iter().enumerate() {
        if i > 0 {
            r = r.child(
                div()
                    .h(2.0)
                    .grow(1.0)
                    .min_w(16.0)
                    .rounded_full()
                    .bg(if i <= current { t.primary } else { t.border })
                    .transition(Spring::SMOOTH),
            );
        }
        let upcoming = i > current;
        r = r.child(
            row().gap(9.0).items_center().child(step_circle(i, current, t)).child(
                col()
                    .gap(1.0)
                    .child(
                        text(*title_text)
                            .font_size(13.0)
                            .medium()
                            .color(if upcoming { t.muted_foreground } else { t.foreground })
                            .nowrap(),
                    )
                    .child_if(!desc.is_empty(), || text(*desc).font_size(11.5).color(t.muted_foreground).nowrap()),
            ),
        );
    }
    r
}

/// Wizard-Fortschritt (nur Titel).
pub fn steps(labels: &[&str], current: usize) -> Element {
    let items: Vec<(&str, &str)> = labels.iter().map(|l| (*l, "")).collect();
    steps_detailed(&items, current)
}

// ------------------------------------------------------------------ Tree View

/// Knoten eines [`tree_view`] (Builder).
#[derive(Clone, Debug, PartialEq)]
pub struct TreeNode {
    pub id: String,
    pub label: String,
    icon: Option<Icon>,
    badge: Option<String>,
    expanded: bool,
    children: Vec<TreeNode>,
}

impl TreeNode {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        TreeNode { id: id.into(), label: label.into(), icon: None, badge: None, expanded: false, children: Vec::new() }
    }
    pub fn child(mut self, n: TreeNode) -> Self {
        self.children.push(n);
        self
    }
    pub fn children(mut self, it: impl IntoIterator<Item = TreeNode>) -> Self {
        self.children.extend(it);
        self
    }
    /// Eigenes Icon statt Ordner/Datei-Symbol.
    pub fn icon(mut self, ic: Icon) -> Self {
        self.icon = Some(ic);
        self
    }
    /// Kleiner Text rechts (z. B. Anzahl, „M“ für geändert).
    pub fn badge(mut self, b: impl Into<String>) -> Self {
        self.badge = Some(b.into());
        self
    }
    /// Anfangs aufgeklappt.
    pub fn expanded(mut self, e: bool) -> Self {
        self.expanded = e;
        self
    }
    pub fn is_folder(&self) -> bool {
        !self.children.is_empty()
    }
}

/// Sichtbare Zeile: (Tiefe, Knoten, Eltern-ID).
pub(crate) fn visible_rows<'a>(
    nodes: &'a [TreeNode],
    open: &HashSet<String>,
) -> Vec<(usize, &'a TreeNode, Option<&'a str>)> {
    fn walk<'a>(
        ns: &'a [TreeNode],
        depth: usize,
        parent: Option<&'a str>,
        open: &HashSet<String>,
        out: &mut Vec<(usize, &'a TreeNode, Option<&'a str>)>,
    ) {
        for n in ns {
            out.push((depth, n, parent));
            if n.is_folder() && open.contains(&n.id) {
                walk(&n.children, depth + 1, Some(&n.id), open, out);
            }
        }
    }
    let mut out = Vec::new();
    walk(nodes, 0, None, open, &mut out);
    out
}

fn initially_open(nodes: &[TreeNode], out: &mut HashSet<String>) {
    for n in nodes {
        if n.expanded && n.is_folder() {
            out.insert(n.id.clone());
        }
        initially_open(&n.children, out);
    }
}

/// Kurzform einer sichtbaren Zeile für die Tastatur-Navigation.
#[derive(Clone, Debug)]
pub(crate) struct NavRow {
    id: String,
    folder: bool,
    open: bool,
    parent: Option<String>,
}

/// Ergebnis einer Taste im Baum: neue Auswahl und ggf. umzuschaltender Ordner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TreeMove {
    select: Option<String>,
    toggle: Option<String>,
}

/// ↑/↓ wandern, → klappt auf bzw. springt zum ersten Kind, ← klappt zu bzw. springt zum Elternknoten,
/// Enter/Leertaste schaltet Ordner um.
pub(crate) fn tree_key(rows: &[NavRow], sel: Option<&str>, key: &Key) -> Option<TreeMove> {
    if rows.is_empty() {
        return None;
    }
    let idx = sel.and_then(|s| rows.iter().position(|r| r.id == s));
    let sel_at = |i: usize| Some(TreeMove { select: Some(rows[i].id.clone()), toggle: None });
    match (key, idx) {
        (Key::Down, None) | (Key::Home, _) => sel_at(0),
        (Key::Up, None) | (Key::End, _) => sel_at(rows.len() - 1),
        (Key::Down, Some(i)) => sel_at((i + 1).min(rows.len() - 1)),
        (Key::Up, Some(i)) => sel_at(i.saturating_sub(1)),
        (Key::Right, Some(i)) => {
            let r = &rows[i];
            if r.folder && !r.open {
                Some(TreeMove { select: Some(r.id.clone()), toggle: Some(r.id.clone()) })
            } else if r.folder && i + 1 < rows.len() {
                sel_at(i + 1)
            } else {
                None
            }
        }
        (Key::Left, Some(i)) => {
            let r = &rows[i];
            if r.folder && r.open {
                Some(TreeMove { select: Some(r.id.clone()), toggle: Some(r.id.clone()) })
            } else {
                r.parent.clone().map(|p| TreeMove { select: Some(p), toggle: None })
            }
        }
        (Key::Enter | Key::Space, Some(i)) if rows[i].folder => {
            Some(TreeMove { select: Some(rows[i].id.clone()), toggle: Some(rows[i].id.clone()) })
        }
        _ => None,
    }
}

/// Baumansicht mit Auf-/Zuklappen, Einrückungslinien und Auswahl (`selected` = Knoten-ID).
/// Klick auf einen Ordner wählt ihn und klappt ihn um; danach steuern die Pfeiltasten.
#[track_caller]
pub fn tree_view(nodes: &[TreeNode], selected: Signal<Option<String>>) -> Element {
    let owner = use_id();
    let open = use_state(|| {
        let mut s = HashSet::new();
        initially_open(nodes, &mut s);
        s
    });
    let t = theme();
    let sel = selected.get();
    let open_set = open.get();
    let rows = visible_rows(nodes, &open_set);
    const INDENT: f32 = 14.0;
    const PAD: f32 = 6.0;

    let nav: Rc<Vec<NavRow>> = Rc::new(
        rows.iter()
            .map(|(_, n, p)| NavRow {
                id: n.id.clone(),
                folder: n.is_folder(),
                open: open_set.contains(&n.id),
                parent: p.map(str::to_string),
            })
            .collect(),
    );
    let toggle = move |id: &str| {
        let id = id.to_string();
        open.update(|s| {
            if !s.remove(&id) {
                s.insert(id);
            }
        });
    };
    let elements: Vec<Element> = rows
        .iter()
        .map(|&(depth, n, _)| {
            let is_sel = sel.as_deref() == Some(n.id.as_str());
            let folder = n.is_folder();
            let is_open = folder && open_set.contains(&n.id);
            let hover = t.accent.fade(0.55);
            let id = n.id.clone();
            let lead = match n.icon {
                Some(ic) => icon(ic).icon_size(15.0).color(t.muted_foreground),
                None if folder => {
                    glyph(if is_open { Glyph::FolderOpen } else { Glyph::Folder }, 15.0, t.muted_foreground)
                }
                None => glyph(Glyph::File, 15.0, t.muted_foreground),
            };
            let guides = (0..depth)
                .map(|d| div().absolute().left(PAD + d as f32 * INDENT + 6.5).top(0.0).bottom(0.0).w(0.5).bg(t.border));
            let r = row()
                .key(n.id.as_str())
                .h(28.0)
                .w_full()
                .pl(PAD + depth as f32 * INDENT)
                .pr(8.0)
                .gap(6.0)
                .items_center()
                .squircle(t.radius_sm().max(5.0))
                .bg(if is_sel { t.accent } else { Color::TRANSPARENT })
                .color(if is_sel { t.accent_foreground } else { t.foreground })
                .transition(Spring::SNAPPY)
                .hover(move |v| if is_sel { v } else { v.bg(hover) })
                .on_click(move |_| {
                    claim_keys(owner);
                    selected.set(Some(id.clone()));
                    if folder {
                        toggle(&id);
                    }
                })
                .children(guides)
                .child(stack().square(14.0).center().child_if(folder, || {
                    icon(if is_open { Icon::ChevronDown } else { Icon::ChevronRight })
                        .icon_size(13.0)
                        .color(t.muted_foreground)
                }))
                .child(lead)
                .child(text(n.label.clone()).font_size(13.0).truncate().grow(1.0))
                .child_opt(
                    n.badge.clone().map(|b| text(b).font_size(11.0).medium().color(t.muted_foreground).nowrap()),
                );
            focus_ring(r, t)
        })
        .collect();
    col()
        .w_full()
        .gap(1.0)
        .name("TreeView")
        .on_key(move |k| {
            if !owns_keys(owner) {
                return false;
            }
            let cur = selected.get();
            match tree_key(&nav, cur.as_deref(), &k.key) {
                Some(m) => {
                    if let Some(tg) = m.toggle {
                        toggle(&tg);
                    }
                    if m.select.is_some() {
                        selected.set(m.select);
                    }
                    true
                }
                None => matches!(k.key, Key::Up | Key::Down | Key::Left | Key::Right),
            }
        })
        .children(elements)
}

#[cfg(test)]
mod tests {
    use super::*;
    use PageItem::{Gap, Page};

    #[test]
    fn pages_small_totals() {
        assert_eq!(page_items(1, 1), vec![Page(1)]);
        assert_eq!(page_items(1, 2), vec![Page(1), Page(2)]);
        assert_eq!(page_items(3, 5), (1..=5).map(Page).collect::<Vec<_>>());
        assert_eq!(page_items(4, 7), (1..=7).map(Page).collect::<Vec<_>>());
    }

    #[test]
    fn pages_with_gaps() {
        assert_eq!(page_items(1, 10), vec![Page(1), Page(2), Page(3), Page(4), Page(5), Gap, Page(10)]);
        assert_eq!(page_items(5, 10), vec![Page(1), Gap, Page(4), Page(5), Page(6), Gap, Page(10)]);
        assert_eq!(page_items(10, 10), vec![Page(1), Gap, Page(6), Page(7), Page(8), Page(9), Page(10)]);
        assert_eq!(page_items(99, 10), page_items(10, 10), "geklemmt");
        for p in 1..=20 {
            assert_eq!(page_items(p, 20).len(), 7, "konstant 7 Plätze (Seite {p})");
        }
    }

    fn sample() -> Vec<TreeNode> {
        vec![
            TreeNode::new("src", "src")
                .expanded(true)
                .child(TreeNode::new("main", "main.rs"))
                .child(TreeNode::new("kit", "kit").child(TreeNode::new("mod", "mod.rs"))),
            TreeNode::new("readme", "README.md"),
        ]
    }

    #[test]
    fn visible_rows_respect_expansion() {
        let nodes = sample();
        let mut open = HashSet::new();
        initially_open(&nodes, &mut open);
        let ids: Vec<(usize, &str)> = visible_rows(&nodes, &open).iter().map(|(d, n, _)| (*d, n.id.as_str())).collect();
        assert_eq!(ids, vec![(0, "src"), (1, "main"), (1, "kit"), (0, "readme")]);
        open.insert("kit".into());
        let rows = visible_rows(&nodes, &open);
        assert_eq!(rows.len(), 5);
        assert_eq!((rows[3].0, rows[3].1.id.as_str(), rows[3].2), (2, "mod", Some("kit")));
    }

    #[test]
    fn keyboard_navigation() {
        let nodes = sample();
        let mut open = HashSet::new();
        initially_open(&nodes, &mut open);
        let nav: Vec<NavRow> = visible_rows(&nodes, &open)
            .iter()
            .map(|(_, n, p)| NavRow {
                id: n.id.clone(),
                folder: n.is_folder(),
                open: open.contains(&n.id),
                parent: p.map(str::to_string),
            })
            .collect();
        let sel = |m: Option<TreeMove>| m.and_then(|m| m.select);
        assert_eq!(sel(tree_key(&nav, None, &Key::Down)), Some("src".into()));
        assert_eq!(sel(tree_key(&nav, Some("src"), &Key::Down)), Some("main".into()));
        assert_eq!(sel(tree_key(&nav, Some("readme"), &Key::Down)), Some("readme".into()), "bleibt am Ende");
        assert_eq!(sel(tree_key(&nav, Some("main"), &Key::Left)), Some("src".into()), "← springt zum Elternknoten");
        let m = tree_key(&nav, Some("kit"), &Key::Right).unwrap();
        assert_eq!(m.toggle.as_deref(), Some("kit"), "→ klappt zu Ordner auf");
        let m = tree_key(&nav, Some("src"), &Key::Left).unwrap();
        assert_eq!(m.toggle.as_deref(), Some("src"), "← klappt offenen Ordner zu");
        assert_eq!(
            sel(tree_key(&nav, Some("src"), &Key::Right)),
            Some("main".into()),
            "→ auf offenem Ordner → erstes Kind"
        );
        assert!(tree_key(&nav, Some("main"), &Key::Enter).is_none(), "Enter auf Datei tut nichts");
    }
}
