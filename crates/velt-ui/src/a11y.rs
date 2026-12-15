//! Barrierefreiheit: semantischer Baum für Screenreader (VoiceOver, Narrator, Orca).
//!
//! Velt zeichnet jedes Pixel selbst – Hilfstechnologien sehen davon nichts. Darum baut
//! die Laufzeit aus dem Element-Baum einen **plattformneutralen** Semantik-Baum
//! (Rolle, Name, Wert, Zustand, Bildschirm-Rechteck). Die Shell übersetzt ihn per
//! AccessKit in die nativen APIs (NSAccessibility, UI Automation, AT-SPI).
//!
//! Die meisten Rollen werden automatisch erkannt (Text → Beschriftung, Textfeld → Eingabe,
//! klickbare Fläche → Schaltfläche mit dem Text ihrer Kinder als Namen). Eigene Komponenten
//! verfeinern das mit `.role(Role::…)`, `.aria_label(…)`, `.aria_checked(…)` usw.

use std::rc::Rc;
use velt_core::{FxHashMap, Rect};

use crate::element::{Element, Kind};
use crate::input::HitRegion;

/// Semantische Rolle eines Elements (Teilmenge von WAI-ARIA / AccessKit).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Role {
    Window,
    Group,
    Button,
    Link,
    CheckBox,
    Switch,
    RadioButton,
    Slider,
    ProgressBar,
    TextInput,
    PasswordInput,
    MultilineTextInput,
    ComboBox,
    Label,
    Heading,
    Image,
    Tab,
    TabList,
    TabPanel,
    List,
    ListItem,
    Menu,
    MenuItem,
    Dialog,
    Alert,
    Tooltip,
    ScrollView,
    Tree,
    TreeItem,
    Grid,
    Cell,
    /// Zeile einer Tabelle/eines Grids.
    Row,
    /// Spaltenkopf (sortierbar über Klick).
    ColumnHeader,
    /// Menüleiste im Fenster (Datei, Bearbeiten …).
    MenuBar,
    /// Werkzeugleiste.
    Toolbar,
    /// Ziehbarer Trenner zwischen Bereichen (Wert = Position in %).
    Splitter,
    /// Statusleiste / Statusmeldung.
    Status,
    /// Navigationsbereich (Seitenleiste, Navigationsmenü).
    Navigation,
    /// Feld mit Auf/Ab-Schritten (Zeit, Zahl).
    SpinButton,
    /// Farbauswahl.
    ColorWell,
}

impl Role {
    /// Rollen, deren Name aus dem Text der Kinder entsteht und die als ein Blatt gelten.
    fn is_leaf_control(self) -> bool {
        matches!(
            self,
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
                | Role::ColumnHeader
                | Role::Splitter
                | Role::SpinButton
                | Role::ColorWell
        )
    }

    /// Stabiler Name für `--dump-tree` / Tests.
    pub fn as_str(self) -> &'static str {
        match self {
            Role::Window => "window",
            Role::Group => "group",
            Role::Button => "button",
            Role::Link => "link",
            Role::CheckBox => "checkbox",
            Role::Switch => "switch",
            Role::RadioButton => "radio",
            Role::Slider => "slider",
            Role::ProgressBar => "progressbar",
            Role::TextInput => "textbox",
            Role::PasswordInput => "password",
            Role::MultilineTextInput => "textarea",
            Role::ComboBox => "combobox",
            Role::Label => "label",
            Role::Heading => "heading",
            Role::Image => "image",
            Role::Tab => "tab",
            Role::TabList => "tablist",
            Role::TabPanel => "tabpanel",
            Role::List => "list",
            Role::ListItem => "listitem",
            Role::Menu => "menu",
            Role::MenuItem => "menuitem",
            Role::Dialog => "dialog",
            Role::Alert => "alert",
            Role::Tooltip => "tooltip",
            Role::ScrollView => "scrollview",
            Role::Tree => "tree",
            Role::TreeItem => "treeitem",
            Role::Grid => "grid",
            Role::Cell => "cell",
            Role::Row => "row",
            Role::ColumnHeader => "columnheader",
            Role::MenuBar => "menubar",
            Role::Toolbar => "toolbar",
            Role::Splitter => "splitter",
            Role::Status => "status",
            Role::Navigation => "navigation",
            Role::SpinButton => "spinbutton",
            Role::ColorWell => "colorwell",
        }
    }
}

/// Semantik, die eine Komponente selbst angibt (`.role()`, `.aria_*()`).
#[derive(Clone, Default, Debug)]
pub struct A11ySpec {
    pub role: Option<Role>,
    pub label: Option<Rc<str>>,
    pub description: Option<Rc<str>>,
    pub value: Option<Rc<str>>,
    pub checked: Option<bool>,
    pub selected: Option<bool>,
    pub expanded: Option<bool>,
    /// (Wert, Minimum, Maximum) für Slider/Fortschritt.
    pub range: Option<(f32, f32, f32)>,
    /// Aus dem Baum ausblenden (rein dekorativ).
    pub hidden: bool,
}

/// Ein Knoten im Semantik-Baum.
#[derive(Clone, Debug, PartialEq)]
pub struct A11yNode {
    pub id: u64,
    pub role: Role,
    pub label: String,
    pub description: Option<String>,
    pub value: Option<String>,
    pub placeholder: Option<String>,
    /// Sichtbares Rechteck in pt (Fensterkoordinaten).
    pub bounds: Rect,
    pub children: Vec<u64>,
    pub clickable: bool,
    pub focusable: bool,
    pub checked: Option<bool>,
    pub selected: Option<bool>,
    pub expanded: Option<bool>,
    pub disabled: bool,
    pub range: Option<(f32, f32, f32)>,
    pub adjustable: bool,
    pub modal: bool,
}

impl A11yNode {
    fn new(id: u64, role: Role, bounds: Rect) -> Self {
        Self {
            id,
            role,
            label: String::new(),
            description: None,
            value: None,
            placeholder: None,
            bounds,
            children: Vec::new(),
            clickable: false,
            focusable: false,
            checked: None,
            selected: None,
            expanded: None,
            disabled: false,
            range: None,
            adjustable: false,
            modal: false,
        }
    }
}

/// Der komplette Semantik-Baum eines Fensters.
#[derive(Clone, Debug, Default)]
pub struct A11yTree {
    pub root: u64,
    /// Knoten mit Tastaturfokus (sonst `root`).
    pub focus: u64,
    pub nodes: Vec<A11yNode>,
}

impl A11yTree {
    pub fn node(&self, id: u64) -> Option<&A11yNode> {
        self.nodes.iter().find(|n| n.id == id)
    }

    /// Erster Knoten mit passender Rolle und Name (für Tests).
    pub fn find(&self, role: Role, label: &str) -> Option<&A11yNode> {
        self.nodes.iter().find(|n| n.role == role && n.label == label)
    }
}

/// Aktion, die eine Hilfstechnologie auslösen will.
#[derive(Clone, Debug, PartialEq)]
pub enum A11yAction {
    Click,
    Focus,
    Blur,
    SetValue(String),
    Increment,
    Decrement,
}

/// ID des Fenster-Wurzelknotens (kollidiert nicht mit Element-IDs aus dem Layout).
pub const WINDOW_NODE: u64 = u64::MAX - 0x5645;

pub(crate) struct BuildCx<'a> {
    pub painted: &'a FxHashMap<u64, Rect>,
    pub regions: &'a [HitRegion],
    pub nodes: Vec<A11yNode>,
    pub seen: FxHashMap<u64, u32>,
}

impl BuildCx<'_> {
    fn region(&self, id: u64) -> Option<&HitRegion> {
        self.regions.iter().rev().find(|r| r.id == id)
    }

    /// Eindeutige Knoten-ID (Elemente aus `memo` können dieselbe ID mehrfach tragen).
    fn unique(&mut self, id: u64) -> u64 {
        let n = self.seen.entry(id).or_insert(0);
        *n += 1;
        if *n == 1 { id } else { velt_core::combine(id, *n as u64) }
    }
}

/// Text aller sichtbaren Nachfahren, mit Leerzeichen verbunden (Name von Schaltflächen).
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

/// Enthält der Teilbaum ein Textfeld oder eine klickbare Fläche?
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

/// Baut die Knoten für `el` und hängt ihre IDs an `parent`.
pub(crate) fn walk(el: &Element, cx: &mut BuildCx, parent: &mut Vec<u64>) {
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
            walk(&cell.borrow().child, cx, parent);
            return;
        }
        // Portale werden separat (über dem Inhalt) eingehängt.
        Kind::Portal(_) => return,
        _ => {}
    }

    let region = cx.region(el.id).cloned();
    let clickable = ex.is_some_and(|e| e.handlers.click.is_some() || e.handlers.press.is_some());
    let inferred = match &el.kind {
        Kind::TextInput(s) if s.secure => Some(Role::PasswordInput),
        Kind::TextInput(s) if s.multiline => Some(Role::MultilineTextInput),
        Kind::TextInput(_) => Some(Role::TextInput),
        Kind::Text(_) => Some(Role::Label),
        Kind::Image(_) => Some(Role::Image),
        Kind::Scroll { .. } | Kind::VirtualList { .. } => Some(Role::ScrollView),
        // Klickbare Fläche mit eigenen Bedienelementen darin (Karte, Dialog-Hintergrund) → Gruppe.
        _ if clickable && el.children.iter().any(has_interactive) => Some(Role::Group),
        _ if clickable => Some(Role::Button),
        _ => None,
    };
    let role = spec.and_then(|s| s.role).or(inferred);
    let Some(role) = role else {
        // Reiner Layout-Container: Kinder direkt beim Eltern-Knoten einhängen.
        for c in &el.children {
            walk(c, cx, parent);
        }
        return;
    };
    // Nicht gezeichnet (weggescrollt/abgeschnitten) → für Screenreader nicht vorhanden.
    let Some(bounds) = cx.painted.get(&el.id).copied().filter(|r| !r.is_empty()) else {
        return;
    };

    let id = cx.unique(el.id);
    let mut node = A11yNode::new(id, role, bounds);
    node.clickable = clickable || region.as_ref().is_some_and(|r| r.clickable() && r.input.is_none());
    node.focusable = el.focusable;
    node.disabled = el.disabled;
    node.adjustable = region.as_ref().is_some_and(|r| r.handlers.adjust.is_some());
    if let Some(s) = spec {
        node.checked = s.checked;
        node.selected = s.selected;
        node.expanded = s.expanded;
        node.range = s.range;
        node.description = s.description.as_deref().map(str::to_string);
        node.value = s.value.as_deref().map(str::to_string);
        node.modal = role == Role::Dialog;
    }

    match &el.kind {
        Kind::TextInput(s) => {
            node.label = spec.and_then(|s| s.label.as_deref()).unwrap_or(&s.placeholder).to_string();
            node.placeholder = Some(s.placeholder.clone()).filter(|p| !p.is_empty());
            // Passwörter: nie den Wert, nur „gefüllt“ über die Maske.
            node.value = Some(if s.secure {
                crate::input::MASK.to_string().repeat(s.value.with(|v| v.chars().count()))
            } else {
                s.value.get()
            });
            node.focusable = true;
        }
        Kind::Text(t) => {
            node.label = spec.and_then(|s| s.label.as_deref()).unwrap_or(&t.text).to_string();
        }
        _ => {}
    }

    if role.is_leaf_control() || matches!(el.kind, Kind::TextInput(_) | Kind::Text(_)) {
        if node.label.is_empty() {
            if let Some(l) = spec.and_then(|s| s.label.as_deref()) {
                node.label = l.to_string();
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
                node.label = s;
            }
        }
        // Leere Beschriftungen tragen nichts bei.
        if role == Role::Label && node.label.trim().is_empty() {
            return;
        }
    } else {
        if let Some(l) = spec.and_then(|s| s.label.as_deref()) {
            node.label = l.to_string();
        }
        let mut kids = Vec::new();
        for c in &el.children {
            walk(c, cx, &mut kids);
        }
        node.children = kids;
    }
    parent.push(id);
    cx.nodes.push(node);
}
