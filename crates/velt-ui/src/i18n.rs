//! Übersetzungen (i18n): Kataloge je Sprache, Platzhalter, Plural, Zahlenformat.
//!
//! ```ignore
//! i18n::load_translations("en", include_str!("../locales/en.txt"))?;
//! i18n::load_translations("de", include_str!("../locales/de.txt"))?;
//! // Die Sprache ist beim Start schon die des Systems (z. B. "de-DE"); fest einstellen mit
//! // `App::new(..).locale("en")`, headless mit `--locale en`, zur Laufzeit mit:
//! i18n::set_locale("en");
//!
//! text(t!("welcome", name = user))                   // "Willkommen, {name}!"
//! text(tr_n("files", count))                         // files.one / files.other
//! button_primary(&tr("save")).on_click(…)
//! ```
//!
//! Katalog-Format (eine Zeile je Eintrag, `#` = Kommentar, `\n` = Zeilenumbruch):
//!
//! ```text
//! save = Speichern
//! welcome = Willkommen, {name}!
//! files.one = {n} Datei
//! files.other = {n} Dateien
//! ```
//!
//! Suche: exakte Sprache (`de-AT`) → Sprache ohne Region (`de`) → Rückfallsprache (Standard `en`)
//! → der Schlüssel selbst (fehlende Texte fallen so sofort auf). Ein Sprachwechsel baut die
//! View neu; `memo`-Teilbäume mit Text sollten [`locale_rev`] in ihren Schlüssel nehmen.

use std::cell::{Cell, RefCell};

use velt_core::FxHashMap;

struct Catalogs {
    locale: String,
    fallback: String,
    rev: u64,
    tables: FxHashMap<String, FxHashMap<String, String>>,
}

thread_local! {
    static I18N: RefCell<Catalogs> = RefCell::new(Catalogs {
        locale: "en".into(),
        fallback: "en".into(),
        rev: 0,
        tables: FxHashMap::default(),
    });
}

/// `de_DE.UTF-8` / `de-de` / `de_DE@euro` → `de-DE`.
pub fn normalize_locale(tag: &str) -> String {
    let base = tag.split(['.', '@']).next().unwrap_or("").trim();
    let mut parts = base.split(['_', '-']).filter(|p| !p.is_empty());
    let Some(lang) = parts.next() else { return "en".into() };
    let mut out = lang.to_ascii_lowercase();
    for p in parts {
        out.push('-');
        if p.len() == 2 { out.push_str(&p.to_ascii_uppercase()) } else { out.push_str(p) }
    }
    if out == "c" || out == "posix" { "en".into() } else { out }
}

/// Sprache des Systems (`LC_ALL` → `LC_MESSAGES` → `LANG`, auf macOS sonst die bevorzugte
/// Sprache aus den Systemeinstellungen), z. B. `de-DE`. Rückfall `en`.
pub fn system_locale() -> String {
    for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(v) = std::env::var(var)
            && !v.trim().is_empty()
            && !matches!(v.trim(), "C" | "POSIX" | "C.UTF-8")
        {
            return normalize_locale(&v);
        }
    }
    // Aus dem Finder gestartete Apps haben kein LANG – die Systemeinstellung fragen.
    #[cfg(target_os = "macos")]
    if let Ok(out) = std::process::Command::new("defaults").args(["read", "-g", "AppleLanguages"]).output()
        && let Some(first) = String::from_utf8_lossy(&out.stdout)
            .split(|c: char| !(c.is_alphanumeric() || c == '-' || c == '_'))
            .find(|s| s.len() >= 2)
    {
        return normalize_locale(first);
    }
    "en".into()
}

/// Aktive Sprache setzen (normalisiert) und die View neu bauen.
pub fn set_locale(tag: &str) {
    let tag = normalize_locale(tag);
    let changed = I18N.with(|c| {
        let mut c = c.borrow_mut();
        if c.locale == tag {
            return false;
        }
        c.locale = tag;
        c.rev += 1;
        true
    });
    if changed {
        crate::ui::request_rebuild();
    }
}

pub fn locale() -> String {
    I18N.with(|c| c.borrow().locale.clone())
}

/// Sprache ohne Region, z. B. `de` für `de-AT`.
pub fn language() -> String {
    let l = locale();
    l.split('-').next().unwrap_or("en").to_string()
}

/// Sprache, deren Texte gelten, wenn in der aktiven etwas fehlt (Standard `en`).
pub fn set_fallback_locale(tag: &str) {
    let tag = normalize_locale(tag);
    I18N.with(|c| {
        let mut c = c.borrow_mut();
        c.fallback = tag;
        c.rev += 1;
    });
    crate::ui::request_rebuild();
}

/// Zählt bei jeder Änderung an Sprache oder Katalogen hoch – für `memo`-Schlüssel.
pub fn locale_rev() -> u64 {
    I18N.with(|c| c.borrow().rev)
}

/// Texte hinzufügen (ergänzt/überschreibt vorhandene Schlüssel).
pub fn add_translations(locale: &str, pairs: &[(&str, &str)]) {
    let tag = normalize_locale(locale);
    I18N.with(|c| {
        let mut c = c.borrow_mut();
        let table = c.tables.entry(tag).or_default();
        for (k, v) in pairs {
            table.insert((*k).to_string(), (*v).to_string());
        }
        c.rev += 1;
    });
    crate::ui::request_rebuild();
}

fn parse_catalog(locale: &str, src: &str) -> Result<Vec<(String, String)>, String> {
    let mut pairs = Vec::new();
    for (i, raw) in src.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            return Err(format!("Übersetzung {locale}, Zeile {}: `=` fehlt in „{line}“", i + 1));
        };
        let k = k.trim();
        if k.is_empty() {
            return Err(format!("Übersetzung {locale}, Zeile {}: Schlüssel fehlt", i + 1));
        }
        pairs.push((k.to_string(), v.trim().replace("\\n", "\n")));
    }
    Ok(pairs)
}

/// Katalog im Format `schlüssel = Text` laden. Rückgabe: Anzahl Einträge.
/// Fehler nennen die Zeile (z. B. fehlendes `=`), damit Übersetzer sie finden.
pub fn load_translations(locale: &str, src: &str) -> Result<usize, String> {
    let pairs = parse_catalog(locale, src)?;
    let n = pairs.len();
    let refs: Vec<(&str, &str)> = pairs.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    add_translations(locale, &refs);
    Ok(n)
}

/// Wie [`load_translations`], aber vorhandene Texte bleiben stehen. Für Pakete mit eingebauten
/// Katalogen (z. B. `velt-kit`): die App lädt ihre Kataloge beim Start und übersteuert damit
/// einzelne Schlüssel, auch wenn das Paket seine Texte erst beim ersten Gebrauch nachlädt.
pub fn load_default_translations(locale: &str, src: &str) -> Result<usize, String> {
    let pairs = parse_catalog(locale, src)?;
    let n = pairs.len();
    let tag = normalize_locale(locale);
    I18N.with(|c| {
        let mut c = c.borrow_mut();
        let table = c.tables.entry(tag).or_default();
        for (k, v) in pairs {
            table.entry(k).or_insert(v);
        }
        c.rev += 1;
    });
    crate::ui::request_rebuild();
    Ok(n)
}

/// Sprache der eingebauten Widget-Texte (Validierung, „Schließen“ …).
const BUILTIN_LANG: &str = "de";

/// Englische Texte der eingebauten Widgets. Die deutschen stehen als Standardtext in [`tr_or`];
/// ohne sie zeigte eine englische Oberfläche deutsche Validierungsmeldungen.
const BUILTIN_EN: &str = include_str!("../locales/en.txt");

thread_local! {
    static BUILTIN_LOADED: Cell<bool> = const { Cell::new(false) };
}

/// Eingebaute Texte einmalig in die Tabellen legen. Kataloge der App haben Vorrang: ein Schlüssel,
/// den die App schon selbst übersetzt hat, wird nicht überschrieben.
fn ensure_builtin() {
    BUILTIN_LOADED.with(|loaded| {
        if loaded.replace(true) {
            return;
        }
        if let Ok(pairs) = parse_catalog("en", BUILTIN_EN) {
            I18N.with(|c| {
                let mut c = c.borrow_mut();
                let table = c.tables.entry("en".to_string()).or_default();
                for (k, v) in pairs {
                    table.entry(k).or_insert(v);
                }
            });
        }
    });
}

fn lookup_in(key: &str, with_fallback: bool) -> Option<String> {
    ensure_builtin();
    I18N.with(|c| {
        let c = c.borrow();
        let lang = c.locale.split('-').next().unwrap_or("");
        let fb_lang = c.fallback.split('-').next().unwrap_or("");
        let chain: &[&str] = if with_fallback {
            &[c.locale.as_str(), lang, c.fallback.as_str(), fb_lang]
        } else {
            &[c.locale.as_str(), lang]
        };
        chain.iter().filter(|l| !l.is_empty()).find_map(|l| c.tables.get(*l).and_then(|t| t.get(key)).cloned())
    })
}

fn lookup(key: &str) -> Option<String> {
    lookup_in(key, true)
}

/// Übersetzung oder – wenn es keine gibt – der Schlüssel selbst.
pub fn tr(key: &str) -> String {
    lookup(key).unwrap_or_else(|| key.to_string())
}

/// Übersetzung oder der eingebaute (deutsche) Standardtext eines Widgets. Bei deutscher
/// Oberfläche gewinnt der Standardtext vor der Rückfallsprache.
pub fn tr_or(key: &str, default: &str) -> String {
    if let Some(v) = lookup_in(key, false) {
        return v;
    }
    if language() == BUILTIN_LANG {
        return default.to_string();
    }
    lookup(key).unwrap_or_else(|| default.to_string())
}

/// `{name}`-Platzhalter ersetzen.
pub fn tr_args(key: &str, args: &[(&str, String)]) -> String {
    fill(&tr(key), args)
}

/// Platzhalter `{name}` in einem Text ersetzen (unbekannte bleiben stehen).
pub fn fill(template: &str, args: &[(&str, String)]) -> String {
    let mut out = template.to_string();
    for (name, value) in args {
        out = out.replace(&format!("{{{name}}}"), value);
    }
    out
}

/// Plural: sucht `key.zero` (nur für 0), `key.one` (für 1), sonst `key.other`; `{n}` wird ersetzt
/// (im Zahlenformat der Sprache). Fehlt die Form, gilt `key.other`, dann `key`.
pub fn tr_n(key: &str, n: i64) -> String {
    let form = match n {
        0 => "zero",
        1 | -1 => "one",
        _ => "other",
    };
    let text = lookup(&format!("{key}.{form}"))
        .or_else(|| lookup(&format!("{key}.other")))
        .or_else(|| lookup(key))
        .unwrap_or_else(|| format!("{key}.{form}"));
    fill(&text, &[("n", format_number(n as f64, 0))])
}

/// Zahl im Format der aktiven Sprache: `de` → `1.234,50`, `en` → `1,234.50`,
/// `fr` → `1 234,50`, `de-CH` → `1’234.50`.
pub fn format_number(value: f64, decimals: usize) -> String {
    let loc = locale();
    let lang = loc.split('-').next().unwrap_or("en");
    let (group, dec) = match (lang, loc.as_str()) {
        (_, "de-CH" | "fr-CH" | "it-CH") => ("’", "."),
        ("de" | "nl" | "it" | "es" | "pt" | "da" | "id" | "tr", _) => (".", ","),
        ("fr" | "sv" | "nb" | "fi" | "pl" | "cs" | "ru" | "uk", _) => ("\u{202F}", ","),
        _ => (",", "."),
    };
    let neg = value < 0.0;
    let s = format!("{:.*}", decimals, value.abs());
    let (int, frac) = match s.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (s.as_str(), None),
    };
    let mut grouped = String::new();
    for (i, ch) in int.chars().enumerate() {
        if i > 0 && (int.len() - i) % 3 == 0 {
            grouped.push_str(group);
        }
        grouped.push(ch);
    }
    let mut out = String::new();
    if neg && s.chars().any(|c| c.is_ascii_digit() && c != '0') {
        out.push('−');
    }
    out.push_str(&grouped);
    if let Some(f) = frac {
        out.push_str(dec);
        out.push_str(f);
    }
    out
}

/// `t!("key")` = [`tr`]; `t!("key", name = wert, …)` ersetzt `{name}` mit `wert.to_string()`.
#[macro_export]
macro_rules! t {
    ($key:expr) => {
        $crate::i18n::tr($key)
    };
    ($key:expr, $($name:ident = $value:expr),+ $(,)?) => {
        $crate::i18n::tr_args($key, &[$((stringify!($name), ($value).to_string())),+])
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reset() {
        BUILTIN_LOADED.with(|l| l.set(false));
        I18N.with(|c| {
            let mut c = c.borrow_mut();
            c.tables.clear();
            c.locale = "en".into();
            c.fallback = "en".into();
        });
    }

    #[test]
    fn builtin_english_texts_and_app_overrides() {
        reset();
        set_locale("en-US");
        assert_eq!(tr_or("validate.required", "Bitte ausfüllen."), "Please fill in this field.");
        assert_eq!(tr_or("widget.close", "Schließen"), "Close");
        set_locale("de-DE");
        assert_eq!(tr_or("validate.required", "Bitte ausfüllen."), "Bitte ausfüllen.");
        // Die App überschreibt einen eingebauten Text, auch wenn der Katalog vor dem ersten Aufruf steht.
        reset();
        add_translations("en", &[("widget.close", "Dismiss")]);
        set_locale("en");
        assert_eq!(tr_or("widget.close", "Schließen"), "Dismiss");
    }

    #[test]
    fn lookup_chain_placeholders_and_plural() {
        reset();
        load_translations(
            "de",
            "# Kommentar\nsave = Speichern\nwelcome = Willkommen, {name}!\nfiles.one = {n} Datei\nfiles.other = {n} Dateien\nmulti = A\\nB",
        )
        .unwrap();
        add_translations("en", &[("save", "Save"), ("only_en", "English only"), ("files.other", "{n} files")]);
        add_translations("de-AT", &[("save", "Sichern")]);

        set_locale("de_AT.UTF-8");
        assert_eq!(locale(), "de-AT");
        assert_eq!(tr("save"), "Sichern", "Region zuerst");
        assert_eq!(t!("welcome", name = "Ada"), "Willkommen, Ada!", "dann Sprache ohne Region");
        assert_eq!(tr("only_en"), "English only", "dann Rückfallsprache");
        assert_eq!(tr("missing.key"), "missing.key", "sonst der Schlüssel");
        assert_eq!(tr("multi"), "A\nB");
        assert_eq!(tr_n("files", 1), "1 Datei");
        assert_eq!(tr_n("files", 2500), "2.500 Dateien");
        assert_eq!(tr_n("files", 0), "0 Dateien", "ohne .zero gilt .other");

        set_locale("en-US");
        assert_eq!(tr("save"), "Save");
        assert_eq!(tr_n("files", 3), "3 files");
        assert_eq!(tr_or("nope", "Standard"), "Standard");
        // Eingebaute deutsche Texte schlagen bei deutscher Oberfläche die englische Rückfallsprache.
        add_translations("en", &[("validate.required", "Required.")]);
        set_locale("de");
        assert_eq!(tr_or("validate.required", "Bitte ausfüllen."), "Bitte ausfüllen.");
        set_locale("fr");
        assert_eq!(tr_or("validate.required", "Bitte ausfüllen."), "Required.", "andere Sprachen: Rückfall en");
    }

    #[test]
    fn bad_catalog_lines_are_reported() {
        reset();
        let err = load_translations("de", "ok = gut\nkaputt\n").unwrap_err();
        assert!(err.contains("Zeile 2"), "{err}");
    }

    #[test]
    fn locale_tags_and_numbers() {
        reset();
        assert_eq!(normalize_locale("de_DE.UTF-8"), "de-DE");
        assert_eq!(normalize_locale("pt-br"), "pt-BR");
        assert_eq!(normalize_locale("C"), "en");
        set_locale("de-DE");
        assert_eq!(format_number(1234567.891, 2), "1.234.567,89");
        assert_eq!(format_number(-42.0, 0), "−42");
        assert_eq!(format_number(-0.001, 2), "0,00");
        set_locale("en");
        assert_eq!(format_number(1234.5, 1), "1,234.5");
        set_locale("de-CH");
        assert_eq!(format_number(1234.5, 2), "1’234.50");
        set_locale("fr");
        assert_eq!(format_number(999.0, 0), "999");
        assert_eq!(format_number(1000.0, 0), "1\u{202F}000");
    }
}
