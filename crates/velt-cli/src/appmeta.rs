//! `[package.metadata.velt]` in der Cargo.toml der App: Kennung, Name und Update-Feed als
//! Vorgaben für `velt bundle`, `velt publish` und `velt updates init`. Flags auf der Kommandozeile
//! haben immer Vorrang; fehlt der Abschnitt, bleibt alles wie ohne ihn.
//!
//! ```toml
//! [package.metadata.velt]
//! id = "io.github.acme.notes"
//! name = "Notes"
//!
//! [package.metadata.velt.updates]
//! github = "acme/notes"                # oder: url = "https://updates.example.com/notes/manifest.json"
//! public-key = "Ho95jP4WO3YN88AO1hAa6ENVYFjtNdbZKJYDPn86svA="
//! auto = true                          # laden, beim Beenden installieren, Bescheid geben
//! ```
//!
//! Gelesen wird das, was `cargo metadata` unter `packages[].metadata.velt` liefert – also echtes
//! TOML. Geschrieben wird (nur von `velt updates init`) zeilenweise mit [`set_keys`], damit
//! Kommentare und Reihenfolge der Cargo.toml bleiben.

use serde_json::Value;

/// Die Werte aus `[package.metadata.velt]`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AppMeta {
    pub id: Option<String>,
    pub name: Option<String>,
    pub updates: Option<Updates>,
}

/// `[package.metadata.velt.updates]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Updates {
    pub feed: Feed,
    /// Public Key aus `velt keygen` (Base64). Ohne ihn bettet `velt bundle` nichts ein.
    pub public_key: Option<String>,
    /// Automatik in der App: laden, beim Beenden installieren, Bescheid geben.
    pub auto: bool,
    /// Nur für `url`: Befehl, der das fertige Release-Verzeichnis hochlädt (`{dir}` = Ordner).
    pub upload: Option<String>,
}

/// Woher die App ihre Updates holt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Feed {
    /// GitHub Releases: `https://github.com/<owner>/<repo>/releases/latest/download/manifest.json`.
    GitHub { owner: String, repo: String },
    /// Eigener Host: die URL der `manifest.json`.
    Url(String),
}

impl Feed {
    /// Die URL, die in die App kommt.
    pub fn manifest_url(&self) -> String {
        match self {
            Feed::GitHub { owner, repo } => {
                format!("https://github.com/{owner}/{repo}/releases/latest/download/manifest.json")
            }
            Feed::Url(u) => u.clone(),
        }
    }
}

const TOP_KEYS: &[&str] = &["id", "name", "updates"];
const UPDATE_KEYS: &[&str] = &["github", "url", "public-key", "auto", "upload"];

/// Liest `metadata.velt` eines Pakets aus `cargo metadata` (`Value::Null`, wenn es fehlt).
pub fn parse(velt: &Value) -> Result<AppMeta, String> {
    if velt.is_null() {
        return Ok(AppMeta::default());
    }
    let obj = velt.as_object().ok_or("[package.metadata.velt] muss eine Tabelle sein")?;
    warn_unknown(obj, TOP_KEYS, "[package.metadata.velt]");
    let s = |k: &str| -> Result<Option<String>, String> {
        match obj.get(k) {
            None => Ok(None),
            Some(Value::String(v)) if !v.trim().is_empty() => Ok(Some(v.trim().to_string())),
            Some(_) => Err(format!("[package.metadata.velt] {k} muss ein nicht leerer Text sein")),
        }
    };
    let id = s("id")?;
    if let Some(id) = &id {
        crate::bundle::check_app_id(id).map_err(|e| format!("[package.metadata.velt] {e}"))?;
    }
    let updates = match obj.get("updates") {
        None => None,
        Some(u) => Some(parse_updates(u)?),
    };
    Ok(AppMeta { id, name: s("name")?, updates })
}

fn parse_updates(v: &Value) -> Result<Updates, String> {
    const T: &str = "[package.metadata.velt.updates]";
    let obj = v.as_object().ok_or(format!("{T} muss eine Tabelle sein"))?;
    warn_unknown(obj, UPDATE_KEYS, T);
    let s = |k: &str| -> Result<Option<String>, String> {
        match obj.get(k) {
            None => Ok(None),
            Some(Value::String(v)) if !v.trim().is_empty() => Ok(Some(v.trim().to_string())),
            Some(_) => Err(format!("{T} {k} muss ein nicht leerer Text sein")),
        }
    };
    let feed = match (s("github")?, s("url")?) {
        (Some(_), Some(_)) => {
            return Err(format!("{T}: entweder github = \"owner/repo\" oder url = \"…\", nicht beides"));
        }
        (None, None) => {
            return Err(format!(
                "{T}: Feed fehlt – github = \"owner/repo\" (GitHub Releases) oder url = \"https://…/manifest.json\""
            ));
        }
        (Some(g), None) => {
            let (owner, repo) = github_slug(&g).ok_or_else(|| {
                format!("{T} github = \"{g}\": erwartet \"owner/repo\" (oder https://github.com/owner/repo)")
            })?;
            Feed::GitHub { owner, repo }
        }
        (None, Some(u)) => {
            check_feed_url(&u).map_err(|e| format!("{T} url: {e}"))?;
            Feed::Url(u)
        }
    };
    let public_key = s("public-key")?;
    if let Some(k) = &public_key {
        velt_update::PublicKey::from_base64(k)
            .map_err(|e| format!("{T} public-key ist kein Public Key aus `velt keygen` ({e})"))?;
    }
    let auto = match obj.get("auto") {
        None => false,
        Some(Value::Bool(b)) => *b,
        Some(_) => return Err(format!("{T} auto muss true oder false sein")),
    };
    let upload = s("upload")?;
    if upload.is_some() && matches!(feed, Feed::GitHub { .. }) {
        return Err(format!("{T} upload gilt nur für url = … (GitHub lädt `velt publish` selbst hoch)"));
    }
    Ok(Updates { feed, public_key, auto, upload })
}

fn warn_unknown(obj: &serde_json::Map<String, Value>, known: &[&str], table: &str) {
    for k in obj.keys().filter(|k| !known.contains(&k.as_str())) {
        eprintln!("Hinweis: {table} kennt `{k}` nicht (bekannt: {}) – ignoriert", known.join(", "));
    }
}

/// Feed-URL: `https://…` (oder `file://` zum Testen); `http://` nur mit Hinweis.
pub fn check_feed_url(u: &str) -> Result<(), String> {
    let l = u.to_ascii_lowercase();
    if l.starts_with("http://") {
        eprintln!("Hinweis: Update-Feed mit http:// – die Signatur schützt den Inhalt, besser https://");
    } else if !l.starts_with("https://") && !l.starts_with("file://") {
        return Err(format!("muss mit https:// (oder file:// zum Testen) beginnen: {u}"));
    }
    if u.chars().any(char::is_whitespace) {
        return Err(format!("enthält Leerzeichen: {u:?}"));
    }
    Ok(())
}

/// `owner/repo`, `https://github.com/owner/repo(.git)`, `git@github.com:owner/repo.git` →
/// (`owner`, `repo`). `None` für alles andere (auch andere Hosts).
pub fn github_slug(s: &str) -> Option<(String, String)> {
    let s = s.trim().trim_end_matches('/');
    let rest = if let Some(r) = s.strip_prefix("git@github.com:") {
        r
    } else if let Some(i) = s.find("github.com/") {
        let scheme = &s[..i];
        if !(scheme.is_empty() || scheme.ends_with("://") || scheme.ends_with('@')) {
            return None;
        }
        &s[i + "github.com/".len()..]
    } else if s.contains("://") || s.contains('@') || s.contains(':') {
        return None;
    } else {
        s
    };
    let rest = rest.trim_end_matches(".git");
    let mut parts = rest.split('/');
    let (owner, repo) = (parts.next()?, parts.next()?);
    let ok = |p: &str| {
        !p.is_empty()
            && p.len() <= 100
            && !p.starts_with('.')
            && p.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    };
    (parts.next().is_none() && ok(owner) && ok(repo)).then(|| (owner.to_string(), repo.to_string()))
}

// ====================================================================== Cargo.toml schreiben

/// TOML-Text für einen String-Wert.
pub fn toml_str(v: &str) -> String {
    let mut out = String::with_capacity(v.len() + 2);
    out.push('"');
    for c in v.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if c.is_control() => out.push_str(&format!("\\u{:04X}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Normalisierter Tabellenname einer Kopfzeile (`[ package.metadata."velt" ] # x` →
/// `package.metadata.velt`); `None` für alles, was keine einfache Tabelle ist.
fn header(line: &str) -> Option<String> {
    let t = strip_comment(line).trim();
    if t.starts_with("[[") {
        return Some(String::new()); // Array-Tabelle: beendet jede andere Tabelle
    }
    let inner = t.strip_prefix('[')?.strip_suffix(']')?;
    Some(inner.chars().filter(|c| !c.is_whitespace() && *c != '"' && *c != '\'').collect())
}

/// Kommentar abschneiden (`#` außerhalb von Strings).
fn strip_comment(line: &str) -> &str {
    let mut in_str: Option<char> = None;
    let mut prev = ' ';
    for (i, c) in line.char_indices() {
        match in_str {
            Some(q) if c == q && !(q == '"' && prev == '\\') => in_str = None,
            Some(_) => {}
            None if c == '"' || c == '\'' => in_str = Some(c),
            None if c == '#' => return &line[..i],
            None => {}
        }
        prev = c;
    }
    line
}

/// Setzt Schlüssel in einer Tabelle der Cargo.toml und lässt den Rest (Kommentare, Reihenfolge,
/// Zeilenenden) stehen: vorhandene Zeilen `key = …` werden ersetzt, neue nach der letzten
/// Zeile der Tabelle eingefügt; fehlt die Tabelle, kommt sie ans Ende. `values` sind fertige
/// TOML-Werte (`toml_str(..)`, `true`). Schreibweisen, die sich nicht sicher ändern lassen
/// (`velt = { … }` als Inline-Tabelle, `velt.updates.x = …` als gepunkteter Schlüssel), meldet es.
pub fn set_keys(src: &str, table: &str, values: &[(&str, String)]) -> Result<String, String> {
    let nl = if src.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = src.lines().map(String::from).collect();
    // Gepunktete oder Inline-Schreibweise der Velt-Metadaten: lieber nicht raten.
    let mut current = String::new();
    for l in &lines {
        if let Some(h) = header(l) {
            current = h;
            continue;
        }
        let code = strip_comment(l).trim();
        let Some((key, _)) = code.split_once('=') else { continue };
        let key_path = key.trim().replace([' ', '"', '\''], "");
        let full = if current.is_empty() { key_path.clone() } else { format!("{current}.{key_path}") };
        let velt_table = current == "package.metadata.velt" || current == "package.metadata.velt.updates";
        let odd =
            !velt_table || key_path.contains('.') || (current == "package.metadata.velt" && key_path == "updates");
        let in_velt = full == "package.metadata.velt" || full.starts_with("package.metadata.velt.");
        if in_velt && odd {
            return Err(format!(
                "Cargo.toml schreibt [package.metadata.velt] als gepunkteten Schlüssel oder Inline-Tabelle ({}) – \
                 bitte als eigene Tabelle [{table}] schreiben oder die Werte von Hand eintragen",
                key.trim()
            ));
        }
    }
    let start = lines.iter().position(|l| header(l).as_deref() == Some(table));
    let Some(start) = start else {
        let mut out = src.to_string();
        if !out.is_empty() && !out.ends_with('\n') {
            out.push_str(nl);
        }
        if !out.trim().is_empty() {
            out.push_str(nl);
        }
        out.push_str(&format!("[{table}]{nl}"));
        for (k, v) in values {
            out.push_str(&format!("{k} = {v}{nl}"));
        }
        return Ok(out);
    };
    let end = lines[start + 1..].iter().position(|l| header(l).is_some()).map_or(lines.len(), |i| start + 1 + i);
    // Letzte Zeile mit Inhalt in der Tabelle (danach eingefügt – Leerzeilen vor der nächsten bleiben).
    let mut last = start;
    for (i, l) in lines.iter().enumerate().take(end).skip(start + 1) {
        if !l.trim().is_empty() {
            last = i;
        }
    }
    let mut inserted = 0;
    for (k, v) in values {
        let existing = (start + 1..end + inserted).find(|&i| {
            strip_comment(&lines[i]).split_once('=').is_some_and(|(key, _)| key.trim().trim_matches('"') == *k)
        });
        match existing {
            Some(i) => {
                let comment = &lines[i][strip_comment(&lines[i]).len()..];
                let comment = if comment.is_empty() { String::new() } else { format!(" {}", comment.trim()) };
                lines[i] = format!("{k} = {v}{comment}");
            }
            None => {
                lines.insert(last + 1 + inserted, format!("{k} = {v}"));
                inserted += 1;
            }
        }
    }
    let mut out = lines.join(nl);
    if src.ends_with('\n') {
        out.push_str(nl);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const KEY: &str = "Ho95jP4WO3YN88AO1hAa6ENVYFjtNdbZKJYDPn86svA=";

    #[test]
    fn missing_metadata_changes_nothing() {
        assert_eq!(parse(&Value::Null).unwrap(), AppMeta::default());
        let m = parse(&json!({ "id": "com.example.notes" })).unwrap();
        assert_eq!((m.id.as_deref(), m.updates), (Some("com.example.notes"), None));
    }

    #[test]
    fn github_feed() {
        let m = parse(&json!({
            "id": "io.github.acme.notes", "name": "Notes",
            "updates": { "github": "acme/notes", "public-key": KEY, "auto": true }
        }))
        .unwrap();
        let u = m.updates.unwrap();
        assert_eq!(u.feed.manifest_url(), "https://github.com/acme/notes/releases/latest/download/manifest.json");
        assert!(matches!(&u.feed, Feed::GitHub { owner, repo } if owner == "acme" && repo == "notes"));
        assert!(u.auto);
        assert_eq!(u.public_key.as_deref(), Some(KEY));
        assert_eq!(m.name.as_deref(), Some("Notes"));
    }

    #[test]
    fn url_feed_and_errors() {
        let u = parse(&json!({ "updates": { "url": "https://u.example/notes/manifest.json", "upload": "rsync -a {dir}/ h:/srv" } }))
            .unwrap()
            .updates
            .unwrap();
        assert_eq!(u.feed, Feed::Url("https://u.example/notes/manifest.json".into()));
        assert!(!u.auto && u.public_key.is_none());
        for (bad, why) in [
            (json!({ "updates": { "github": "a/b", "url": "https://x/m.json" } }), "nicht beides"),
            (json!({ "updates": {} }), "Feed fehlt"),
            (json!({ "updates": { "github": "nur-owner" } }), "owner/repo"),
            (json!({ "updates": { "url": "ftp://x/m.json" } }), "https://"),
            (json!({ "updates": { "github": "a/b", "public-key": "kaputt" } }), "public-key"),
            (json!({ "updates": { "github": "a/b", "auto": "ja" } }), "auto"),
            (json!({ "updates": { "github": "a/b", "upload": "scp" } }), "upload"),
            (json!({ "id": "kein id!" }), "erlaubt"),
            (json!({ "id": 5 }), "Text"),
        ] {
            let e = parse(&bad).unwrap_err();
            assert!(e.contains(why), "{bad}: {e}");
        }
    }

    #[test]
    fn github_slugs() {
        let ok = |s: &str| github_slug(s).map(|(o, r)| format!("{o}/{r}"));
        assert_eq!(ok("acme/notes").as_deref(), Some("acme/notes"));
        assert_eq!(ok("https://github.com/acme/notes.git").as_deref(), Some("acme/notes"));
        assert_eq!(ok("https://github.com/acme/notes/").as_deref(), Some("acme/notes"));
        assert_eq!(ok("git@github.com:acme/my.app.git").as_deref(), Some("acme/my.app"));
        assert_eq!(ok("ssh://git@github.com/acme/notes.git").as_deref(), Some("acme/notes"));
        for bad in
            ["acme", "a/b/c", "https://gitlab.com/a/b", "git@gitlab.com:a/b.git", "../x", "a b/c", "evilgithub.com/a/b"]
        {
            assert_eq!(github_slug(bad), None, "{bad}");
        }
    }

    #[test]
    fn set_keys_appends_table_and_replaces_values() {
        let src = "[package]\nname = \"notes\"\n\n[dependencies]\nvelt = \"0.2\"\n";
        let out = set_keys(src, "package.metadata.velt", &[("id", toml_str("com.x.notes"))]).unwrap();
        assert_eq!(out, format!("{src}\n[package.metadata.velt]\nid = \"com.x.notes\"\n"));
        // Vorhandenen Wert ersetzen (Kommentar bleibt), neuen nach der letzten Zeile der Tabelle einfügen.
        let src = "[package.metadata.velt]\nid = \"alt\" # Kennung\n\n[dependencies]\nvelt = \"0.2\"\n";
        let out =
            set_keys(src, "package.metadata.velt", &[("id", toml_str("neu")), ("name", toml_str("Notes"))]).unwrap();
        assert_eq!(
            out,
            "[package.metadata.velt]\nid = \"neu\" # Kennung\nname = \"Notes\"\n\n[dependencies]\nvelt = \"0.2\"\n"
        );
        // Ergebnis ist gültiges TOML im Sinne von Cargo – der Schlüssel steht in der richtigen Tabelle.
        let out = set_keys(&out, "package.metadata.velt.updates", &[("auto", "true".into())]).unwrap();
        assert!(out.ends_with("velt = \"0.2\"\n\n[package.metadata.velt.updates]\nauto = true\n"), "{out}");
        // CRLF bleibt CRLF.
        let out =
            set_keys("[package]\r\nname = \"x\"\r\n", "package.metadata.velt", &[("id", toml_str("a.b"))]).unwrap();
        assert_eq!(out, "[package]\r\nname = \"x\"\r\n\r\n[package.metadata.velt]\r\nid = \"a.b\"\r\n");
    }

    #[test]
    fn set_keys_refuses_dotted_and_inline_forms() {
        for src in [
            "[package.metadata]\nvelt = { id = \"a\" }\n",
            "[package.metadata]\nvelt.id = \"a\"\n",
            "[package.metadata.velt]\nupdates.github = \"a/b\"\n",
        ] {
            let table = "package.metadata.velt.updates";
            assert!(set_keys(src, table, &[("auto", "true".into())]).is_err(), "{src}");
        }
        assert_eq!(toml_str("a\"b\\c"), "\"a\\\"b\\\\c\"");
    }
}
