//! # velt-ui
//!
//! Deklarative UI auf eigener GPU-Engine:
//! - Builder-API (`row()`, `col()`, `text()`, …) mit eigenem Flex-Layout
//! - Zustand über `Signal<T>` – nur bei Änderungen wird neu gebaut
//! - Jede Eigenschaft per Feder animierbar, inkl. Layout-Animationen (FLIP)
//! - Hover/Press/Fokus-Varianten, Scroll mit Momentum & Gummiband, Textfelder
//! - Widget-Kit + Design-Tokens (OKLCH) + Inspector (⌘⇧I)

pub mod charts;
mod clipboard;
mod component;
mod element;
mod icons;
mod image;
mod input;
mod inspector;
mod layout;
#[macro_use]
mod macros;
mod overlay;
mod paint;
mod state;
mod style;
mod theme;
mod tw;
mod tw_palette;
mod ui;
pub mod widgets;

pub use charts::{area_chart, bar_chart, donut_chart, line_chart, ring_gauge, sparkline_curve};

pub use component::{memo, state_count, use_id, use_state, with_key};
pub use element::{Element, Enter, Handlers, IntoText, canvas, col, div, grid, row, scroll, spacer, stack, text, virtual_list};
pub use icons::{Icon, IconSpec, icon};
pub use image::{ImageFit, ImageSpec, image_rgba};
pub use input::{
    ControlsSide, DragPhase, EventCx, Key, KeyEvent, Modifiers, MouseButton, ScrollPhase, WindowAction, WindowMetrics,
};
pub use overlay::{Anchor, Placement, PortalSpec, anchored_portal, point_portal, portal, viewport_portal};
pub use paint::CanvasCx;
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
    Cx, FrameStats, Ui, request_frame, request_rebuild, set_timeout, toggle_inspector, window_action, window_metrics,
};
