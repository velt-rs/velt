//! UI-Tests für {{name}} mit `velt::testing`: echte Klicks und Tasten gegen die App – ohne
//! Fenster, mit `cargo test` (auch in der CI). Anleitung: `velt docs testing`.
//!
//! - Ziele wie bei `velt devtools`: `"#inc-btn"` (`.test_id(..)`), `"+1"` (sichtbarer Text),
//!   `"role:button:Speichern"`.
//! - Snapshots landen in `tests/snapshots/` – mit einchecken. Absichtlich geändert?
//!   `VELT_UPDATE_SNAPSHOTS=1 cargo test` übernimmt den neuen Stand.

// `velt new` legt diese Datei in jedes Projekt; das Makro wählt die Tests zum Template.
// Eigene Tests einfach unten anfügen: `#[test] fn …() { let mut app = test_app(); … }`.
macro_rules! ui_tests {
    // Jede App: `main()` aus src/main.rs startet hier ohne Fenster (`TestApp::from_main`).
    // Beginnt main.rs einmal mit `//!` oder `#![…]`, geht `include!` nicht mehr – dann dort
    // `pub fn main()` schreiben und hier `#[path = "../src/main.rs"] mod app;` + `app::main`.
    (@app) => {
        include!("../src/main.rs");

        use velt::testing::{TestApp, assert_tree_snapshot};

        fn test_app() -> TestApp {
            TestApp::from_main(main)
        }

        #[test]
        fn startet_ohne_fehler() {
            let mut app = test_app();
            app.assert_no_errors();
            assert_tree_snapshot!(app, "start");
        }
    };
    // Plugins haben kein `src/main.rs`; ihre Komponenten testet `TestApp::new(|_cx| …)`
    // (dafür `velt` unter [dev-dependencies] mit `features = ["testing"]`).
    ("plugin") => {};
    ("minimal") => {
        ui_tests!(@app);

        #[test]
        fn zaehler_zaehlt() {
            let mut app = test_app();
            app.assert_text("Klicks:", "Klicks: 0");
            app.click("#inc-btn").click("+1");
            app.assert_text("Klicks:", "Klicks: 2");
            assert_tree_snapshot!(app, "zwei-klicks");
            app.click("Reset");
            app.assert_text("Klicks:", "Klicks: 0");
        }
    };
    ($template:literal) => {
        ui_tests!(@app);
    };
}

ui_tests!("{{template}}");
