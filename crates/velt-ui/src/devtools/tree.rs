//! Semantischer Baum für Devtools & KI-Agents: Rollen, Namen, Zustände, `test_id`, Rechtecke.
//! Passwortfelder verraten weder Wert noch Länge – nur, ob sie gefüllt sind.

use std::fmt::Write as _;
use velt_core::{Point, Rect, Size};

use super::json::{self, Json};

/// Ein Knoten im Devtools-Baum.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct DevNode {
    /// Element-ID (stabil über Rebuilds; Ziel für `node`-Selektoren).
    pub node: u64,
    /// Rolle wie im Screenreader-Baum (`button`, `textbox`, `label`, `group` …).
    pub role: &'static str,
    /// Zugänglicher Name (Beschriftung, Text, Placeholder).
    pub name: String,
    /// `.test_id("…")` des Elements.
    pub test_id: Option<String>,
    /// Wert von Eingaben, Slidern … – bei Passwortfeldern immer `None`.
    pub value: Option<String>,
    pub placeholder: Option<String>,
    pub description: Option<String>,
    /// Sichtbares Rechteck in pt (Fensterkoordinaten, nach Scroll/Transform/Clip).
    pub bounds: Rect,
    pub focused: bool,
    pub focusable: bool,
    pub clickable: bool,
    pub disabled: bool,
    pub checked: Option<bool>,
    pub selected: Option<bool>,
    pub expanded: Option<bool>,
    /// Passwortfeld: Inhalt bleibt verborgen.
    pub secure: bool,
    /// Nur bei Passwortfeldern: ist etwas eingegeben?
    pub filled: Option<bool>,
    /// (Wert, Minimum, Maximum) bei Slidern/Fortschritt.
    pub range: Option<(f32, f32, f32)>,
    pub modal: bool,
    pub children: Vec<DevNode>,
}

/// Der ganze Baum eines Fensters.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct DevTree {
    pub title: String,
    pub viewport: Size,
    pub scale: f32,
    /// Knoten mit Tastaturfokus.
    pub focus: Option<u64>,
    /// Ein modaler Dialog ist offen – der Baum zeigt dann nur ihn (wie ein Screenreader).
    pub modal: bool,
    /// Kinder des Fensters.
    pub nodes: Vec<DevNode>,
    /// Gerade angezeigte Fehlerhinweise (abgefangene Panics, `report_error`).
    pub errors: Vec<String>,
}

/// Kurze Element-ID für Ausgaben (40 Bit): passt verlustfrei in JSON-Zahlen und spart Tokens.
/// Selektoren vergleichen ebenfalls nur diese Bits.
pub fn short_id(id: u64) -> u64 {
    id & 0xFF_FFFF_FFFF
}

fn r1(v: f32) -> f64 {
    (f64::from(v) * 10.0).round() / 10.0
}

impl DevNode {
    fn states(&self) -> Vec<&'static str> {
        let mut s = Vec::new();
        if self.focused {
            s.push("focused");
        }
        if self.disabled {
            s.push("disabled");
        }
        match self.checked {
            Some(true) => s.push("checked"),
            Some(false) => s.push("unchecked"),
            None => {}
        }
        if self.selected == Some(true) {
            s.push("selected");
        }
        match self.expanded {
            Some(true) => s.push("expanded"),
            Some(false) => s.push("collapsed"),
            None => {}
        }
        if self.modal {
            s.push("modal");
        }
        s
    }

    pub fn to_json(&self) -> Json {
        let mut o = Json::obj().with("node", short_id(self.node)).with("role", self.role);
        if !self.name.is_empty() {
            o.set("name", self.name.as_str());
        }
        if let Some(t) = &self.test_id {
            o.set("id", t.as_str());
        }
        o.set("bounds", json::rect(self.bounds));
        if self.secure {
            o.set("secure", true);
            o.set("filled", self.filled.unwrap_or(false));
        } else if let Some(v) = &self.value {
            o.set("value", v.as_str());
        }
        if let Some(p) = &self.placeholder {
            o.set("placeholder", p.as_str());
        }
        if let Some(d) = &self.description {
            o.set("description", d.as_str());
        }
        if let Some((v, lo, hi)) = self.range {
            o.set("range", Json::Arr(vec![Json::Num(r1(v)), Json::Num(r1(lo)), Json::Num(r1(hi))]));
        }
        if self.clickable {
            o.set("clickable", true);
        }
        if self.focusable {
            o.set("focusable", true);
        }
        let states = self.states();
        if !states.is_empty() {
            o.set("states", Json::Arr(states.into_iter().map(Json::from).collect()));
        }
        if !self.children.is_empty() {
            o.set("children", Json::Arr(self.children.iter().map(DevNode::to_json).collect()));
        }
        o
    }

    fn write_text(&self, depth: usize, out: &mut String, budget: &mut usize) {
        if *budget == 0 {
            return;
        }
        *budget -= 1;
        for _ in 0..depth {
            out.push_str("  ");
        }
        out.push_str(self.role);
        if !self.name.is_empty() {
            out.push(' ');
            json::escape_into(&truncate(&self.name, 120), out);
        }
        if let Some(t) = &self.test_id {
            let _ = write!(out, " #{t}");
        } else if self.clickable || self.focusable {
            let _ = write!(out, " node={}", short_id(self.node));
        }
        if self.secure {
            out.push_str(if self.filled == Some(true) { " value=<verborgen>" } else { " value=\"\"" });
        } else if let Some(v) = &self.value {
            out.push_str(" value=");
            json::escape_into(&truncate(v, 120), out);
        }
        if let Some((v, lo, hi)) = self.range {
            let _ = write!(out, " range={}/{}–{}", r1(v), r1(lo), r1(hi));
        }
        let states = self.states();
        if !states.is_empty() {
            let _ = write!(out, " [{}]", states.join(","));
        }
        let b = self.bounds;
        let _ = writeln!(out, " @{},{} {}x{}", b.x.round(), b.y.round(), b.w.round(), b.h.round());
        for c in &self.children {
            c.write_text(depth + 1, out, budget);
        }
    }

    fn count(&self) -> usize {
        1 + self.children.iter().map(DevNode::count).sum::<usize>()
    }
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut t: String = s.chars().take(max).collect();
        t.push('…');
        t
    }
}

impl DevTree {
    pub fn to_json(&self) -> Json {
        Json::obj()
            .with("title", self.title.as_str())
            .with("viewport", Json::Arr(vec![Json::Num(r1(self.viewport.w)), Json::Num(r1(self.viewport.h))]))
            .with("scale", self.scale)
            .with("focus", self.focus.map(short_id))
            .with("modal", self.modal)
            .with("errors", Json::Arr(self.errors.iter().map(Json::from).collect()))
            .with("nodes", Json::Arr(self.nodes.iter().map(DevNode::to_json).collect()))
    }

    /// Kompakte Textform (eine Zeile je Knoten, eingerückt) – spart Tokens für KI-Agents.
    /// `max_nodes` begrenzt die Länge; der Rest wird gezählt.
    pub fn to_text(&self, max_nodes: usize) -> String {
        let mut out = String::new();
        let _ = write!(out, "window ");
        json::escape_into(&self.title, &mut out);
        let _ = write!(out, " {}x{} @{}x", self.viewport.w.round(), self.viewport.h.round(), self.scale);
        if self.modal {
            out.push_str(" [modal: nur der offene Dialog ist bedienbar]");
        }
        out.push('\n');
        for e in &self.errors {
            out.push_str("! Fehler: ");
            out.push_str(&truncate(e, 300));
            out.push_str(" (Details: `logs`)\n");
        }
        let mut budget = max_nodes.max(1);
        for n in &self.nodes {
            n.write_text(1, &mut out, &mut budget);
        }
        let total = self.count();
        if total > max_nodes {
            let _ = writeln!(out, "  … {} weitere Knoten (format=json oder max_nodes erhöhen)", total - max_nodes);
        }
        out
    }

    pub fn count(&self) -> usize {
        self.nodes.iter().map(DevNode::count).sum()
    }

    /// Alle Knoten in Baum-Reihenfolge (Vorordnung: Eltern vor Kindern, später = weiter oben).
    pub fn flatten(&self) -> Vec<&DevNode> {
        fn go<'a>(n: &'a DevNode, out: &mut Vec<&'a DevNode>) {
            out.push(n);
            for c in &n.children {
                go(c, out);
            }
        }
        let mut out = Vec::new();
        for n in &self.nodes {
            go(n, &mut out);
        }
        out
    }
}

/// Wie ein Element gefunden wird. Mehrere Felder kombinieren sich (z. B. `role` + `text`).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Selector {
    /// `.test_id("…")` – exakt.
    pub id: Option<String>,
    /// Sichtbarer Text / Name: exakt vor Groß-/Kleinschreibung egal vor „enthält“.
    pub text: Option<String>,
    /// Rolle, z. B. `button`, `textbox`, `checkbox`.
    pub role: Option<String>,
    /// Element-ID aus dem Baum (`node`).
    pub node: Option<u64>,
    /// Fensterkoordinaten in pt.
    pub point: Option<Point>,
    /// Nur exakte Text-Treffer (kein „enthält“).
    pub exact: bool,
}

impl Selector {
    pub fn id(id: impl Into<String>) -> Selector {
        Selector { id: Some(id.into()), ..Default::default() }
    }

    pub fn text(t: impl Into<String>) -> Selector {
        Selector { text: Some(t.into()), ..Default::default() }
    }

    pub fn at(x: f32, y: f32) -> Selector {
        Selector { point: Some(Point::new(x, y)), ..Default::default() }
    }

    pub fn is_empty(&self) -> bool {
        self.id.is_none() && self.text.is_none() && self.role.is_none() && self.node.is_none() && self.point.is_none()
    }

    /// Aus einer Devtools-Anfrage: `id`, `text`, `role`, `node`, `x`+`y`, `exact`.
    /// `Ok(None)`, wenn keines der Felder gesetzt ist. Eine *Zahl* als `id` ist keine test_id,
    /// sondern eine Anfrage-Nummer im JSON-RPC-Stil und wird hier ignoriert.
    pub fn from_json(v: &Json) -> Result<Option<Selector>, String> {
        let s = |k: &str| -> Result<Option<String>, String> {
            match v.get(k) {
                None | Some(Json::Null) => Ok(None),
                Some(Json::Num(_)) if k == "id" => Ok(None),
                Some(Json::Str(s)) if s.trim().is_empty() => Err(format!("`{k}` ist leer")),
                Some(Json::Str(s)) => Ok(Some(s.clone())),
                Some(Json::Num(n)) if k == "text" => Ok(Some(json::Json::Num(*n).to_string())),
                Some(other) => Err(format!("`{k}` muss ein Text sein, nicht {other}")),
            }
        };
        let num = |k: &str| -> Result<Option<f32>, String> {
            match v.get(k) {
                None | Some(Json::Null) => Ok(None),
                Some(Json::Num(n)) if n.is_finite() => Ok(Some(*n as f32)),
                Some(Json::Str(t)) => t
                    .trim()
                    .parse::<f32>()
                    .ok()
                    .filter(|f| f.is_finite())
                    .map(Some)
                    .ok_or_else(|| format!("`{k}` ist keine Zahl")),
                Some(_) => Err(format!("`{k}` ist keine Zahl")),
            }
        };
        let node = match v.get("node") {
            None | Some(Json::Null) => None,
            Some(n) => Some(n.as_u64().ok_or("`node` muss eine Element-ID (ganze Zahl) sein")?),
        };
        let point = match (num("x")?, num("y")?) {
            (Some(x), Some(y)) => Some(Point::new(x, y)),
            (None, None) => None,
            _ => return Err("Koordinaten brauchen `x` und `y`".into()),
        };
        let sel = Selector {
            id: s("id")?,
            text: s("text")?,
            role: s("role")?.map(|r| r.to_ascii_lowercase()),
            node,
            point,
            exact: v.get("exact").and_then(Json::as_bool).unwrap_or(false),
        };
        Ok(if sel.is_empty() { None } else { Some(sel) })
    }

    pub fn to_json(&self) -> Json {
        let mut o = Json::obj();
        if let Some(v) = &self.id {
            o.set("id", v.as_str());
        }
        if let Some(v) = &self.text {
            o.set("text", v.as_str());
        }
        if let Some(v) = &self.role {
            o.set("role", v.as_str());
        }
        if let Some(v) = self.node {
            o.set("node", v);
        }
        if let Some(p) = self.point {
            o.set("x", p.x);
            o.set("y", p.y);
        }
        if self.exact {
            o.set("exact", true);
        }
        o
    }

    /// Kurzbeschreibung für Meldungen: `id 'save'`, `Text 'Speichern'` …
    pub fn describe(&self) -> String {
        let mut parts = Vec::new();
        if let Some(v) = &self.role {
            parts.push(format!("Rolle '{v}'"));
        }
        if let Some(v) = &self.id {
            parts.push(format!("test_id '{v}'"));
        }
        if let Some(v) = &self.text {
            parts.push(format!("Text '{v}'"));
        }
        if let Some(v) = self.node {
            parts.push(format!("node {v}"));
        }
        if let Some(p) = self.point {
            parts.push(format!("Punkt ({}, {})", p.x, p.y));
        }
        parts.join(" + ")
    }

    /// Wie gut passt `n`? `None` = gar nicht; kleiner = besser.
    pub fn score(&self, n: &DevNode) -> Option<u8> {
        if let Some(id) = &self.id
            && n.test_id.as_deref() != Some(id.as_str())
        {
            return None;
        }
        if let Some(node) = self.node
            && short_id(n.node) != short_id(node)
        {
            return None;
        }
        if let Some(role) = &self.role
            && n.role != role.as_str()
        {
            return None;
        }
        if let Some(p) = self.point
            && !n.bounds.contains(p)
        {
            return None;
        }
        let Some(t) = &self.text else { return Some(0) };
        let mut best: Option<u8> = None;
        let mut consider = |hay: &str| {
            let s = text_score(hay, t, self.exact);
            if let Some(s) = s {
                best = Some(best.map_or(s, |b| b.min(s)));
            }
        };
        consider(&n.name);
        if !n.secure {
            if let Some(v) = &n.value {
                consider(v);
            }
            if let Some(p) = &n.placeholder {
                consider(p);
            }
        }
        best
    }
}

/// 0 = exakt, 1 = exakt ohne Groß-/Kleinschreibung, 2 = enthält, 3 = enthält (ohne Groß/klein).
fn text_score(hay: &str, needle: &str, exact: bool) -> Option<u8> {
    let (h, n) = (hay.trim(), needle.trim());
    if h == n {
        return Some(0);
    }
    if h.to_lowercase() == n.to_lowercase() {
        return Some(1);
    }
    if exact || n.is_empty() {
        return None;
    }
    if h.contains(n) {
        return Some(2);
    }
    if h.to_lowercase().contains(&n.to_lowercase()) {
        return Some(3);
    }
    None
}

/// Treffer einer Suche.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    /// Sichtbares Rechteck in pt.
    pub rect: Rect,
    /// Wohin geklickt wird (Mitte des sichtbaren Teils bzw. der angegebene Punkt).
    pub point: Point,
    pub node: Option<u64>,
    pub role: Option<&'static str>,
    pub name: Option<String>,
    pub test_id: Option<String>,
    /// Weitere gleich gute Treffer (der oberste gewinnt).
    pub others: usize,
}

impl Found {
    pub fn to_json(&self) -> Json {
        let mut o =
            Json::obj().with("x", r1(self.point.x)).with("y", r1(self.point.y)).with("bounds", json::rect(self.rect));
        if let Some(n) = self.node {
            o.set("node", short_id(n));
        }
        if let Some(r) = self.role {
            o.set("role", r);
        }
        if let Some(n) = &self.name {
            o.set("name", n.as_str());
        }
        if let Some(t) = &self.test_id {
            o.set("id", t.as_str());
        }
        if self.others > 0 {
            o.set("ambiguous", self.others);
        }
        o
    }
}

/// Nichts gefunden – mit Vorschlägen für den nächsten Versuch.
#[derive(Clone, Debug, PartialEq)]
pub struct NotFound {
    pub message: String,
    pub hint: String,
    pub suggestions: Vec<String>,
}

impl NotFound {
    pub fn new(sel: &Selector, suggestions: Vec<String>, modal: bool) -> NotFound {
        let message = format!("kein sichtbares Element mit {}", sel.describe());
        let mut hint = String::new();
        if !suggestions.is_empty() {
            hint.push_str(&format!("Ähnlich: {}. ", suggestions.join(", ")));
        }
        if modal {
            hint.push_str("Ein modaler Dialog ist offen – nur sein Inhalt ist erreichbar (Escape schließt ihn). ");
        }
        hint.push_str(
            "`tree` zeigt alle sichtbaren Elemente mit Rolle, Name und #test_id; weggescrollte Elemente erst \
             hineinscrollen, auf Erscheinendes mit `wait` warten.",
        );
        NotFound { message, hint, suggestions }
    }
}

/// Ähnlichster Kandidat (Tippfehler, vertauschte Buchstaben), falls nah genug dran.
pub fn closest<'a>(word: &str, candidates: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    let w = word.to_lowercase();
    candidates
        .map(|c| (edit_distance(&w, &c.to_lowercase()), c))
        .filter(|(d, c)| *d <= 2.max(c.chars().count() / 3))
        .min_by_key(|(d, _)| *d)
        .map(|(_, c)| c)
}

/// Bis zu `n` ähnliche Kandidaten, die besten zuerst (Teilstrings zählen als sehr ähnlich).
pub fn similar<'a>(word: &str, candidates: impl Iterator<Item = &'a str>, n: usize) -> Vec<String> {
    let w = word.to_lowercase();
    let mut scored: Vec<(usize, &str)> = candidates
        .filter(|c| !c.trim().is_empty())
        .filter_map(|c| {
            let cl = c.to_lowercase();
            let (lw, lc) = (w.chars().count(), cl.chars().count());
            // Kandidat im Suchwort enthalten zählt nur, wenn er nicht winzig ist („mi“ in „submit“).
            let part = cl.contains(&w) || (w.contains(&cl) && lc >= 3 && lc * 2 >= lw);
            let d = if part { 1 } else { edit_distance(&w, &cl) + 1 };
            (d <= 1 + (lw.max(lc) / 3).max(1)).then_some((d, c))
        })
        .collect();
    scored.sort_by_key(|(d, _)| *d);
    let mut out: Vec<String> = Vec::new();
    for (_, c) in scored {
        let c = c.to_string();
        if !out.contains(&c) {
            out.push(c);
        }
        if out.len() >= n {
            break;
        }
    }
    out
}

/// Editierdistanz mit Vertauschungen (Damerau–Levenshtein, „optimal string alignment“).
pub fn edit_distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    if a.len() > 64 || b.len() > 64 {
        return usize::MAX / 2;
    }
    let mut d = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for (i, row) in d.iter_mut().enumerate() {
        row[0] = i;
    }
    for (j, cell) in d[0].iter_mut().enumerate() {
        *cell = j;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            let mut v = (d[i - 1][j] + 1).min(d[i][j - 1] + 1).min(d[i - 1][j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                v = v.min(d[i - 2][j - 2] + 1);
            }
            d[i][j] = v;
        }
    }
    d[a.len()][b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(role: &'static str, name: &str, tid: Option<&str>) -> DevNode {
        DevNode {
            node: 7,
            role,
            name: name.into(),
            test_id: tid.map(str::to_string),
            bounds: Rect::new(10.0, 20.0, 100.0, 30.0),
            clickable: role == "button",
            ..Default::default()
        }
    }

    #[test]
    fn selector_from_json() {
        let v = Json::parse(r#"{"cmd":"click","role":"Button","text":"Speichern","exact":true}"#).unwrap();
        let s = Selector::from_json(&v).unwrap().unwrap();
        assert_eq!(s.role.as_deref(), Some("button"));
        assert_eq!(s.text.as_deref(), Some("Speichern"));
        assert!(s.exact);
        assert!(Selector::from_json(&Json::parse(r#"{"cmd":"tree"}"#).unwrap()).unwrap().is_none());
        assert!(Selector::from_json(&Json::parse(r#"{"x":1}"#).unwrap()).is_err());
        assert!(Selector::from_json(&Json::parse(r#"{"id":""}"#).unwrap()).is_err());
        assert!(Selector::from_json(&Json::parse(r#"{"node":"abc"}"#).unwrap()).is_err());
        let p = Selector::from_json(&Json::parse(r#"{"x":"12.5","y":3}"#).unwrap()).unwrap().unwrap();
        assert_eq!(p.point, Some(Point::new(12.5, 3.0)));
        assert_eq!(Selector::from_json(&s.to_json()).unwrap().unwrap(), s);
    }

    #[test]
    fn scoring_prefers_exact() {
        let b = node("button", "Speichern", Some("save"));
        assert_eq!(Selector::text("Speichern").score(&b), Some(0));
        assert_eq!(Selector::text("speichern").score(&b), Some(1));
        assert_eq!(Selector::text("Speich").score(&b), Some(2));
        assert_eq!(Selector::text("speich").score(&b), Some(3));
        assert_eq!(Selector { exact: true, ..Selector::text("Speich") }.score(&b), None);
        assert_eq!(Selector::id("save").score(&b), Some(0));
        assert_eq!(Selector::id("sav").score(&b), None);
        assert_eq!(Selector { role: Some("textbox".into()), ..Selector::text("Speichern") }.score(&b), None);
        assert_eq!(Selector::at(15.0, 25.0).score(&b), Some(0));
        assert_eq!(Selector::at(1.0, 1.0).score(&b), None);
    }

    #[test]
    fn secure_nodes_never_show_values() {
        let pw = DevNode {
            role: "password",
            name: "Passwort".into(),
            secure: true,
            filled: Some(true),
            value: None,
            ..node("password", "Passwort", Some("pw"))
        };
        let j = pw.to_json().to_string();
        assert!(j.contains("\"secure\":true") && j.contains("\"filled\":true"));
        assert!(!j.contains("value"));
        let tree = DevTree { title: "T".into(), nodes: vec![pw], ..Default::default() };
        let text = tree.to_text(100);
        assert!(text.contains("value=<verborgen>"), "{text}");
    }

    #[test]
    fn text_format_is_compact() {
        let mut g = node("group", "", None);
        g.children = vec![node("button", "+1", Some("inc")), node("label", "Zähler", None)];
        let tree = DevTree {
            title: "Hallo".into(),
            viewport: Size::new(620.0, 480.0),
            scale: 2.0,
            nodes: vec![g],
            ..Default::default()
        };
        let t = tree.to_text(100);
        assert!(t.starts_with("window \"Hallo\" 620x480 @2x\n"), "{t}");
        assert!(t.contains("    button \"+1\" #inc @10,20 100x30\n"), "{t}");
        assert_eq!(tree.count(), 3);
        let short = tree.to_text(1);
        assert!(short.contains("… 2 weitere Knoten"), "{short}");
    }

    #[test]
    fn suggestions() {
        let ids = ["save-btn", "cancel", "new-chat"];
        assert_eq!(closest("sav-btn", ids.iter().copied()), Some("save-btn"));
        assert_eq!(similar("save", ids.iter().copied(), 3), vec!["save-btn".to_string()]);
        assert!(similar("zzzz", ids.iter().copied(), 3).is_empty());
        // Winzige Teilwörter sind keine Vorschläge („Mi“ steckt in „Submit“).
        let labels = ["Mi", "Absenden", "Speichern"];
        assert!(similar("Submit", labels.iter().copied(), 3).is_empty());
        assert_eq!(similar("Speichen", labels.iter().copied(), 3), vec!["Speichern".to_string()]);
        assert_eq!(edit_distance("assret-id", "assert-id"), 1);
    }
}
