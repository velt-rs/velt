//! # velt-ui
//!
//! Deklarative UI auf eigener GPU-Engine:
//! - Builder-API (`row()`, `col()`, `text()`, …) mit eigenem Flex-Layout
//! - Zustand über `Signal<T>` – nur bei Änderungen wird neu gebaut
//! - Jede Eigenschaft per Feder animierbar, inkl. Layout-Animationen (FLIP)
//! - Hover/Press/Fokus-Varianten, Scroll mit Momentum & Gummiband, Textfelder
//! - Widget-Kit + Design-Tokens (OKLCH) + Inspector (⌘⇧I)

pub mod a11y;
pub mod charts;
mod clipboard;
mod component;
mod element;
pub mod form;
pub mod i18n;
mod icons;
mod image;
mod input;
mod inspector;
pub mod kit;
mod layout;
#[macro_use]
mod macros;
mod overlay;
mod paint;
pub mod router;
mod state;
mod style;
mod theme;
mod tw;
mod tw_palette;
mod ui;
pub mod widgets;

pub use a11y::{A11yAction, A11yNode, A11yTree, Role};
pub use charts::{area_chart, bar_chart, donut_chart, line_chart, ring_gauge, sparkline_curve};
pub use kit::{
    Date, Glyph, MenuEntry, SheetSide, Toast, ToastId, ToastKind, TreeNode, breadcrumb, calendar, chip, chip_list,
    chip_removable, combobox, context_menu, context_menu_at, date_picker, dismiss_all_toasts, dismiss_toast, drawer,
    dropdown_menu, dropdown_menu_with, empty_state, glyph, hover_card, number_input, pagination, radio_cards,
    radio_group, rating, rating_display, sheet, sheet_with_size, star, stepper, steps, steps_detailed, tag_input,
    toast, toast_error, toast_info, toast_loading, toast_success, toast_warning, toaster, toggle_group,
    toggle_group_icons, toggle_group_multi, tree_view, update_toast,
};

pub use component::{memo, state_count, use_id, use_state, with_key};
pub use element::{
    Element, Enter, Handlers, IntoText, canvas, col, div, grid, row, scroll, spacer, stack, text, virtual_list,
};
pub use form::{Form, Rule, form_valid, use_form, validate};
pub use i18n::{format_number, locale, set_locale, tr, tr_n};
pub use icons::{Icon, IconSpec, icon};
pub use image::{DecodedImage, ImageFit, ImageSpec, MAX_IMAGE_PX, decode_image, image_bytes, image_file, image_rgba};
pub use input::{
    ControlsSide, DragPhase, EventCx, Key, KeyEvent, Modifiers, MouseButton, ScrollPhase, WindowAction, WindowMetrics,
};
pub use overlay::{Anchor, Placement, PortalSpec, anchored_portal, point_portal, portal, viewport_portal};
pub use paint::CanvasCx;
pub use router::Router;
pub use style::{
    Align, Background, Cursor, Direction, Effect, Glass, HAIRLINE, Inset, Justify, LayoutStyle, Length, Shadow,
    TextProps, TextTransform, Visual, sides,
};
pub use theme::{
    BaseColor, Theme, ThemeMode, base_color, is_dark, palette, parse_css_color, set_base_color, set_dark,
    set_system_dark, set_system_dark_instant, set_theme, set_theme_instant, set_theme_mode, set_theme_recipe,
    target_theme, theme, theme_file_error, theme_mode, watch_theme_file,
};
pub use ui::{
    Cx, FrameStats, Ui, report_error, request_frame, request_rebuild, set_error_hook, set_timeout, toggle_inspector,
    window_action, window_metrics,
};

#[cfg(test)]
mod hot_registry_tests {
    /// Jede `hot::str_at`/`hot::f32_at`-Stelle in velt-ui muss im Patch-Register von velt-core stehen,
    /// sonst meldet `velt dev` „neu bauen“ für eine Änderung, die eigentlich live ginge.
    #[test]
    fn every_hot_call_site_is_registered() {
        let sources = [include_str!("element.rs"), include_str!("widgets.rs")];
        let mut missing = Vec::new();
        for src in sources {
            for (marker, is_str) in [("hot::str_at(", true), ("hot::f32_at(", false)] {
                for part in src.split(marker).skip(1) {
                    let Some(q0) = part.find('"') else { continue };
                    let rest = &part[q0 + 1..];
                    let Some(q1) = rest.find('"') else { continue };
                    let func = &rest[..q1];
                    let idx: u8 = rest[q1 + 1..]
                        .trim_start_matches([',', ' '])
                        .chars()
                        .take_while(|c| c.is_ascii_digit())
                        .collect::<String>()
                        .parse()
                        .unwrap_or(255);
                    if !velt_core::hot::is_patchable(func, idx, is_str) {
                        missing.push(format!("{func}#{idx}"));
                    }
                }
            }
        }
        assert!(missing.is_empty(), "nicht registriert: {missing:?}");
    }
}
