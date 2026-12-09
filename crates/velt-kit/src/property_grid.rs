//! Eigenschaftsliste für Inspektoren (wie in Figma, VS Code, Visual Studio): Abschnitte zum
//! Auf- und Zuklappen, links die Bezeichnung, rechts ein kompaktes Bedienelement.
//! Zahlen lassen sich ziehen (wie in Design-Tools) oder nach Klick mit ↑/↓ ändern.
//!
//! ```ignore
//! PropertyGrid::new()
//!     .section("Layout")
//!     .number("Breite", width, 0.0, 2000.0, 1.0)
//!     .toggle("Sichtbar", visible)
//!     .choice("Ausrichtung", &["Links", "Mitte", "Rechts"], align)
//!     .section("Info")
//!     .text("ID", "#10432")
//! ```

use std::cell::Cell;
use std::rc::Rc;
use velt_core::{Color, Signal, Spring};

use super::color::color_picker_compact;
use super::glyphs::{Glyph, glyph};
use super::inputs::{decimals_for, step_value};
use super::menu::{MenuEntry, dropdown_menu};
use super::{claim_keys, owns_keys};
use velt_ui::*;
use velt_ui::{Icon, icon};
use velt_ui::{Key, KeyEvent};
use velt_ui::{Theme, theme};
use velt_ui::{use_id, use_state, with_key};

const ROW_H: f32 = 34.0;
const CTRL_H: f32 = 26.0;

struct Section {
    title: Option<String>,
    rows: Vec<(String, Element)>,
}

/// Eigenschaftsliste (Builder, wird per `.child(..)` eingehängt).
pub struct PropertyGrid {
    sections: Vec<Section>,
    collapsed: Signal<Vec<usize>>,
    label_frac: f32,
}

impl PropertyGrid {
    /// Neue, leere Liste (Zustand der aufgeklappten Abschnitte inklusive).
    #[track_caller]
    pub fn new() -> Self {
        PropertyGrid {
            sections: vec![Section { title: None, rows: Vec::new() }],
            collapsed: use_state(Vec::new),
            label_frac: 0.42,
        }
    }
    /// Anteil der Bezeichnungs-Spalte (Standard 0,42).
    pub fn label_width(mut self, frac: f32) -> Self {
        self.label_frac = frac.clamp(0.15, 0.85);
        self
    }
    /// Neuer Abschnitt mit Überschrift (Klick klappt ihn zu).
    pub fn section(mut self, title_text: &str) -> Self {
        self.sections.push(Section { title: Some(title_text.to_string()), rows: Vec::new() });
        self
    }
    /// Zeile mit beliebigem Bedienelement.
    pub fn row(mut self, label: &str, control: impl Into<Element>) -> Self {
        if let Some(s) = self.sections.last_mut() {
            s.rows.push((label.to_string(), control.into()));
        }
        self
    }
    /// Nur-Lese-Wert (auswählbar wirkender, gedämpfter Text).
    pub fn text(self, label: &str, value: impl Into<String>) -> Self {
        let t = theme();
        let v = value.into();
        self.row(label, text(v).font_size(12.5).tabular().color(t.foreground.fade(0.8)).truncate().px(7.0))
    }
    /// Einzeiliger Text, direkt bearbeitbar.
    pub fn string(self, label: &str, value: Signal<String>) -> Self {
        let el = inline_input(value, label);
        self.row(label, el)
    }
    /// Zahl: Ziehen nach links/rechts ändert sie, nach Klick auch ↑/↓ (⇧ = zehnfach).
    #[track_caller]
    pub fn number(self, label: &str, value: Signal<f64>, min: f64, max: f64, step: f64) -> Self {
        let id = use_id();
        let el = scrub_field(value, min, max, step, id, label);
        self.row(label, el)
    }
    /// An/Aus-Schalter.
    pub fn toggle(self, label: &str, value: Signal<bool>) -> Self {
        let el = row().h(CTRL_H).px(6.0).items_center().child(velt_ui::widgets::switch(value).aria_label(label));
        self.row(label, el)
    }
    /// Auswahl aus festen Optionen (Menü mit Tastatur).
    #[track_caller]
    pub fn choice(self, label: &str, options: &[&str], value: Signal<usize>) -> Self {
        let el = choice_field(options, value, label);
        self.row(label, el)
    }
    /// Farbe (Feld mit Farbwähler-Popover).
    #[track_caller]
    pub fn color(self, label: &str, value: Signal<Color>) -> Self {
        let el = color_picker_compact(value);
        self.row(label, el)
    }
}

impl From<PropertyGrid> for Element {
    fn from(g: PropertyGrid) -> Element {
        let t = theme();
        let collapsed = g.collapsed;
        let closed = collapsed.get();
        let frac = g.label_frac;
        let mut out = col().w_full().name("PropertyGrid").role(Role::Grid).font_size(12.5);
        let mut k = 0usize;
        for (si, s) in g.sections.into_iter().enumerate() {
            if s.title.is_none() && s.rows.is_empty() {
                continue;
            }
            let is_closed = closed.contains(&si);
            if let Some(title_text) = s.title {
                let hover = t.accent.fade(0.6);
                out = out.child(
                    row()
                        .w_full()
                        .h(30.0)
                        .px(6.0)
                        .gap(6.0)
                        .items_center()
                        .when(k > 0, |r| r.border_t(HAIRLINE, t.border))
                        .bg(Color::TRANSPARENT)
                        .transition(Spring::SNAPPY)
                        .hover(move |v| v.bg(hover))
                        .cursor(Cursor::Pointer)
                        .on_click(move |_| {
                            collapsed.update(|c| match c.iter().position(|x| *x == si) {
                                Some(p) => {
                                    c.remove(p);
                                }
                                None => c.push(si),
                            })
                        })
                        .role(Role::Button)
                        .aria_expanded(!is_closed)
                        .aria_label(title_text.clone())
                        .child(
                            icon(if is_closed { Icon::ChevronRight } else { Icon::ChevronDown })
                                .icon_size(13.0)
                                .icon_stroke(2.0)
                                .color(t.muted_foreground),
                        )
                        .child(
                            text(title_text)
                                .font_size(11.5)
                                .semibold()
                                .uppercase()
                                .tracking(0.04)
                                .color(t.muted_foreground),
                        ),
                );
                k += 1;
            }
            if is_closed {
                continue;
            }
            for (label, control) in s.rows {
                let hover = t.muted.fade(0.35);
                out = out.child(
                    row()
                        .w_full()
                        .h(ROW_H)
                        .items_center()
                        .border_t(HAIRLINE, t.border.fade(0.6))
                        .transition(Spring::SNAPPY)
                        .hover(move |v| v.bg(hover))
                        .role(Role::Row)
                        .child(
                            row()
                                .w_pct(frac)
                                .h_full()
                                .px(10.0)
                                .items_center()
                                .role(Role::Cell)
                                .child(text(label).font_size(12.5).color(t.muted_foreground).truncate()),
                        )
                        .child(
                            row().grow(1.0).min_w(0.0).h_full().pr(6.0).items_center().role(Role::Cell).child(control),
                        ),
                );
                k += 1;
            }
        }
        out
    }
}

impl Default for PropertyGrid {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

// ------------------------------------------------------------------ Kompakte Felder

fn inline_shell(t: Theme) -> Element {
    let (hover_bg, border) = (t.surface_input(), t.input);
    row()
        .h(CTRL_H)
        .w_full()
        .px(7.0)
        .items_center()
        .squircle(t.radius_sm().max(5.0))
        .bg(Color::TRANSPARENT)
        .border(HAIRLINE, Color::TRANSPARENT)
        .transition(Spring::SNAPPY)
        .hover(move |v| v.bg(hover_bg).border_color(border))
}

fn inline_input(value: Signal<String>, label: &str) -> Element {
    let t = theme();
    let (bg, ring) = (t.surface_input(), t.ring);
    raw_input(value, String::new())
        .h(CTRL_H)
        .w_full()
        .px(7.0)
        .squircle(t.radius_sm().max(5.0))
        .bg(Color::TRANSPARENT)
        .border(HAIRLINE, Color::TRANSPARENT)
        .font_size(12.5)
        .transition(Spring::SNAPPY)
        .hover(move |v| v.bg(bg).border_color(t.input))
        .focused(move |v| v.bg(bg).border_color(ring).ring(2.0, ring.fade(0.3)))
        .aria_label(label)
}

/// Neuer Wert beim Ziehen um `dx` pt ab `start` (ein Schritt je 3 pt, mit Grenzen).
pub(crate) fn scrub_value(start: f64, dx: f32, step: f64, min: f64, max: f64) -> f64 {
    let steps = (dx / 3.0).round() as i64;
    let v = start + steps as f64 * step;
    let d = decimals_for(step) as i32;
    let p = 10f64.powi(d);
    ((v * p).round() / p).clamp(min, max)
}

fn scrub_field(value: Signal<f64>, min: f64, max: f64, step: f64, id: u64, label: &str) -> Element {
    let t = theme();
    let v = value.get();
    let start = Rc::new(Cell::new(v));
    let shown = velt_ui::format_number(v, decimals_for(step));
    let ring = t.ring;
    let has = owns_keys(id);
    inline_shell(t)
        .cursor(Cursor::ResizeHorizontal)
        .gap(6.0)
        .when(has, move |r| r.bg(t.surface_input()).border(HAIRLINE, ring).ring(2.0, ring.fade(0.3)))
        .on_press(move |_| claim_keys(id))
        .on_drag(move |e| {
            if e.phase == DragPhase::Start {
                claim_keys(id);
                start.set(value.get());
            }
            value.set(scrub_value(start.get(), e.total.x, step, min, max));
        })
        .on_key(move |k: &KeyEvent| {
            if !owns_keys(id) {
                return false;
            }
            let n = if k.modifiers.shift { 10 } else { 1 };
            match k.key {
                Key::Up | Key::Right => value.update(|x| *x = step_value(*x, n, step, min, max)),
                Key::Down | Key::Left => value.update(|x| *x = step_value(*x, -n, step, min, max)),
                Key::Home => value.set(min),
                Key::End => value.set(max),
                _ => return false,
            }
            true
        })
        .focusable()
        .focused(move |vis| {
            claim_keys(id);
            vis
        })
        .role(Role::SpinButton)
        .aria_label(label)
        .aria_range(v as f32, min as f32, max as f32)
        .aria_value(shown.clone())
        .child(glyph(Glyph::GripVertical, 11.0, t.muted_foreground.fade(0.6)))
        .child(text(shown).font_size(12.5).tabular().color(t.foreground).nowrap())
}

#[track_caller]
fn choice_field(options: &[&str], value: Signal<usize>, label: &str) -> Element {
    let t = theme();
    let cur = value.get().min(options.len().saturating_sub(1));
    let entries: Vec<MenuEntry> = options
        .iter()
        .enumerate()
        .map(|(i, o)| MenuEntry::item(*o).checked(i == cur).on_select(move || value.set(i)))
        .collect();
    let trigger = inline_shell(t)
        .justify_between()
        .cursor(Cursor::Pointer)
        .role(Role::ComboBox)
        .aria_label(label)
        .aria_value(options.get(cur).copied().unwrap_or(""))
        .child(text(options.get(cur).copied().unwrap_or("")).font_size(12.5).truncate())
        .child(glyph(Glyph::ChevronsUpDown, 12.0, t.muted_foreground));
    with_key(("PropertyChoice", label), || dropdown_menu(trigger, entries)).w_full()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrubbing_steps_and_clamps() {
        assert_eq!(scrub_value(10.0, 0.0, 1.0, 0.0, 100.0), 10.0);
        assert_eq!(scrub_value(10.0, 9.0, 1.0, 0.0, 100.0), 13.0, "ein Schritt je 3 pt");
        assert_eq!(scrub_value(10.0, -60.0, 1.0, 0.0, 100.0), 0.0, "untere Grenze");
        assert_eq!(scrub_value(0.5, 6.0, 0.1, 0.0, 1.0), 0.7, "ohne Rundungsrauschen");
        assert_eq!(scrub_value(99.0, 300.0, 1.0, 0.0, 100.0), 100.0, "obere Grenze");
    }
}
