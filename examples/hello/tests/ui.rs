//! UI-Tests für `hello` mit `velt::testing` – ohne Fenster: `cargo test -p hello`.
//!
//! Die App kommt unverändert aus `src/main.rs` (dort `pub fn main()`); Goldens liegen in
//! `tests/snapshots/`. Neue Stände übernehmen: `VELT_UPDATE_SNAPSHOTS=1 cargo test -p hello`.

#[path = "../src/main.rs"]
mod app;

use std::panic::{AssertUnwindSafe, catch_unwind};

use velt::testing::{TestApp, assert_snapshot, assert_tree_snapshot};

fn hello() -> TestApp {
    TestApp::from_main(app::main)
}

#[test]
fn zaehler_zaehlt() {
    let mut app = hello();
    app.assert_text("#count", "0");
    app.click("+1").click("+1").click("−1");
    app.assert_text("#count", "1");
    app.click("Zurücksetzen");
    app.assert_text("#count", "0");
    app.assert_no_errors();
}

#[test]
fn startansicht_als_baum() {
    let mut app = hello();
    assert_tree_snapshot!(app, "start");
}

#[test]
fn dialog_mit_tastatur_bedienen() {
    let mut app = hello();
    app.click("Dialog testen");
    app.assert_visible("role:dialog:Live-Patch Testdialog");
    // Ziele per Placeholder bzw. Beschriftung – wie bei `velt devtools`.
    app.fill("z. B. Ada Lovelace", "Ada Lovelace");
    app.assert_focused("z. B. Ada Lovelace");
    app.press("Tab");
    app.assert_focused("ada@velt.rs");
    app.type_text("ada@example.org");
    app.assert_text("ada@velt.rs", "ada@example.org");
    assert_tree_snapshot!(app, "dialog-ausgefuellt");
    // Hinter dem Dialog bleibt der Zähler sichtbar (nur nicht bedienbar).
    app.assert_text("#count", "0");
    app.press("Escape");
    app.assert_gone("role:dialog");
    app.assert_no_errors();
}

#[test]
fn zaehler_als_bild() {
    let mut app = hello();
    app.click("+1").click("+1");
    // Pixelvergleich mit Toleranz: Farbabstand je Pixel (threshold), Kantenglättung zählt nicht,
    // höchstens 0,02 % abweichende Pixel (~60 von 297.600). Eine geänderte Ziffer der großen Zahl
    // sind schon ~280 Pixel – die fiele auf. Goldens je System (`zaehler.macos.png`,
    // `zaehler.linux.png` …); verglichen wird nur, wo Renderer und Systemversion zum Golden passen
    // (andere Schriftversionen weichen sichtbar ab). Ohne GPU (Linux-CI ohne Mesa) übersprungen.
    assert_snapshot!(
        app,
        "zaehler",
        threshold = 0.1,
        max_diff_ratio = 0.0002,
        same_renderer_only = true,
        skip_without_gpu = true
    );
}

#[test]
fn fehlermeldung_hilft_weiter() {
    let mut app = hello();
    let err = catch_unwind(AssertUnwindSafe(|| {
        app.click("+2");
    }))
    .expect_err("Klick auf ein fehlendes Element scheitert");
    let msg = err.downcast_ref::<String>().expect("Meldung als String");
    assert!(msg.contains("click(\"+2\") fehlgeschlagen: kein sichtbares Element mit Text '+2'"), "{msg}");
    assert!(msg.contains("Ähnlich: \"+1\""), "{msg}");
    assert!(msg.contains("button \"Dialog testen\""), "zeigt, was sichtbar ist:\n{msg}");

    let err = catch_unwind(AssertUnwindSafe(|| {
        app.assert_text("#count", "7");
    }))
    .expect_err("falscher Text scheitert");
    let msg = err.downcast_ref::<String>().expect("Meldung als String");
    assert!(msg.contains("zeigt:    \"0\"\n  erwartet: \"7\""), "{msg}");
}
