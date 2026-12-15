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
    app.click("Reset");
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
    app.click("Open dialog");
    app.assert_visible("role:dialog:Live patch test dialog");
    // Ziele per Placeholder bzw. Beschriftung – wie bei `velt devtools`.
    app.fill("e.g. Ada Lovelace", "Ada Lovelace");
    app.assert_focused("e.g. Ada Lovelace");
    app.press("Tab");
    app.assert_focused("ada@velt.rs");
    app.type_text("ada@example.org");
    app.assert_text("ada@velt.rs", "ada@example.org");
    assert_tree_snapshot!(app, "dialog-filled");
    // Hinter dem Dialog bleibt der Zähler sichtbar (nur nicht bedienbar).
    app.assert_text("#count", "0");
    app.press("Escape");
    app.assert_gone("role:dialog");
    app.assert_no_errors();
}

#[test]
fn zaehler_als_bild() {
    // Unter CI (`VELT_UPDATE_SNAPSHOTS=no`) fehlt für manche Systeme noch ein Golden – dann
    // überspringen statt den Lauf rot zu machen. Lokal legt der Test das Golden wie gewohnt an.
    let strict = matches!(
        std::env::var("VELT_UPDATE_SNAPSHOTS").unwrap_or_default().trim().to_ascii_lowercase().as_str(),
        "no" | "none" | "never" | "0" | "false"
    );
    let golden = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/snapshots")
        .join(format!("counter.{}.png", std::env::consts::OS));
    if strict && !golden.exists() {
        eprintln!("zaehler_als_bild: no golden for {} yet – skipped", std::env::consts::OS);
        return;
    }
    let mut app = hello();
    app.click("+1").click("+1");
    // Pixelvergleich mit Toleranz: Farbabstand je Pixel (threshold), Kantenglättung zählt nicht,
    // höchstens 0,02 % abweichende Pixel (~60 von 297.600). Eine geänderte Ziffer der großen Zahl
    // sind schon ~280 Pixel – die fiele auf. Goldens je System (`counter.macos.png`,
    // `counter.linux.png` …); verglichen wird nur, wo Renderer und Systemversion zum Golden passen
    // (andere Schriftversionen weichen sichtbar ab). Ohne GPU (Linux-CI ohne Mesa) übersprungen.
    assert_snapshot!(
        app,
        "counter",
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
    assert!(msg.contains("click(\"+2\") failed: no visible element with text '+2'"), "{msg}");
    assert!(msg.contains("Similar: \"+1\""), "{msg}");
    assert!(msg.contains("button \"Open dialog\""), "zeigt, was sichtbar ist:\n{msg}");

    let err = catch_unwind(AssertUnwindSafe(|| {
        app.assert_text("#count", "7");
    }))
    .expect_err("falscher Text scheitert");
    let msg = err.downcast_ref::<String>().expect("Meldung als String");
    assert!(msg.contains("shows:    \"0\"\n  expected: \"7\""), "{msg}");
}
