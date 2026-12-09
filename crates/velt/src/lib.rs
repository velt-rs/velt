//! # Velt
//!
//! GPU-native Desktop-UI in reinem Rust – kein WebView, kein JavaScript, kein Electron.
//! Eigener Renderer (SDF-Squircles, analytische Schatten, Milchglas), eigenes Layout,
//! Feder-Animationen auf jeder Eigenschaft, 0 % CPU im Leerlauf.
//!
//! ```ignore
//! use velt::prelude::*;
//!
//! fn main() {
//!     let count = Signal::new(0);
//!     App::new(move |_cx| {
//!         col().p(32.0).gap(12.0)
//!             .child(title(format!("Klicks: {}", count.get())))
//!             .child(button_primary("+1").on_click(move |_| count.update(|n| *n += 1)))
//!     })
//!     .title("Zähler")
//!     .run();
//! }
//! ```

pub use velt_core as core;
pub use velt_render as render;
pub use velt_shell::{App, cloud, os, wake_ui};
#[cfg(feature = "updater")]
pub use velt_shell::{
    UpdateStatus, auto_download_enabled, check_for_updates, dismiss_update, install_update, relaunch_app,
    set_auto_download, update_configured, update_current_version, update_status,
};
pub use velt_text as text_engine;
pub use velt_ui as ui;
#[cfg(feature = "updater")]
pub use velt_update as update;

pub mod prelude {
    pub use velt_core::{Color, Corners, Edges, Point, Rect, Signal, Size, Spring};
    pub use velt_shell::{App, cloud, os, wake_ui};
    #[cfg(feature = "updater")]
    pub use velt_shell::{
        UpdateStatus, auto_download_enabled, check_for_updates, dismiss_update, install_update, relaunch_app,
        set_auto_download, update_configured, update_current_version, update_status,
    };
    pub use velt_text::{FontFamily, TextAlign};
    pub use velt_ui::widgets::*;
    pub use velt_ui::{card_box, hstack, vstack, zstack};
    pub use velt_ui::{
        Align, Anchor, Background, BaseColor, CanvasCx, ControlsSide, Cursor, Cx, Direction, DragPhase, Effect, Element,
        Enter, EventCx, FrameStats, HAIRLINE, Icon, ImageFit, IntoText, Justify, Key, KeyEvent, Length, Modifiers,
        Placement, Shadow, Theme, ThemeMode, Visual, WindowAction, WindowMetrics, anchored_portal, base_color, canvas,
        col, div, grid, icon, image_rgba, is_dark, memo, palette, point_portal, portal, request_frame, request_rebuild,
        row, scroll, set_base_color, set_dark, set_system_dark, set_theme, set_theme_instant, set_theme_mode,
        set_theme_recipe, set_timeout, sides, spacer, stack, target_theme, text, theme, theme_mode, toggle_inspector,
        use_id, use_state, viewport_portal, virtual_list, watch_theme_file, window_action, window_metrics, with_key,
    };
}
