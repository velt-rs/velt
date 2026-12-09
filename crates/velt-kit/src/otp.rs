//! Einmal-Code-Eingabe (shadcn Input OTP): einzelne Felder je Zeichen, optional in Gruppen
//! mit Trennstrich („123–456“). Darunter liegt ein echtes, unsichtbares Textfeld – Tippen,
//! ⌫, Einfügen (auch „123-456“ aus der Zwischenablage), Tab und Screenreader verhalten sich
//! wie bei jedem Eingabefeld.
//!
//! ```ignore
//! let code = use_state(String::new);
//! input_otp(code, 6).groups(&[3, 3]).on_complete(|c| println!("Code {c}"))
//! ```

use std::cell::Cell;
use std::rc::Rc;
use velt_core::{Color, Corners, Signal, Spring};

use super::TextAction;
use velt_ui::use_state;
use velt_ui::*;
use velt_ui::{Icon, icon};
use velt_ui::{Theme, theme};

// ------------------------------------------------------------------ Fokus-Sonde

/// Macht den Tastaturfokus eines Kind-Elements (z. B. eines Textfelds) im Build sichtbar:
/// `watch` markiert das Element, `probe` (danach gezeichnet) meldet Wechsel per Rebuild.
#[derive(Clone)]
pub(crate) struct FocusProbe {
    state: Signal<bool>,
    seen: Rc<Cell<bool>>,
}

impl FocusProbe {
    #[track_caller]
    pub(crate) fn new() -> Self {
        FocusProbe { state: use_state(|| false), seen: Rc::new(Cell::new(false)) }
    }
    /// Hatte das beobachtete Element beim letzten Zeichnen den Fokus?
    pub(crate) fn focused(&self) -> bool {
        self.state.get()
    }
    /// Element beobachten (setzt beim Zeichnen mit Fokus eine Marke).
    pub(crate) fn watch(&self, e: Element) -> Element {
        let seen = self.seen.clone();
        e.focused(move |v| {
            seen.set(true);
            v
        })
    }
    /// Unsichtbare Sonde – muss NACH dem beobachteten Element im Baum stehen.
    pub(crate) fn probe(&self) -> Element {
        let (seen, state) = (self.seen.clone(), self.state);
        canvas(move |_| {
            let now = seen.replace(false);
            state.set_if_changed(now);
        })
        .absolute()
        .inset(0.0)
        .aria_hidden()
    }
}

// ------------------------------------------------------------------ OTP

const SLOT: f32 = 38.0;
const SEP_W: f32 = 28.0;

/// Erlaubte Zeichen übernehmen und auf `len` kürzen.
pub(crate) fn sanitize(s: &str, len: usize, alnum: bool) -> String {
    s.chars().filter(|c| if alnum { c.is_ascii_alphanumeric() } else { c.is_ascii_digit() }).take(len).collect()
}

/// Gruppengrößen; passen sie nicht zur Länge, gibt es eine einzige Gruppe.
pub(crate) fn group_sizes(len: usize, groups: &[usize]) -> Vec<usize> {
    if !groups.is_empty() && groups.iter().all(|g| *g > 0) && groups.iter().sum::<usize>() == len {
        groups.to_vec()
    } else {
        vec![len]
    }
}

/// Einmal-Code-Feld (Builder, wird per `.child(..)` eingehängt).
pub struct InputOtp {
    value: Signal<String>,
    len: usize,
    groups: Vec<usize>,
    alnum: bool,
    invalid: bool,
    label: Option<String>,
    on_complete: Option<TextAction>,
    focus: FocusProbe,
}

/// Code-Eingabe mit `length` Feldern (Ziffern; `.alphanumeric()` erlaubt auch Buchstaben).
#[track_caller]
pub fn input_otp(value: Signal<String>, length: usize) -> InputOtp {
    InputOtp {
        value,
        len: length.clamp(1, 12),
        groups: Vec::new(),
        alnum: false,
        invalid: false,
        label: None,
        on_complete: None,
        focus: FocusProbe::new(),
    }
}

impl InputOtp {
    /// Felder gruppieren, z. B. `&[3, 3]` → „123 – 456“ (Summe = Länge).
    pub fn groups(mut self, sizes: &[usize]) -> Self {
        self.groups = sizes.to_vec();
        self
    }
    /// Buchstaben und Ziffern erlauben (Standard: nur Ziffern).
    pub fn alphanumeric(mut self) -> Self {
        self.alnum = true;
        self
    }
    /// Als fehlerhaft markieren (roter Rahmen, z. B. nach falschem Code).
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }
    /// Name für Screenreader (Standard: „Einmal-Code“).
    pub fn label(mut self, label: &str) -> Self {
        self.label = Some(label.to_string());
        self
    }
    /// Wird aufgerufen, sobald alle Felder gefüllt sind.
    #[track_caller]
    pub fn on_complete<R>(mut self, f: impl Fn(&str) -> R + 'static) -> Self {
        velt_ui::check_handler_return::<R>();
        self.on_complete = Some(Rc::new(move |s: &str| {
            f(s);
        }));
        self
    }
}

fn slot(ch: Option<char>, first: bool, last: bool, active: bool, caret: bool, invalid: bool, t: Theme) -> Element {
    let r = t.radius_md().max(6.0);
    let border = if invalid { t.destructive } else { t.input };
    // Felder einer Gruppe stoßen aneinander: links nur beim ersten ein Rahmen.
    let edges = sides::TOP | sides::RIGHT | sides::BOTTOM | if first { sides::LEFT } else { 0 };
    let (l, rr) = (if first { r } else { 0.0 }, if last { r } else { 0.0 });
    let mut s = stack()
        .size(SLOT, SLOT)
        .center()
        .bg(if t.dark { t.surface_input() } else { Color::TRANSPARENT })
        .border_sides(HAIRLINE, border, edges)
        .radii(Corners::new(l, rr, rr, l))
        .shadows(t.shadow_2xs())
        .transition(Spring::SNAPPY);
    if active {
        let (b, ring) = if invalid { (t.destructive, t.destructive.fade(0.25)) } else { (t.ring, t.ring.fade(0.45)) };
        s = s.border(HAIRLINE, b).ring(2.5, ring);
    }
    match ch {
        Some(c) => s.child(text(c.to_string()).font_size(15.0).medium().tabular()),
        None if caret => s.child(div().w(1.5).h(17.0).rounded_full().bg(t.foreground).pulse()),
        None => s,
    }
}

impl From<InputOtp> for Element {
    fn from(o: InputOtp) -> Element {
        let t = theme();
        let n = o.len;
        let raw = o.value.get();
        let clean = sanitize(&raw, n, o.alnum);
        if clean != raw {
            // Fremdzeichen (Buchstaben, Bindestrich, zu lang) gleich wieder entfernen.
            o.value.set(clean.clone());
        }
        let chars: Vec<char> = clean.chars().collect();
        let focused = o.focus.focused();
        let active = chars.len().min(n - 1);
        let sizes = group_sizes(n, &o.groups);
        let total = n as f32 * SLOT + (sizes.len() - 1) as f32 * SEP_W;

        let mut slots_row = row().items_center();
        let mut i = 0;
        for (gi, g) in sizes.iter().enumerate() {
            if gi > 0 {
                slots_row = slots_row.child(
                    stack()
                        .w(SEP_W)
                        .h(SLOT)
                        .center()
                        .child(icon(Icon::Minus).icon_size(14.0).color(t.muted_foreground)),
                );
            }
            for j in 0..*g {
                let is_active = focused && i == active;
                let caret = is_active && chars.len() < n;
                slots_row =
                    slots_row.child(slot(chars.get(i).copied(), j == 0, j + 1 == *g, is_active, caret, o.invalid, t));
                i += 1;
            }
        }

        let (value, alnum, done) = (o.value, o.alnum, o.on_complete.clone());
        // Unsichtbares Textfeld über die ganze Fläche: Klick, Tippen, Einfügen, Tab. Text,
        // Cursor und Markierung liegen weit links außerhalb und werden weggeschnitten (nicht per
        // Deckkraft – sonst verschwände die Klickfläche, solange Eltern ein- oder ausblenden);
        // jeder Klick landet so hinter dem letzten Zeichen.
        let field = raw_input(value, String::new())
            .full()
            .pl(-4000.0)
            .font_size(1.0)
            .color(Color::TRANSPARENT)
            .on_change(move |s| {
                let c = sanitize(s, n, alnum);
                if c.chars().count() == n
                    && let Some(f) = &done
                {
                    f(&c);
                }
            })
            .aria_label(o.label.clone().unwrap_or_else(|| crate::tr("kit.otp")))
            .aria_description(crate::tr_n("kit.otp_hint", n as i64));
        stack()
            .w(total)
            .h(SLOT)
            .name("InputOtp")
            .child(stack().full().clip().child(o.focus.watch(field)))
            .child(slots_row)
            .child(o.focus.probe())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizing_keeps_allowed_characters() {
        assert_eq!(sanitize("12-34 56", 6, false), "123456");
        assert_eq!(sanitize("1234567", 6, false), "123456", "zu lang");
        assert_eq!(sanitize("a1b2", 6, false), "12");
        assert_eq!(sanitize("a1-B2", 6, true), "a1B2");
        assert_eq!(sanitize("äö12", 6, true), "12", "nur ASCII");
    }

    #[test]
    fn groups_must_add_up() {
        assert_eq!(group_sizes(6, &[3, 3]), vec![3, 3]);
        assert_eq!(group_sizes(6, &[2, 2, 2]), vec![2, 2, 2]);
        assert_eq!(group_sizes(6, &[4, 4]), vec![6], "passt nicht");
        assert_eq!(group_sizes(4, &[]), vec![4]);
        assert_eq!(group_sizes(4, &[4, 0]), vec![4], "leere Gruppe");
    }
}
