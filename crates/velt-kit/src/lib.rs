//! # velt-kit – erweiterte Komponenten im shadcn/ui-Look
//!
//! Optionales Paket zu [Velt](https://crates.io/crates/velt). `velt add kit` aktiviert das
//! Feature `kit` für `velt`. Damit sind die Komponenten in `velt::prelude` verfügbar.
//! Bei direkter Abhängigkeit (`cargo add velt-kit`) liegen sie im Modul `velt_kit`.
//!
//! Alles, was man aus modernen UI-Kits (shadcn/ui, Radix, Sonner, Fluent) erwartet –
//! komplett auf Design-Tokens (`theme()`) und denselben Feder-Mikrointeraktionen wie
//! das Basis-Kit in [`velt_ui::widgets`]:
//!
//! - **Feedback:** [`toast`] (Sonner-Stapel, erscheint von selbst), [`empty_state`], [`progress_circle`],
//!   [`avatar_group`], [`drop_zone`]
//! - **Menüs:** [`context_menu`], [`dropdown_menu`], [`menubar`] mit Tastatur-Navigation,
//!   Befehlspalette [`command`] / [`command_dialog`]
//! - **Eingaben:** [`radio_group`], [`radio_cards`], [`toggle_group`], [`toggle_button`],
//!   [`button_group`], [`number_input`], [`rating`], [`combobox`], [`tag_input`], [`chip`],
//!   [`slider_with`], [`slider_range`], [`input_group`], [`input_otp`], [`color_picker`]
//! - **Datum & Zeit:** [`calendar`], [`date_picker`], [`calendar_range`], [`date_range_picker`],
//!   [`time_picker`] (eigene Kalender-Mathematik, ohne `chrono`)
//! - **Daten:** [`DataTable`] (virtuell, sortier- und filterbar), [`Table`], [`PropertyGrid`]
//! - **Navigation:** [`breadcrumb`], [`pagination`], [`steps`], [`tree_view`],
//!   [`navigation_menu`], [`sidebar`]
//! - **Layout:** [`resizable_h`] / [`resizable_v`], [`carousel`], [`collapsible`], [`item`],
//!   [`toolbar`], [`status_bar`]
//! - **Overlays:** [`Sheet`] (auch als [`Sheet::drawer`]), [`hover_card`], [`alert_dialog`]
//!
//! ```ignore
//! use velt::prelude::*;
//!
//! button_primary("Speichern").on_click(|_| toast_success("Gespeichert"))
//! ```

#![doc(
    html_logo_url = "https://velt.edgarkessler.de/assets/brand/mark.svg",
    html_favicon_url = "https://velt.edgarkessler.de/favicon.svg"
)]

use std::cell::Cell;
use std::rc::Rc;
use velt_core::{Color, Point, Rect};

use velt_ui::*;

mod bars;
mod carousel;
mod color;
mod command;
mod data_table;
mod date;
mod date_range;
mod display;
mod extras;
mod glyphs;
mod inputs;
mod menu;
mod nav;
mod otp;
mod overlays;
mod pickers;
mod property_grid;
mod resizable;
mod sidebar;
mod sliders;
mod time;
mod toast;

pub use bars::{
    NavItem, menubar, nav_link, navigation_menu, status_bar, status_indicator, status_item, toolbar, toolbar_button,
    toolbar_separator, toolbar_toggle,
};
pub use carousel::{Carousel, carousel};
pub use color::{color_input, color_panel, color_panel_with, color_picker, color_swatch, color_swatches};
pub use command::{CommandItem, command, command_dialog};
pub use data_table::{Column, DataTable, SelectionMode, SortDir, Table, TableState, table, use_table_state};
pub use date::{Date, month_label, weekday_label};
#[allow(deprecated)]
pub use date::{month_name, weekday_short};
pub use date_range::{DateRange, calendar_range, date_range_picker};
pub use display::{chip, chip_list, chip_removable, empty_state, tag_input};
pub use extras::{
    AlertDialog, DropZone, InputGroup, Toggle, alert_dialog, avatar_group, blockquote, button_group,
    button_group_vertical, collapsible, drop_zone, input_group, kbd_group, lead, progress_circle, separator_vertical,
    toggle_button,
};
pub use glyphs::{Glyph, Symbol, glyph, star};
pub use inputs::{
    number_input, number_input_labeled, radio_cards, radio_group, rating, rating_display, stepper, stepper_labeled,
    toggle_group, toggle_group_icons, toggle_group_multi,
};
pub use menu::{MenuEntry, context_menu, context_menu_at, dropdown_menu, dropdown_menu_with};
pub use nav::{TreeNode, breadcrumb, pagination, steps, steps_detailed, tree_view};
pub use otp::{InputOtp, input_otp};
pub use overlays::{Sheet, SheetSide, hover_card};
#[allow(deprecated)]
pub use overlays::{drawer, sheet, sheet_with_size};
pub use pickers::{calendar, combobox, date_picker};
pub use property_grid::PropertyGrid;
pub use resizable::{Pane, Resizable, resizable_h, resizable_v};
pub use sidebar::{Item, Sidebar, SidebarItem, item, sidebar, sidebar_trigger};
pub use sliders::{slider_range, slider_with};
pub use time::{Time, TimePicker, time_picker};
#[allow(deprecated)]
pub use toast::toaster;
pub use toast::{
    Toast, ToastId, ToastKind, ToastPlacement, ToasterStyle, dismiss_all_toasts, dismiss_toast, set_toaster_style,
    toast, toast_error, toast_info, toast_loading, toast_success, toast_warning, toaster_style, update_toast,
};

/// Rückruf ohne Argumente (Menüpunkt, Toast-Aktion …).
pub(crate) type Action = Rc<dyn Fn()>;

/// Rückruf mit Text (Eingabe abgeschickt, Code vollständig …).
pub(crate) type TextAction = Rc<dyn Fn(&str)>;

// ------------------------------------------------------------------ Eingebaute Texte (i18n)

thread_local! {
    /// Die Kataloge des Kits sind in diesem Thread geladen.
    static LOCALES: Cell<bool> = const { Cell::new(false) };
}

/// Eingebauter Text des Kits in der Sprache der Oberfläche (`kit.*`, `date.*`).
///
/// Die Kataloge liegen in `locales/` und werden beim ersten Aufruf geladen. Texte, die eine App
/// schon selbst übersetzt hat, bleiben dabei stehen; fehlt ein Text in der aktiven Sprache,
/// gilt Englisch. Die Sprache wechselt zur Laufzeit mit `set_locale(..)`.
pub(crate) fn tr(key: &str) -> String {
    load_locales();
    velt_ui::i18n::tr(key)
}

/// Eingebauter Text in Ein- oder Mehrzahl (`key.one`, `key.other`; `{n}` im Zahlenformat der Sprache).
pub(crate) fn tr_n(key: &str, n: i64) -> String {
    load_locales();
    velt_ui::i18n::tr_n(key, n)
}

fn load_locales() {
    LOCALES.with(|loaded| {
        if !loaded.replace(true) {
            let _ = velt_ui::i18n::load_default_translations("en", include_str!("../locales/en.txt"));
            let _ = velt_ui::i18n::load_default_translations("de", include_str!("../locales/de.txt"));
        }
    });
}

// ------------------------------------------------------------------ Tastatur-Besitz

thread_local! {
    /// Welche Kit-Komponente gerade Pfeiltasten & Co. bekommt (zuletzt angeklickt).
    static KEY_OWNER: Cell<u64> = const { Cell::new(0) };
}

/// Diese Komponente bekommt ab jetzt Pfeiltasten (Baum, Kalender, Radio-Gruppe …).
pub(crate) fn claim_keys(id: u64) {
    KEY_OWNER.with(|k| k.set(id));
}

/// Gehören die Pfeiltasten gerade dieser Komponente?
pub(crate) fn owns_keys(id: u64) -> bool {
    id != 0 && KEY_OWNER.with(|k| k.get() == id)
}

// ------------------------------------------------------------------ Gemeinsame Bausteine

/// Fokus-Ring wie bei den Basis-Buttons (`ring-2 ring-ring/45`).
pub(crate) fn focus_ring(e: Element, t: Theme) -> Element {
    let c = t.ring.fade(0.45);
    e.focused(move |v| v.ring(2.0, c))
}

/// Fokus-Ring **und** Tastatur-Besitz: Erreicht man das Element per Tab, gehören die
/// Pfeiltasten ab dann dieser Komponente – genau wie nach einem Klick hinein.
pub(crate) fn keyboard_focus(e: Element, owner: u64, t: Theme) -> Element {
    let c = t.ring.fade(0.45);
    e.focusable().focused(move |v| {
        if !owns_keys(owner) {
            claim_keys(owner);
            // Sichtbare Tastatur-Markierung (aktive Zeile, Zelle …) beim nächsten Frame zeigen.
            request_rebuild();
        }
        v.ring(2.0, c)
    })
}

/// Element nicht per Tab erreichbar machen (z. B. unsichtbare Klickflächen).
pub(crate) fn no_tab(e: Element) -> Element {
    e.no_focus()
}

/// Schwebende Fläche für Menüs, Listen & Popover (`bg-popover border shadow-lg rounded-lg`).
pub(crate) fn surface(t: Theme) -> Element {
    col()
        .p(4.0)
        .bg(t.popover)
        .color(t.popover_foreground)
        .squircle(t.radius_lg())
        .hairline(t.elevated_border())
        .shadows(t.shadow_lg())
        .opaque()
}

/// Standard-Einblendung für Menüs & Popover.
pub(crate) const POP_IN: Enter = Enter { opacity: 0.0, scale: 0.96, offset: Point { x: 0.0, y: 4.0 } };

/// Portal mit ausdrücklicher Modalität. `viewport_portal` ist immer modal (Fokus-Falle,
/// a11y-Baum zeigt nur dieses Portal) – richtig für Sheets, falsch für den Toaster und die
/// Klick-außen-Ebene. Menüs & Listen sind dagegen modal, obwohl sie verankert sind.
fn portal_spec(anchor: Anchor, placement: Placement, offset: f32, modal: bool, content: Element) -> Element {
    match anchor {
        Anchor::Viewport => viewport_portal(content),
        Anchor::Point(p) => point_portal(p, content),
        _ => anchored_portal(placement, offset, content),
    }
    .modal(modal)
}

/// Fenster-füllende Ebene **ohne** Fokus-Falle (Toaster, Klick-außen-Fläche).
pub(crate) fn passive_layer(content: Element) -> Element {
    portal_spec(Anchor::Viewport, Placement::BottomStart, 0.0, false, content)
}

/// Verankertes Popover **mit** Fokus-Falle: Tab bleibt im Menü, der a11y-Baum zeigt nur
/// das Menü, beim Schließen kehrt der Fokus zum Auslöser zurück.
pub(crate) fn modal_anchored(placement: Placement, offset: f32, content: Element) -> Element {
    portal_spec(Anchor::Parent, placement, offset, true, content)
}

/// Wie [`modal_anchored`], aber an einer Fensterkoordinate (Kontextmenü).
pub(crate) fn modal_point(pos: Point, content: Element) -> Element {
    portal_spec(Anchor::Point(pos), Placement::BottomStart, 2.0, true, content)
}

/// Unsichtbare Fläche über dem ganzen Fenster: ein Klick (oder Rechtsklick) außerhalb
/// des Overlays schließt es. Muss **vor** dem Overlay-Portal eingehängt werden.
pub(crate) fn dismiss_layer(on_press: impl Fn(&EventCx) + 'static, on_context: impl Fn(&EventCx) + 'static) -> Element {
    passive_layer(
        div()
            .full()
            .opaque()
            .cursor(Cursor::Default)
            .on_press(on_press)
            .on_context_menu(on_context)
            .name("DismissLayer"),
    )
}

/// Ziel-Rechteck enthält Punkt (für „Rechtsklick erneut im selben Bereich“).
pub(crate) fn rect_has(r: Rect, p: Point) -> bool {
    r.w > 0.0 && r.contains(p)
}

/// Deckende Mischfarbe (vermeidet Säume, wenn Flächen überlappend gezeichnet werden).
pub(crate) fn solid_mix(a: Color, b: Color, t: f32) -> Color {
    let c = a.mix(b, t);
    c.with_alpha(1.0)
}

/// Kleiner Ghost-Icon-Button (Schließen, Vor/Zurück …).
pub(crate) fn ghost_square(size: f32, child: Element, t: Theme) -> Element {
    let (hover, fg) = (t.accent, t.accent_foreground);
    let el = stack()
        .square(size)
        .center()
        .squircle(t.radius_sm().max(5.0))
        .bg(Color::TRANSPARENT)
        .color(t.muted_foreground)
        .transition(velt_core::Spring::SNAPPY)
        .hover(move |v| v.bg(hover).color(fg))
        .active(|v| v.scale(0.94))
        .cursor(Cursor::Pointer)
        .child(child);
    focus_ring(el, t)
}
