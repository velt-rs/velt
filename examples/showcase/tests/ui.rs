//! UI-Tests für den Showcase mit `velt::testing` – ohne Fenster: `cargo test -p showcase`.
//!
//! Alle Seiten als Baum-Snapshot über die Seitenleiste, Kit-Bedienung (Kontextmenü, Toast mit
//! virtueller Zeit), Befehlspalette per Tastenkürzel, Hell/Dunkel und Sprache. Die App kommt
//! unverändert aus `src/main.rs` (dort `pub fn main()`); Goldens liegen in `tests/snapshots/`.

#[path = "../src/main.rs"]
mod app;

use velt::testing::{TestApp, assert_tree_snapshot};

fn showcase() -> TestApp {
    // Hoch genug, dass jede Seite ganz hineinpasst: Linux-Schriften laufen etwas höher als die
    // des Macs, sonst fällt das Ende der Media-Seite aus dem Fenster und der Baum weicht ab.
    TestApp::from_main(app::main).size(1320.0, 3000.0)
}

#[test]
fn alle_seiten_ueber_die_seitenleiste() {
    let mut app = showcase();
    assert_tree_snapshot!(app, "seite-overview");
    // „Components“ gibt es auf der Übersicht zweimal (Seitenleiste und Kopfzeile) – erst danach.
    for (nav, page) in [
        ("Motion", "seite-motion"),
        ("Components", "seite-components"),
        ("Lists 1M", "seite-lists"),
        ("Typography", "seite-typography"),
        ("Glass", "seite-glass"),
        ("Media", "seite-media"),
        ("Kit", "seite-kit"),
        ("Data", "seite-data"),
        ("Controls", "seite-controls"),
    ] {
        app.click(nav);
        assert_tree_snapshot!(app, page);
    }
    app.assert_no_errors();
}

#[test]
fn alle_seiten_barrierefrei() {
    let mut app = showcase();
    app.assert_accessibility();
    for nav in ["Motion", "Components", "Lists 1M", "Typography", "Glass", "Media", "Kit", "Data", "Controls"] {
        app.click(nav);
        app.assert_accessibility();
    }
    // Auch die Befehlspalette (Modal) muss einen Namen und fokussierbare Ziele haben.
    app.press("CmdOrCtrl+K");
    app.assert_accessibility();
    app.assert_no_errors();
}

#[test]
fn kit_kontextmenue_und_toast() {
    let mut app = showcase();
    app.click("Kit");
    app.right_click("#kit-context-area");
    app.assert_visible("Copy ⌘C");
    app.click("Copy ⌘C");
    app.assert_gone("Copy ⌘C");
    app.assert_visible("Last: Copy");

    // Toasts verschwinden nach ein paar Sekunden – virtuelle Zeit, der Test wartet nicht wirklich.
    app.click("#kit-toast");
    app.assert_visible("Appointment created");
    app.wait_ms(6000);
    app.assert_gone("Appointment created");
    app.assert_no_errors();
}

#[test]
fn befehlspalette_per_tastenkuerzel() {
    let mut app = showcase();
    // ⌘K auf macOS, Strg+K sonst – derselbe Test auf jedem System.
    app.press("CmdOrCtrl+K");
    app.fill("Search for a command or page …", "typo");
    let hits = app.find_all("role:button");
    assert_eq!(hits.len(), 1, "{hits:#?}");
    assert_eq!(hits[0].name, "Go to Typography ⌘5");
    app.click("Go to Typography ⌘5");
    app.assert_gone("Search for a command or page …");
    app.assert_visible("Retina typography, weights, ligatures, emoji & wrapping");

    // ⌘8 = achte Seite (Kit); ⌘7 ist seit der Medien-Seite „Media“.
    app.press("CmdOrCtrl+8");
    app.assert_visible("#kit-toast");
    app.assert_no_errors();
}

#[test]
fn hell_und_dunkel() {
    let mut app = showcase();
    assert!(velt::ui::is_dark(), "der Showcase startet dunkel");
    assert_eq!(app.find_all("role:switch")[0].checked, Some(true));
    app.click("Toggle light / dark");
    assert!(!velt::ui::is_dark());
    assert_eq!(app.find_all("role:switch")[0].checked, Some(false), "Schalter „Dark mode“ folgt");
}

#[test]
fn deutsch() {
    let mut app = showcase().locale("de-DE");
    app.click("Kit");
    app.assert_visible("Toasts, Menüs, Picker, Navigation & Overlays");
    app.right_click("#kit-context-area");
    app.assert_visible("Kopieren ⌘C");
}
