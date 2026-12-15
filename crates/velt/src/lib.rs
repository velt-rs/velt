//! # Velt
//!
//! **GPU-native desktop UI in pure Rust.** No WebView, no JavaScript, no Electron: Velt ships its
//! own renderer (SDF squircles, analytic shadows, frosted glass), its own flex/grid layout and
//! spring animations on every property — and draws nothing while idle (0 % CPU).
//!
//! - **One builder API.** `col()`, `row()`, `text()`, `button_primary()` … all return an
//!   [`Element`](prelude::Element). Chain methods (`.p(16.0).gap(8.0)`) or Tailwind classes
//!   (`.tw("p-4 gap-2 rounded-lg bg-card")`) to style it.
//! - **Signals instead of callbacks soup.** [`Signal<T>`](prelude::Signal) is an 8-byte `Copy`
//!   handle: move it into any click handler, change it, and the view is rebuilt in the next frame.
//!   Hooks keep the rest next to the UI that uses it: `use_state` for local state, `use_memo`
//!   for expensive derived values, `use_resource` to load data on a background thread.
//! - **Build your own components.** Compose elements and style them with OKLCH design tokens
//!   in light and dark mode. Enable the optional `kit` feature for toasts, menus, date pickers,
//!   sheets and more.
//! - **Made to be driven by AI agents.** Every Velt app can render itself headless, click through
//!   a script with assertions and dump its UI tree as JSON — no test harness needed.
//!
//! ## Hello, Velt
//!
//! ```rust,no_run
//! use velt::prelude::*;
//!
//! fn main() {
//!     // App-wide state: create signals once, before the window opens.
//!     let count = Signal::new(0);
//!
//!     App::new(move |_cx| {
//!         // The view function runs again after every signal change.
//!         col()
//!             .full()
//!             .center()
//!             .gap(16.0)
//!             .child(text(format!("Clicked {} times", count.get())).font_size(28.0).semibold())
//!             .child(button_primary("Click me").test_id("inc").on_click(move |_| count.update(|n| *n += 1)))
//!     })
//!     .title("Hello Velt")
//!     .size(480.0, 320.0)
//!     .run();
//! }
//! ```
//!
//! `cargo run` opens the window. The same binary also runs headless — this is how agents and CI
//! check a UI without looking at the screen:
//!
//! ```text
//! cargo run -- --screenshot shot.png --script "click-id inc; click-id inc; assert-text Clicked 2 times"
//! ```
//!
//! ## The guide
//!
//! The [`guide`] is part of this crate. Its code samples are doctested with the features they use.
//!
//! | Chapter | What you learn |
//! |---|---|
//! | [Quickstart](guide::quickstart) | Install, create a project, run, screenshot |
//! | [Mental model](guide::mental_model) | View function → element tree → layout → GPU scene; what triggers rebuilds |
//! | [Layout and styling](guide::layout_and_styling) | Stacks, sizing, spacing, the full `.tw()` table |
//! | [Components](guide::components) | Own components, hooks, keys, `memo` |
//! | [Widgets catalog](guide::widgets_catalog) | Every built-in widget and kit component |
//! | [State and data](guide::state_and_data) | Signals, `use_memo`, `use_resource`, background work, timers |
//! | [Routing, forms, i18n](guide::routing_forms_i18n) | `Router`, `use_form`, translations |
//! | [Theming and motion](guide::theming_and_motion) | Themes, dark mode, springs, enter animations |
//! | [Text input and accessibility](guide::text_input_and_accessibility) | Inputs, focus, keys, screen readers |
//! | [Testing and headless](guide::testing_and_headless) | Script language, screenshots, `--dump-tree`, CI |
//! | [CLI](guide::cli) | Every `velt` command and flag |
//! | [Packaging and updates](guide::packaging_and_updates) | `.app`/`.dmg`, signing, delta updates |
//! | [Recipes](guide::recipes) | 20+ copy-paste solutions |
//! | [Troubleshooting](guide::troubleshooting) | Compiler errors, runtime mistakes, performance |
//! | [API index](guide::api_index) | Every prelude item in one line |
//! | [Desktop integration](guide::desktop_integration) | Tray, notifications, single instance, deep links, global shortcuts, autostart, window state, dialogs |
//! | [Images and vector graphics](guide::images_and_vector) | PNG/JPEG/GIF/WebP, SVG, Lucide icons, vector paths |
//! | [Multiple windows](guide::multiple_windows) | `open_window`, settings and document windows, closing, devtools and tests |
//!
//! ## Crate features
//!
//! | Feature | Default | Adds |
//! |---|---|---|
//! | `a11y` | yes | Screen reader support (AccessKit) |
//! | `kit` | no | The component kit (`velt::kit`): toasts, menus, combobox, calendar, sheets … |
//! | `fallback-font` | yes | Built-in Inter (~300 KB, OFL) used only when the system has no usable font |
//! | `cloud` | no | `cloud::http_get`, `cloud::http_post_json`, JSON prefs (`cloud::pref_get_str` …) |
//! | `updater` | no | Signed Ed25519 + bsdiff delta updater (`App::updater`, `update_status()` …) |
//! | `secrets` | no | API keys and tokens in the OS keychain (`velt::secrets`) |
//! | `dialogs` | yes | Native file, folder and message dialogs on macOS, Windows and Linux (`os::FileDialog`, `os::confirm` …) |
//! | `window-state` | yes | Remember window size, position and maximized state (`App::remember_window_state`) |
//! | `tray` | no | Tray / menu bar icon with menu (`App::tray`, `os::Tray`) |
//! | `notifications` | no | Native notifications with an action button (`os::notify`, `os::Notification`) |
//! | `single-instance` | no | A second launch hands its arguments to the running app (`App::single_instance`) |
//! | `deep-link` | no | Custom URL schemes `myapp://…` (`App::on_open_url`, `os::register_url_scheme`) |
//! | `global-shortcut` | no | System-wide keyboard shortcuts (`App::global_shortcut`) |
//! | `autostart` | no | Launch at login (`os::set_autostart`) |
//! | `desktop` | no | All of the desktop integration above |
//! | `vector` | no | Vector paths in `canvas` (`VectorPath`, `fill_path`, `stroke_path`) |
//! | `svg` | no | `svg(…)`, `svg_file(…)`, SVG in `image_*`, own SVG icons (`Icon::svg`); includes `vector` |
//! | `icons` | no | The Lucide icon set (2000+ icons) as `lucide::house()` …; includes `svg` |
//! | `gif` | no | GIF images, animated ones included |
//! | `webp` | no | WebP images (lossy, lossless, animated) |
//! | `media` | no | `svg` + `icons` + `gif` + `webp` |
//! | `clipboard-image` | no | Images on the clipboard: `clipboard::image()`, `clipboard::set_image(..)` (paste a screenshot) |
//! | `full` | no | `kit` + `cloud` + `updater` + `secrets` + `media` + `desktop` + `clipboard-image` |
//! | `testing` | no | UI tests with `cargo test` (`velt::testing`) — enable it under `[dev-dependencies]` |
//!
//! ## Crate map
//!
//! `use velt::prelude::*;` is all an app needs. The building blocks are re-exported for advanced use:
//! [`core`] (signals, springs, colors, geometry), [`ui`] (elements, layout,
//! widgets, theme, router, forms, i18n), `kit` (extra components, feature `kit`),
//! [`render`] (wgpu renderer), [`text_engine`] (text shaping),
//! `update` (delta updates, feature `updater`) and `testing` (UI tests, feature `testing`).
//!
//! ## For AI coding agents
//!
//! - `velt docs` prints this guide in the terminal; `velt docs --search "<words>"` finds the right
//!   section, `velt docs --llms` prints everything at once.
//! - The whole guide as one plain-text file: <https://velt.edgarkessler.de/llms-full.txt>
//!   (index: <https://velt.edgarkessler.de/llms.txt>).
//! - Projects created with `velt new` contain an `AGENTS.md` with the most important rules.

#![doc(
    html_logo_url = "https://velt.edgarkessler.de/assets/brand/mark.svg",
    html_favicon_url = "https://velt.edgarkessler.de/favicon.svg"
)]

pub use velt_core as core;
/// Per-OS user folders (config, data, state, cache) and crash-safe `write_atomic`.
pub use velt_core::paths;
#[cfg(feature = "kit")]
pub use velt_kit as kit;
pub use velt_render as render;
#[cfg(feature = "secrets")]
pub use velt_shell::secrets;
pub use velt_shell::{App, cloud, os, spawn_bg, wake_ui};
#[cfg(feature = "updater")]
pub use velt_shell::{
    UpdateStatus, auto_download_enabled, check_for_updates, dismiss_update, install_update, relaunch_app,
    set_auto_download, update_configured, update_current_version, update_status,
};
/// UI tests with plain `cargo test`: [`TestApp`](testing::TestApp) clicks, types and checks a
/// headless app; tree and image snapshots. Feature `testing`, meant for `[dev-dependencies]`.
#[cfg(feature = "testing")]
pub use velt_testing as testing;
pub use velt_text as text_engine;
pub use velt_ui as ui;
/// Native window handles (raw-window-handle 0.6) – what
/// [`WindowHandle::raw_window_handle`](ui::WindowHandle::raw_window_handle) returns.
pub use velt_ui::raw_window_handle;
#[cfg(feature = "updater")]
pub use velt_update as update;

pub mod guide;

/// Everything a Velt app needs: `use velt::prelude::*;`
///
/// Contains the element builders, core widgets (plus the components with feature `kit`),
/// signals, hooks, theme functions, router, forms and i18n. One-line descriptions of every
/// item: [`guide::api_index`].
pub mod prelude {
    pub use velt_core::{Color, Corners, Edges, Point, Rect, Signal, Size, Spring};
    pub use velt_shell::{App, cloud, os, spawn_bg, wake_ui};
    #[cfg(feature = "updater")]
    pub use velt_shell::{
        UpdateStatus, auto_download_enabled, check_for_updates, dismiss_update, install_update, relaunch_app,
        set_auto_download, update_configured, update_current_version, update_status,
    };
    pub use velt_text::{FontFamily, TextAlign};
    pub use velt_ui::{
        A11yAction, A11yNode, A11yTree, GpuInfo, ResizeSample, ResizeStats, Role, StartupPhase, gpu_info, report_error,
        resize_stats, set_error_hook, startup_phases,
    };
    // Bilder & Vektorgrafik.
    #[cfg(feature = "icons")]
    pub use velt_ui::lucide;
    #[cfg(feature = "vector")]
    pub use velt_ui::{Stroke, StrokeCap, StrokeJoin, VectorPath};
    pub use velt_ui::{image_bytes, image_data, image_file, image_loader};
    #[cfg(feature = "svg")]
    pub use velt_ui::{svg, svg_bytes, svg_file};
    // Navigation, Formulare & Übersetzungen; Zwischenablage.
    pub use velt_ui::clipboard;
    pub use velt_ui::i18n;
    pub use velt_ui::t;
    pub use velt_ui::widgets::*;
    pub use velt_ui::{
        ActionEvent, Align, Anchor, Background, BaseColor, CanvasCx, Chord, ChordKey, ControlsSide, Cursor, Cx,
        Direction, DragPhase, Effect, Element, Enter, EventCx, Exit, FrameStats, HAIRLINE, Icon, ImageFit,
        InputHandler, InputHandlerRef, IntoText, Justify, Key, KeyBinding, KeyEvent, KeyScheme, KeyStyle, Keymap,
        Length, Mark, Modifiers, Placement, Resource, ResourceState, ScrollHandle, Shadow, Theme, ThemeMode, Timer,
        TimerHandle, Visual, WindowAction, WindowMetrics, anchored_portal, base_color, bind_action, bind_action_in,
        canvas, clear_keymap, col, div, focus, focus_end, grid, icon, image_frames, image_rgba, is_dark, key_style,
        keymap, memo, palette, paste_instead, point_portal, portal, raw_input, request_frame, request_rebuild, row,
        scroll, scroll_x, set_base_color, set_dark, set_interval, set_key_style, set_keymap, set_system_dark,
        set_theme, set_theme_instant, set_theme_mode, set_theme_recipe, set_timeout, shared_input, shortcut_text,
        sides, spacer, stack, target_theme, text, theme, theme_mode, toggle_inspector, use_id, use_memo, use_resource,
        use_scroll_handle, use_state, use_timer, viewport_portal, virtual_list, virtual_list_measured,
        watch_theme_file, window_action, window_metrics, with_key,
    };
    pub use velt_ui::{
        Form, Router, Rule, form_valid, format_number, locale, parse_number, set_locale, tr, tr_n, use_form, validate,
    };
    pub use velt_ui::{card_box, hstack, vstack, zstack};
    // Arbeit in `use_resource` früh beenden, wenn ihr Ergebnis nicht mehr gebraucht wird.
    pub use velt_ui::resource_cancelled;
    // Weitere Fenster.
    pub use velt_ui::{Window, WindowHandle, current_window, open_window};
    // Suche im Text einer Scroll-Fläche (⌘F).
    pub use velt_ui::{FindHandle, use_find};
    // Komponenten-Kit (Feature `kit`, Paket `velt-kit`) – explizit, damit nichts mehrdeutig wird.
    #[cfg(feature = "kit")]
    pub use velt_kit::{
        AlertDialog, Carousel, Column, CommandItem, DataTable, Date, DateRange, DropZone, Glyph, InputGroup, InputOtp,
        Item, MenuEntry, NavItem, Pane, PropertyGrid, Resizable, SelectionMode, Sheet, SheetSide, Sidebar, SidebarItem,
        SortDir, Symbol, Table, TableState, Time, TimePicker, Toast, ToastId, ToastKind, ToastPlacement, ToasterStyle,
        Toggle, TreeNode, alert_dialog, avatar_group, blockquote, breadcrumb, button_group, button_group_vertical,
        calendar, calendar_range, carousel, chip, chip_list, chip_removable, collapsible, color_input, color_panel,
        color_panel_with, color_picker, color_swatch, color_swatches, combobox, command, command_dialog, context_menu,
        context_menu_at, date_picker, date_range_picker, dismiss_all_toasts, dismiss_toast, drop_zone, dropdown_menu,
        dropdown_menu_with, empty_state, glyph, hover_card, input_group, input_otp, item, kbd_group, lead, menubar,
        nav_link, navigation_menu, number_input, number_input_labeled, pagination, progress_circle, radio_cards,
        radio_group, rating, rating_display, resizable_h, resizable_v, separator_vertical, set_toaster_style, sidebar,
        sidebar_trigger, slider_range, slider_with, star, status_bar, status_indicator, status_item, stepper,
        stepper_labeled, steps, steps_detailed, table, tag_input, time_picker, toast, toast_error, toast_info,
        toast_loading, toast_success, toast_warning, toggle_button, toggle_group, toggle_group_icons,
        toggle_group_multi, toolbar, toolbar_button, toolbar_separator, toolbar_toggle, tree_view, update_toast,
        use_table_state,
    };
    #[cfg(feature = "kit")]
    #[allow(deprecated)]
    pub use velt_kit::{drawer, sheet, sheet_with_size, toaster};
}

// Hilfsmakros für die Guide-Doctests: Beispiele, die ein optionales Feature brauchen, werden nur
// mit diesem Feature übersetzt (`cargo test --all-features`) und sind sonst leer. In der
// gerenderten Doku stehen die Aufrufe auf versteckten `# `-Zeilen, `scripts/build-llms.sh`
// entfernt sie für llms-full.txt und `velt docs`.

#[doc(hidden)]
#[macro_export]
#[cfg(feature = "cloud")]
macro_rules! __doc_cloud {
    ($($t:tt)*) => { $($t)* };
}

#[doc(hidden)]
#[macro_export]
#[cfg(not(feature = "cloud"))]
macro_rules! __doc_cloud {
    ($($t:tt)*) => {};
}

#[doc(hidden)]
#[macro_export]
#[cfg(feature = "updater")]
macro_rules! __doc_updater {
    ($($t:tt)*) => { $($t)* };
}

#[doc(hidden)]
#[macro_export]
#[cfg(not(feature = "updater"))]
macro_rules! __doc_updater {
    ($($t:tt)*) => {};
}

#[doc(hidden)]
#[macro_export]
#[cfg(feature = "secrets")]
macro_rules! __doc_secrets {
    ($($t:tt)*) => { $($t)* };
}

#[doc(hidden)]
#[macro_export]
#[cfg(not(feature = "secrets"))]
macro_rules! __doc_secrets {
    ($($t:tt)*) => {};
}

#[doc(hidden)]
#[macro_export]
#[cfg(feature = "media")]
macro_rules! __doc_media {
    ($($t:tt)*) => { $($t)* };
}

#[doc(hidden)]
#[macro_export]
#[cfg(feature = "testing")]
macro_rules! __doc_testing {
    ($($t:tt)*) => { $($t)* };
}

#[doc(hidden)]
#[macro_export]
#[cfg(not(feature = "media"))]
macro_rules! __doc_media {
    ($($t:tt)*) => {};
}

#[doc(hidden)]
#[macro_export]
#[cfg(not(feature = "testing"))]
macro_rules! __doc_testing {
    ($($t:tt)*) => {};
}

#[doc(hidden)]
#[macro_export]
#[cfg(feature = "kit")]
macro_rules! __doc_kit {
    ($($t:tt)*) => { $($t)* };
}

#[doc(hidden)]
#[macro_export]
#[cfg(not(feature = "kit"))]
macro_rules! __doc_kit {
    ($($t:tt)*) => {};
}

#[doc(hidden)]
#[macro_export]
#[cfg(feature = "desktop")]
macro_rules! __doc_desktop {
    ($($t:tt)*) => { $($t)* };
}

#[doc(hidden)]
#[macro_export]
#[cfg(not(feature = "desktop"))]
macro_rules! __doc_desktop {
    ($($t:tt)*) => {};
}
