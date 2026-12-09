//! # velt-core
//!
//! Das Fundament von Velt – bewusst ohne eine einzige Dependency:
//! Geometrie, OKLCH-Farben, reaktive Signals, Feder-Physik und das Wecken des UI-Threads.

#![doc(
    html_logo_url = "https://velt.edgarkessler.de/assets/brand/mark.svg",
    html_favicon_url = "https://velt.edgarkessler.de/favicon.svg"
)]

pub mod clock;
pub mod color;
pub mod devtools;
pub mod geom;
pub mod hash;
pub mod hot;
pub mod motion;
pub mod paths;
pub mod signal;
pub mod wake;

pub use color::Color;
pub use geom::{Corners, Edges, Point, Rect, Size, Transform};
pub use hash::{FxHashMap, combine, hash_of};
pub use motion::{Animatable, Animated, Spring};
pub use signal::{
    Signal, begin_track, deps_changed, dirty_epoch, end_track, is_dirty, mark_dirty, record_deps, signal_count,
    take_dirty,
};

/// Tests: `scenario` in einem eigenen Prozess ausführen – für Abläufe, die bei einem Fehler den
/// ganzen Prozess abbrechen (eine Panik im `Drop` eines Thread-Locals beendet ihn hart). `name`
/// ist der volle Testname; der Kindprozess führt genau diesen Test aus.
#[cfg(test)]
pub(crate) fn run_isolated(name: &str, scenario: impl FnOnce()) {
    const VAR: &str = "VELT_CORE_ISOLATED_TEST";
    if std::env::var_os(VAR).is_some_and(|v| v == name) {
        scenario();
        return;
    }
    let exe = std::env::current_exe().expect("Testprogramm");
    let out = std::process::Command::new(exe)
        .args([name, "--exact", "--nocapture", "--test-threads=1"])
        .env(VAR, name)
        .output()
        .expect("Kindprozess starten");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success() && stdout.contains("1 passed"),
        "Kindprozess für {name}: {}\n{stdout}\n{}",
        out.status,
        String::from_utf8_lossy(&out.stderr)
    );
}
