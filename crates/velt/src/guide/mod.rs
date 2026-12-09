//! # The Velt guide
//!
//! Everything you need to build desktop apps with Velt, chapter by chapter. Every Rust sample is
//! compiled as a doctest, so the code you see here works with this exact version of Velt.
//!
//! New to Velt? Read [Quickstart](crate::guide::quickstart) and
//! [Mental model](crate::guide::mental_model) first, then jump to the
//! [Recipes](crate::guide::recipes) when you need something concrete.
//!
//! | # | Chapter | What you learn |
//! |---|---|---|
//! | 1 | [Quickstart](crate::guide::quickstart) | Install the CLI, create a project, run it, take a headless screenshot |
//! | 2 | [Mental model](crate::guide::mental_model) | View function → element tree → layout → GPU scene; what triggers a rebuild |
//! | 3 | [Layout and styling](crate::guide::layout_and_styling) | Stacks, sizing, spacing, colors, typography and the full `.tw()` class table |
//! | 4 | [Components](crate::guide::components) | Own components, composition, hooks (`use_state` …), keys, `memo` |
//! | 5 | [Widgets catalog](crate::guide::widgets_catalog) | Every built-in widget and kit component with a short example |
//! | 6 | [State and data](crate::guide::state_and_data) | Signals, derived values (`use_memo`), loading data (`use_resource`), timers, persistence |
//! | 7 | [Routing, forms and i18n](crate::guide::routing_forms_i18n) | Pages with history, validated forms, translations and number formats |
//! | 8 | [Theming and motion](crate::guide::theming_and_motion) | Themes, dark mode, design tokens, springs, enter and layout animations |
//! | 9 | [Text input and accessibility](crate::guide::text_input_and_accessibility) | Text fields, focus, keyboard shortcuts, screen readers |
//! | 10 | [Testing and headless](crate::guide::testing_and_headless) | UI tests with `cargo test` (`velt::testing`), screenshots, the script language, `--dump-tree`, CI |
//! | 11 | [CLI](crate::guide::cli) | Every `velt` command and flag |
//! | 12 | [Packaging and updates](crate::guide::packaging_and_updates) | `velt bundle` for macOS (`.app`/`.dmg`, signing, notarization), Windows (`.zip`, installer) and Linux (`.tar.gz`, `.deb`, AppImage); signed delta updates |
//! | 13 | [Recipes](crate::guide::recipes) | Copy-paste solutions for common app features |
//! | 14 | [Troubleshooting](crate::guide::troubleshooting) | Compiler errors, runtime mistakes, performance pitfalls |
//! | 15 | [API index](crate::guide::api_index) | Every item of `velt::prelude` with a one-line description |
//! | 16 | [Desktop integration](crate::guide::desktop_integration) | Tray, notifications, single instance, deep links, global shortcuts, launch at login, window state, dialogs |
//! | 17 | [Images and vector graphics](crate::guide::images_and_vector) | PNG, JPEG, GIF, WebP, SVG, Lucide icons and vector paths in `canvas` |
//! | 18 | [Multiple windows](crate::guide::multiple_windows) | `open_window`, settings and document windows, what windows share, closing, devtools and tests |
//!
//! The same text is available offline with `velt docs`, and as one file for language models at
//! <https://velt.edgarkessler.de/llms-full.txt>.
//!
//! The Markdown sources live in `crates/velt/src/guide/`; `scripts/build-llms.sh` turns them into
//! `llms-full.txt` and the copy that `velt docs` prints.

// Die Kapitel sind Markdown-Dateien; jede wird als Doku eines leeren Moduls eingebunden, damit
// docs.rs sie als eigene Seite zeigt und `cargo test --doc` jedes Beispiel übersetzt.
// Die Beispiele benutzen das Komponenten-Kit – ohne Feature `kit` bleiben die Seiten leer.
// Neues Kapitel: Datei anlegen, hier eintragen, `crates/velt-cli/src/docs.rs` ergänzen und
// `scripts/build-llms.sh` laufen lassen (`--check` meldet fehlende Einträge).

macro_rules! chapter {
    ($(#[$meta:meta])* $name:ident, $file:literal) => {
        $(#[$meta])*
        #[cfg_attr(feature = "kit", doc = include_str!($file))]
        #[cfg_attr(not(feature = "kit"), doc = "This chapter needs the default `kit` feature.")]
        pub mod $name {}
    };
}

chapter!(quickstart, "01-quickstart.md");
chapter!(mental_model, "02-mental-model.md");
chapter!(layout_and_styling, "03-layout-and-styling.md");
chapter!(components, "04-components.md");
chapter!(widgets_catalog, "05-widgets-catalog.md");
chapter!(state_and_data, "06-state-and-data.md");
chapter!(routing_forms_i18n, "07-routing-forms-i18n.md");
chapter!(theming_and_motion, "08-theming-and-motion.md");
chapter!(text_input_and_accessibility, "09-text-input-and-accessibility.md");
chapter!(testing_and_headless, "10-testing-and-headless.md");
chapter!(cli, "11-cli.md");
chapter!(packaging_and_updates, "12-packaging-and-updates.md");
chapter!(recipes, "13-recipes.md");
chapter!(troubleshooting, "14-troubleshooting.md");
chapter!(api_index, "15-api-index.md");
chapter!(desktop_integration, "16-desktop-integration.md");
chapter!(images_and_vector, "17-images-and-vector.md");
chapter!(multiple_windows, "18-multiple-windows.md");
