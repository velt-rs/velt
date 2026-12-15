//! # velt-ui
//!
//! Deklarative UI auf eigener GPU-Engine:
//! - Builder-API (`row()`, `col()`, `text()`, …) mit eigenem Flex-Layout
//! - Zustand über `Signal<T>` – nur bei Änderungen wird neu gebaut; Hooks `use_state`, `use_memo`,
//!   `use_resource` (Laden im Hintergrund)
//! - Jede Eigenschaft per Feder animierbar, inkl. Layout-Animationen (FLIP)
//! - Hover/Press/Fokus-Varianten, Scroll mit Momentum & Gummiband, Textfelder
//! - Widget-Kit + Design-Tokens (OKLCH) + Inspector (⌘⇧I)

#![doc(
    html_logo_url = "https://velt.edgarkessler.de/assets/brand/mark.svg",
    html_favicon_url = "https://velt.edgarkessler.de/favicon.svg"
)]

pub mod a11y;
pub mod actions;
pub mod charts;
/// Zwischenablage: Text (`get`/`set`), kopierte Dateien (`files`), Bilder (`image`, Feature `clipboard-image`).
pub mod clipboard;
mod component;
mod decode;
pub mod devtools;
mod element;
mod find;
pub mod form;
mod gpu;
pub mod i18n;
mod icons;
mod image;
mod image_cache;
mod input;
mod input_protocol;
mod inspector;
pub mod keys;
mod layout;
mod link;
#[macro_use]
mod macros;
#[cfg(feature = "svg")]
mod icon_hint;
mod overlay;
mod paint;
mod paint_cache;
mod resize;
mod resource;
pub mod router;
mod scroll_handle;
mod startup;
mod state;
mod style;
#[cfg(feature = "svg")]
mod svg;
mod theme;
mod tw;
mod tw_palette;
mod ui;
#[cfg(feature = "vector")]
mod vector;
pub mod widgets;
mod window;

/// Lucide-Icons (ISC-Lizenz, <https://lucide.dev>) als `Icon`: `icon(lucide::house())`.
/// Feature `icons`; nur die benutzten Icons landen im Binary.
#[cfg(feature = "icons")]
pub mod lucide;

pub use a11y::{A11yAction, A11yNode, A11yTree, Role};
pub use charts::{area_chart, bar_chart, donut_chart, line_chart, ring_gauge, sparkline_curve};

pub use actions::{
    ActionEvent, ActionFn, Chord, ChordKey, KeyBinding, Keymap, bind_action, bind_action_in, clear_keymap, keymap,
    set_keymap,
};
pub use component::{
    Timer, memo, state_count, use_id, use_id_at, use_memo, use_spring, use_state, use_timer, with_key,
};
pub use element::{
    ChangeSlot, Element, Enter, Exit, Handlers, IntoText, Mark, canvas, check_handler_return, col, div, grid,
    raw_input, row, scroll, scroll_x, spacer, stack, text, virtual_list, virtual_list_measured,
};
pub use find::{FindHandle, use_find};
pub use form::{Form, Rule, form_valid, parse_number, use_form, validate};
#[doc(hidden)]
pub use gpu::set_gpu_info;
pub use gpu::{GpuInfo, gpu_info};
pub use i18n::{format_number, locale, set_locale, tr, tr_n};
pub use icons::{Icon, IconSpec, SvgIcon, icon};
pub use image::{
    DecodedImage, ImageFit, ImageSpec, MAX_IMAGE_PX, decode_image, decode_image_fit, image_bytes, image_cache_usage,
    image_data, image_file, image_frames, image_loader, image_rgba, is_svg, set_image_cache_budget,
};
pub use input::{
    ControlsSide, DragPhase, EventCx, Key, KeyEvent, KeyScheme, Modifiers, MouseButton, ScrollPhase, WindowAction,
    WindowMetrics,
};
pub use input_protocol::{InputHandler, InputHandlerRef, shared_input};
pub use keys::{KeyStyle, default_key_style_if_unset, key_style, set_key_style, shortcut_text};
pub use link::{clear_link_handler, is_web_link, open_link, set_link_handler, set_url_opener};
pub use overlay::{Anchor, Placement, PortalSpec, anchored_portal, point_portal, portal, viewport_portal};
pub use paint::CanvasCx;
pub use resize::record_resize;
#[doc(hidden)]
pub use resize::{ResizeSample, ResizeStats, resize_stats};
pub use resource::{Resource, ResourceState, resource_cancelled, use_resource};
pub use router::Router;
pub use scroll_handle::{ScrollHandle, use_scroll_handle};
pub use startup::record_startup_phase;
pub use startup::{StartupPhase, startup_phases};
pub use style::{
    Align, Background, Cursor, Direction, Effect, Glass, HAIRLINE, Inset, Justify, LayoutRare, LayoutStyle, Length,
    Shadow, Shimmer, TextProps, TextTransform, Visual, sides,
};
#[cfg(feature = "svg")]
pub use svg::{svg, svg_bytes, svg_file};
pub use theme::{
    BaseColor, Theme, ThemeMode, base_color, is_dark, palette, parse_css_color, set_base_color, set_dark,
    set_system_dark, set_system_dark_instant, set_theme, set_theme_instant, set_theme_mode, set_theme_recipe,
    target_theme, theme, theme_file_error, theme_mode, watch_theme_file,
};
#[doc(hidden)]
pub use ui::next_timer;
#[doc(hidden)]
pub use ui::notify_error_hook;
pub use ui::{
    Cx, FrameStats, TimerHandle, Ui, add_root_layer, focus, focus_end, held_modifiers, paste_instead, report_error,
    request_frame, request_rebuild, set_error_hook, set_interval, set_timeout, toggle_inspector, window_action,
    window_metrics,
};
#[cfg(feature = "vector")]
pub use vector::{Stroke, StrokeCap, StrokeJoin, VectorPath};
pub use window::{Window, WindowHandle, current_window, open_window, raw_window_handle};
#[doc(hidden)]
pub use window::{
    WindowParts, WindowRequest, WindowView, has_window_requests, in_window, open_windows, set_main_always_on_top,
    set_raw_handles, take_window_requests, window_closed,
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
