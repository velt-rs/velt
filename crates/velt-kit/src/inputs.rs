//! Eingabe-Bausteine: Radio-Gruppen, Toggle-Gruppen, Zahlenfeld (Stepper) und Sterne-Bewertung.
//! Nach einem Klick hinein reagieren sie auch auf Pfeiltasten.

use std::rc::Rc;

use velt_core::{Color, Signal, Spring};

use super::glyphs::star;
use super::{claim_keys, focus_ring, owns_keys, solid_mix};
use velt_ui::*;
use velt_ui::{Icon, icon};
use velt_ui::{Key, KeyEvent};
use velt_ui::{Theme, theme};
use velt_ui::{use_id, use_state};

/// Einfach-Auswahl mit `.on_change`: übernimmt einen Index und meldet die Beschriftung.
#[derive(Clone)]
struct Choice {
    sel: Signal<usize>,
    labels: Rc<[String]>,
    changed: ChangeSlot,
}

impl Choice {
    fn new(sel: Signal<usize>, labels: impl IntoIterator<Item = String>) -> Choice {
        Choice { sel, labels: labels.into_iter().collect(), changed: ChangeSlot::new() }
    }

    fn pick(&self, i: usize) {
        if self.sel.get() != i {
            self.sel.set(i);
            self.changed.emit(self.labels.get(i).map_or("", |s| s.as_str()));
        }
    }

    /// Pfeiltasten (←/↑ zurück, →/↓ vor, mit Umlauf), Pos1/Ende.
    fn key(&self, k: &KeyEvent) -> bool {
        let n = self.labels.len();
        if n == 0 {
            return false;
        }
        let cur = self.sel.get().min(n - 1);
        let next = match k.key {
            Key::Left | Key::Up => (cur + n - 1) % n,
            Key::Right | Key::Down => (cur + 1) % n,
            Key::Home => 0,
            Key::End => n - 1,
            _ => return false,
        };
        self.pick(next);
        true
    }
}

// ------------------------------------------------------------------ Radio

fn radio_dot(on: bool, t: Theme) -> Element {
    stack()
        .square(16.0)
        .rounded_full()
        .bg(t.surface_input())
        .border(if on { 1.5 } else { HAIRLINE }, if on { t.primary } else { t.input })
        .shadows(t.shadow_2xs())
        .transition(Spring::SNAPPY)
        .center()
        .child(
            div()
                .square(8.0)
                .rounded_full()
                .bg(t.primary)
                .scale(if on { 1.0 } else { 0.2 })
                .opacity(if on { 1.0 } else { 0.0 })
                .transition(Spring::BOUNCY),
        )
}

/// shadcn RadioGroup (senkrecht). `.direction(Direction::Row)` stellt sie waagerecht.
/// `.on_change(|label| ..)` bekommt die Beschriftung der gewählten Option.
#[track_caller]
pub fn radio_group(options: &[&str], selected: Signal<usize>) -> Element {
    let owner = use_id();
    let t = theme();
    let cur = selected.get();
    let choice = Choice::new(selected, options.iter().map(|o| o.to_string()));
    let keys = choice.clone();
    col()
        .gap(11.0)
        .name("RadioGroup")
        .change_slot(&choice.changed)
        .on_key(move |k| owns_keys(owner) && keys.key(k))
        .children(options.iter().enumerate().map(|(i, o)| {
            let on = i == cur;
            let c = choice.clone();
            let item = row()
                .gap(9.0)
                .items_center()
                .squircle(4.0)
                .cursor(Cursor::Pointer)
                .on_click(move |_| {
                    claim_keys(owner);
                    c.pick(i);
                })
                .child(radio_dot(on, t))
                .child(text(*o).font_size(13.0).color(t.foreground).nowrap());
            focus_ring(item, t)
        }))
}

/// Radio-Karten (Titel + Beschreibung je Option, ausgewählte Karte mit Primär-Rahmen).
/// `.on_change(|title| ..)` bekommt den Titel der gewählten Karte.
#[track_caller]
pub fn radio_cards(options: &[(&str, &str)], selected: Signal<usize>) -> Element {
    let owner = use_id();
    let t = theme();
    let cur = selected.get();
    let choice = Choice::new(selected, options.iter().map(|(title, _)| title.to_string()));
    let keys = choice.clone();
    col()
        .gap(8.0)
        .w_full()
        .name("RadioCards")
        .change_slot(&choice.changed)
        .on_key(move |k| owns_keys(owner) && keys.key(k))
        .children(options.iter().enumerate().map(|(i, (title_text, desc))| {
            let on = i == cur;
            let hover = t.accent.fade(0.5);
            let c = choice.clone();
            let card = row()
                .w_full()
                .p(12.0)
                .gap(12.0)
                .items_start()
                .squircle(t.radius_lg())
                .bg(if on { t.primary.fade(0.05) } else { Color::TRANSPARENT })
                .border(if on { 1.5 } else { HAIRLINE }, if on { t.primary } else { t.border })
                .transition(Spring::SNAPPY)
                .hover(move |v| if on { v } else { v.bg(hover) })
                .cursor(Cursor::Pointer)
                .on_click(move |_| {
                    claim_keys(owner);
                    c.pick(i);
                })
                .child(
                    col()
                        .grow(1.0)
                        .gap(2.0)
                        .child(text(*title_text).font_size(13.0).medium().color(t.foreground))
                        .child(text(*desc).font_size(12.0).line_height(1.4).color(t.muted_foreground)),
                )
                .child(div().pt(1.0).child(radio_dot(on, t)));
            focus_ring(card, t)
        }))
}

// ------------------------------------------------------------------ Toggle-Gruppe

fn toggle_shell(t: Theme) -> Element {
    row()
        .h(34.0)
        .p(3.0)
        .gap(2.0)
        .items_center()
        .squircle(t.radius_md().max(7.0))
        .bg(t.surface_control())
        .hairline(t.input)
        .shadows(t.shadow_2xs())
}

fn toggle_item(on: bool, child: Element, t: Theme) -> Element {
    let hover = t.accent.fade(0.6);
    let hover_fg = t.foreground;
    let item = row()
        .h_full()
        .px(10.0)
        .gap(6.0)
        .center()
        .squircle(t.radius_sm().max(5.0))
        .bg(if on { t.accent } else { Color::TRANSPARENT })
        .color(if on { t.accent_foreground } else { t.muted_foreground })
        .transition(Spring::SNAPPY)
        .hover(move |v| if on { v } else { v.bg(hover).color(hover_fg) })
        .active(|v| v.scale(0.96))
        .cursor(Cursor::Pointer)
        .child(child);
    focus_ring(item, t)
}

/// Toggle-Gruppe mit Einfach-Auswahl (z. B. Ausrichtung, Ansicht). `.on_change(|label| ..)`
/// bekommt die Beschriftung der gewählten Option.
#[track_caller]
pub fn toggle_group(options: &[&str], selected: Signal<usize>) -> Element {
    let owner = use_id();
    let t = theme();
    let cur = selected.get();
    let choice = Choice::new(selected, options.iter().map(|o| o.to_string()));
    let keys = choice.clone();
    toggle_shell(t)
        .name("ToggleGroup")
        .change_slot(&choice.changed)
        .on_key(move |k| owns_keys(owner) && keys.key(k))
        .children(options.iter().enumerate().map(|(i, o)| {
            let c = choice.clone();
            toggle_item(i == cur, text(*o).font_size(12.5).medium().nowrap(), t).on_click(move |_| {
                claim_keys(owner);
                c.pick(i);
            })
        }))
}

/// Zugänglicher Name eines eingebauten Icons für reine Icon-Schaltflächen (lokalisiert).
fn icon_name(ic: &Icon) -> String {
    let key = match ic {
        Icon::Check => "kit.icon.check",
        Icon::X => "kit.icon.close",
        Icon::Plus => "kit.icon.plus",
        Icon::Minus => "kit.icon.minus",
        Icon::Search => "kit.icon.search",
        Icon::ChevronRight => "kit.icon.chevron_right",
        Icon::ChevronDown => "kit.icon.chevron_down",
        Icon::ChevronUp => "kit.icon.chevron_up",
        Icon::ChevronLeft => "kit.icon.chevron_left",
        Icon::ArrowRight => "kit.icon.arrow_right",
        Icon::ArrowUpRight => "kit.icon.arrow_up_right",
        Icon::Sun => "kit.icon.sun",
        Icon::Moon => "kit.icon.moon",
        Icon::Settings => "kit.icon.settings",
        Icon::Command => "kit.icon.command",
        Icon::Layers => "kit.icon.layers",
        Icon::Sparkles => "kit.icon.sparkles",
        Icon::List => "kit.icon.list",
        Icon::Type => "kit.icon.type",
        Icon::Sliders => "kit.icon.sliders",
        Icon::Bell => "kit.icon.bell",
        Icon::Info => "kit.icon.info",
        Icon::AlertTriangle => "kit.icon.alert",
        Icon::CheckCircle => "kit.icon.check_circle",
        Icon::Terminal => "kit.icon.terminal",
        Icon::LayoutDashboard => "kit.icon.dashboard",
        Icon::Palette => "kit.icon.palette",
        Icon::Zap => "kit.icon.zap",
        Icon::Copy => "kit.icon.copy",
        Icon::ExternalLink => "kit.icon.external_link",
        Icon::MoreHorizontal => "kit.icon.more",
        Icon::Loader => "kit.icon.loading",
        Icon::Svg(s) => return s.name().to_string(),
    };
    crate::tr(key)
}

/// Toggle-Gruppe nur mit Icons (Einfach-Auswahl), z. B. Listen-/Kachelansicht.
/// `.on_change(|index| ..)` bekommt den Index der gewählten Option als Text (`"0"`, `"1"` …).
#[track_caller]
pub fn toggle_group_icons(icons: &[Icon], selected: Signal<usize>) -> Element {
    let owner = use_id();
    let t = theme();
    let cur = selected.get();
    let choice = Choice::new(selected, (0..icons.len()).map(|i| i.to_string()));
    let keys = choice.clone();
    toggle_shell(t)
        .name("ToggleGroup")
        .change_slot(&choice.changed)
        .on_key(move |k| owns_keys(owner) && keys.key(k))
        .children(icons.iter().enumerate().map(|(i, ic)| {
            let c = choice.clone();
            toggle_item(i == cur, icon(*ic).icon_size(15.0), t).px(7.0).aria_label(icon_name(ic)).on_click(move |_| {
                claim_keys(owner);
                c.pick(i);
            })
        }))
}

/// Mehrfach-Auswahl umschalten (Index rein/raus, sortiert).
pub(crate) fn toggle_in(set: &mut Vec<usize>, i: usize) {
    match set.binary_search(&i) {
        Ok(pos) => {
            set.remove(pos);
        }
        Err(pos) => set.insert(pos, i),
    }
}

/// Toggle-Gruppe mit Mehrfach-Auswahl (z. B. Fett / Kursiv / Unterstrichen).
pub fn toggle_group_multi(options: &[&str], selected: Signal<Vec<usize>>) -> Element {
    let t = theme();
    let cur = selected.get();
    toggle_shell(t).name("ToggleGroup").children(options.iter().enumerate().map(|(i, o)| {
        toggle_item(cur.contains(&i), text(*o).font_size(12.5).medium().nowrap(), t)
            .on_click(move |_| selected.update(|s| toggle_in(s, i)))
    }))
}

// ------------------------------------------------------------------ Zahlenfeld / Stepper

/// Nachkommastellen passend zur Schrittweite (0.25 → 2, 0.5 → 1, 5 → 0).
pub(crate) fn decimals_for(step: f64) -> usize {
    let mut x = step.abs();
    for d in 0..6 {
        if (x - x.round()).abs() < 1e-9 {
            return d;
        }
        x *= 10.0;
    }
    6
}

/// Einen Schritt weiter (dir ±n), am Raster ausgerichtet und auf [min, max] begrenzt.
pub(crate) fn step_value(v: f64, dir: i32, step: f64, min: f64, max: f64) -> f64 {
    let step = if step > 0.0 { step } else { 1.0 };
    let n = ((v - min) / step).round() + dir as f64;
    let raw = (min + n * step).clamp(min, max);
    let p = 10f64.powi(decimals_for(step) as i32);
    (raw * p).round() / p
}

/// Zahl im deutschen Format mit passender Nachkommastellenzahl.
pub(crate) fn format_number(v: f64, step: f64) -> String {
    let d = decimals_for(step);
    // −0 vermeiden.
    let v = if v == 0.0 { 0.0 } else { v };
    format!("{v:.d$}").replace('.', ",")
}

fn stepper_button(ic: Icon, enabled: bool, t: Theme) -> Element {
    let (hover, fg) = (t.accent, t.accent_foreground);
    let b = stack()
        .w(32.0)
        .h_full()
        .center()
        .color(t.muted_foreground)
        .bg(Color::TRANSPARENT)
        .transition(Spring::SNAPPY)
        .hover(move |v| v.bg(hover).color(fg))
        .active(|v| v.scale(0.92))
        .disabled(!enabled)
        .child(icon(ic).icon_size(14.0).icon_stroke(2.0));
    focus_ring(b, t)
}

/// Zahlenfeld mit −/+ (min/max/Schrittweite). Nach Klick: ↑/↓ ein Schritt, Bild↑/↓ zehn, Pos1/Ende Grenzen.
#[track_caller]
pub fn number_input(value: Signal<f64>, min: f64, max: f64, step: f64) -> Element {
    let owner = use_id();
    let t = theme();
    let v = value.get();
    let can_dec = v > min + 1e-9;
    let can_inc = v < max - 1e-9;
    let bump = move |dir: i32| value.update(|x| *x = step_value(*x, dir, step, min, max));
    let chars = format_number(max, step).chars().count().max(format_number(min, step).chars().count()) as f32;
    row()
        .h(34.0)
        .items_center()
        .squircle(t.radius_md().max(6.0))
        .bg(t.surface_input())
        .hairline(t.input)
        .shadows(t.shadow_2xs())
        .clip()
        .name("NumberInput")
        .on_key(move |k| {
            if !owns_keys(owner) {
                return false;
            }
            match k.key {
                Key::Up | Key::Right => bump(1),
                Key::Down | Key::Left => bump(-1),
                Key::PageUp => bump(10),
                Key::PageDown => bump(-10),
                Key::Home => value.set(min),
                Key::End => value.set(max),
                _ => return false,
            }
            true
        })
        .child(stepper_button(Icon::Minus, can_dec, t).tooltip(crate::tr("kit.less")).on_click(move |_| {
            claim_keys(owner);
            bump(-1);
        }))
        .child(div().w(0.5).h_full().bg(t.input))
        .child(
            stack()
                .w((chars * 8.0 + 28.0).max(56.0))
                .h_full()
                .center()
                .cursor(Cursor::Default)
                .on_press(move |_| claim_keys(owner))
                .child(text(format_number(v, step)).font_size(13.0).medium().tabular().color(t.foreground).nowrap()),
        )
        .child(div().w(0.5).h_full().bg(t.input))
        .child(stepper_button(Icon::Plus, can_inc, t).tooltip(crate::tr("kit.more")).on_click(move |_| {
            claim_keys(owner);
            bump(1);
        }))
}

/// Alias für [`number_input`] (Stepper).
#[track_caller]
pub fn stepper(value: Signal<f64>, min: f64, max: f64, step: f64) -> Element {
    number_input(value, min, max, step)
}

// ------------------------------------------------------------------ Bewertung

fn star_colors(t: Theme) -> (Color, Color) {
    let off = solid_mix(t.muted_foreground, t.card, if t.dark { 0.66 } else { 0.7 });
    (t.warning.with_alpha(1.0), off)
}

/// Sterne-Bewertung 0…`max` (Hover zeigt Vorschau, Klick auf den aktuellen Wert setzt auf 0).
#[track_caller]
pub fn rating(value: Signal<u8>, max: u8) -> Element {
    let owner = use_id();
    let hover = use_state(|| None::<u8>);
    let t = theme();
    let (on, off) = star_colors(t);
    let shown = hover.get().unwrap_or(value.get());
    row()
        .gap(2.0)
        .items_center()
        .name("Rating")
        .on_key(move |k| {
            if !owns_keys(owner) {
                return false;
            }
            let v = value.get();
            match k.key {
                Key::Right | Key::Up => value.set((v + 1).min(max)),
                Key::Left | Key::Down => value.set(v.saturating_sub(1)),
                Key::Home => value.set(0),
                Key::End => value.set(max),
                _ => return false,
            }
            true
        })
        .children((1..=max).map(|n| {
            let filled = n <= shown;
            let s = stack()
                .square(24.0)
                .center()
                .squircle(5.0)
                .transition(Spring::BOUNCY)
                .hover(|v| v.scale(1.14))
                .active(|v| v.scale(0.9))
                .tooltip(velt_ui::i18n::fill(
                    &crate::tr("kit.rating"),
                    &[("n", n.to_string()), ("max", max.to_string())],
                ))
                .on_hover(move |h| {
                    if h {
                        hover.set_if_changed(Some(n));
                    } else if hover.get() == Some(n) {
                        hover.set(None);
                    }
                })
                .on_click(move |_| {
                    claim_keys(owner);
                    value.set(if value.get() == n { 0 } else { n });
                })
                .child(star(20.0, if filled { 1.0 } else { 0.0 }, on, off));
            focus_ring(s, t)
        }))
}

/// Nur-Lese-Bewertung mit Bruchteilen (z. B. 4,5 von 5).
pub fn rating_display(value: f32, max: u8) -> Element {
    let t = theme();
    let (on, off) = star_colors(t);
    row()
        .gap(1.0)
        .items_center()
        .name("RatingDisplay")
        .children((0..max).map(|i| star(16.0, (value - i as f32).clamp(0.0, 1.0), on, off)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decimals() {
        assert_eq!(decimals_for(1.0), 0);
        assert_eq!(decimals_for(5.0), 0);
        assert_eq!(decimals_for(0.5), 1);
        assert_eq!(decimals_for(0.25), 2);
        assert_eq!(decimals_for(0.1), 1);
    }

    #[test]
    fn stepping_snaps_and_clamps() {
        assert_eq!(step_value(3.0, 1, 1.0, 0.0, 10.0), 4.0);
        assert_eq!(step_value(10.0, 1, 1.0, 0.0, 10.0), 10.0);
        assert_eq!(step_value(0.0, -1, 1.0, 0.0, 10.0), 0.0);
        assert_eq!(step_value(0.2, 1, 0.1, 0.0, 1.0), 0.3, "kein 0.30000000000000004");
        assert_eq!(step_value(1.26, 1, 0.25, 0.0, 5.0), 1.5, "am Raster ausgerichtet");
        assert_eq!(step_value(2.0, 10, 0.5, 0.0, 4.0), 4.0);
        assert_eq!(step_value(5.0, 1, 0.0, 0.0, 10.0), 6.0, "Schritt 0 → 1");
    }

    #[test]
    fn german_number_format() {
        assert_eq!(format_number(2.5, 0.5), "2,5");
        assert_eq!(format_number(3.0, 1.0), "3");
        assert_eq!(format_number(1.25, 0.25), "1,25");
        assert_eq!(format_number(-1.5, 0.5), "-1,5");
    }

    #[test]
    fn multi_toggle_set() {
        let mut s = vec![];
        toggle_in(&mut s, 2);
        toggle_in(&mut s, 0);
        assert_eq!(s, vec![0, 2]);
        toggle_in(&mut s, 2);
        assert_eq!(s, vec![0]);
    }
}
