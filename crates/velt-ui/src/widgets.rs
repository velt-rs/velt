//! Widget-Kit im **shadcn/ui-Stil** (New York / v4): sauber, modern, kontrastscharf,
//! komplett auf Design-Tokens (`theme()`) aufgebaut und mit Feder-Mikrointeraktionen.
//!
//! Jedes Widget liefert ein normales `Element` und lässt sich direkt mit `.tw("…")`
//! oder Builder-Methoden weiter anpassen.

use std::panic::Location;
use std::rc::Rc;
use velt_core::{Color, Point, Rect, Signal, Spring, hot};
use velt_text::TextAlign;

use crate::element::*;
use crate::icons::{Icon, icon};
use crate::input::Key;
use crate::overlay::{Placement, anchored_portal, viewport_portal};
use crate::style::*;
use crate::theme::{ThemeMode, set_theme_mode, theme, theme_mode};

// ------------------------------------------------------------------ Typografie

#[track_caller]
pub fn display(s: impl crate::element::IntoText) -> Element {
    let s = hot::str_at(Location::caller(), "display", 0).unwrap_or_else(|| s.into_text());
    text(s).font_size(32.0).bold().tracking(-0.03).line_height(1.15).role(crate::a11y::Role::Heading)
}

#[track_caller]
pub fn title(s: impl crate::element::IntoText) -> Element {
    let s = hot::str_at(Location::caller(), "title", 0).unwrap_or_else(|| s.into_text());
    text(s).font_size(24.0).semibold().tracking(-0.025).line_height(1.2).role(crate::a11y::Role::Heading)
}

#[track_caller]
pub fn heading(s: impl crate::element::IntoText) -> Element {
    let s = hot::str_at(Location::caller(), "heading", 0).unwrap_or_else(|| s.into_text());
    text(s).font_size(15.5).semibold().tracking(-0.015).line_height(1.3).role(crate::a11y::Role::Heading)
}

#[track_caller]
pub fn subheading(s: impl crate::element::IntoText) -> Element {
    let s = hot::str_at(Location::caller(), "subheading", 0).unwrap_or_else(|| s.into_text());
    text(s).font_size(14.0).medium().tracking(-0.01).line_height(1.4)
}

#[track_caller]
pub fn body(s: impl crate::element::IntoText) -> Element {
    let s = hot::str_at(Location::caller(), "body", 0).unwrap_or_else(|| s.into_text());
    text(s).font_size(13.5).line_height(1.55)
}

#[track_caller]
pub fn muted(s: impl crate::element::IntoText) -> Element {
    let s = hot::str_at(Location::caller(), "muted", 0).unwrap_or_else(|| s.into_text());
    text(s).font_size(13.0).line_height(1.5).color(theme().muted_foreground)
}

#[track_caller]
pub fn caption(s: impl crate::element::IntoText) -> Element {
    let s = hot::str_at(Location::caller(), "caption", 0).unwrap_or_else(|| s.into_text());
    text(s).font_size(12.0).line_height(1.45).color(theme().muted_foreground)
}

/// Formular-/Abschnitts-Label (klein, kompakt, muted).
#[track_caller]
pub fn label(s: impl crate::element::IntoText) -> Element {
    let s = hot::str_at(Location::caller(), "label", 0).unwrap_or_else(|| s.into_text());
    text(s).font_size(11.0).semibold().tracking(0.06).color(theme().muted_foreground).nowrap()
}

/// Formular-Beschriftung im shadcn-Stil (`text-sm font-medium`).
#[track_caller]
pub fn field_label(s: impl crate::element::IntoText) -> Element {
    let s = hot::str_at(Location::caller(), "field_label", 0).unwrap_or_else(|| s.into_text());
    text(s).font_size(13.0).medium().color(theme().foreground).nowrap()
}

/// Inline-Code-Pill (`bg-muted font-mono`).
pub fn code_inline(s: impl crate::element::IntoText) -> Element {
    let t = theme();
    row()
        .px(6.0)
        .py(2.0)
        .squircle(t.radius_sm().max(4.0))
        .bg(t.muted)
        .hairline(t.border)
        .child(text(s).mono().font_size(12.0).color(t.foreground).nowrap())
}

// ------------------------------------------------------------------ Buttons (shadcn-Varianten)

fn button_base(lbl: &str) -> Element {
    let t = theme();
    row()
        .h(34.0)
        .px(14.0)
        .gap(7.0)
        .center()
        .squircle(t.radius_md().max(6.0))
        .child(text(lbl).font_size(13.0).medium().nowrap())
        .transition(Spring::SNAPPY)
        .active(|v| v.scale(0.97))
        .focused(move |v| v.ring(2.0, t.ring.fade(0.45)))
        .cursor(Cursor::Pointer)
        .role(crate::a11y::Role::Button)
}

/// Primärer shadcn-Button (`bg-primary text-primary-foreground`).
#[track_caller]
pub fn button_primary(lbl: &str) -> Element {
    let p = hot::str_at(Location::caller(), "button_primary", 0);
    let lbl = p.as_deref().unwrap_or(lbl);
    let t = theme();
    let hover = t.primary.fade(0.88);
    button_base(lbl).bg(t.primary).color(t.primary_foreground).shadows(t.shadow_xs()).hover(move |v| v.bg(hover))
}

/// Standard-Button (shadcn `outline` – clean, universell einsetzbar).
#[track_caller]
pub fn button(lbl: &str) -> Element {
    let p = hot::str_at(Location::caller(), "button", 0);
    button_outline(p.as_deref().unwrap_or(lbl))
}

/// shadcn `outline` Button (`border border-input bg-background hover:bg-accent`).
#[track_caller]
pub fn button_outline(lbl: &str) -> Element {
    let p = hot::str_at(Location::caller(), "button_outline", 0);
    let lbl = p.as_deref().unwrap_or(lbl);
    let t = theme();
    let bg = t.surface_control();
    let hover = t.accent;
    let hover_fg = t.accent_foreground;
    button_base(lbl)
        .bg(bg)
        .hairline(t.input)
        .color(t.foreground)
        .shadows(t.shadow_2xs())
        .hover(move |v| v.bg(hover).color(hover_fg))
}

/// shadcn `secondary` Button (`bg-secondary text-secondary-foreground`).
#[track_caller]
pub fn button_secondary(lbl: &str) -> Element {
    let p = hot::str_at(Location::caller(), "button_secondary", 0);
    let lbl = p.as_deref().unwrap_or(lbl);
    let t = theme();
    let hover = t.secondary_hover();
    button_base(lbl).bg(t.secondary).color(t.secondary_foreground).hover(move |v| v.bg(hover))
}

/// shadcn `ghost` Button (transparent, Hover-Fläche `bg-accent`).
#[track_caller]
pub fn button_ghost(lbl: &str) -> Element {
    let p = hot::str_at(Location::caller(), "button_ghost", 0);
    let lbl = p.as_deref().unwrap_or(lbl);
    let t = theme();
    let (hover, txt) = (t.accent, t.accent_foreground);
    button_base(lbl).bg(Color::TRANSPARENT).color(t.muted_foreground).hover(move |v| v.bg(hover).color(txt))
}

/// shadcn `destructive` Button (`bg-destructive text-destructive-foreground`).
#[track_caller]
pub fn button_destructive(lbl: &str) -> Element {
    let p = hot::str_at(Location::caller(), "button_destructive", 0);
    let lbl = p.as_deref().unwrap_or(lbl);
    let t = theme();
    let hover = t.destructive.fade(0.88);
    button_base(lbl)
        .bg(t.destructive)
        .color(t.destructive_foreground)
        .shadows(t.shadow_xs())
        .hover(move |v| v.bg(hover))
}

/// Alias für `button_destructive`.
pub fn button_danger(lbl: &str) -> Element {
    button_destructive(lbl)
}

/// shadcn `link` Button (nur Text, ohne Rahmen).
pub fn button_link(lbl: &str) -> Element {
    let t = theme();
    let hover_c = t.foreground.fade(0.75);
    row()
        .h(32.0)
        .px(6.0)
        .center()
        .color(t.foreground)
        .child(text(lbl).font_size(13.0).medium().nowrap())
        .transition(Spring::SNAPPY)
        .hover(move |v| v.color(hover_c))
        .cursor(Cursor::Pointer)
}

/// Primär-Button mit scharfem Vektor-Icon links.
pub fn button_icon(ic: Icon, lbl: &str) -> Element {
    let t = theme();
    let hover = t.primary.fade(0.88);
    row()
        .h(34.0)
        .px(13.0)
        .gap(7.0)
        .center()
        .squircle(t.radius_md().max(6.0))
        .bg(t.primary)
        .color(t.primary_foreground)
        .shadows(t.shadow_xs())
        .child(icon(ic).icon_size(14.5))
        .child(text(lbl).font_size(13.0).medium().nowrap())
        .transition(Spring::SNAPPY)
        .hover(move |v| v.bg(hover))
        .active(|v| v.scale(0.97))
        .focused(move |v| v.ring(2.0, t.ring.fade(0.45)))
        .cursor(Cursor::Pointer)
}

/// Outline-Button mit scharfem Vektor-Icon links.
pub fn button_outline_icon(ic: Icon, lbl: &str) -> Element {
    let t = theme();
    let bg = t.surface_control();
    let hover = t.accent;
    row()
        .h(34.0)
        .px(13.0)
        .gap(7.0)
        .center()
        .squircle(t.radius_md().max(6.0))
        .bg(bg)
        .hairline(t.input)
        .color(t.foreground)
        .shadows(t.shadow_2xs())
        .child(icon(ic).icon_size(14.5).color(t.muted_foreground))
        .child(text(lbl).font_size(13.0).medium().nowrap())
        .transition(Spring::SNAPPY)
        .hover(move |v| v.bg(hover))
        .active(|v| v.scale(0.97))
        .focused(move |v| v.ring(2.0, t.ring.fade(0.45)))
        .cursor(Cursor::Pointer)
}

/// Quadratischer Icon-Button (Symbol/Text).
pub fn icon_button(symbol: &str) -> Element {
    let t = theme();
    let (hover, txt) = (t.accent, t.accent_foreground);
    row()
        .size(32.0, 32.0)
        .center()
        .squircle(t.radius_md().max(6.0))
        .bg(Color::TRANSPARENT)
        .color(t.muted_foreground)
        .child(text(symbol).font_size(15.0).nowrap())
        .transition(Spring::SNAPPY)
        .hover(move |v| v.bg(hover).color(txt))
        .active(|v| v.scale(0.94))
        .cursor(Cursor::Pointer)
}

/// Quadratischer Icon-Button mit scharfem Vektor-Icon (ghost).
pub fn icon_button_vec(ic: Icon) -> Element {
    let t = theme();
    let (hover, txt) = (t.accent, t.accent_foreground);
    row()
        .size(32.0, 32.0)
        .center()
        .squircle(t.radius_md().max(6.0))
        .bg(Color::TRANSPARENT)
        .color(t.muted_foreground)
        .child(icon(ic).icon_size(15.5))
        .transition(Spring::SNAPPY)
        .hover(move |v| v.bg(hover).color(txt))
        .active(|v| v.scale(0.94))
        .cursor(Cursor::Pointer)
}

/// Quadratischer Outline-Icon-Button (`border border-input`).
pub fn icon_button_outline(ic: Icon) -> Element {
    let t = theme();
    let bg = t.surface_control();
    let (hover, txt) = (t.accent, t.accent_foreground);
    row()
        .size(32.0, 32.0)
        .center()
        .squircle(t.radius_md().max(6.0))
        .bg(bg)
        .hairline(t.input)
        .color(t.muted_foreground)
        .shadows(t.shadow_2xs())
        .child(icon(ic).icon_size(15.0))
        .transition(Spring::SNAPPY)
        .hover(move |v| v.bg(hover).color(txt))
        .active(|v| v.scale(0.94))
        .cursor(Cursor::Pointer)
}

// ------------------------------------------------------------------ Eingaben (shadcn-Stil)

/// `"true"`/`"false"` für `.on_change(..)` an Schaltern.
pub(crate) fn bool_text(b: bool) -> &'static str {
    if b { "true" } else { "false" }
}

/// shadcn Switch – kompakt (38×22), hoher Kontrast, Knopf federt per Layout-Animation.
/// `.on_change(|v| ..)` bekommt `"true"`/`"false"`.
pub fn toggle(on: Signal<bool>) -> Element {
    let t = theme();
    let v = on.get();
    let changed = ChangeSlot::new();
    let ch = changed.clone();
    let track_off = t.switch_track();
    let knob = if v { t.primary_foreground } else { Color::WHITE };
    let knob_shadow = [Shadow::new(Color::rgba(0.0, 0.0, 0.0, 0.22), 0.0, 1.0, 3.0, 0.0), Shadow::NONE];
    row()
        .size(38.0, 22.0)
        .p(2.0)
        .rounded_full()
        .bg(if v { t.primary } else { track_off })
        .justify(if v { Justify::End } else { Justify::Start })
        .transition(Spring::SNAPPY)
        .active(|v| v.scale(0.95))
        .on_click(move |_| {
            on.toggle();
            ch.emit(bool_text(on.get()));
        })
        .change_slot(&changed)
        .role(crate::a11y::Role::Switch)
        .aria_checked(v)
        .focused(move |v| v.ring(2.0, t.ring.fade(0.45)))
        .child(
            div().size(18.0, 18.0).rounded_full().bg(knob).shadows(knob_shadow).animate_layout(Spring::new(0.28, 0.78)),
        )
}

/// Alias im shadcn-Vokabular.
pub fn switch(on: Signal<bool>) -> Element {
    toggle(on)
}

/// shadcn Checkbox (16×16, scharfe Kante, Vektor-Häkchen). `.on_change(|v| ..)` bekommt
/// `"true"`/`"false"`.
pub fn checkbox(checked: Signal<bool>, lbl: &str) -> Element {
    let t = theme();
    let v = checked.get();
    let ring = t.ring;
    let changed = ChangeSlot::new();
    let ch = changed.clone();
    row()
        .gap(9.0)
        .cursor(Cursor::Pointer)
        .on_click(move |_| {
            checked.toggle();
            ch.emit(bool_text(checked.get()));
        })
        .change_slot(&changed)
        .role(crate::a11y::Role::CheckBox)
        .aria_checked(v)
        .focused(move |v| v.ring(2.0, ring.fade(0.45)))
        .child(
            stack()
                .size(16.0, 16.0)
                .squircle(4.0)
                .bg(if v { t.primary } else { Color::TRANSPARENT })
                .hairline(if v { t.primary } else { t.input })
                .transition(Spring::SNAPPY)
                .center()
                .child(
                    icon(Icon::Check)
                        .icon_size(12.0)
                        .icon_stroke(2.4)
                        .color(t.primary_foreground)
                        .opacity(if v { 1.0 } else { 0.0 })
                        .scale(if v { 1.0 } else { 0.45 })
                        .transition(Spring::BOUNCY),
                ),
        )
        .child(text(lbl).font_size(13.0).color(t.foreground))
}

/// shadcn Slider (0..1) mit sauberer Spur und gerahmtem Thumb. `.on_change(|v| ..)` bekommt
/// den neuen Wert als Zahl (`"0.25"`).
pub fn slider(value: Signal<f32>) -> Element {
    let t = theme();
    let v = value.get().clamp(0.0, 1.0);
    const K: f32 = 16.0;
    let changed = ChangeSlot::new();
    let ch = changed.clone();
    let update = move |x: f32| {
        if value.get() != x {
            value.set(x);
            ch.emit(&x.to_string());
        }
    };
    let adjust = update.clone();
    stack()
        .h(22.0)
        .w_full()
        .cursor(Cursor::Pointer)
        .role(crate::a11y::Role::Slider)
        .aria_range(v, 0.0, 1.0)
        .aria_value(format!("{:.0} %", v * 100.0))
        .on_adjust(move |steps| adjust(((value.get() * 100.0).round() + steps as f32).clamp(0.0, 100.0) / 100.0))
        .focused(move |v| v.ring(2.0, t.ring))
        .on_drag(move |e| {
            update(((e.local.x - K * 0.5) / (e.rect.w - K).max(1.0)).clamp(0.0, 1.0));
        })
        .change_slot(&changed)
        .child(row().w_full().px(K * 0.5).child(div().h(5.0).w_full().rounded_full().bg(t.muted)))
        .child(
            row()
                .w_full()
                .px(K * 0.5)
                .child(div().h(5.0).w_pct(v).rounded_full().bg(t.primary).animate_layout(Spring::INTERACTIVE)),
        )
        .child(
            row().w_full().pr(K).child(div().w_pct(v).h(1.0).animate_layout(Spring::INTERACTIVE)).child(
                div()
                    .size(K, K)
                    .rounded_full()
                    .bg(t.background)
                    .border(1.5, t.primary)
                    .shadows(t.shadow_sm())
                    .animate_layout(Spring::INTERACTIVE),
            ),
        )
}

/// shadcn Tabs / Segment-Leiste mit gleitender aktiver Karte.
pub fn segmented(options: &[&str], selected: Signal<usize>) -> Element {
    let t = theme();
    let n = options.len().max(1);
    let sel = selected.get().min(n - 1);
    let longest = options.iter().map(|o| o.chars().count()).max().unwrap_or(4) as f32;
    let cell_w = (longest * 7.2 + 28.0).max(68.0);
    let pill = t.surface_pill();
    let pill_border = t.border.fade(t.dark_t);
    let indicator = row().h_full().child(div().w(cell_w * sel as f32).animate_layout(Spring::new(0.28, 0.84))).child(
        div()
            .w(cell_w)
            .h_full()
            .squircle(t.radius_sm().max(5.0))
            .bg(pill)
            .hairline(pill_border)
            .shadows(t.shadow_xs())
            .animate_layout(Spring::new(0.28, 0.84)),
    );
    let changed = ChangeSlot::new();
    let labels = row().h_full().children(options.iter().enumerate().map(|(i, o)| {
        let active = i == sel;
        let (ch, label) = (changed.clone(), o.to_string());
        stack()
            .w(cell_w)
            .h_full()
            .center()
            .cursor(Cursor::Pointer)
            .on_click(move |_| {
                if selected.get() != i {
                    selected.set(i);
                    ch.emit(&label);
                }
            })
            .role(crate::a11y::Role::Tab)
            .aria_selected(active)
            .child(text(*o).font_size(12.5).medium().nowrap().color(if active {
                t.foreground
            } else {
                t.muted_foreground
            }))
    }));
    stack()
        .h(34.0)
        .w(cell_w * n as f32 + 6.0)
        .p(3.0)
        .squircle(t.radius_md().max(7.0))
        .bg(t.muted)
        .role(crate::a11y::Role::TabList)
        .change_slot(&changed)
        .child(indicator.aria_hidden())
        .child(labels)
}

/// Alias für shadcn `Tabs`.
pub fn tabs(options: &[&str], selected: Signal<usize>) -> Element {
    segmented(options, selected)
}

/// shadcn Input (34 pt, `border-input`, sauberer Fokus-Ring `ring-ring/50`).
#[track_caller]
pub fn text_input(value: Signal<String>, placeholder: &str) -> Element {
    let p = hot::str_at(Location::caller(), "text_input", 1);
    styled_input(value, p.as_deref().unwrap_or(placeholder))
}

fn styled_input(value: Signal<String>, placeholder: &str) -> Element {
    let t = theme();
    let bg = t.surface_input();
    let hover_border = t.input_hover();
    let ring_col = t.ring;
    raw_input(value, placeholder.to_string())
        .h(34.0)
        .px(11.0)
        .squircle(t.radius_md().max(6.0))
        .bg(bg)
        .hairline(t.input)
        .shadows(t.shadow_2xs())
        .font_size(13.0)
        .transition(Spring::SNAPPY)
        .hover(move |v| v.border_color(hover_border))
        .focused(move |v| v.border_color(ring_col).ring(2.5, ring_col.fade(0.32)))
}

/// shadcn Textarea: mehrzeilig, Umbruch, wächst mit dem Inhalt (mind. `rows` Zeilen).
/// Enter = neue Zeile, ⌘Enter bzw. Strg+Enter = absenden (`on_submit`), ⌘Z/⇧⌘Z bzw. Strg+Z/Strg+Y =
/// Rückgängig/Wiederholen.
#[track_caller]
pub fn textarea(value: Signal<String>, placeholder: &str) -> Element {
    let p = hot::str_at(Location::caller(), "textarea", 1);
    let t = theme();
    let bg = t.surface_input();
    let hover_border = t.input_hover();
    let ring_col = t.ring;
    raw_input(value, p.as_deref().unwrap_or(placeholder).to_string())
        .multiline(3)
        .w_full()
        .min_h(78.0)
        .px(11.0)
        .py(8.0)
        .squircle(t.radius_md().max(6.0))
        .bg(bg)
        .hairline(t.input)
        .shadows(t.shadow_2xs())
        .font_size(13.0)
        .line_height(1.45)
        .transition(Spring::SNAPPY)
        .hover(move |v| v.border_color(hover_border))
        .focused(move |v| v.border_color(ring_col).ring(2.5, ring_col.fade(0.32)))
}

/// Alias im shadcn-Vokabular.
#[track_caller]
pub fn input(value: Signal<String>, placeholder: &str) -> Element {
    let p = hot::str_at(Location::caller(), "input", 1);
    styled_input(value, p.as_deref().unwrap_or(placeholder))
}

/// Suchfeld mit führendem Such-Icon.
#[track_caller]
pub fn search_input(value: Signal<String>, placeholder: &str) -> Element {
    let p = hot::str_at(Location::caller(), "search_input", 1);
    let placeholder = p.as_deref().unwrap_or(placeholder);
    let t = theme();
    let bg = t.surface_input();
    row()
        .h(34.0)
        .px(10.0)
        .gap(8.0)
        .items_center()
        .squircle(t.radius_md().max(6.0))
        .bg(bg)
        .hairline(t.input)
        .shadows(t.shadow_2xs())
        .child(icon(Icon::Search).icon_size(14.0).color(t.muted_foreground))
        .child(raw_input(value, placeholder.to_string()).grow(1.0).h_full().font_size(13.0))
}

// ------------------------------------------------------------------ Anzeige & Karten

/// shadcn Progress (6 pt, `bg-primary/20` + `bg-primary`).
pub fn progress(value: f32) -> Element {
    let t = theme();
    div()
        .h(6.0)
        .w_full()
        .rounded_full()
        .bg(t.primary.fade(0.18))
        .role(crate::a11y::Role::ProgressBar)
        .aria_range(value.clamp(0.0, 1.0), 0.0, 1.0)
        .aria_value(format!("{:.0} %", value.clamp(0.0, 1.0) * 100.0))
        .clip()
        .child(div().h_full().w_pct(value.clamp(0.0, 1.0)).rounded_full().bg(t.primary).animate_layout(Spring::SMOOTH))
}

/// Wie lange ein Lade-Platzhalter unsichtbar wartet: Was schneller lädt, blitzt nicht auf.
pub const SKELETON_DELAY: std::time::Duration = std::time::Duration::from_millis(150);

/// Pulsierender Lade-Platzhalter (shadcn Skeleton, Werte von T3 Code): gedämpfte Schrift mit 15 %
/// Deckkraft, so passt er auf jede Fläche; pulsiert ruhig (2,4 s) und erscheint erst nach
/// [`SKELETON_DELAY`] – kurze Ladezeiten zeigen gar keinen Platzhalter.
pub fn skeleton(w: f32, h: f32) -> Element {
    skeleton_base().size(w, h)
}

/// Lade-Platzhalter für eine Textzeile: volle Breite des Elternteils bis `max_w`, Höhe passend
/// zur Schriftgröße `size` (etwa die Höhe der Kleinbuchstaben), abgerundet.
pub fn skeleton_text(max_w: f32, size: f32) -> Element {
    let h = (size * 0.62).round().max(6.0);
    skeleton_base().h(h).w_full().max_w(max_w).rounded_full()
}

/// Gemeinsamer Teil aller Lade-Platzhalter – für eigene Formen (Avatar, Bild, Karte):
/// `skeleton_base().square(32.0).rounded_full()`.
pub fn skeleton_base() -> Element {
    let t = theme();
    div()
        .squircle(t.radius_sm().max(4.0))
        .bg(t.muted_foreground.fade(0.15))
        .pulse()
        .enter(Enter::FADE)
        .enter_delay(SKELETON_DELAY)
        .transition(Spring::REVEAL)
}

/// shadcn Badge (`default` / primary).
#[track_caller]
pub fn badge_primary(lbl: &str) -> Element {
    let p = hot::str_at(Location::caller(), "badge_primary", 0);
    let lbl = p.as_deref().unwrap_or(lbl);
    let t = theme();
    row()
        .h(20.0)
        .px(8.0)
        .center()
        .rounded_full()
        .bg(t.primary)
        .color(t.primary_foreground)
        .child(text(lbl).font_size(11.0).semibold().nowrap())
}

/// shadcn Badge (`secondary`).
#[track_caller]
pub fn badge_secondary(lbl: &str) -> Element {
    let p = hot::str_at(Location::caller(), "badge_secondary", 0);
    let lbl = p.as_deref().unwrap_or(lbl);
    let t = theme();
    row()
        .h(20.0)
        .px(8.0)
        .center()
        .rounded_full()
        .bg(t.secondary)
        .color(t.secondary_foreground)
        .child(text(lbl).font_size(11.0).medium().nowrap())
}

/// shadcn Badge (`outline`).
#[track_caller]
pub fn badge_outline(lbl: &str) -> Element {
    let p = hot::str_at(Location::caller(), "badge_outline", 0);
    let lbl = p.as_deref().unwrap_or(lbl);
    let t = theme();
    row()
        .h(20.0)
        .px(8.0)
        .center()
        .rounded_full()
        .hairline(t.border)
        .color(t.foreground)
        .child(text(lbl).font_size(11.0).medium().nowrap())
}

/// shadcn Badge (`destructive`).
#[track_caller]
pub fn badge_destructive(lbl: &str) -> Element {
    let p = hot::str_at(Location::caller(), "badge_destructive", 0);
    let lbl = p.as_deref().unwrap_or(lbl);
    let t = theme();
    row()
        .h(20.0)
        .px(8.0)
        .center()
        .rounded_full()
        .bg(t.destructive.fade(0.14))
        .hairline(t.destructive.fade(0.32))
        .child(text(lbl).font_size(11.0).semibold().color(t.destructive).nowrap())
}

/// Farbiges Status-Badge (weiche Tönung + feiner Rand).
#[track_caller]
pub fn badge(lbl: &str, color: Color) -> Element {
    let p = hot::str_at(Location::caller(), "badge", 0);
    let lbl = p.as_deref().unwrap_or(lbl);
    row()
        .h(20.0)
        .px(8.0)
        .center()
        .rounded_full()
        .bg(color.fade(0.13))
        .hairline(color.fade(0.28))
        .child(text(lbl).font_size(11.0).semibold().color(color).nowrap())
}

/// shadcn Alert (clean Karte mit Icon, Titel & Beschreibung).
pub fn alert(ic: Icon, heading_text: &str, description: &str) -> Element {
    let t = theme();
    row()
        .w_full()
        .p(14.0)
        .gap(12.0)
        .items_start()
        .squircle(t.radius_lg())
        .bg(t.card)
        .hairline(t.border)
        .child(div().pt(2.0).child(icon(ic).icon_size(16.0).color(t.foreground)))
        .child(
            col()
                .grow(1.0)
                .gap(3.0)
                .child(text(heading_text).font_size(13.5).semibold().color(t.foreground))
                .child(text(description).font_size(12.5).line_height(1.45).color(t.muted_foreground)),
        )
}

/// shadcn Destructive Alert.
pub fn alert_destructive(heading_text: &str, description: &str) -> Element {
    let t = theme();
    row()
        .w_full()
        .p(14.0)
        .gap(12.0)
        .items_start()
        .squircle(t.radius_lg())
        .bg(t.destructive.fade(0.08))
        .hairline(t.destructive.fade(0.35))
        .child(div().pt(2.0).child(icon(Icon::AlertTriangle).icon_size(16.0).color(t.destructive)))
        .child(
            col()
                .grow(1.0)
                .gap(3.0)
                .child(text(heading_text).font_size(13.5).semibold().color(t.destructive))
                .child(text(description).font_size(12.5).line_height(1.45).color(t.destructive.fade(0.85))),
        )
}

/// Tastenkürzel-Kappe (shadcn `kbd`).
pub fn kbd(keys: &str) -> Element {
    let t = theme();
    row().h(20.0).px(6.0).center().squircle(4.5).bg(t.muted).hairline(t.border).child(
        text(crate::keys::shortcut_text(keys)).mono().font_size(10.5).medium().color(t.muted_foreground).nowrap(),
    )
}

/// Rundes Avatar mit Initialen.
pub fn avatar(initials: &str, hue: f32, size: f32) -> Element {
    let t = theme();
    stack()
        .size(size, size)
        .rounded_full()
        .gradient(135.0, Color::oklch(0.68, 0.14, hue), Color::oklch(0.52, 0.17, hue + 36.0))
        .hairline(t.border)
        .center()
        .child(text(initials).font_size(size * 0.36).semibold().color(Color::WHITE).nowrap())
}

/// Ziehbarer Platzhalter exakt in Höhe der nativen Titelleiste / Traffic-Lights.
/// Schrumpft im Vollbild und auf Windows/Linux automatisch auf 0 (oder Notch-Höhe).
pub fn titlebar_spacer() -> Element {
    let m = crate::ui::window_metrics();
    let h = m.titlebar_height.max(m.safe_area.top);
    div().h(h).w_full().drag_window()
}

/// Horizontaler Platzhalter für die macOS-Ampeln links oben (für einzeilige Header ohne Sidebar).
/// Im Vollbild automatisch 0 pt breit.
pub fn controls_spacer() -> Element {
    let m = crate::ui::window_metrics();
    div().w(m.controls_clearance_left()).h(1.0)
}

/// Haarlinie als Trenner (shadcn Separator).
pub fn divider() -> Element {
    div().h(0.5).w_full().bg(theme().border)
}

/// Alias im shadcn-Vokabular.
pub fn separator() -> Element {
    divider()
}

/// shadcn Card (`bg-card text-card-foreground border rounded-xl p-5 shadow-xs`).
pub fn card() -> Element {
    let t = theme();
    col()
        .p(20.0)
        .gap(14.0)
        .bg(t.card)
        .color(t.card_foreground)
        .squircle(t.radius_xl())
        .hairline(t.border)
        .shadows(t.shadow_xs())
}

/// shadcn CardHeader (Titel + gedämpfte Beschreibung).
#[track_caller]
pub fn card_header(title_text: &str, description: &str) -> Element {
    let loc = Location::caller();
    let pt = hot::str_at(loc, "card_header", 0);
    let pd = hot::str_at(loc, "card_header", 1);
    let title_text = pt.as_deref().unwrap_or(title_text);
    let description = pd.as_deref().unwrap_or(description);
    let t = theme();
    col()
        .gap(3.0)
        .child(text(title_text).font_size(15.0).semibold().tracking(-0.015).color(t.card_foreground))
        .child(text(description).font_size(12.5).line_height(1.45).color(t.muted_foreground))
}

/// shadcn CardFooter (rechtsbündige Aktionsleiste).
pub fn card_footer() -> Element {
    row().w_full().justify_end().gap(8.0).pt(4.0)
}

/// Typische shadcn Dashboard-KPI-Karte (Titel, große Zahl, Trend/Subtext).
pub fn stat_card(metric_label: &str, value: impl crate::element::IntoText, delta: &str, ic: Icon) -> Element {
    let t = theme();
    card()
        .p(18.0)
        .gap(8.0)
        .child(
            row()
                .justify_between()
                .child(text(metric_label).font_size(12.5).medium().color(t.muted_foreground).nowrap())
                .child(icon(ic).icon_size(15.0).color(t.muted_foreground)),
        )
        .child(text(value).font_size(24.0).bold().tabular().tracking(-0.03).nowrap())
        .child(text(delta).font_size(11.5).color(t.muted_foreground).nowrap())
}

/// Lade-Indikator (läuft auf der GPU-Zeitbasis, ohne Rebuild).
pub fn spinner(size: f32) -> Element {
    let color = theme().muted_foreground;
    canvas(move |c| {
        let center = Point::new(c.width() * 0.5, c.height() * 0.5);
        let r = c.width().min(c.height()) * 0.36;
        let dots = 8;
        for i in 0..dots {
            let a = i as f32 / dots as f32 * std::f32::consts::TAU;
            let phase = (c.time * 1.4 - i as f32 / dots as f32).rem_euclid(1.0);
            let alpha = 0.16 + 0.84 * (1.0 - phase).powf(2.2);
            let p = Point::new(center.x + a.sin() * r, center.y - a.cos() * r);
            c.circle(p, c.width() * 0.085, color.fade(alpha));
        }
        c.request_frame();
    })
    .size(size, size)
}

/// Einfache Balken-Sparkline.
pub fn sparkline(values: Vec<f32>, color: Color) -> Element {
    canvas(move |c| {
        if values.is_empty() {
            return;
        }
        let max = values.iter().copied().fold(1e-3, f32::max);
        let n = values.len() as f32;
        let bw = (c.width() / n).max(1.0);
        for (i, v) in values.iter().enumerate() {
            let h = (v / max * c.height()).max(1.5);
            c.fill(Rect::new(i as f32 * bw, c.height() - h, (bw - 1.5).max(1.0), h), 1.5, color);
        }
    })
}

// ------------------------------------------------------------------ Overlays (Portal-basiert)

/// Eintrag für Dropdown-Menü, Popover oder Command-Palette.
pub fn menu_item(ic: Option<Icon>, lbl: &str, shortcut: Option<&str>) -> Element {
    let t = theme();
    let (hover_bg, hover_fg) = (t.accent, t.accent_foreground);
    row()
        .h(32.0)
        .w_full()
        .px(8.0)
        .gap(8.0)
        .items_center()
        .squircle(t.radius_sm().max(5.0))
        .bg(Color::TRANSPARENT)
        .color(t.popover_foreground)
        .transition(Spring::SNAPPY)
        .hover(move |v| v.bg(hover_bg).color(hover_fg))
        .cursor(Cursor::Pointer)
        .child_opt(ic.map(|i| icon(i).icon_size(14.5).color(t.muted_foreground)))
        .child(text(lbl).font_size(13.0).nowrap())
        .child(spacer())
        .child_opt(shortcut.map(kbd))
}

/// Verankertes Popover: ein Klick auf den Auslöser öffnet und schließt es, ein Klick daneben
/// oder Escape schließt es. Aus dem Inhalt heraus schließt `open.set(false)`.
///
/// Hat der Auslöser schon ein `on_click`, läuft es zuerst; schaltet es `open` selbst um, bleibt
/// es bei diesem einen Wechsel.
pub fn popover(open: Signal<bool>, trigger: Element, placement: Placement, content: Element) -> Element {
    let t = theme();
    let is_open = open.get();
    let own_click = trigger.extra.as_ref().and_then(|x| x.handlers.click.clone());
    let trigger = trigger.aria_expanded(is_open).on_click(move |e| {
        let was = open.get();
        if let Some(f) = &own_click {
            f(e);
        }
        if open.get() == was {
            open.set(!was);
        }
    });
    let wrap = stack().name("Popover").child(trigger);
    if !is_open {
        return wrap;
    }
    let panel = col()
        .p(5.0)
        .gap(2.0)
        .bg(t.popover)
        .color(t.popover_foreground)
        .squircle(t.radius_lg())
        .hairline(t.elevated_border())
        .shadows(t.shadow_lg())
        .opaque()
        .enter(Enter { opacity: 0.0, scale: 0.96, offset: Point::new(0.0, 4.0) })
        .on_key(move |k| {
            let esc = k.key == Key::Escape;
            if esc {
                open.set(false);
            }
            esc
        })
        .child(content);
    wrap.child(dismiss_layer(open)).child(anchored_portal(placement, 6.0, panel))
}

/// Unsichtbare Fläche über dem ganzen Fenster, unter einem Overlay: ein Klick (auch rechts)
/// daneben schließt es. Muss **vor** dem Overlay-Portal eingehängt werden. Ohne Fokus-Falle.
pub(crate) fn dismiss_layer(open: Signal<bool>) -> Element {
    viewport_portal(
        div()
            .full()
            .opaque()
            .cursor(Cursor::Default)
            .on_press(move |_| open.set(false))
            .on_context_menu(move |_| open.set(false))
            .name("DismissLayer"),
    )
    .modal(false)
}

/// shadcn Dialog: zentriert über einem Scrim, schließt mit Esc, Klick daneben und ×.
/// Fehlende Teile (Beschreibung, Inhalt, Fußzeile) bleiben einfach weg.
///
/// ```ignore
/// Dialog::new(open)
///     .title("Neues Projekt")
///     .description("Gib ihm einen Namen.")
///     .child(input(name, "Name"))
///     .footer(button_outline("Abbrechen").on_click(move |_| open.set(false)))
///     .footer(button_primary("Anlegen").on_click(move |_| create()))
/// ```
#[must_use = "a dialog only appears as a child: `.child(Dialog::new(open)…)`"]
pub struct Dialog {
    open: Signal<bool>,
    width: f32,
    title: String,
    description: String,
    content: Vec<Element>,
    footer: Vec<Element>,
    /// Alte Funktionen `dialog(..)`: Fußzeile genau so, wie übergeben.
    footer_raw: Option<Element>,
}

impl Dialog {
    /// Dialog, der zu sehen ist, solange `open` wahr ist.
    pub fn new(open: Signal<bool>) -> Dialog {
        Dialog {
            open,
            width: 460.0,
            title: String::new(),
            description: String::new(),
            content: Vec::new(),
            footer: Vec::new(),
            footer_raw: None,
        }
    }

    /// Überschrift (mit `velt dev` live änderbar).
    #[track_caller]
    pub fn title(mut self, title: &str) -> Self {
        let p = hot::str_at(Location::caller(), "title", 0);
        self.title = p.as_deref().unwrap_or(title).to_string();
        self
    }

    /// Gedämpfte Zeile unter der Überschrift.
    pub fn description(mut self, description: &str) -> Self {
        self.description = description.to_string();
        self
    }

    /// Breite in pt (Standard 460).
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Inhalt unter der Überschrift; mehrfach aufrufen für mehrere Elemente untereinander.
    pub fn child(mut self, el: impl Into<Element>) -> Self {
        self.content.push(el.into());
        self
    }

    /// Mehrere Inhalts-Elemente auf einmal.
    pub fn children<I, E>(mut self, iter: I) -> Self
    where
        I: IntoIterator<Item = E>,
        E: Into<Element>,
    {
        self.content.extend(iter.into_iter().map(Into::into));
        self
    }

    /// Unten rechts, meist Buttons; mehrfach aufrufen für mehrere nebeneinander.
    pub fn footer(mut self, el: impl Into<Element>) -> Self {
        self.footer.push(el.into());
        self
    }

    /// Für die alten Funktionen: Teile genau so übernehmen wie bisher.
    fn legacy(
        open: Signal<bool>,
        width: f32,
        title: &str,
        description: &str,
        content: Element,
        footer: Element,
    ) -> Self {
        let mut d = Dialog::new(open).width(width).description(description).child(content);
        d.title = title.to_string();
        d.footer_raw = Some(footer);
        d
    }
}

impl From<Dialog> for Element {
    fn from(d: Dialog) -> Element {
        let open = d.open;
        if !open.get() {
            return div().hidden(true);
        }
        let t = theme();
        let header = col()
            .gap(3.0)
            .grow(1.0)
            .child(text(d.title.as_str()).font_size(15.0).semibold().tracking(-0.015).color(t.card_foreground))
            .child_if(!d.description.is_empty(), || {
                text(d.description.as_str()).font_size(12.5).line_height(1.45).color(t.muted_foreground)
            });
        let footer = match d.footer_raw {
            Some(f) => Some(f),
            None if d.footer.is_empty() => None,
            None => Some(row().w_full().justify_end().gap(8.0).children(d.footer)),
        };
        let box_el = col()
            .w(d.width)
            .p(22.0)
            .gap(16.0)
            .bg(t.popover)
            .color(t.popover_foreground)
            .squircle(t.radius_xl() + 2.0)
            .hairline(t.elevated_border())
            .shadows(t.shadow_2xl())
            .opaque()
            .role(crate::a11y::Role::Dialog)
            .aria_label(d.title.as_str())
            .aria_description(d.description.as_str())
            .enter(Enter { opacity: 0.0, scale: 0.96, offset: Point::new(0.0, 10.0) })
            .child(
                row().justify_between().items_start().gap(12.0).child(header).child(
                    icon_button_vec(Icon::X)
                        .size(28.0, 28.0)
                        .aria_label(crate::i18n::tr_or("widget.close", "Schließen"))
                        .on_click(move |_| open.set(false)),
                ),
            )
            .children(d.content)
            .child_opt(footer);

        viewport_portal(
            stack()
                .full()
                .glass(t.overlay)
                .center()
                .opaque()
                .on_click(move |_| open.set(false))
                .no_focus()
                .on_key(move |k| {
                    if k.key == Key::Escape {
                        open.set(false);
                        return true;
                    }
                    false
                })
                .enter(Enter::FADE)
                .child(box_el),
        )
    }
}

/// Alter Dialog mit Breite und festen Teilen.
#[deprecated(
    since = "0.2.0",
    note = "use Dialog::new(open).width(..).title(..).description(..).child(..).footer(..) – just leave out empty parts"
)]
#[track_caller]
pub fn dialog_with_width(
    open: Signal<bool>,
    width: f32,
    title_text: &str,
    description: &str,
    content: Element,
    footer: Element,
) -> Element {
    let loc = Location::caller();
    let width = hot::f32_at(loc, "dialog_with_width", 1, width);
    let pt = hot::str_at(loc, "dialog_with_width", 2);
    let pd = hot::str_at(loc, "dialog_with_width", 3);
    Dialog::legacy(
        open,
        width,
        pt.as_deref().unwrap_or(title_text),
        pd.as_deref().unwrap_or(description),
        content,
        footer,
    )
    .into()
}

/// Alter Dialog mit festen Teilen.
#[deprecated(
    since = "0.2.0",
    note = "use Dialog::new(open).title(..).description(..).child(..).footer(..) – just leave out empty parts"
)]
#[track_caller]
pub fn dialog(open: Signal<bool>, title_text: &str, description: &str, content: Element, footer: Element) -> Element {
    let loc = Location::caller();
    let pt = hot::str_at(loc, "dialog", 1);
    let pd = hot::str_at(loc, "dialog", 2);
    Dialog::legacy(
        open,
        460.0,
        pt.as_deref().unwrap_or(title_text),
        pd.as_deref().unwrap_or(description),
        content,
        footer,
    )
    .into()
}

/// 3-Wege-Umschalter für natives Hell / Dunkel / System (`Auto | Hell | Dunkel`)
/// mit gleitender Feder-Pille und stufenloser OKLab-Überblendung. `.on_change(..)` meldet die
/// Wahl als `"system"`, `"light"` oder `"dark"`.
pub fn theme_switcher() -> Element {
    theme_switcher_width(74.0)
}

/// Wie [`theme_switcher`], aber mit frei wählbarer Zellbreite (z. B. `62.0` für kompakte Modals/Header).
pub fn theme_switcher_width(cell_w: f32) -> Element {
    let t = theme();
    let mode = theme_mode();
    let modes = [
        (ThemeMode::System, None, crate::i18n::tr_or("widget.theme_auto", "Auto")),
        (ThemeMode::Light, Some(Icon::Sun), crate::i18n::tr_or("widget.theme_light", "Hell")),
        (ThemeMode::Dark, Some(Icon::Moon), crate::i18n::tr_or("widget.theme_dark", "Dunkel")),
    ];
    let idx = match mode {
        ThemeMode::System => 0,
        ThemeMode::Light => 1,
        ThemeMode::Dark => 2,
    };
    let pill = t.surface_pill();
    let pill_border = t.border.fade(t.dark_t);
    // `.on_change(..)` meldet "system" / "light" / "dark" (zum Speichern der Wahl).
    let changed = crate::element::ChangeSlot::new();

    let indicator = row().h_full().child(div().w(cell_w * idx as f32).animate_layout(Spring::new(0.26, 0.86))).child(
        div()
            .w(cell_w)
            .h_full()
            .squircle(t.radius_sm().max(5.0))
            .bg(pill)
            .hairline(pill_border)
            .shadows(t.shadow_xs())
            .animate_layout(Spring::new(0.26, 0.86)),
    );

    let labels = row().h_full().children(modes.into_iter().map(|(m, ic, lbl)| {
        let active = m == mode;
        let fg = if active { t.foreground } else { t.muted_foreground };
        let ch = changed.clone();
        row()
            .w(cell_w)
            .h_full()
            .center()
            .gap(4.0)
            .cursor(Cursor::Pointer)
            .on_click(move |_| {
                if theme_mode() != m {
                    set_theme_mode(m);
                    ch.emit(match m {
                        ThemeMode::System => "system",
                        ThemeMode::Light => "light",
                        ThemeMode::Dark => "dark",
                    });
                }
            })
            .child_opt(ic.map(|i| icon(i).icon_size(12.0).color(fg)))
            .child(text(lbl).font_size(11.5).medium().color(fg).nowrap())
    }));

    stack()
        .h(28.0)
        .w(cell_w * 3.0 + 6.0)
        .p(3.0)
        .squircle(t.radius_md().max(7.0))
        .bg(t.muted)
        .change_slot(&changed)
        .child(indicator)
        .child(labels)
}

/// Kompakter Hell/Dunkel-Toggle-Button (wechselt weich zwischen Light und Dark).
pub fn theme_toggle() -> Element {
    let dark = crate::theme::is_dark();
    icon_button_vec(if dark { Icon::Sun } else { Icon::Moon })
        .tooltip(if dark {
            crate::i18n::tr_or("widget.theme_to_light", "In den Hellmodus wechseln")
        } else {
            crate::i18n::tr_or("widget.theme_to_dark", "In den Dunkelmodus wechseln")
        })
        .on_click(move |_| set_theme_mode(if dark { ThemeMode::Light } else { ThemeMode::Dark }))
}

// ------------------------------------------------------------------ Power-Widgets (Markdown, Split, Select, Accordion, Chart)

/// Überschriften sind schon fett: `**`, `__` und Backticks nur entfernen statt sie wörtlich zu zeigen.
fn strip_inline_marks(s: &str) -> String {
    s.replace("**", "").replace("__", "").replace('`', "")
}

/// `1. Text` / `2) Text` → (Nummer, Text).
fn ordered_item(line: &str) -> Option<(&str, &str)> {
    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
    if digits == 0 || digits > 3 {
        return None;
    }
    let rest = &line[digits..];
    let item = rest.strip_prefix(". ").or_else(|| rest.strip_prefix(") "))?;
    Some((&line[..digits], item))
}

/// `[Text](Ziel)` am Anfang von `s` → (Text, Ziel, Länge des ganzen Links in Bytes).
fn link_at(s: &str) -> Option<(&str, &str, usize)> {
    let rest = s.strip_prefix('[')?;
    let close = rest.find("](")?;
    let label = &rest[..close];
    if label.is_empty() || label.contains('[') {
        return None;
    }
    let target = &rest[close + 2..];
    let end = target.find(')')?;
    if target[..end].contains(char::is_whitespace) {
        return None;
    }
    Some((label, &target[..end], 1 + close + 2 + end + 1))
}

/// Beginnt `s` mit `http://` oder `https://` (Groß/klein egal)?
fn starts_with_web_scheme(s: &str) -> bool {
    let lower = |n: usize| s.get(..n).map(str::to_ascii_lowercase);
    lower(7).as_deref() == Some("http://") || lower(8).as_deref() == Some("https://")
}

/// Nackte URL am Anfang von `s` (GFM-Autolink) → Länge in Bytes. Satzzeichen am Ende gehören
/// nicht dazu, eine schließende Klammer nur, wenn die URL selbst eine geöffnet hat
/// (`(siehe https://a.de/x_(y))`).
fn bare_url_at(s: &str) -> Option<usize> {
    if !starts_with_web_scheme(s) {
        return None;
    }
    let mut end = s.find(|c: char| c.is_whitespace() || c == '<' || c == '>' || c == '`').unwrap_or(s.len());
    loop {
        let url = &s[..end];
        let last = url.chars().next_back()?;
        let unbalanced = last == ')' && url.matches(')').count() > url.matches('(').count();
        if unbalanced || matches!(last, '.' | ',' | ';' | ':' | '!' | '?' | '"' | '\'' | '*' | '_' | '~') {
            end -= last.len_utf8();
        } else {
            break;
        }
    }
    let host = &s[s.find("://")? + 3..end];
    (!host.is_empty()).then_some(end)
}

/// `<https://…>` / `<mailto:…>` am Anfang von `s` → (Ziel, Länge mit Klammern).
fn angle_link_at(s: &str) -> Option<(&str, usize)> {
    let rest = s.strip_prefix('<')?;
    let end = rest.find('>')?;
    let url = &rest[..end];
    let web = starts_with_web_scheme(url) || url.get(..7).is_some_and(|m| m.eq_ignore_ascii_case("mailto:"));
    (web && url.len() > 8 && !url.contains(char::is_whitespace)).then_some((url, end + 2))
}

/// Ein Wort eines Links: Hand-Cursor, beim Hovern unterstrichen – alle Wörter desselben Links
/// zugleich (`hover_group`), auch wenn er umbricht. Klick ohne Ziehen öffnet ihn ([`crate::open_link`]).
fn link_word(word: &str, url: &Rc<str>, group: u64, tip: bool, size: f32) -> Element {
    let t = theme();
    let ink = t.info;
    let target = url.clone();
    let mut el = div()
        .group()
        .hover_group(group)
        .cursor(Cursor::Pointer)
        .on_click(move |e| {
            // Gezogen statt geklickt (z. B. beim Markieren): nicht öffnen.
            if e.total.x.abs().max(e.total.y.abs()) < 4.0 {
                crate::link::open_link(&target);
            }
        })
        .child(text(word).font_size(size).medium().line_height(1.5).color(ink).nowrap())
        .child(
            div().absolute().left(0.0).right(0.0).bottom((size * 0.2).round()).h(1.0).group_hover(move |v| v.bg(ink)),
        );
    if tip {
        el = el.tooltip(url.to_string());
    }
    el
}

/// Zellen einer Tabellenzeile `| a | b |` (äußere Striche optional, `\|` bleibt im Text).
fn table_cells(line: &str) -> Option<Vec<String>> {
    let inner = line.trim().strip_prefix('|')?;
    let inner = inner.strip_suffix('|').filter(|i| !i.ends_with('\\')).unwrap_or(inner);
    let mut cells = vec![String::new()];
    let mut chars = inner.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&'|') => {
                chars.next();
                cells.last_mut().unwrap().push('|');
            }
            '|' => cells.push(String::new()),
            _ => cells.last_mut().unwrap().push(c),
        }
    }
    Some(cells.into_iter().map(|c| c.trim().to_string()).collect())
}

/// Trennzeile `|---|:--:|--:|` → Ausrichtung je Spalte.
fn table_align(line: &str) -> Option<Vec<TextAlign>> {
    let cells = table_cells(line)?;
    cells
        .iter()
        .map(|c| {
            let dashes = c.trim_start_matches(':').trim_end_matches(':');
            if dashes.is_empty() || !dashes.chars().all(|ch| ch == '-') {
                return None;
            }
            Some(match (c.starts_with(':'), c.ends_with(':')) {
                (true, true) => TextAlign::Center,
                (false, true) => TextAlign::End,
                _ => TextAlign::Start,
            })
        })
        .collect()
}

/// GFM-Tabelle: Kopfzeile abgesetzt, Spalten so breit wie ihr längster Inhalt es nahelegt
/// (Anteil, nicht Pixel – lange Zellen brechen um), Ausrichtung aus der Trennzeile.
fn md_table(head: Vec<String>, align: Vec<TextAlign>, rows: Vec<Vec<String>>) -> Element {
    let t = theme();
    let n = head.len();
    let weight = |col: usize| {
        let longest = std::iter::once(&head)
            .chain(rows.iter())
            .filter_map(|r| r.get(col))
            .map(|c| c.chars().count())
            .max()
            .unwrap_or(0);
        longest.clamp(3, 40) as f32
    };
    let weights: Vec<f32> = (0..n).map(weight).collect();
    let line = |cells: &[String], header: bool| {
        row().w_full().items_stretch().children((0..n).map(|i| {
            let cell = cells.get(i).map(String::as_str).unwrap_or("");
            let a = align.get(i).copied().unwrap_or(TextAlign::Start);
            let body = if header {
                text(strip_inline_marks(cell)).font_size(12.5).semibold().line_height(1.5).color(t.foreground)
            } else if cell.contains('`') || cell.contains("**") || cell.contains('[') || cell.contains("://") {
                rich_inline(cell, 13.0)
            } else {
                text(cell).font_size(13.0).line_height(1.5).tabular().color(t.foreground)
            };
            div()
                .grow(weights[i])
                .min_w(0.0)
                .px(10.0)
                .py(6.0)
                .when(i > 0, |d| d.border_l(HAIRLINE, t.border))
                .child(body.w_full().text_align(a))
        }))
    };
    let mut table =
        col().w_full().hairline(t.border).squircle(t.radius_md()).clip().child(line(&head, true).bg(t.muted.fade(0.5)));
    for r in &rows {
        table = table.child(line(r, false).border_t(HAIRLINE, t.border));
    }
    table
}

fn rich_inline(line: &str, size: f32) -> Element {
    let t = theme();
    if !line.contains('`') && !line.contains("**") && !line.contains("](") && !line.contains(':') {
        return text(line).font_size(size).line_height(1.55).color(t.foreground);
    }
    enum Span<'a> {
        Plain(&'a str),
        Bold(&'a str),
        Code(&'a str),
        /// Beschriftung, Ziel, Byte-Position in der Zeile (für den Hover-Schlüssel), `[..](..)`?
        Link(&'a str, &'a str, usize, bool),
    }
    let mut spans: Vec<Span<'_>> = Vec::new();
    let mut i = 0;
    let bytes = line.as_bytes();
    let mut plain_start = 0;
    while i < bytes.len() {
        let link = match bytes[i] {
            b'[' => link_at(&line[i..]).map(|(label, url, len)| (label, url, len, true)),
            b'<' => angle_link_at(&line[i..]).map(|(url, len)| (url, url, len, false)),
            b'h' | b'H' if i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'/') => {
                bare_url_at(&line[i..]).map(|len| (&line[i..i + len], &line[i..i + len], len, false))
            }
            _ => None,
        };
        if let Some((label, url, len, md)) = link {
            if i > plain_start {
                spans.push(Span::Plain(&line[plain_start..i]));
            }
            spans.push(Span::Link(label, url, i, md));
            i += len;
            plain_start = i;
            continue;
        }
        if bytes[i] == b'`'
            && let Some(rel_end) = line[i + 1..].find('`')
        {
            if i > plain_start {
                spans.push(Span::Plain(&line[plain_start..i]));
            }
            spans.push(Span::Code(&line[i + 1..i + 1 + rel_end]));
            i = i + 1 + rel_end + 1;
            plain_start = i;
            continue;
        }
        if line[i..].starts_with("**")
            && let Some(rel_end) = line[i + 2..].find("**")
        {
            if i > plain_start {
                spans.push(Span::Plain(&line[plain_start..i]));
            }
            spans.push(Span::Bold(&line[i + 2..i + 2 + rel_end]));
            i = i + 2 + rel_end + 2;
            plain_start = i;
            continue;
        }
        let ch_len = line[i..].chars().next().map(char::len_utf8).unwrap_or(1);
        i += ch_len;
    }
    if plain_start < line.len() {
        spans.push(Span::Plain(&line[plain_start..]));
    }
    if let [Span::Plain(only)] = spans.as_slice() {
        return text(*only).font_size(size).line_height(1.55).color(t.foreground);
    }

    let mut r = row().w_full().wrap().items_center().gap(0.0).row_gap(3.0);
    for sp in spans {
        match sp {
            Span::Plain(s) => {
                for tok in s.split_inclusive(' ') {
                    if !tok.is_empty() {
                        r = r.child(text(tok).font_size(size).line_height(1.5).color(t.foreground).nowrap());
                    }
                }
            }
            Span::Bold(s) => {
                for tok in s.split_inclusive(' ') {
                    if !tok.is_empty() {
                        r = r.child(text(tok).font_size(size).semibold().line_height(1.5).color(t.foreground).nowrap());
                    }
                }
            }
            Span::Code(c) => {
                r = r.child(code_inline(c));
            }
            Span::Link(label, url, at, md) => {
                let label = if md { strip_inline_marks(label) } else { label.to_string() };
                let target: Rc<str> = url.into();
                // Gleiche Zeile, gleiche Stelle, gleiches Ziel: derselbe Link (stabil über Neuaufbauten).
                let group = velt_core::hash_of(&(line, at, url));
                let tip = md && label != url;
                for tok in label.split_inclusive(' ') {
                    if !tok.is_empty() {
                        r = r.child(link_word(tok, &target, group, tip, size));
                    }
                }
            }
        }
    }
    r
}

/// Nativer GPU-Markdown-Renderer im shadcn-Stil:
/// unterstützt `#`/`##`/`###` Überschriften, Fenced Code-Blöcke (```` ``` ````), Inline-Code (`` `…` ``),
/// Fettdruck (`**…**`), Links (`[Text](Ziel)`, `<https://…>` und nackte `https://…`-URLs: Hand-Cursor,
/// beim Hovern unterstrichen, Klick → [`crate::open_link`]), Aufzählungen (`- ` / `* `),
/// nummerierte Listen, Zitate (`> `), Tabellen (GFM: `| a | b |` mit Trennzeile `|---|--:|`),
/// Trennlinien (`---`) und Absätze.
pub fn markdown(src: &str) -> Element {
    let t = theme();
    let mut root = col().w_full().gap(8.0);
    let mut in_code = false;
    let mut code_lang = String::new();
    let mut code_lines: Vec<&str> = Vec::new();

    let flush_code = |root: Element, lang: &str, lines: &[&str]| -> Element {
        let code_body = lines.join("\n");
        let code_bg = t.muted.fade(0.45).mix(t.card, t.dark_t);
        let card = col()
            .w_full()
            .bg(code_bg)
            .squircle(t.radius_md())
            .hairline(t.border)
            .clip()
            .child_if(!lang.is_empty(), || {
                row()
                    .w_full()
                    .h(26.0)
                    .px(10.0)
                    .items_center()
                    .bg(t.muted.fade(0.75))
                    .border_b(HAIRLINE, t.border)
                    .child(text(lang).mono().font_size(10.5).color(t.muted_foreground))
            })
            // Code bricht nie um: lange Zeilen scrollen waagerecht (Trackpad, ⇧+Mausrad).
            .child(
                scroll_x().w_full().child(
                    div()
                        .p(11.0)
                        .child(text(code_body).mono().font_size(12.0).line_height(1.5).nowrap().color(t.foreground)),
                ),
            );
        root.child(card)
    };

    let lines: Vec<&str> = src.lines().collect();
    let mut at = 0;
    while at < lines.len() {
        let raw = lines[at];
        at += 1;
        let trimmed = raw.trim();
        if let Some(rest) = trimmed.strip_prefix("```") {
            if in_code {
                root = flush_code(root, &code_lang, &code_lines);
                code_lines.clear();
                code_lang.clear();
                in_code = false;
            } else {
                in_code = true;
                code_lang = rest.trim().to_string();
            }
            continue;
        }
        if in_code {
            code_lines.push(raw);
            continue;
        }
        if trimmed.is_empty() {
            continue;
        }
        // Tabelle: Kopfzeile, Trennzeile, dann alle folgenden `|`-Zeilen.
        if let (Some(head), Some(align)) = (table_cells(trimmed), lines.get(at).and_then(|l| table_align(l)))
            && head.len() == align.len()
        {
            at += 1;
            let mut rows = Vec::new();
            while let Some(cells) = lines.get(at).and_then(|l| table_cells(l)) {
                rows.push(cells);
                at += 1;
            }
            root = root.child(md_table(head, align, rows));
            continue;
        }
        if trimmed == "---" || trimmed == "***" {
            root = root.child(separator().my(2.0));
        } else if let Some(h) = trimmed.strip_prefix("### ") {
            root = root.child(subheading(strip_inline_marks(h)).pt(2.0));
        } else if let Some(h) = trimmed.strip_prefix("## ") {
            root = root.child(heading(strip_inline_marks(h)).pt(4.0));
        } else if let Some(h) = trimmed.strip_prefix("# ") {
            root = root.child(title(strip_inline_marks(h)).pt(4.0));
        } else if let Some(q) = trimmed.strip_prefix("> ") {
            root = root.child(
                row()
                    .w_full()
                    .pl(12.0)
                    .py(3.0)
                    .border_l(2.5, t.border.lighten(0.1))
                    .child(text(q).font_size(13.0).italic().color(t.muted_foreground).grow(1.0)),
            );
        } else if let Some(item) = trimmed.strip_prefix("- ").or_else(|| trimmed.strip_prefix("* ")) {
            root = root.child(
                row()
                    .w_full()
                    .gap(8.0)
                    .items_start()
                    .child(div().pt(7.0).child(div().size(4.5, 4.5).rounded_full().bg(t.muted_foreground)))
                    .child(rich_inline(item, 13.5).grow(1.0)),
            );
        } else if let Some((num, item)) = ordered_item(trimmed) {
            root = root.child(
                row()
                    .w_full()
                    .gap(8.0)
                    .items_start()
                    .child(
                        text(format!("{num}.")).font_size(13.5).line_height(1.55).tabular().color(t.muted_foreground),
                    )
                    .child(rich_inline(item, 13.5).grow(1.0)),
            );
        } else {
            root = root.child(rich_inline(trimmed, 13.5));
        }
    }
    if in_code && !code_lines.is_empty() {
        root = flush_code(root, &code_lang, &code_lines);
    }
    root
}

/// Ziehbare horizontale Zweiteilung (Split-Pane): linke Fläche flexibel, rechte Fläche per Drag skalierbar.
/// Arbeitet ohne Feder-Verzögerung direkt 1:1 mit dem Cursor – komplett flüssig bei 120 Hz.
pub fn split_h(right_width: Signal<f32>, min_right: f32, max_right: f32, left: Element, right: Element) -> Element {
    let t = theme();
    let rw = right_width.get().clamp(min_right, max_right);
    let hover_bar = t.ring.fade(0.32);
    let handle = stack()
        .w(6.0)
        .h_full()
        .center()
        .cursor(Cursor::ResizeHorizontal)
        .bg(Color::TRANSPARENT)
        .transition(Spring::SNAPPY)
        .hover(move |v| v.bg(hover_bar))
        .on_drag(move |e| {
            right_width.update(|w| *w = (*w - e.delta.x).clamp(min_right, max_right));
        })
        .child(div().w(0.5).h_full().bg(t.border));

    row().full().items_stretch().child(left.grow(1.0).h_full()).child(handle).child(right.w(rw).h_full())
}

/// Ziehbare vertikale Zweiteilung (oben flexibel, unten per Drag skalierbar).
pub fn split_v(bottom_height: Signal<f32>, min_bottom: f32, max_bottom: f32, top: Element, bottom: Element) -> Element {
    let t = theme();
    let bh = bottom_height.get().clamp(min_bottom, max_bottom);
    let hover_bar = t.ring.fade(0.32);
    let handle = stack()
        .h(6.0)
        .w_full()
        .center()
        .cursor(Cursor::ResizeVertical)
        .bg(Color::TRANSPARENT)
        .transition(Spring::SNAPPY)
        .hover(move |v| v.bg(hover_bar))
        .on_drag(move |e| {
            bottom_height.update(|h| *h = (*h - e.delta.y).clamp(min_bottom, max_bottom));
        })
        .child(div().h(0.5).w_full().bg(t.border));

    col().full().items_stretch().child(top.grow(1.0).w_full()).child(handle).child(bottom.h(bh).w_full())
}

mod sealed {
    pub trait Sealed {}
    impl Sealed for velt_core::Signal<usize> {}
    impl Sealed for velt_core::Signal<Option<usize>> {}
}

/// Die Auswahl von [`select`] und `combobox` (velt-kit): ein `Signal<usize>` hat immer eine
/// Option gewählt, ein `Signal<Option<usize>>` darf leer sein (`None` zeigt den Platzhalter,
/// in `combobox` hebt erneutes Wählen die Auswahl auf). Nur für diese beiden Typen.
pub trait SelectedIndex: Copy + 'static + sealed::Sealed {
    /// Gewählter Index wie gespeichert; `None` = nichts gewählt.
    fn selected_index(&self) -> Option<usize>;
    /// Wählt `index`; `None` leert ein `Signal<Option<usize>>`, ein `Signal<usize>` bleibt dann,
    /// wie es ist.
    fn set_selected_index(&self, index: Option<usize>);
    /// `true` für `Signal<Option<usize>>`: die Auswahl darf leer sein.
    fn can_clear(&self) -> bool;
    /// Gewählter Index unter `len` Optionen: ein `Signal<usize>` außerhalb zeigt die letzte
    /// Option, eine leere oder zu große `Option`-Auswahl nichts.
    fn index_among(&self, len: usize) -> Option<usize> {
        match self.selected_index() {
            Some(i) if i < len => Some(i),
            Some(_) if !self.can_clear() => len.checked_sub(1),
            _ => None,
        }
    }
}

impl SelectedIndex for Signal<usize> {
    fn selected_index(&self) -> Option<usize> {
        Some(self.get())
    }
    fn set_selected_index(&self, index: Option<usize>) {
        if let Some(i) = index {
            self.set(i);
        }
    }
    fn can_clear(&self) -> bool {
        false
    }
}

impl SelectedIndex for Signal<Option<usize>> {
    fn selected_index(&self) -> Option<usize> {
        self.get()
    }
    fn set_selected_index(&self, index: Option<usize>) {
        self.set(index);
    }
    fn can_clear(&self) -> bool {
        true
    }
}

/// Eigenständiges shadcn Select-Dropdown (Offen-Zustand per `use_state`, Portal-Overlay).
/// `selected`: `Signal<usize>` (immer eine Option gewählt) oder `Signal<Option<usize>>` (startet
/// leer, `None` zeigt gedämpft „Auswählen …“) – siehe [`SelectedIndex`]. `.on_change(|label| ..)`
/// bekommt die Beschriftung der gewählten Option.
#[track_caller]
pub fn select(options: &[&str], selected: impl SelectedIndex) -> Element {
    let open = crate::component::use_state(|| false);
    let t = theme();
    let cur = selected.index_among(options.len());
    let current = match cur.and_then(|i| options.get(i)) {
        Some(label) => text(*label),
        None => text(crate::i18n::tr_or("widget.select", "Auswählen …")).color(t.muted_foreground),
    };
    let bg = t.surface_control();
    let hover = t.accent;

    let trigger = row()
        .h(34.0)
        .min_w(150.0)
        .px(11.0)
        .gap(8.0)
        .items_center()
        .justify_between()
        .squircle(t.radius_md().max(6.0))
        .bg(bg)
        .hairline(t.input)
        .shadows(t.shadow_2xs())
        .cursor(Cursor::Pointer)
        .transition(Spring::SNAPPY)
        .hover(move |v| v.bg(hover))
        .on_click(move |_| open.toggle())
        .child(current.font_size(13.0).nowrap())
        .child(icon(Icon::ChevronDown).icon_size(13.5).color(t.muted_foreground));

    let changed = ChangeSlot::new();
    let items: Vec<String> = options.iter().map(|s| (*s).to_string()).collect();
    let list = col().min_w(160.0).children(items.into_iter().enumerate().map(|(i, lbl)| {
        let is_sel = cur == Some(i);
        let h_bg = t.accent;
        let (ch, label) = (changed.clone(), lbl.clone());
        row()
            .h(30.0)
            .w_full()
            .px(8.0)
            .gap(8.0)
            .items_center()
            .squircle(t.radius_sm().max(4.5))
            .bg(if is_sel { t.accent.fade(0.6) } else { Color::TRANSPARENT })
            .hover(move |v| v.bg(h_bg))
            .cursor(Cursor::Pointer)
            .on_click(move |_| {
                open.set(false);
                if selected.selected_index() != Some(i) {
                    selected.set_selected_index(Some(i));
                    ch.emit(&label);
                }
            })
            .child(text(lbl).font_size(12.5).grow(1.0).nowrap())
            .child_if(is_sel, || icon(Icon::Check).icon_size(13.0).color(t.foreground))
    }));

    popover(open, trigger, Placement::BottomStart, list).change_slot(&changed)
}

/// Aufklappbares shadcn Accordion (Zustand per `use_state`). Von außen steuern:
/// [`accordion_with`].
#[track_caller]
pub fn accordion(title_text: &str, content: Element) -> Element {
    accordion_with(crate::component::use_state(|| false), title_text, content)
}

/// Accordion mit eigenem Offen-Zustand – zum Vorbelegen, „alle aufklappen“ oder damit immer nur
/// eines offen ist.
pub fn accordion_with(open: Signal<bool>, title_text: &str, content: Element) -> Element {
    let t = theme();
    let is_open = open.get();
    let hover = t.accent.fade(0.5);
    col()
        .w_full()
        .border_b(HAIRLINE, t.border)
        .child(
            row()
                .w_full()
                .h(40.0)
                .px(4.0)
                .justify_between()
                .items_center()
                .squircle(t.radius_sm())
                .hover(move |v| v.bg(hover))
                .cursor(Cursor::Pointer)
                .on_click(move |_| open.toggle())
                .aria_expanded(is_open)
                .child(text(title_text).font_size(13.5).medium())
                .child(
                    icon(if is_open { Icon::ChevronDown } else { Icon::ChevronRight })
                        .icon_size(14.0)
                        .color(t.muted_foreground),
                ),
        )
        .child_if(is_open, || div().pb(12.0).px(4.0).enter(Enter::FADE).child(content))
}

/// Auf- und Zuklappen mit Höhenfeder: `content` wird von oben aufgedeckt, die folgenden
/// Geschwister rücken in jedem Frame mit (die Höhe ist echtes Layout, kein Zeichentrick). Beim
/// Zuklappen bleibt der Inhalt gebaut, bis die Feder zu ist; danach wird `content` nicht mehr
/// aufgerufen. Beim ersten Erscheinen steht es ohne Animation auf `open`.
///
/// Feder `Spring::new(0.32, 1.0)` (kritisch gedämpft). Abstände gehören als Padding in den
/// Inhalt, nicht als `gap` an den Elterncontainer – sonst springt der `gap` beim Öffnen.
/// Identität wie `use_state`: in Listen mit `with_key(..)` bzw. stabilen Aufrufen.
///
/// ```ignore
/// let open = use_state(|| false);
/// col()
///     .child(row().on_click(move |_| open.toggle()).child(icon(CARET_RIGHT).rotate(if open.get() { 90.0 } else { 0.0 })))
///     .child(collapse(open.get(), || col().pt(6.0).child(text("Inhalt"))))
///     .child(text("rückt mit"))
/// ```
#[track_caller]
pub fn collapse(open: bool, content: impl FnOnce() -> Element) -> Element {
    collapse_with(open, Spring::new(0.32, 1.0), content)
}

/// [`collapse`] mit eigener Feder.
#[track_caller]
pub fn collapse_with(open: bool, spring: Spring, content: impl FnOnce() -> Element) -> Element {
    let f = crate::component::use_spring(if open { 1.0 } else { 0.0 }, spring);
    if !open && f <= 0.0 {
        return div().hidden(true);
    }
    div().w_full().clip().reveal(f).child(content())
}

/// Ziffern-Tick: Text (meist eine Zahl), der bei jedem neuen Wert 3 pt von unten einblendet –
/// der alte verschwindet sofort, was mit `.tabular()` nicht auffällt. Beim ersten Erscheinen
/// steht er ohne Animation (alte Zeilen federn beim Start oder Neubau nicht ein); bei
/// `reduce_motion` tauscht er nur. Kein Zahlen-Tween (dafür `use_spring`). Nicht für Werte, die
/// sich jede Sekunde ändern (Laufzeit), sonst zappelt es. Identität wie `use_state`
/// (Aufrufstelle + Reihenfolge + `with_key`).
///
/// ```ignore
/// row().child(text("·")).child(tick_text(format!("{n} Dateien")).tabular())
/// ```
#[track_caller]
pub fn tick_text(value: impl Into<String>) -> Element {
    tick_text_with(value, Enter::slide(0.0, 3.0), Spring::new(0.22, 1.0))
}

/// [`tick_text`] mit eigenem Einstieg und eigener Feder.
#[track_caller]
pub fn tick_text_with(value: impl Into<String>, enter: Enter, spring: Spring) -> Element {
    type Last = Rc<std::cell::RefCell<(String, u32)>>;
    fn keep(_: &dyn std::any::Any) {}
    let value = value.into();
    let (key, epoch) = crate::component::hook_key(Location::caller());
    let (last, created) = crate::component::hook_slot(key, epoch, || -> Last { Rc::new(Default::default()) }, keep);
    let generation = {
        let mut l = last.borrow_mut();
        if created {
            l.0.clone_from(&value);
        } else if l.0 != value {
            l.0.clone_from(&value);
            l.1 = l.1.wrapping_add(1);
        }
        l.1
    };
    let t = text(value).key((key, generation));
    if generation == 0 { t } else { t.enter(enter).transition(spring) }
}

pub use crate::charts::{area_chart, bar_chart, donut_chart, line_chart, ring_gauge, sparkline_curve};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown_helpers() {
        assert_eq!(strip_inline_marks("Willkommen in **meine-app** mit `code`"), "Willkommen in meine-app mit code");
        assert_eq!(ordered_item("1. Erstens"), Some(("1", "Erstens")));
        assert_eq!(ordered_item("12) Zwölf"), Some(("12", "Zwölf")));
        assert_eq!(ordered_item("2024 war gut"), None);
        assert_eq!(ordered_item("1.5 Liter"), None);
    }

    #[test]
    fn markdown_links_and_tables() {
        assert_eq!(
            link_at("[probe.txt](file:///tmp/probe.txt) liegt da"),
            Some(("probe.txt", "file:///tmp/probe.txt", 34))
        );
        assert_eq!(link_at("[a] (b)"), None);
        assert_eq!(link_at("[a](b c)"), None, "Leerzeichen im Ziel: kein Link");
        fn bare(s: &str) -> Option<&str> {
            bare_url_at(s).map(|n| &s[..n])
        }
        assert_eq!(bare("https://velt.dev/a?b=1."), Some("https://velt.dev/a?b=1"));
        assert_eq!(bare("HTTP://x.de/y), dann"), Some("HTTP://x.de/y"));
        assert_eq!(bare("https://de.wikipedia.org/wiki/A_(B)) mehr"), Some("https://de.wikipedia.org/wiki/A_(B)"));
        assert_eq!(bare("https://"), None);
        assert_eq!(bare("ftp://x.de"), None);
        assert_eq!(angle_link_at("<https://a.de/x> b"), Some(("https://a.de/x", 16)));
        assert_eq!(angle_link_at("<mailto:a@b.de>"), Some(("mailto:a@b.de", 15)));
        assert_eq!(angle_link_at("<div>"), None);
        assert_eq!(table_cells("| Fall | vorher |"), Some(vec!["Fall".into(), "vorher".into()]));
        assert_eq!(table_cells("| a \\| b | c"), Some(vec!["a | b".into(), "c".into()]));
        assert_eq!(table_cells("kein | Tisch"), None);
        assert_eq!(table_align("|---|:--:|--:|"), Some(vec![TextAlign::Start, TextAlign::Center, TextAlign::End]));
        assert_eq!(table_align("| a | b |"), None);
        assert_eq!(table_align("|---|x--|"), None);
    }
}
