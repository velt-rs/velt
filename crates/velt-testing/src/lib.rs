//! # velt-testing – UI-Tests für Velt-Apps mit `cargo test`
//!
//! Was Flutters Widget- und Golden-Tests oder Playwright anderswo leisten, für Velt: die App ohne
//! Fenster starten, klicken, tippen, Tasten drücken und prüfen, was zu sehen ist – mit denselben
//! Zielen und Befehlen wie `velt devtools` und Headless-Scripts (es ist derselbe Ausführer).
//!
//! In einer App unter `[dev-dependencies]`:
//!
//! ```toml
//! velt = { version = "0.2", features = ["testing"] }
//! ```
//!
//! und dann `velt::testing`:
//!
//! ```ignore
//! use velt::prelude::*;
//! use velt::testing::{TestApp, assert_snapshot, assert_tree_snapshot};
//!
//! #[test]
//! fn zaehler() {
//!     let count = Signal::new(0);
//!     let mut app = TestApp::new(move |_cx| {
//!         col()
//!             .child(text(format!("Klicks: {}", count.get())).test_id("count"))
//!             .child(button_primary("+1").test_id("inc").on_click(move |_| count.update(|n| *n += 1)))
//!     });
//!     app.click("#inc").click("+1");
//!     app.assert_text("#count", "Klicks: 2");
//!     assert_tree_snapshot!(app, "zaehler"); // tests/snapshots/zaehler.tree.txt
//!     assert_snapshot!(app, "zaehler"); // tests/snapshots/zaehler.<os>.png
//! }
//! ```
//!
//! - **Deterministisch:** feste Größe, `scale`, Theme (hell, falls die App nichts vorgibt) und
//!   Sprache (`en-US`); eine virtuelle Uhr, die je Frame genau 1/60 s weiterläuft – Animationen,
//!   Timer, Tooltips und Doppelklick-Fenster hängen nicht von der Rechnergeschwindigkeit ab. Jede
//!   Aktion wartet, bis Animationen zur Ruhe gekommen sind.
//! - **Ohne GPU, wo es geht:** Klicks, Texte und Bäume rechnet die CPU. Erst ein Bild
//!   ([`TestApp::screenshot`], [`assert_snapshot!`]) öffnet eine GPU – eine echte oder
//!   Software-Rendering (Mesa lavapipe unter Linux, `VELT_GPU=software`); ein Device für alle Tests
//!   des Prozesses.
//! - **Parallel:** Velt-Zustand gilt je Thread, libtest gibt jedem Test einen eigenen.
//! - **Snapshots:** der semantische Baum als stabiler Text ([`assert_tree_snapshot!`], auf jedem
//!   System gleich) und Bilder als PNG-Golden mit wahrnehmungsnahem Vergleich und Toleranz
//!   ([`assert_snapshot!`], ein Golden je Betriebssystem). Bei Abweichung liegen `.actual.png` und
//!   `.diff.png` daneben; `VELT_UPDATE_SNAPSHOTS=1` übernimmt neue Stände, `VELT_UPDATE_SNAPSHOTS=no`
//!   (für CI) legt auch fehlende Goldens nicht an.
//!
//! ## Warum ein eigenes Paket
//!
//! `velt::testing` ist ein Feature von `velt`, das nur dieses Paket dazunimmt. Es steht unter
//! `[dev-dependencies]` – Cargo schaltet es nur für Tests ein, und weil es keine Features anderer
//! Velt-Pakete ändert, werden `velt-shell`, `velt-ui` & Co. für `cargo test` nicht ein zweites Mal
//! übersetzt: zum normalen Build kommt nur dieses kleine Paket hinzu (ohne neue Abhängigkeiten –
//! PNG und GPU-Zugang nutzt Velt ohnehin). Als Feature in `velt-shell` würde jedes `cargo test` nach
//! `cargo build` den ganzen Stapel ab `velt-shell` neu bauen.

#![doc(
    html_logo_url = "https://velt.edgarkessler.de/assets/brand/mark.svg",
    html_favicon_url = "https://velt.edgarkessler.de/favicon.svg"
)]

mod app;
mod gpu;
mod image;
mod query;
mod snapshot;

pub use app::TestApp;
pub use gpu::{gpu_available, renderer_info};
pub use image::Image;
pub use query::Node;
#[doc(hidden)]
pub use snapshot::Location as __Location;
pub use snapshot::SnapshotOptions;
/// Baum- und Selektor-Typen der Devtools (für [`TestApp::tree`], [`TestApp::state`] …).
pub use velt_ui::devtools::{DevNode, DevTree, Json};

impl TestApp {
    #[doc(hidden)]
    #[track_caller]
    pub fn __assert_snapshot(&mut self, name: &str, options: &SnapshotOptions, at: __Location) {
        snapshot::assert_image(self, name, options, at);
    }

    #[doc(hidden)]
    #[track_caller]
    pub fn __assert_tree_snapshot(&mut self, name: &str, at: __Location) {
        snapshot::assert_tree(self, name, at);
    }
}

/// Bild-Snapshot: vergleicht ein Bildschirmfoto der App mit dem Golden
/// `snapshots/<name>.<os>.png` neben der Testdatei.
///
/// Fehlt das Golden, wird es angelegt (einchecken!). Weicht das Bild ab, scheitert der Test;
/// daneben liegen dann `<name>.<os>.actual.png` und `<name>.<os>.diff.png` (rot = anders,
/// gelb = nur Kantenglättung). Vorher kommen Animationen zur Ruhe. Toleranzen und Regeln als
/// `name = wert` (siehe [`SnapshotOptions`]):
///
/// ```ignore
/// assert_snapshot!(app, "start");
/// assert_snapshot!(app, "dialog", threshold = 0.2, max_diff_ratio = 0.0002);
/// assert_snapshot!(app, "linux-ci", skip_without_gpu = true);
/// ```
///
/// Braucht eine GPU (echt oder Software-Rendering, siehe [`gpu_available`]).
#[macro_export]
macro_rules! assert_snapshot {
    ($app:expr, $name:expr $(, $key:ident = $value:expr)* $(,)?) => {{
        #[allow(unused_mut)]
        let mut options = $crate::SnapshotOptions::default();
        $(options.$key = $value;)*
        $app.__assert_snapshot(
            $name,
            &options,
            $crate::__Location { manifest_dir: env!("CARGO_MANIFEST_DIR"), file: file!() },
        )
    }};
}

/// Baum-Snapshot: vergleicht den semantischen Baum (Rollen, Namen, `#test_id`, Werte, Zustände –
/// ohne Koordinaten) mit `snapshots/<name>.tree.txt` neben der Testdatei. Dieselbe Datei für alle
/// Systeme und ohne GPU; bei Abweichung zeigt die Meldung einen Zeilen-Diff.
///
/// ```ignore
/// assert_tree_snapshot!(app, "nach-dem-speichern");
/// ```
#[macro_export]
macro_rules! assert_tree_snapshot {
    ($app:expr, $name:expr $(,)?) => {
        $app.__assert_tree_snapshot(
            $name,
            $crate::__Location { manifest_dir: env!("CARGO_MANIFEST_DIR"), file: file!() },
        )
    };
}
