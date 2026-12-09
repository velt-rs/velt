//! Zero-Compile State-Preserving Live Hot-Patching (Pure Rust).
//!
//! Ermöglicht in `velt dev`, Literal-Änderungen (Abstände, Größen, Texte, Tailwind-Klassen,
//! Dialog-Breiten, Button-Labels …) in Millisekunden direkt in das laufende Fenster zu
//! injizieren – ohne `cargo build`, ohne Neustart und bei vollem Erhalt von Dialogen,
//! Texteingaben, Cursor-Position, Scroll-Offsets und Tastaturfokus.
//!
//! Wenn nicht aktiviert (`ACTIVE == false`, z. B. im Release-Bundle), kostet jeder Check
//! exakt einen `AtomicBool::load(Relaxed)` – praktisch 0 ns Overhead.

use std::panic::Location;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{OnceLock, RwLock};

use crate::hash::FxHashMap;

static ACTIVE: AtomicBool = AtomicBool::new(false);
static GEN: AtomicU64 = AtomicU64::new(0);
static LAST_FILE_HASH: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug, PartialEq)]
pub enum PatchValue {
    Float(f32),
    Str(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct PatchEntry {
    pub file: String,
    pub line: u32,
    pub col: u32,
    pub func: String,
    pub arg_idx: u8,
    pub value: PatchValue,
}

#[derive(Clone, Debug, PartialEq)]
pub enum DiffResult {
    Unchanged,
    Patched(Vec<PatchEntry>),
    NeedsRebuild,
}

#[derive(Default)]
struct PatchStore {
    /// Nach Dateiname (`main.rs`, …) indiziert → extrem schneller Lookup pro Call-Site.
    by_name: FxHashMap<String, Vec<PatchEntry>>,
}

static STORE: OnceLock<RwLock<PatchStore>> = OnceLock::new();

fn store() -> &'static RwLock<PatchStore> {
    STORE.get_or_init(|| RwLock::new(PatchStore::default()))
}

#[inline]
fn norm_path(p: &str) -> String {
    p.replace('\\', "/")
}

#[inline]
fn file_basename(p: &str) -> &str {
    p.rsplit('/').next().unwrap_or(p)
}

#[inline]
fn paths_match(caller: &str, entry: &str) -> bool {
    caller == entry || caller.ends_with(entry) || entry.ends_with(caller)
}

/// Aktiviert den Hot-Patch-Store (wird nur im Live-Dev-Modus gerufen).
pub fn enable() {
    ACTIVE.store(true, Ordering::Release);
}

#[inline]
pub fn is_active() -> bool {
    ACTIVE.load(Ordering::Acquire)
}

/// Steigt bei jeder Änderung am Patch-Bestand – triggert `Ui::frame()` & invalidiert `memo()`.
#[inline]
pub fn generation() -> u64 {
    GEN.load(Ordering::Acquire)
}

/// Ersetzt alle aktiven Live-Patches atomar.
pub fn apply_patches(entries: Vec<PatchEntry>) {
    ACTIVE.store(true, Ordering::Release);
    let mut by_name: FxHashMap<String, Vec<PatchEntry>> = FxHashMap::default();
    for mut e in entries {
        e.file = norm_path(&e.file);
        let base = file_basename(&e.file).to_string();
        by_name.entry(base).or_default().push(e);
    }
    if let Ok(mut g) = store().write() {
        g.by_name = by_name;
    }
    GEN.fetch_add(1, Ordering::AcqRel);
}

/// Entfernt alle aktiven Live-Patches (z. B. nach erfolgreichem Full-Rebuild).
pub fn clear_patches() {
    if let Ok(mut g) = store().write() {
        if g.by_name.is_empty() {
            return;
        }
        g.by_name.clear();
    }
    GEN.fetch_add(1, Ordering::AcqRel);
}

fn lookup(loc: &Location<'static>, func: &str, arg_idx: u8) -> Option<PatchValue> {
    if !ACTIVE.load(Ordering::Acquire) {
        return None;
    }
    let caller_norm = norm_path(loc.file());
    let base = file_basename(&caller_norm);
    let guard = store().read().ok()?;
    let list = guard.by_name.get(base)?;
    let line = loc.line();
    let col = loc.column();

    // 1) Exakter Treffer (Datei + Zeile + Spalte + Parameter-Index)
    for e in list {
        if e.line == line && e.col == col && e.arg_idx == arg_idx && paths_match(&caller_norm, &e.file) {
            return Some(e.value.clone());
        }
    }
    // 2) Fallback: Datei + Zeile + Funktionsname + kleinster Spaltenabstand
    // (fängt rustc-Spaltenunterschiede `.methode()` vs `methode()` zuverlässig ab).
    let mut best: Option<(u32, &PatchValue)> = None;
    for e in list {
        if e.line == line && e.arg_idx == arg_idx && e.func == func && paths_match(&caller_norm, &e.file) {
            let dist = e.col.abs_diff(col);
            if best.is_none_or(|(d, _)| dist < d) {
                best = Some((dist, &e.value));
            }
        }
    }
    best.map(|(_, v)| v.clone())
}

#[inline]
pub fn f32_at(loc: &Location<'static>, func: &str, arg_idx: u8, default: f32) -> f32 {
    if !ACTIVE.load(Ordering::Relaxed) {
        return default;
    }
    match lookup(loc, func, arg_idx) {
        Some(PatchValue::Float(v)) => v,
        _ => default,
    }
}

#[inline]
pub fn str_at(loc: &Location<'static>, func: &str, arg_idx: u8) -> Option<String> {
    if !ACTIVE.load(Ordering::Relaxed) {
        return None;
    }
    match lookup(loc, func, arg_idx) {
        Some(PatchValue::Str(s)) => Some(s),
        _ => None,
    }
}

// ------------------------------------------------------------------ Serialisierung (.veltpatch)

fn escape_field(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            c => out.push(c),
        }
    }
    out
}

fn unescape_field(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('\\') => out.push('\\'),
                Some('t') => out.push('\t'),
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some(o) => {
                    out.push('\\');
                    out.push(o);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(ch);
        }
    }
    out
}

pub fn encode_patches(entries: &[PatchEntry]) -> String {
    let mut out = String::new();
    for e in entries {
        let (kind, val) = match &e.value {
            PatchValue::Float(v) => ("F", format!("{v}")),
            PatchValue::Str(s) => ("S", escape_field(s)),
        };
        out.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            escape_field(&norm_path(&e.file)),
            e.line,
            e.col,
            escape_field(&e.func),
            e.arg_idx,
            kind,
            val
        ));
    }
    out
}

pub fn decode_patches(text: &str) -> Vec<PatchEntry> {
    let mut out = Vec::new();
    for raw in text.lines() {
        if raw.trim().is_empty() {
            continue;
        }
        let cols: Vec<&str> = raw.split('\t').collect();
        if cols.len() != 7 {
            continue;
        }
        let Ok(line) = cols[1].parse::<u32>() else { continue };
        let Ok(col) = cols[2].parse::<u32>() else { continue };
        let Ok(arg_idx) = cols[4].parse::<u8>() else { continue };
        let value = match cols[5] {
            "F" => match cols[6].parse::<f32>() {
                Ok(v) => PatchValue::Float(v),
                Err(_) => continue,
            },
            "S" => PatchValue::Str(unescape_field(cols[6])),
            _ => continue,
        };
        out.push(PatchEntry {
            file: unescape_field(cols[0]),
            line,
            col,
            func: unescape_field(cols[3]),
            arg_idx,
            value,
        });
    }
    out
}

/// Lädt eine Patch-Datei (`VELT_HOT_PATCH`) und liefert `true`, falls sich der Inhalt geändert hat.
pub fn load_patch_file(path: &Path) -> bool {
    let Ok(text) = std::fs::read_to_string(path) else {
        return false;
    };
    let h = crate::hash::hash_of(&text);
    if LAST_FILE_HASH.swap(h, Ordering::AcqRel) == h {
        return false;
    }
    apply_patches(decode_patches(&text));
    true
}

// ------------------------------------------------------------------ Rust-Lexer & Struktureller Literal-Diff

#[derive(Clone, Debug, PartialEq, Eq)]
enum TokKind {
    Ident,
    Punct,
    Number,
    Str,
}

#[derive(Clone, Debug)]
struct Tok {
    kind: TokKind,
    line: u32,
    col: u32,
    raw: String,
    decoded: String,
}

fn tokenize(src: &str) -> Option<Vec<Tok>> {
    let chars: Vec<char> = src.chars().collect();
    let len = chars.len();
    let mut i = 0usize;
    let mut line = 1u32;
    let mut col = 1u32;
    let mut out: Vec<Tok> = Vec::new();

    let bump = |i: &mut usize, line: &mut u32, col: &mut u32, ch: char| {
        *i += 1;
        if ch == '\n' {
            *line += 1;
            *col = 1;
        } else {
            *col += 1;
        }
    };

    while i < len {
        let ch = chars[i];
        // Whitespace
        if ch.is_whitespace() {
            bump(&mut i, &mut line, &mut col, ch);
            continue;
        }
        // Zeilenkommentar //
        if ch == '/' && i + 1 < len && chars[i + 1] == '/' {
            while i < len && chars[i] != '\n' {
                let c = chars[i];
                bump(&mut i, &mut line, &mut col, c);
            }
            continue;
        }
        // Blockkommentar /* ... */ (inkl. Verschachtelung)
        if ch == '/' && i + 1 < len && chars[i + 1] == '*' {
            let mut depth = 1usize;
            bump(&mut i, &mut line, &mut col, '/');
            bump(&mut i, &mut line, &mut col, '*');
            while i < len && depth > 0 {
                if chars[i] == '/' && i + 1 < len && chars[i + 1] == '*' {
                    depth += 1;
                    bump(&mut i, &mut line, &mut col, '/');
                    bump(&mut i, &mut line, &mut col, '*');
                } else if chars[i] == '*' && i + 1 < len && chars[i + 1] == '/' {
                    depth -= 1;
                    bump(&mut i, &mut line, &mut col, '*');
                    bump(&mut i, &mut line, &mut col, '/');
                } else {
                    let c = chars[i];
                    bump(&mut i, &mut line, &mut col, c);
                }
            }
            continue;
        }

        let start_line = line;
        let start_col = col;

        // Raw-String: r"..." oder r#"..."#
        if ch == 'r' && is_raw_string_start(&chars, i) {
            let (raw, decoded, consumed) = scan_raw_string(&chars, i)?;
            for _ in 0..consumed {
                let c = chars[i];
                bump(&mut i, &mut line, &mut col, c);
            }
            out.push(Tok { kind: TokKind::Str, line: start_line, col: start_col, raw, decoded });
            continue;
        }

        // Normaler String "..."
        if ch == '"' {
            let (raw, decoded, consumed) = scan_normal_string(&chars, i)?;
            for _ in 0..consumed {
                let c = chars[i];
                bump(&mut i, &mut line, &mut col, c);
            }
            out.push(Tok { kind: TokKind::Str, line: start_line, col: start_col, raw, decoded });
            continue;
        }

        // Zeichen-Literal 'x' (als Punct/Struktur-Token behandeln, verhindert Verwechslung)
        if ch == '\'' && is_char_literal(&chars, i) {
            let mut raw = String::new();
            raw.push('\'');
            bump(&mut i, &mut line, &mut col, '\'');
            if i < len && chars[i] == '\\' {
                let c = chars[i];
                raw.push(c);
                bump(&mut i, &mut line, &mut col, c);
            }
            if i < len {
                let c = chars[i];
                raw.push(c);
                bump(&mut i, &mut line, &mut col, c);
            }
            if i < len && chars[i] == '\'' {
                raw.push('\'');
                bump(&mut i, &mut line, &mut col, '\'');
            }
            out.push(Tok { kind: TokKind::Punct, line: start_line, col: start_col, decoded: raw.clone(), raw });
            continue;
        }

        // Unäres Minus vor Zahl als Teil des Numbers-Tokens (nur direkt nach `(`, `,`, `=`, `:`, `[`)
        if ch == '-'
            && i + 1 < len
            && chars[i + 1].is_ascii_digit()
            && out.last().is_none_or(|prev| {
                prev.kind == TokKind::Punct && matches!(prev.raw.as_str(), "(" | "," | "=" | ":" | "[")
            })
        {
            let mut raw = String::from("-");
            bump(&mut i, &mut line, &mut col, '-');
            scan_number(&chars, &mut i, &mut line, &mut col, &mut raw);
            out.push(Tok { kind: TokKind::Number, line: start_line, col: start_col, decoded: raw.clone(), raw });
            continue;
        }

        // Zahlenliteral
        if ch.is_ascii_digit() {
            let mut raw = String::new();
            scan_number(&chars, &mut i, &mut line, &mut col, &mut raw);
            out.push(Tok { kind: TokKind::Number, line: start_line, col: start_col, decoded: raw.clone(), raw });
            continue;
        }

        // Bezeichner / Schlüsselwort
        if ch.is_alphabetic() || ch == '_' {
            let mut raw = String::new();
            while i < len && (chars[i].is_alphanumeric() || chars[i] == '_') {
                raw.push(chars[i]);
                let c = chars[i];
                bump(&mut i, &mut line, &mut col, c);
            }
            out.push(Tok { kind: TokKind::Ident, line: start_line, col: start_col, decoded: raw.clone(), raw });
            continue;
        }

        // Satzzeichen / Operator
        let raw = ch.to_string();
        bump(&mut i, &mut line, &mut col, ch);
        out.push(Tok { kind: TokKind::Punct, line: start_line, col: start_col, decoded: raw.clone(), raw });
    }
    Some(out)
}

fn scan_number(chars: &[char], i: &mut usize, line: &mut u32, col: &mut u32, raw: &mut String) {
    let len = chars.len();
    while *i < len {
        let c = chars[*i];
        let is_float_dot = c == '.' && *i + 1 < len && chars[*i + 1].is_ascii_digit();
        if c.is_ascii_alphanumeric() || c == '_' || is_float_dot {
            raw.push(c);
            *i += 1;
            *col += 1;
            if c == '\n' {
                *line += 1;
                *col = 1;
            }
        } else {
            break;
        }
    }
}

fn is_raw_string_start(chars: &[char], i: usize) -> bool {
    let mut j = i + 1;
    while j < chars.len() && chars[j] == '#' {
        j += 1;
    }
    j < chars.len() && chars[j] == '"'
}

fn scan_raw_string(chars: &[char], start: usize) -> Option<(String, String, usize)> {
    let mut hashes = 0usize;
    let mut j = start + 1;
    while j < chars.len() && chars[j] == '#' {
        hashes += 1;
        j += 1;
    }
    if j >= chars.len() || chars[j] != '"' {
        return None;
    }
    j += 1;
    let content_start = j;
    while j < chars.len() {
        if chars[j] == '"' {
            let mut k = 0;
            while k < hashes && j + 1 + k < chars.len() && chars[j + 1 + k] == '#' {
                k += 1;
            }
            if k == hashes {
                let decoded: String = chars[content_start..j].iter().collect();
                let end = j + 1 + hashes;
                let raw: String = chars[start..end].iter().collect();
                return Some((raw, decoded, end - start));
            }
        }
        j += 1;
    }
    None
}

fn scan_normal_string(chars: &[char], start: usize) -> Option<(String, String, usize)> {
    let mut j = start + 1;
    let mut decoded = String::new();
    while j < chars.len() {
        let c = chars[j];
        if c == '"' {
            let end = j + 1;
            let raw: String = chars[start..end].iter().collect();
            return Some((raw, decoded, end - start));
        }
        if c == '\\' {
            j += 1;
            if j >= chars.len() {
                return None;
            }
            match chars[j] {
                'n' => decoded.push('\n'),
                'r' => decoded.push('\r'),
                't' => decoded.push('\t'),
                '\\' => decoded.push('\\'),
                '"' => decoded.push('"'),
                '\'' => decoded.push('\''),
                '0' => decoded.push('\0'),
                other => {
                    // Komplexe Escapes wie \u{...} sicherheitshalber konservativ behandeln
                    decoded.push('\\');
                    decoded.push(other);
                }
            }
            j += 1;
        } else {
            decoded.push(c);
            j += 1;
        }
    }
    None
}

fn is_char_literal(chars: &[char], start: usize) -> bool {
    if start + 2 >= chars.len() {
        return false;
    }
    if chars[start + 1] == '\\' {
        start + 3 < chars.len() && chars[start + 3] == '\''
    } else {
        chars[start + 1] != '\'' && chars[start + 2] == '\''
    }
}

fn parse_float_literal(raw: &str) -> Option<f32> {
    let clean = raw.replace('_', "");
    let clean = clean
        .strip_suffix("f32")
        .or_else(|| clean.strip_suffix("f64"))
        .or_else(|| clean.strip_suffix("u32"))
        .or_else(|| clean.strip_suffix("i32"))
        .unwrap_or(&clean);
    clean.parse::<f32>().ok()
}

/// Sucht den unmittelbar umschließenden Funktions-/Methodenaufruf `func(arg0, arg1, …)`
/// in `base_toks` und liefert `(func_name, line, col, arg_idx)`.
fn enclosing_call(base_toks: &[Tok], lit_idx: usize) -> Option<(String, u32, u32, u8)> {
    let mut paren_depth = 0i32;
    let mut bracket_depth = 0i32;
    let mut brace_depth = 0i32;
    let mut arg_idx = 0u8;
    let mut i = lit_idx;

    while i > 0 {
        i -= 1;
        let t = &base_toks[i];
        if t.kind != TokKind::Punct {
            continue;
        }
        match t.raw.as_str() {
            ")" => paren_depth += 1,
            "(" => {
                if paren_depth == 0 && bracket_depth == 0 && brace_depth == 0 {
                    // Prüfe, ob direkt davor ein Methoden-/Funktionsname steht
                    if i == 0 {
                        return None;
                    }
                    let fn_tok = &base_toks[i - 1];
                    if fn_tok.kind == TokKind::Ident {
                        return Some((fn_tok.raw.clone(), fn_tok.line, fn_tok.col, arg_idx));
                    }
                    return None;
                }
                paren_depth -= 1;
            }
            "]" => bracket_depth += 1,
            "[" => {
                if bracket_depth == 0 {
                    return None;
                }
                bracket_depth -= 1;
            }
            "}" => brace_depth += 1,
            "{" => {
                if brace_depth == 0 {
                    return None;
                }
                brace_depth -= 1;
            }
            "," if paren_depth == 0 && bracket_depth == 0 && brace_depth == 0 => {
                arg_idx = arg_idx.saturating_add(1);
            }
            ";" => return None,
            _ => {}
        }
    }
    None
}

/// Alle Aufrufe, deren **Zahl**-Argument die Laufzeit live patchen kann (`hot::f32_at`).
/// Ein geändertes Literal an einer anderen Stelle führt ehrlich zu `NeedsRebuild`,
/// statt einen Patch zu melden, den das Fenster nie übernimmt.
pub const PATCHABLE_F32: &[(&str, u8)] = &[
    ("dialog_with_width", 1),
    ("font_size", 0),
    ("gap", 0),
    ("h", 0),
    ("m", 0),
    ("max_h", 0),
    ("max_w", 0),
    ("mb", 0),
    ("min_h", 0),
    ("min_w", 0),
    ("ml", 0),
    ("mr", 0),
    ("mt", 0),
    ("mx", 0),
    ("my", 0),
    ("opacity", 0),
    ("p", 0),
    ("pb", 0),
    ("pl", 0),
    ("pr", 0),
    ("pt", 0),
    ("px", 0),
    ("py", 0),
    ("radius", 0),
    ("row_gap", 0),
    ("size", 0),
    ("size", 1),
    ("square", 0),
    ("squircle", 0),
    ("w", 0),
];

/// Alle Aufrufe, deren **Text**-Argument live patchbar ist (`hot::str_at`).
pub const PATCHABLE_STR: &[(&str, u8)] = &[
    ("badge", 0),
    ("badge_destructive", 0),
    ("badge_outline", 0),
    ("badge_primary", 0),
    ("badge_secondary", 0),
    ("body", 0),
    ("button", 0),
    ("button_destructive", 0),
    ("button_ghost", 0),
    ("button_outline", 0),
    ("button_primary", 0),
    ("button_secondary", 0),
    ("caption", 0),
    ("card_header", 0),
    ("card_header", 1),
    ("dialog", 1),
    ("dialog", 2),
    ("dialog_with_width", 2),
    ("dialog_with_width", 3),
    ("display", 0),
    ("field_label", 0),
    ("heading", 0),
    ("input", 1),
    ("label", 0),
    ("muted", 0),
    ("search_input", 1),
    ("subheading", 0),
    ("text", 0),
    ("text_input", 1),
    ("textarea", 1),
    ("title", 0),
    ("tw", 0),
];

/// Kann die Laufzeit dieses Literal ohne Neubau übernehmen?
pub fn is_patchable(func: &str, arg_idx: u8, is_str: bool) -> bool {
    let list = if is_str { PATCHABLE_STR } else { PATCHABLE_F32 };
    list.iter().any(|(f, a)| *f == func && *a == arg_idx)
}

/// Vergleicht einen kompilierten Baseline-Quelltext mit der neu gespeicherten Datei.
/// Liefert `Patched`, wenn nur Literal-Argumente bestehender Aufrufe geändert wurden.
pub fn diff_file(rel_path: &str, baseline: &str, edited: &str) -> DiffResult {
    if baseline == edited {
        return DiffResult::Unchanged;
    }
    let Some(base_toks) = tokenize(baseline) else {
        return DiffResult::NeedsRebuild;
    };
    let Some(edit_toks) = tokenize(edited) else {
        return DiffResult::NeedsRebuild;
    };
    if base_toks.len() != edit_toks.len() {
        return DiffResult::NeedsRebuild;
    }

    let file = norm_path(rel_path);
    let mut patches = Vec::new();

    for (idx, (b, e)) in base_toks.iter().zip(edit_toks.iter()).enumerate() {
        if b.kind != e.kind {
            return DiffResult::NeedsRebuild;
        }
        match b.kind {
            TokKind::Ident | TokKind::Punct => {
                if b.raw != e.raw {
                    return DiffResult::NeedsRebuild;
                }
            }
            TokKind::Number => {
                if b.raw == e.raw {
                    continue;
                }
                let Some(val) = parse_float_literal(&e.raw) else {
                    return DiffResult::NeedsRebuild;
                };
                let Some((func, line, col, arg_idx)) = enclosing_call(&base_toks, idx) else {
                    return DiffResult::NeedsRebuild;
                };
                if !is_patchable(&func, arg_idx, false) {
                    return DiffResult::NeedsRebuild;
                }
                patches.push(PatchEntry {
                    file: file.clone(),
                    line,
                    col,
                    func,
                    arg_idx,
                    value: PatchValue::Float(val),
                });
            }
            TokKind::Str => {
                if b.decoded == e.decoded {
                    continue;
                }
                let Some((func, line, col, arg_idx)) = enclosing_call(&base_toks, idx) else {
                    return DiffResult::NeedsRebuild;
                };
                if !is_patchable(&func, arg_idx, true) {
                    return DiffResult::NeedsRebuild;
                }
                patches.push(PatchEntry {
                    file: file.clone(),
                    line,
                    col,
                    func,
                    arg_idx,
                    value: PatchValue::Str(e.decoded.clone()),
                });
            }
        }
    }

    if patches.is_empty() { DiffResult::Unchanged } else { DiffResult::Patched(patches) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diff_detects_spacing_and_copy_without_rebuild() {
        let base = r#"
fn dialog(open: Signal<bool>) -> Element {
    row()
        .gap(8.0)
        .child(button_outline("Abbrechen"))
        .child(button_primary("OK"))
        .tw("px-3 py-2")
}
"#;
        let edited = r#"
// Kommentar hinzugefügt – Zeilen verschieben sich!

fn dialog(open: Signal<bool>) -> Element {
    row()
        .gap(24.0)
        .child(button_outline("Schließen"))
        .child(button_primary("Speichern"))
        .tw("px-5 py-3")
}
"#;
        let DiffResult::Patched(patches) = diff_file("examples/hello/src/main.rs", base, edited) else {
            panic!("erwartete Patched ohne Rebuild");
        };
        assert_eq!(patches.len(), 4);
        assert_eq!(patches[0].func, "gap");
        assert_eq!(patches[0].line, 4); // zeigt weiterhin auf die Baseline-Zeile von rustc!
        assert_eq!(patches[0].value, PatchValue::Float(24.0));
        assert_eq!(patches[1].func, "button_outline");
        assert_eq!(patches[1].value, PatchValue::Str("Schließen".into()));
        assert_eq!(patches[2].func, "button_primary");
        assert_eq!(patches[2].value, PatchValue::Str("Speichern".into()));
        assert_eq!(patches[3].func, "tw");
        assert_eq!(patches[3].value, PatchValue::Str("px-5 py-3".into()));

        // Strukturelle Änderung muss Rebuild auslösen
        let structural = base.replace("row()", "col()");
        assert_eq!(diff_file("examples/hello/src/main.rs", base, &structural), DiffResult::NeedsRebuild);
    }

    #[test]
    fn unknown_call_sites_need_rebuild_instead_of_fake_success() {
        // Eigene Funktion, die nicht live-fähig ist → ehrlich neu bauen.
        let base = "fn v() -> Element { my_widget(\"Hallo\", 3.0) }";
        assert_eq!(diff_file("a.rs", base, &base.replace("Hallo", "Tschüss")), DiffResult::NeedsRebuild);
        assert_eq!(diff_file("a.rs", base, &base.replace("3.0", "4.0")), DiffResult::NeedsRebuild);
        // Platzhalter eines Eingabefelds ist live patchbar.
        let base = "fn v() -> Element { input(name, \"z. B. Ada\") }";
        let DiffResult::Patched(p) = diff_file("a.rs", base, &base.replace("z. B. Ada", "Vor- und Nachname")) else {
            panic!("Platzhalter muss live patchbar sein");
        };
        assert_eq!((p[0].func.as_str(), p[0].arg_idx), ("input", 1));
    }

    #[test]
    fn encode_decode_roundtrip() {
        let entries = vec![
            PatchEntry {
                file: "src/main.rs".into(),
                line: 12,
                col: 9,
                func: "gap".into(),
                arg_idx: 0,
                value: PatchValue::Float(18.5),
            },
            PatchEntry {
                file: "src/main.rs".into(),
                line: 15,
                col: 14,
                func: "text".into(),
                arg_idx: 0,
                value: PatchValue::Str("Zeile 1\tA\nZeile 2".into()),
            },
        ];
        let enc = encode_patches(&entries);
        let dec = decode_patches(&enc);
        assert_eq!(entries, dec);
    }
}
