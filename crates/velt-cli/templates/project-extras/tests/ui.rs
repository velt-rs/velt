//! UI tests for {{name}} with `velt::testing`: real clicks and key presses against the app – no
//! window, just `cargo test` (in CI too). Guide: `velt docs testing`.
//!
//! - Targets work as in `velt devtools`: `"#inc-btn"` (`.test_id(..)`), `"+1"` (visible text),
//!   `"role:button:Save"`.
//! - Snapshots go to `tests/snapshots/` – commit them. Changed on purpose?
//!   `VELT_UPDATE_SNAPSHOTS=1 cargo test` accepts the new state.

// `velt new` puts this file into every project; the macro picks the tests for the template.
// Add your own tests at the bottom: `#[test] fn …() { let mut app = test_app(); … }`.
macro_rules! ui_tests {
    // Every app: `main()` from src/main.rs starts here without a window (`TestApp::from_main`).
    // If main.rs ever starts with `//!` or `#![…]`, `include!` stops working – then write
    // `pub fn main()` there and use `#[path = "../src/main.rs"] mod app;` + `app::main` here.
    (@app) => {
        include!("../src/main.rs");

        use velt::testing::{TestApp, assert_tree_snapshot};

        fn test_app() -> TestApp {
            TestApp::from_main(main)
        }

        #[test]
        fn starts_without_errors() {
            let mut app = test_app();
            app.assert_no_errors();
            assert_tree_snapshot!(app, "start");
        }
    };
    // Plugins have no `src/main.rs`; test their components with `TestApp::new(|_cx| …)`
    // (needs `velt` under [dev-dependencies] with `features = ["testing"]`).
    ("plugin") => {};
    ("minimal") => {
        ui_tests!(@app);

        #[test]
        fn counter_counts() {
            let mut app = test_app();
            app.assert_text("Clicks:", "Clicks: 0");
            app.click("#inc-btn").click("+1");
            app.assert_text("Clicks:", "Clicks: 2");
            assert_tree_snapshot!(app, "two-clicks");
            app.click("Reset");
            app.assert_text("Clicks:", "Clicks: 0");
        }
    };
    ($template:literal) => {
        ui_tests!(@app);
    };
}

ui_tests!("{{template}}");
