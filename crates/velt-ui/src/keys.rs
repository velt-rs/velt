//! Anzeige von Tastenkürzeln: Apps schreiben `⌘K`, `⇧⌘P` oder `kbd_group(&["⌘", "K"])`.
//! Unter Windows und Linux zeigt Velt dafür „Strg+K“ bzw. „Strg+Umschalt+P“ (englisch
//! Ctrl, Shift, Alt) – so sieht niemand Mac-Symbole, die es auf seiner Tastatur nicht gibt.
//!
//! Die Umwandlung betrifft nur den **angezeigten** Text. Gesteuert wird sie über, in dieser
//! Reihenfolge: [`set_key_style`], die Umgebungsvariable `VELT_KEYS` (`mac` oder `pc`) und die
//! Plattform. Der Headless-Modus bleibt bei der Mac-Schreibweise, damit Snapshots auf jedem
//! System gleich sind; mit `VELT_KEYS=pc` zeigt er die Windows-Schreibweise.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU8, Ordering};

/// Schreibweise der Tastenkürzel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyStyle {
    /// `⌘ ⇧ ⌥` wie auf dem Mac.
    Mac,
    /// `Strg+Umschalt+Alt` (je nach Sprache Ctrl, Shift, Alt).
    Pc,
}

// 0: nicht gesetzt, 1: Mac, 2: Pc
static STYLE: AtomicU8 = AtomicU8::new(0);

/// Schreibweise festlegen (`None`: wieder `VELT_KEYS` bzw. die Plattform).
pub fn set_key_style(style: Option<KeyStyle>) {
    let new = match style {
        None => 0,
        Some(KeyStyle::Mac) => 1,
        Some(KeyStyle::Pc) => 2,
    };
    if STYLE.swap(new, Ordering::Relaxed) != new {
        crate::ui::request_rebuild();
    }
}

/// Nur für Headless/TestApp: setzt die plattformneutrale Mac-Schreibweise als Vorgabe, ohne
/// einen zuvor explizit gesetzten Stil zu überschreiben.
#[doc(hidden)]
pub fn default_key_style_if_unset(style: KeyStyle) {
    let new = match style {
        KeyStyle::Mac => 1,
        KeyStyle::Pc => 2,
    };
    let _ = STYLE.compare_exchange(0, new, Ordering::Relaxed, Ordering::Relaxed);
}

/// Aktuelle Schreibweise der Tastenkürzel.
pub fn key_style() -> KeyStyle {
    match STYLE.load(Ordering::Relaxed) {
        1 => KeyStyle::Mac,
        2 => KeyStyle::Pc,
        _ => {
            static FROM_ENV: OnceLock<Option<KeyStyle>> = OnceLock::new();
            let env = *FROM_ENV.get_or_init(|| match std::env::var("VELT_KEYS").ok()?.to_lowercase().as_str() {
                "mac" | "macos" => Some(KeyStyle::Mac),
                "pc" | "windows" | "linux" => Some(KeyStyle::Pc),
                _ => None,
            });
            env.unwrap_or(if cfg!(target_os = "macos") { KeyStyle::Mac } else { KeyStyle::Pc })
        }
    }
}

/// Tastenkürzel so, wie es auf diesem System gezeigt werden soll.
pub fn shortcut_text(s: &str) -> String {
    if key_style() == KeyStyle::Mac || !s.contains(['⌘', '⇧', '⌥']) {
        return s.to_string();
    }
    let names = [
        crate::i18n::tr_or("key.ctrl", "Strg"),
        crate::i18n::tr_or("key.alt", "Alt"),
        crate::i18n::tr_or("key.shift", "Umschalt"),
    ];
    to_pc(s, [&names[0], &names[1], &names[2]])
}

/// `names`: Namen für ⌘, ⌥ und ⇧. Die Reihenfolge Strg, Alt, Umschalt entspricht der Konvention.
fn to_pc(s: &str, names: [&str; 3]) -> String {
    let (mut ctrl, mut alt, mut shift) = (false, false, false);
    let mut rest = String::new();
    for c in s.chars() {
        match c {
            '⌘' => ctrl = true,
            '⌥' => alt = true,
            '⇧' => shift = true,
            c => rest.push(c),
        }
    }
    let mut parts: Vec<&str> = Vec::new();
    if ctrl {
        parts.push(names[0]);
    }
    if alt {
        parts.push(names[1]);
    }
    if shift {
        parts.push(names[2]);
    }
    if !rest.is_empty() {
        parts.push(&rest);
    }
    parts.join("+")
}

#[cfg(test)]
mod tests {
    use super::*;

    const DE: [&str; 3] = ["Strg", "Alt", "Umschalt"];

    #[test]
    fn modifier_werden_zu_namen() {
        assert_eq!(to_pc("⌘K", DE), "Strg+K");
        assert_eq!(to_pc("⇧⌘P", DE), "Strg+Umschalt+P");
        assert_eq!(to_pc("⌘⌥⇧I", DE), "Strg+Alt+Umschalt+I");
        assert_eq!(to_pc("⌘'", DE), "Strg+'");
    }

    #[test]
    fn einzelne_kappen_bleiben_einzeln() {
        assert_eq!(to_pc("⌘", DE), "Strg");
        assert_eq!(to_pc("⇧", DE), "Umschalt");
        assert_eq!(to_pc("K", DE), "K");
    }

    #[test]
    fn mac_und_text_ohne_modifier_bleiben_unverändert() {
        set_key_style(Some(KeyStyle::Mac));
        assert_eq!(shortcut_text("⇧⌘P"), "⇧⌘P");
        set_key_style(Some(KeyStyle::Pc));
        assert_eq!(shortcut_text("F12"), "F12");
        assert_eq!(shortcut_text("⌫"), "⌫");
        // Strg oder Ctrl, je nach Sprache des Prozesses.
        assert!(matches!(shortcut_text("⌘N").as_str(), "Strg+N" | "Ctrl+N"));
        // Headless/TestApp setzen Mac nur als Vorgabe, wenn nichts explizit gesetzt wurde.
        set_key_style(None);
        default_key_style_if_unset(KeyStyle::Pc);
        assert_eq!(key_style(), KeyStyle::Pc);
        set_key_style(Some(KeyStyle::Mac));
        default_key_style_if_unset(KeyStyle::Pc);
        assert_eq!(key_style(), KeyStyle::Mac, "expliziter Stil hat Vorrang");
        set_key_style(None);
    }
}
