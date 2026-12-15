//! `velt dev` – App bauen, starten und bei jeder Änderung nachziehen: Zahlen, Texte und Styles
//! als Hot-Patch ohne Neustart (über die Datei in `VELT_HOT_PATCH`), alles andere per Neubau im
//! Hintergrund, während das alte Fenster offen bleibt.
//!
//! Aufräumen: Strg+C, SIGTERM, ein geschlossenes Terminal (SIGHUP) bzw. das Schließen der
//! Konsole unter Windows beenden die App mit und löschen die Patch-Datei
//! (`$VELT_DEVTOOLS_DIR` bzw. dem privaten Devtools-Ordner unter `velt-devtools/hot/velt-hot-<pid>.patch`). Schließt man das Fenster selbst (Exit-Code 0), endet
//! `velt dev` ebenso; stürzt die App ab, wartet `velt dev` auf die nächste Änderung.
//!
//! UI-Pakete ohne Binary (`velt new --template plugin`) laufen über ihre Demo `examples/demo.rs`.

use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant, SystemTime};

use velt_core::hot::{DiffResult, PatchEntry, diff_file, encode_patches};

/// Gesetzt von Strg+C, SIGTERM/SIGHUP bzw. dem Schließen der Konsole (Windows).
static STOP: AtomicBool = AtomicBool::new(false);

fn stopped() -> bool {
    STOP.load(Ordering::SeqCst)
}

/// Was `velt dev` baut und startet.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Target {
    /// Paket bzw. Binary (`--bin <name>`; ohne: das Paket im Ordner).
    Bin(Option<String>),
    /// Beispiel eines UI-Pakets ohne Binary, z. B. `demo`.
    Example(String),
}

impl Target {
    fn detect(root: &Path, bin: Option<String>) -> Target {
        if bin.is_some() {
            return Target::Bin(bin);
        }
        let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap_or_default();
        let has_binary = root.join("src/main.rs").is_file()
            || root.join("src/bin").is_dir()
            || manifest.lines().any(|l| l.trim() == "[[bin]]");
        if !has_binary && manifest.contains("[package]") && root.join("examples/demo.rs").is_file() {
            return Target::Example("demo".into());
        }
        Target::Bin(None)
    }

    /// Cargo-Argumente hinter `build` bzw. `run`.
    fn cargo_args(&self) -> Vec<String> {
        match self {
            Target::Bin(Some(b)) => vec!["-p".into(), b.clone()],
            Target::Bin(None) => Vec::new(),
            Target::Example(e) => vec!["--example".into(), e.clone()],
        }
    }

    /// Erwarteter Pfad der gebauten App unter `target/debug` (für den schnellen Start ohne Cargo).
    fn exe(&self, root: &Path) -> Option<PathBuf> {
        let file = |name: &str| if cfg!(windows) { format!("{name}.exe") } else { name.to_string() };
        match self {
            Target::Example(e) => Some(root.join("target/debug/examples").join(file(e))),
            Target::Bin(bin) => {
                bin.clone().or_else(|| infer_package_name(root)).map(|n| root.join("target/debug").join(file(&n)))
            }
        }
    }
}

/// Die laufende Sitzung: App-Prozess und Patch-Datei. `Drop` räumt beides weg – beim normalen
/// Ende, nach Strg+C/SIGTERM und wenn `velt dev` mit einem Fehler aussteigt.
struct Session {
    patch: PathBuf,
    app: Option<Child>,
}

impl Session {
    fn new(patch: PathBuf) -> Result<Session, String> {
        write_atomic(&patch, "")?;
        Ok(Session { patch, app: None })
    }

    fn stop_app(&mut self) {
        if let Some(mut app) = self.app.take() {
            let _ = app.kill();
            let _ = app.wait();
        }
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.stop_app();
        let _ = fs::remove_file(&self.patch);
        let _ = fs::remove_file(tmp_path(&self.patch));
    }
}

/// Patch-Datei dieses `velt dev`-Prozesses in einem privaten (`0700`) Ordner – nicht im
/// geteilten Temp-Verzeichnis, wo andere Benutzer Symlinks vorbereiten könnten.
fn patch_path() -> Result<PathBuf, String> {
    let dir = velt_core::devtools::discovery_dir().join("hot");
    velt_core::devtools::ensure_private_dir(&dir).map_err(|e| format!("Patch-Ordner {}: {e}", dir.display()))?;
    Ok(dir.join(format!("velt-hot-{}.patch", std::process::id())))
}

pub fn cmd_dev(args: &[String]) -> Result<(), String> {
    if let Some(unknown) = args.iter().find(|a| a.starts_with('-') && *a != "--bin") {
        return Err(format!("Unbekannte Option '{unknown}' für `velt dev` – Hilfe mit `velt dev --help`"));
    }
    let watch_root = env::current_dir().map_err(|e| e.to_string())?;
    let target = Target::detect(&watch_root, crate::flag_val(args, "--bin"));
    install_stop_handler();
    let mut session = Session::new(patch_path()?)?;

    println!(
        "velt dev: beobachte {} (Live Hot-Patch ohne Neustart für Abstände/Texte/Styles · Strg+C zum Beenden)",
        watch_root.display()
    );
    if let Target::Example(e) = &target {
        println!("velt dev: kein Binary – starte das Beispiel examples/{e}.rs");
    }

    let t0 = Instant::now();
    match build(&target)? {
        Build::Ok => {}
        Build::Failed => return Err("Erstbuild fehlgeschlagen".into()),
        Build::Stopped => return Ok(()),
    }
    println!("velt dev: Erstbuild bereit in {:.2} s", t0.elapsed().as_secs_f32());

    let mut baseline = collect_rs_sources(&watch_root);
    let mut last_seen = collect_watch_stamps(&watch_root);
    session.app = Some(spawn_app(&watch_root, &target, &session.patch)?);

    loop {
        if stopped() {
            break;
        }
        std::thread::sleep(Duration::from_millis(60));
        if stopped() {
            break;
        }

        // App von selbst beendet? Fenster geschlossen (Exit 0) → fertig; Absturz → weiter beobachten.
        if let Some(app) = session.app.as_mut()
            && let Ok(Some(status)) = app.try_wait()
        {
            session.app = None;
            if status.success() {
                println!("velt dev: App beendet – velt dev auch.");
                return Ok(());
            }
            eprintln!("velt dev: App beendet ({status}) – nach der nächsten Änderung wird neu gebaut und gestartet.");
        }

        let now_stamps = collect_watch_stamps(&watch_root);
        let changed_files: Vec<PathBuf> = now_stamps
            .iter()
            .filter(|(p, stamp)| last_seen.get(*p) != Some(*stamp))
            .map(|(p, _)| p.clone())
            .chain(last_seen.keys().filter(|p| !now_stamps.contains_key(*p)).cloned())
            .collect();

        if changed_files.is_empty() {
            continue;
        }
        last_seen = now_stamps;

        let all_rs = changed_files.iter().all(|p| p.extension().and_then(|s| s.to_str()) == Some("rs") && p.exists());

        // Hot-Patch nur, wenn eine App läuft, die ihn lesen kann.
        if all_rs && session.app.is_some() {
            let patch_t0 = Instant::now();
            let mut needs_rebuild = false;
            let mut combined: Vec<PatchEntry> = Vec::new();

            for (rel_path, base_src) in &baseline {
                let abs = watch_root.join(rel_path);
                let Ok(cur_src) = fs::read_to_string(&abs) else {
                    needs_rebuild = true;
                    break;
                };
                if &cur_src == base_src {
                    continue;
                }
                let rel_str = rel_path.to_string_lossy();
                match diff_file(&rel_str, base_src, &cur_src) {
                    DiffResult::Unchanged => {}
                    DiffResult::Patched(mut ps) => combined.append(&mut ps),
                    DiffResult::NeedsRebuild => {
                        needs_rebuild = true;
                        break;
                    }
                }
            }

            // Neue .rs-Datei außerhalb der Baseline? → Rebuild nötig.
            if !needs_rebuild
                && changed_files
                    .iter()
                    .any(|abs| abs.strip_prefix(&watch_root).map(|r| !baseline.contains_key(r)).unwrap_or(true))
            {
                needs_rebuild = true;
            }

            if !needs_rebuild {
                write_atomic(&session.patch, &encode_patches(&combined))?;
                println!(
                    "⚡ Hot-Patch in {:.1} ms ({} Anpassungen – Dialog, Eingaben & Fokus bleiben erhalten)",
                    patch_t0.elapsed().as_secs_f32() * 1000.0,
                    combined.len()
                );
                continue;
            }
        }

        println!("velt dev: Strukturänderung erkannt – baue im Hintergrund neu (Fenster bleibt offen) …");
        let build_t0 = Instant::now();
        match build(&target)? {
            Build::Ok => {
                baseline = collect_rs_sources(&watch_root);
                let _ = write_atomic(&session.patch, "");
                session.stop_app();
                session.app = Some(spawn_app(&watch_root, &target, &session.patch)?);
                println!("✓ Neu gebaut & gestartet in {:.2} s", build_t0.elapsed().as_secs_f32());
            }
            Build::Failed => {
                eprintln!(
                    "velt dev: Build fehlgeschlagen – bestehendes Fenster läuft weiter bis zum nächsten Speichern."
                )
            }
            Build::Stopped => break,
        }
    }
    println!("velt dev: beendet.");
    Ok(())
}

pub fn print_help() {
    println!(
        r#"velt dev – App bauen, starten und bei jeder Änderung live nachziehen

AUFRUF:
  velt dev [--bin <paket>]

  --bin <paket>   Paket/Binary im Workspace (Vorgabe: das Paket im aktuellen Ordner;
                  UI-Pakete ohne Binary starten examples/demo.rs)

Zahlen, Texte und Styles ändern sich ohne Neustart (Hot-Patch, Dialoge und Eingaben bleiben);
andere Änderungen bauen im Hintergrund neu und starten die App dann neu. Die App läuft mit
Devtools: `velt devtools tree|click|screenshot …` bzw. `velt mcp` docken an.

Strg+C beendet velt dev samt App; das Schließen des Fensters beendet velt dev ebenfalls."#
    );
}

// ---------------------------------------------------------------- Bauen & Starten

#[derive(Debug, PartialEq, Eq)]
enum Build {
    Ok,
    Failed,
    /// Abgebrochen (Strg+C/SIGTERM) – Cargo ist beendet.
    Stopped,
}

/// `cargo build` mit sichtbarer Ausgabe; bricht bei Strg+C/SIGTERM ab, statt den Build abzuwarten.
fn build(target: &Target) -> Result<Build, String> {
    let mut cargo = Command::new("cargo")
        .arg("build")
        .args(target.cargo_args())
        .spawn()
        .map_err(|e| format!("cargo build: {e}"))?;
    loop {
        if let Some(status) = cargo.try_wait().map_err(|e| format!("cargo build: {e}"))? {
            return Ok(match () {
                _ if stopped() => Build::Stopped,
                _ if status.success() => Build::Ok,
                _ => Build::Failed,
            });
        }
        if stopped() {
            let _ = cargo.kill();
            let _ = cargo.wait();
            return Ok(Build::Stopped);
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn spawn_app(root: &Path, target: &Target, patch: &Path) -> Result<Child, String> {
    if let Some(exe) = target.exe(root).filter(|e| e.exists()) {
        return Command::new(&exe).env("VELT_HOT_PATCH", patch).spawn().map_err(|e| format!("{}: {e}", exe.display()));
    }
    // Anderes Zielverzeichnis (CARGO_TARGET_DIR, Workspace): Cargo findet die App selbst.
    Command::new("cargo")
        .arg("run")
        .args(target.cargo_args())
        .env("VELT_HOT_PATCH", patch)
        .spawn()
        .map_err(|e| format!("cargo run: {e}"))
}

fn infer_package_name(watch_root: &Path) -> Option<String> {
    let cargo = fs::read_to_string(watch_root.join("Cargo.toml")).ok()?;
    let mut in_pkg = false;
    for raw in cargo.lines() {
        let t = raw.trim();
        if t.starts_with('[') {
            in_pkg = t == "[package]";
            continue;
        }
        if in_pkg && let Some(rest) = t.strip_prefix("name") {
            let val = rest.trim_start().strip_prefix('=')?.trim().trim_matches('"');
            if !val.is_empty() {
                return Some(val.to_string());
            }
        }
    }
    None
}

/// Hilfsdatei von [`write_atomic`] neben der Patch-Datei.
fn tmp_path(path: &Path) -> PathBuf {
    path.with_extension("tmp")
}

fn write_atomic(path: &Path, body: &str) -> Result<(), String> {
    let tmp = tmp_path(path);
    fs::write(&tmp, body).map_err(|e| e.to_string())?;
    fs::rename(&tmp, path).map_err(|e| e.to_string())
}

// ---------------------------------------------------------------- Dateien beobachten

fn walk_sources(dir: &Path, exts: &[&str], out: &mut Vec<(PathBuf, SystemTime)>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for entry in rd.flatten() {
        let p = entry.path();
        let name = entry.file_name();
        if matches!(name.to_str(), Some("target" | ".git" | "dist" | "docs")) {
            continue;
        }
        if p.is_dir() {
            walk_sources(&p, exts, out);
        } else if p.extension().and_then(|s| s.to_str()).is_some_and(|e| exts.contains(&e))
            && let Ok(m) = entry.metadata().and_then(|m| m.modified())
        {
            out.push((p, m));
        }
    }
}

fn collect_rs_sources(watch_root: &Path) -> HashMap<PathBuf, String> {
    let mut files = Vec::new();
    walk_sources(watch_root, &["rs"], &mut files);
    let mut map = HashMap::with_capacity(files.len());
    for (abs, _) in files {
        if let (Ok(rel), Ok(src)) = (abs.strip_prefix(watch_root), fs::read_to_string(&abs)) {
            map.insert(rel.to_path_buf(), src);
        }
    }
    map
}

fn collect_watch_stamps(watch_root: &Path) -> HashMap<PathBuf, SystemTime> {
    let mut files = Vec::new();
    walk_sources(watch_root, &["rs", "toml", "wgsl", "css"], &mut files);
    files.into_iter().collect()
}

// ---------------------------------------------------------------- Signale

/// Strg+C (SIGINT), SIGTERM und SIGHUP setzen nur [`STOP`]; die Hauptschleife räumt dann auf.
#[cfg(unix)]
fn install_stop_handler() {
    use std::os::raw::c_int;
    unsafe extern "C" {
        fn signal(signum: c_int, handler: extern "C" fn(c_int)) -> usize;
    }
    extern "C" fn on_signal(_: c_int) {
        STOP.store(true, Ordering::SeqCst);
    }
    // SIGHUP = 1, SIGINT = 2, SIGTERM = 15 – auf Linux und macOS gleich.
    for sig in [1, 2, 15] {
        // SAFETY: Der Handler setzt nur ein AtomicBool – das ist async-signal-sicher.
        unsafe { signal(sig, on_signal) };
    }
}

/// Strg+C, Strg+Pause und das Schließen der Konsole setzen [`STOP`].
#[cfg(windows)]
fn install_stop_handler() {
    type Handler = unsafe extern "system" fn(u32) -> i32;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn SetConsoleCtrlHandler(handler: Option<Handler>, add: i32) -> i32;
    }
    unsafe extern "system" fn on_ctrl(kind: u32) -> i32 {
        STOP.store(true, Ordering::SeqCst);
        // Konsole geschlossen, Abmelden, Herunterfahren: Windows beendet den Prozess, sobald der
        // Handler zurückkehrt – der Hauptschleife kurz Zeit zum Aufräumen geben.
        if kind >= 2 {
            std::thread::sleep(Duration::from_millis(500));
        }
        1
    }
    // SAFETY: Der Handler setzt nur ein AtomicBool und wartet höchstens kurz.
    unsafe { SetConsoleCtrlHandler(Some(on_ctrl), 1) };
}

#[cfg(not(any(unix, windows)))]
fn install_stop_handler() {}

#[cfg(test)]
mod tests {
    use super::*;

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(tag: &str) -> TempDir {
            let dir = env::temp_dir().join(format!("velt-dev-{tag}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            TempDir(dir)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn apps_run_their_binary_ui_packages_their_demo() {
        let tmp = TempDir::new("target");
        let root = &tmp.0;
        fs::write(root.join("Cargo.toml"), "[package]\nname = \"velt-kpi\"\n").unwrap();
        fs::create_dir_all(root.join("examples")).unwrap();
        fs::write(root.join("examples/demo.rs"), "fn main() {}").unwrap();
        let demo = Target::detect(root, None);
        assert_eq!(demo, Target::Example("demo".into()));
        assert_eq!(demo.cargo_args(), ["--example", "demo"]);
        assert!(demo.exe(root).unwrap().starts_with(root.join("target/debug/examples")));

        fs::create_dir_all(root.join("src")).unwrap();
        fs::write(root.join("src/main.rs"), "fn main() {}").unwrap();
        let app = Target::detect(root, None);
        assert_eq!(app, Target::Bin(None));
        assert!(app.cargo_args().is_empty());
        assert_eq!(app.exe(root).unwrap().file_stem().unwrap(), "velt-kpi");
        assert_eq!(Target::detect(root, Some("hello".into())).cargo_args(), ["-p", "hello"]);
    }

    /// Ein Prozess, der von selbst nicht endet (nur Unix; unter Windows `None`).
    fn long_running() -> Option<Child> {
        if cfg!(unix) { Command::new("sleep").arg("30").spawn().ok() } else { None }
    }

    #[test]
    fn session_removes_patch_file_and_stops_the_app() {
        let tmp = TempDir::new("session");
        let patch = tmp.0.join("velt-hot-1.patch");
        let mut session = Session::new(patch.clone()).unwrap();
        write_atomic(&patch, "x").unwrap();
        fs::write(tmp_path(&patch), "übrig").unwrap();
        session.app = long_running();
        let pid = session.app.as_ref().map(Child::id);
        assert!(patch.exists());
        drop(session);
        assert!(!patch.exists(), "Patch-Datei bleibt nicht liegen");
        assert!(!tmp_path(&patch).exists());
        if let Some(pid) = pid {
            let alive = Command::new("kill").args(["-0", &pid.to_string()]).status().is_ok_and(|s| s.success());
            assert!(!alive, "App {pid} läuft nach dem Ende von velt dev weiter");
        }
    }
}
