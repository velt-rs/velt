//! Formulare mit Validierung: Regeln je Feld, Fehlermeldung unter dem Feld, Absenden nur
//! wenn alles stimmt.
//!
//! ```ignore
//! let name = Signal::new(String::new());
//! let mail = Signal::new(String::new());
//! App::new(move |_cx| {
//!     let form = use_form();
//!     let rules_name = [Rule::Required, Rule::MinLen(2)];
//!     let rules_mail = [Rule::Required, Rule::Email];
//!     col().gap(12.0)
//!         .child(form.field("Name", name, "Ada Lovelace", &rules_name))
//!         .child(form.field("E-Mail", mail, "ada@firma.de", &rules_mail))
//!         .child(button_primary("Senden").on_click(move |_| {
//!             if form.submit(&[(name, &rules_name[..]), (mail, &rules_mail[..])]) { /* speichern */ }
//!         }))
//! })
//! ```
//!
//! Fehler erscheinen erst, wenn das Feld bearbeitet wurde oder abgesendet werden sollte – nicht
//! schon beim ersten Anzeigen. Texte sind deutsch und über i18n überschreibbar
//! (`validate.required`, `validate.min_len`, `validate.max_len`, `validate.email`,
//! `validate.number`, `validate.range`).

use velt_core::Signal;

use crate::component::use_state;
use crate::element::{Element, col, text};
use crate::i18n::{fill, format_number, tr_or};
use crate::theme::theme;
use crate::widgets::{field_label, input};

/// Eine Prüfregel für ein Textfeld. Leere Felder prüft nur `Required` – alle anderen Regeln
/// lassen ein leeres (optionales) Feld durch.
#[derive(Clone, Debug)]
pub enum Rule {
    /// Nicht leer (Leerzeichen zählen nicht).
    Required,
    /// Mindestens so viele Zeichen.
    MinLen(usize),
    /// Höchstens so viele Zeichen.
    MaxLen(usize),
    /// Plausible E-Mail-Adresse (`name@domain.tld`).
    Email,
    /// Zahl (Komma oder Punkt als Dezimaltrenner).
    Number,
    /// Zahl im Bereich (inklusive).
    Range(f64, f64),
    /// Eigene Prüfung: `Err(meldung)` bei Fehler.
    Custom(fn(&str) -> Result<(), String>),
}

/// Zahl aus Nutzereingabe: `1.234,5`, `1234.5`, `1 234,5` → 1234.5.
pub fn parse_number(s: &str) -> Option<f64> {
    let t: String = s.trim().chars().filter(|c| !c.is_whitespace() && *c != '\u{202F}' && *c != '’').collect();
    if t.is_empty() {
        return None;
    }
    let t = t.replace('−', "-");
    let normalized = match (t.rfind(','), t.rfind('.')) {
        // Beide vorhanden: das hintere Zeichen ist der Dezimaltrenner.
        (Some(c), Some(d)) if c > d => t.replace('.', "").replace(',', "."),
        (Some(_), Some(_)) => t.replace(',', ""),
        (Some(_), None) => t.replace(',', "."),
        _ => t,
    };
    normalized.parse::<f64>().ok().filter(|v| v.is_finite())
}

fn is_email(s: &str) -> bool {
    let s = s.trim();
    let Some((local, domain)) = s.split_once('@') else { return false };
    !local.is_empty()
        && !domain.contains('@')
        && !s.contains(char::is_whitespace)
        && domain.split('.').count() >= 2
        && domain.split('.').all(|p| !p.is_empty())
        && domain.rsplit('.').next().is_some_and(|tld| tld.len() >= 2)
}

/// Prüft einen Wert; die erste verletzte Regel liefert ihre Meldung.
pub fn validate(value: &str, rules: &[Rule]) -> Result<(), String> {
    let v = value.trim();
    for rule in rules {
        let empty = v.is_empty();
        let err = match rule {
            Rule::Required if empty => Some(tr_or("validate.required", "Bitte ausfüllen.")),
            Rule::Required => None,
            _ if empty => None,
            Rule::MinLen(n) if v.chars().count() < *n => {
                Some(fill(&tr_or("validate.min_len", "Mindestens {n} Zeichen."), &[("n", n.to_string())]))
            }
            Rule::MaxLen(n) if v.chars().count() > *n => {
                Some(fill(&tr_or("validate.max_len", "Höchstens {n} Zeichen."), &[("n", n.to_string())]))
            }
            Rule::Email if !is_email(v) => Some(tr_or("validate.email", "Bitte eine gültige E-Mail-Adresse eingeben.")),
            Rule::Number if parse_number(v).is_none() => Some(tr_or("validate.number", "Bitte eine Zahl eingeben.")),
            Rule::Range(lo, hi) => match parse_number(v) {
                Some(x) if x >= *lo && x <= *hi => None,
                _ => Some(fill(
                    &tr_or("validate.range", "Bitte eine Zahl von {min} bis {max} eingeben."),
                    &[("min", format_number(*lo, decimals_of(*lo))), ("max", format_number(*hi, decimals_of(*hi)))],
                )),
            },
            Rule::Custom(f) => f(v).err(),
            _ => None,
        };
        if let Some(e) = err {
            return Err(e);
        }
    }
    Ok(())
}

fn decimals_of(x: f64) -> usize {
    if x.fract() == 0.0 { 0 } else { 2 }
}

/// Formular-Zustand (`Copy`): merkt sich, ob schon abgesendet wurde. Erzeugen mit [`use_form`]
/// in der View.
#[derive(Clone, Copy)]
pub struct Form {
    submitted: Signal<bool>,
}

/// Formular-Hook – an derselben Stelle der View immer dasselbe Formular.
#[track_caller]
pub fn use_form() -> Form {
    Form { submitted: use_state(|| false) }
}

impl Form {
    /// Eingabefeld mit Label, Prüfung und Fehlermeldung darunter. Der Fehler erscheint, sobald
    /// das Feld geändert wurde oder [`Form::submit`] lief.
    #[track_caller]
    pub fn field(&self, label: &str, value: Signal<String>, placeholder: &str, rules: &[Rule]) -> Element {
        // `#[track_caller]` reicht die Aufrufstelle durch: jedes Feld hat seinen eigenen Zustand.
        let initial = use_state(|| value.get());
        let edited = value.with(|v| *v != initial.get());
        let show = edited || self.submitted.get();
        let error = if show { validate(&value.get(), rules).err() } else { None };
        let required = rules.iter().any(|r| matches!(r, Rule::Required));
        let t = theme();
        let mut field = input(value, placeholder).w_full().aria_label(label);
        if let Some(e) = &error {
            let red = t.destructive;
            field = field
                .hairline(red)
                .hover(move |v| v.border_color(red))
                .focused(move |v| v.border_color(red).ring(2.5, red.fade(0.3)))
                .aria_description(e.clone());
        }
        let mut c = col()
            .w_full()
            .gap(6.0)
            .child(field_label(if required { format!("{label} *") } else { label.to_string() }))
            .child(field);
        if let Some(e) = error {
            c = c.child(text(e).font_size(12.0).color(t.destructive).role(crate::a11y::Role::Alert));
        }
        c
    }

    /// Absenden versuchen: zeigt ab jetzt alle Fehler und liefert `true`, wenn alles gültig ist.
    pub fn submit(&self, fields: &[(Signal<String>, &[Rule])]) -> bool {
        self.submitted.set(true);
        fields.iter().all(|(v, rules)| validate(&v.get(), rules).is_ok())
    }

    /// Nach erfolgreichem Speichern: Fehleranzeige zurücksetzen.
    pub fn reset(&self) {
        self.submitted.set(false);
    }

    pub fn was_submitted(&self) -> bool {
        self.submitted.get()
    }
}

/// Ob alle Felder gültig sind (z. B. für `button_primary(..).disabled(!form_valid(..))`).
pub fn form_valid(fields: &[(Signal<String>, &[Rule])]) -> bool {
    fields.iter().all(|(v, rules)| validate(&v.get(), rules).is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules() {
        crate::i18n::set_locale("de");
        let r = [Rule::Required, Rule::MinLen(2), Rule::MaxLen(5)];
        assert!(validate("", &r).unwrap_err().contains("ausfüllen"));
        assert!(validate("   ", &r).is_err());
        assert!(validate("A", &r).unwrap_err().contains("2"));
        assert!(validate("Ada", &r).is_ok());
        assert!(validate("Ada Lovelace", &r).unwrap_err().contains("5"));
        // Optional: leer ist ok, gefüllt muss passen.
        assert!(validate("", &[Rule::Email]).is_ok());
        for ok in ["a@b.de", "ada.lovelace+test@firma.co.uk"] {
            assert!(validate(ok, &[Rule::Email]).is_ok(), "{ok}");
        }
        for bad in ["ada", "ada@", "@b.de", "a@b", "a@b.c", "a b@c.de", "a@@b.de", "a@b..de"] {
            assert!(validate(bad, &[Rule::Email]).is_err(), "{bad}");
        }
        assert!(validate("12,5", &[Rule::Number, Rule::Range(0.0, 100.0)]).is_ok());
        assert!(validate("1.234,5", &[Rule::Range(0.0, 1000.0)]).is_err());
        assert!(validate("zwölf", &[Rule::Number]).is_err());
        let even: fn(&str) -> Result<(), String> =
            |s| if s.len() % 2 == 0 { Ok(()) } else { Err("gerade Länge".into()) };
        assert_eq!(validate("abc", &[Rule::Custom(even)]).unwrap_err(), "gerade Länge");
        // Englische Oberfläche: die eingebauten Texte kommen aus dem englischen Katalog.
        crate::i18n::set_locale("en-US");
        assert_eq!(validate("", &r).unwrap_err(), "Please fill in this field.");
        assert_eq!(validate("A", &r).unwrap_err(), "At least 2 characters.");
    }

    #[test]
    fn numbers_from_user_input() {
        assert_eq!(parse_number("1.234,5"), Some(1234.5));
        assert_eq!(parse_number("1,234.5"), Some(1234.5));
        assert_eq!(parse_number("1 234,5"), Some(1234.5));
        assert_eq!(parse_number("−3"), Some(-3.0));
        assert_eq!(parse_number("12,"), Some(12.0));
        assert_eq!(parse_number(""), None);
        assert_eq!(parse_number("inf"), None);
    }
}
