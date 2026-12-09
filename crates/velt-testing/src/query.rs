//! Ziele (Selektoren), gefundene Elemente und die stabile Textform des UI-Baums.
//!
//! Ziele schreibt man wie bei `velt devtools`:
//!
//! | Ziel | findet |
//! |---|---|
//! | `#save` | Element mit `.test_id("save")` |
//! | `Speichern` oder `text:Speichern` | sichtbarer Text/Name – exakt vor Groß/klein egal vor „enthält“ |
//! | `role:button` / `role:button:Speichern` | nach Rolle (und Name) |
//! | `120,48` | Punkt in pt (Fensterkoordinaten) |
//! | `node:123` | Element-ID aus dem Devtools-Baum |

use std::fmt::{self, Write as _};

use velt_core::{Point, Rect};
use velt_ui::devtools::{DevNode, DevTree, Found, Selector, json};

/// Ziel-Text → [`Selector`] (gleiche Schreibweise wie `velt devtools`).
pub(crate) fn parse_selector(s: &str) -> Result<Selector, String> {
    let s = s.trim();
    if s.is_empty() {
        return Err("leeres Ziel – z. B. \"#save\", \"Speichern\" oder \"role:button:Speichern\"".into());
    }
    if let Some(id) = s.strip_prefix('#').filter(|r| !r.is_empty()) {
        return Ok(Selector::id(id));
    }
    if let Some((x, y)) = s.split_once(',')
        && let (Ok(x), Ok(y)) = (x.trim().parse::<f32>(), y.trim().parse::<f32>())
        && x.is_finite()
        && y.is_finite()
    {
        return Ok(Selector::at(x, y));
    }
    if let Some(n) = s.strip_prefix("node:").or_else(|| s.strip_prefix("node=")) {
        let n = n.trim().parse::<u64>().map_err(|_| format!("`{s}`: node braucht eine Element-ID (Zahl)"))?;
        return Ok(Selector { node: Some(n), ..Default::default() });
    }
    if let Some(rest) = s.strip_prefix("role:") {
        let (role, name) = match rest.split_once(':') {
            Some((r, n)) => (r, Some(n.to_string()).filter(|n| !n.trim().is_empty())),
            None => (rest, None),
        };
        if role.trim().is_empty() {
            return Err(format!("`{s}`: Rolle fehlt – z. B. role:button oder role:textbox:Name"));
        }
        return Ok(Selector { role: Some(role.trim().to_ascii_lowercase()), text: name, ..Default::default() });
    }
    Ok(Selector::text(s.strip_prefix("text:").unwrap_or(s)))
}

/// Ein sichtbares Element, wie der Devtools-Baum es sieht – eine Momentaufnahme.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Node {
    /// Rolle wie im Screenreader-Baum: `button`, `textbox`, `label`, `checkbox`, `group` …
    pub role: String,
    /// Zugänglicher Name: Beschriftung, Text oder Placeholder.
    pub name: String,
    /// Was das Element zeigt: der Inhalt bei Eingaben, sonst der Name, bei Containern ohne Namen
    /// die Texte der Kinder (mit Leerzeichen verbunden). Passwortfelder verraten nichts.
    pub text: String,
    /// `.test_id("…")` des Elements.
    pub test_id: Option<String>,
    /// Inhalt von Eingaben, Wert von Slidern … – bei Passwortfeldern immer `None`.
    pub value: Option<String>,
    pub placeholder: Option<String>,
    pub description: Option<String>,
    /// Sichtbares Rechteck in pt (Fensterkoordinaten).
    pub bounds: Rect,
    pub focused: bool,
    pub focusable: bool,
    pub clickable: bool,
    pub disabled: bool,
    pub checked: Option<bool>,
    pub selected: Option<bool>,
    pub expanded: Option<bool>,
    /// (Wert, Minimum, Maximum) bei Slidern und Fortschrittsbalken.
    pub range: Option<(f32, f32, f32)>,
    /// Passwortfeld (Inhalt bleibt verborgen).
    pub secure: bool,
    /// Element-ID (wie `node:…` im Ziel).
    pub node: u64,
}

impl Node {
    pub(crate) fn from_dev(n: &DevNode) -> Node {
        Node {
            role: n.role.to_string(),
            name: n.name.clone(),
            text: shown_text(n),
            test_id: n.test_id.clone(),
            value: n.value.clone(),
            placeholder: n.placeholder.clone(),
            description: n.description.clone(),
            bounds: n.bounds,
            focused: n.focused,
            focusable: n.focusable,
            clickable: n.clickable,
            disabled: n.disabled,
            checked: n.checked,
            selected: n.selected,
            expanded: n.expanded,
            range: n.range,
            secure: n.secure,
            node: velt_ui::devtools::short_id(n.node),
        }
    }

    /// Treffer außerhalb des Vordergrund-Baums (hinter einem Dialog, Rückfallsuche).
    pub(crate) fn from_found(f: &Found) -> Node {
        let name = f.name.clone().unwrap_or_default();
        Node {
            role: f.role.unwrap_or("element").to_string(),
            text: name.clone(),
            name,
            test_id: f.test_id.clone(),
            bounds: f.rect,
            node: f.node.map(velt_ui::devtools::short_id).unwrap_or(0),
            ..Default::default()
        }
    }

    /// Mitte des sichtbaren Rechtecks – dorthin klickt `click`.
    pub fn center(&self) -> Point {
        self.bounds.center()
    }
}

impl fmt::Display for Node {
    /// Eine Zeile wie im Baum, mit Rechteck: `button "+1" #inc @24,180 64x32`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut s = String::new();
        line(&mut s, &self.role, &self.name, self.test_id.as_deref(), &self.attrs());
        let b = self.bounds;
        write!(f, "{s} @{},{} {}x{}", b.x.round(), b.y.round(), b.w.round(), b.h.round())
    }
}

/// Siehe [`Node::text`].
fn shown_text(n: &DevNode) -> String {
    if n.secure {
        return n.name.clone();
    }
    if let Some(v) = &n.value {
        return v.clone();
    }
    if !n.name.trim().is_empty() {
        return n.name.clone();
    }
    let parts: Vec<String> = n.children.iter().map(shown_text).filter(|t| !t.trim().is_empty()).collect();
    parts.join(" ")
}

/// Merkmale eines Knotens für die Textform (ohne Rolle/Name/ID).
struct Attrs<'a> {
    value: Option<&'a str>,
    secure: Option<bool>,
    placeholder: Option<&'a str>,
    description: Option<&'a str>,
    range: Option<(f32, f32, f32)>,
    states: Vec<&'static str>,
}

impl Node {
    fn attrs(&self) -> Attrs<'_> {
        Attrs {
            value: self.value.as_deref(),
            secure: self.secure.then_some(false),
            placeholder: self.placeholder.as_deref().filter(|p| *p != self.name),
            description: self.description.as_deref(),
            range: self.range,
            states: states(self.focused, self.disabled, self.checked, self.selected, self.expanded, false),
        }
    }
}

fn states(
    focused: bool,
    disabled: bool,
    checked: Option<bool>,
    selected: Option<bool>,
    expanded: Option<bool>,
    modal: bool,
) -> Vec<&'static str> {
    let mut s = Vec::new();
    if focused {
        s.push("focused");
    }
    if disabled {
        s.push("disabled");
    }
    match checked {
        Some(true) => s.push("checked"),
        Some(false) => s.push("unchecked"),
        None => {}
    }
    if selected == Some(true) {
        s.push("selected");
    }
    match expanded {
        Some(true) => s.push("expanded"),
        Some(false) => s.push("collapsed"),
        None => {}
    }
    if modal {
        s.push("modal");
    }
    s
}

fn r2(v: f32) -> f32 {
    (v * 100.0).round() / 100.0
}

fn line(out: &mut String, role: &str, name: &str, test_id: Option<&str>, a: &Attrs) {
    out.push_str(role);
    if !name.is_empty() {
        out.push(' ');
        json::escape_into(name, out);
    }
    if let Some(t) = test_id {
        let _ = write!(out, " #{t}");
    }
    match a.secure {
        Some(filled) => out.push_str(if filled { " value=<verborgen>" } else { " value=\"\"" }),
        None => {
            if let Some(v) = a.value {
                out.push_str(" value=");
                json::escape_into(v, out);
            }
        }
    }
    if let Some(p) = a.placeholder {
        out.push_str(" placeholder=");
        json::escape_into(p, out);
    }
    if let Some(d) = a.description {
        out.push_str(" description=");
        json::escape_into(d, out);
    }
    if let Some((v, lo, hi)) = a.range {
        let _ = write!(out, " range={}/{}..{}", r2(v), r2(lo), r2(hi));
    }
    if !a.states.is_empty() {
        let _ = write!(out, " [{}]", a.states.join(","));
    }
}

fn dev_attrs(n: &DevNode) -> Attrs<'_> {
    Attrs {
        value: n.value.as_deref(),
        secure: n.secure.then_some(n.filled == Some(true)),
        placeholder: n.placeholder.as_deref().filter(|p| *p != n.name),
        description: n.description.as_deref(),
        range: n.range,
        states: states(n.focused, n.disabled, n.checked, n.selected, n.expanded, n.modal),
    }
}

/// Stabile Textform des Baums für Snapshots: Rollen, Namen, `#test_id`, Werte und Zustände –
/// ohne Koordinaten und Element-IDs. Damit ist sie auf jeder Plattform gleich (Schriften
/// verschieben nur Rechtecke) und ändert sich nur, wenn sich an der UI wirklich etwas ändert.
pub(crate) fn stable_text(t: &DevTree) -> String {
    let mut out = String::from("window ");
    json::escape_into(&t.title, &mut out);
    let _ = write!(out, " {}x{}", t.viewport.w.round(), t.viewport.h.round());
    if t.modal {
        out.push_str(" [modal]");
    }
    out.push('\n');
    for e in &t.errors {
        out.push_str("! ");
        json::escape_into(e, &mut out);
        out.push('\n');
    }
    fn go(n: &DevNode, depth: usize, out: &mut String) {
        for _ in 0..depth {
            out.push_str("  ");
        }
        line(out, n.role, &n.name, n.test_id.as_deref(), &dev_attrs(n));
        out.push('\n');
        for c in &n.children {
            go(c, depth + 1, out);
        }
    }
    for n in &t.nodes {
        go(n, 1, &mut out);
    }
    out
}

/// Ausschnitt für Fehlermeldungen: höchstens `max` Zeilen der stabilen Textform, eingerückt.
pub(crate) fn excerpt(t: &DevTree, max: usize, indent: &str) -> String {
    let text = stable_text(t);
    let total = text.lines().count();
    let mut out = String::new();
    for l in text.lines().take(max) {
        out.push_str(indent);
        out.push_str(l);
        out.push('\n');
    }
    if total > max {
        let _ = writeln!(out, "{indent}… {} weitere Zeilen (app.tree_text() zeigt alles)", total - max);
    }
    out
}

/// `"Text"` in Anführungszeichen (JSON-Schreibweise) für Meldungen.
pub(crate) fn quoted(s: &str) -> String {
    let mut out = String::new();
    json::escape_into(s, &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use velt_core::Size;

    #[test]
    fn selectors_like_velt_devtools() {
        assert_eq!(parse_selector("#save").unwrap(), Selector::id("save"));
        assert_eq!(parse_selector(" Speichern ").unwrap(), Selector::text("Speichern"));
        assert_eq!(parse_selector("text:#1 Hit").unwrap(), Selector::text("#1 Hit"));
        assert_eq!(parse_selector("12, 40.5").unwrap(), Selector::at(12.0, 40.5));
        assert_eq!(parse_selector("node:42").unwrap().node, Some(42));
        let r = parse_selector("role:Button:Speichern").unwrap();
        assert_eq!((r.role.as_deref(), r.text.as_deref()), (Some("button"), Some("Speichern")));
        assert_eq!(parse_selector("role:checkbox").unwrap().text, None);
        assert!(parse_selector("").is_err());
        assert!(parse_selector("node:abc").is_err());
        assert!(parse_selector("role:").is_err());
        // Ein Komma allein macht noch keinen Punkt.
        assert_eq!(parse_selector("Hallo, Welt").unwrap(), Selector::text("Hallo, Welt"));
    }

    fn dev(role: &'static str, name: &str) -> DevNode {
        DevNode { node: 1, role, name: name.into(), bounds: Rect::new(10.0, 20.0, 80.0, 30.0), ..Default::default() }
    }

    #[test]
    fn stable_text_has_no_coordinates() {
        let mut field = dev("textbox", "Name");
        field.value = Some("Ada".into());
        field.placeholder = Some("z. B. Ada".into());
        field.focused = true;
        let mut pw = dev("password", "Passwort");
        pw.secure = true;
        pw.filled = Some(true);
        let mut group = dev("group", "");
        group.test_id = Some("form".into());
        group.children = vec![field, pw, dev("button", "Speichern")];
        let tree = DevTree {
            title: "Demo".into(),
            viewport: Size::new(640.0, 480.0),
            scale: 2.0,
            nodes: vec![group],
            errors: vec!["Klick-Handler: boom".into()],
            ..Default::default()
        };
        let t = stable_text(&tree);
        assert_eq!(
            t,
            "window \"Demo\" 640x480\n! \"Klick-Handler: boom\"\n  group #form\n    textbox \"Name\" value=\"Ada\" \
             placeholder=\"z. B. Ada\" [focused]\n    password \"Passwort\" value=<verborgen>\n    button \
             \"Speichern\"\n"
        );
        assert!(!t.contains('@'));
        let short = excerpt(&tree, 2, "  ");
        assert!(short.contains("… 4 weitere Zeilen"), "{short}");
    }

    #[test]
    fn node_text_and_display() {
        let mut field = dev("textbox", "Name");
        assert_eq!(Node::from_dev(&field).text, "Name");
        field.value = Some("Ada".into());
        field.test_id = Some("name".into());
        let n = Node::from_dev(&field);
        assert_eq!(n.text, "Ada");
        assert_eq!(n.to_string(), "textbox \"Name\" #name value=\"Ada\" @10,20 80x30");
        assert_eq!(n.center(), Point::new(50.0, 35.0));
        // Container ohne Namen: Texte der Kinder.
        let mut card = dev("group", "");
        card.children = vec![dev("label", "Klicks:"), dev("label", ""), dev("label", "3")];
        assert_eq!(Node::from_dev(&card).text, "Klicks: 3");
        // Passwortfelder verraten nichts.
        let mut pw = dev("password", "Passwort");
        pw.secure = true;
        pw.value = Some("geheim".into());
        assert_eq!(Node::from_dev(&pw).text, "Passwort");
    }
}
