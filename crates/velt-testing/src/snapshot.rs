//! Snapshots: Bilder (PNG-Golden, wahrnehmungsnaher Vergleich mit Toleranz) und der semantische
//! Baum (stabile Textform). Goldens liegen in `snapshots/` neben der Testdatei.
//!
//! `VELT_UPDATE_SNAPSHOTS` steuert, was geschrieben wird:
//!
//! | Wert | fehlendes Golden | Abweichung |
//! |---|---|---|
//! | nicht gesetzt (Vorgabe) | wird angelegt | Test scheitert, `.actual`/`.diff` daneben |
//! | `1` / `all` | wird angelegt | Golden wird überschrieben |
//! | `no` (für CI) | Test scheitert | Test scheitert |

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use crate::app::TestApp;
use crate::gpu;
use crate::image::{self, Image};

/// Wo die Prüfung steht – vom Makro (`env!("CARGO_MANIFEST_DIR")` und `file!()` des Aufrufers).
#[doc(hidden)]
#[derive(Clone, Copy, Debug)]
pub struct Location {
    pub manifest_dir: &'static str,
    pub file: &'static str,
}

/// Toleranzen und Regeln für [`assert_snapshot!`](crate::assert_snapshot). Im Makro als
/// `name = wert` angeben: `assert_snapshot!(app, "start", max_diff_ratio = 0.001)`.
#[derive(Clone, Debug, PartialEq)]
pub struct SnapshotOptions {
    /// Ab welchem Farbabstand ein Pixel als anders zählt: 0…1 im YIQ-Farbraum wie bei pixelmatch
    /// (0 = jede Abweichung, 0.1 = Vorgabe, 1 = nur Schwarz gegen Weiß).
    pub threshold: f32,
    /// Anteil der Pixel, die abweichen dürfen (0…1). Vorgabe 0: jeder abweichende Pixel lässt den
    /// Test scheitern – Kantenglättung ausgenommen. Kleiner wählen als die kleinste Änderung, die
    /// auffallen soll: eine andere Ziffer in 64 pt sind ~280 Pixel, bei 800 × 600 pt und `scale` 1
    /// also 0,06 % – `0.001` ließe sie durch, `0.0002` nicht.
    pub max_diff_ratio: f32,
    /// Auch Pixel zählen, die nur in der Kantenglättung abweichen (Vorgabe: nein).
    pub count_antialiasing: bool,
    /// Ein Golden je Betriebssystem: `name.macos.png`, `name.linux.png`, `name.windows.png`
    /// (Vorgabe). Systemschriften sehen überall anders aus; mit [`TestApp::font_dir`] und
    /// `per_os = false` teilen sich alle Systeme ein `name.png`.
    pub per_os: bool,
    /// Ohne nutzbare GPU überspringen statt scheitern (Vorgabe: scheitern).
    pub skip_without_gpu: bool,
    /// Nur vergleichen, wenn das Golden mit demselben Renderer (GPU, Treiber) auf demselben
    /// System (inkl. Version) entstand – sonst überspringen. Für Goldens, die auf fremden
    /// Maschinen zwangsläufig abweichen (z. B. CI mit anderer macOS-Version und damit anderen
    /// Schriften). Vorgabe: immer vergleichen.
    pub same_renderer_only: bool,
}

impl Default for SnapshotOptions {
    fn default() -> SnapshotOptions {
        SnapshotOptions {
            threshold: 0.1,
            max_diff_ratio: 0.0,
            count_antialiasing: false,
            per_os: true,
            skip_without_gpu: false,
            same_renderer_only: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Update {
    /// Fehlende anlegen, Abweichungen melden.
    Missing,
    /// Alles übernehmen.
    All,
    /// Nichts schreiben – fehlende Goldens sind Fehler (CI).
    Never,
}

fn update_mode() -> Result<Update, String> {
    let raw = std::env::var("VELT_UPDATE_SNAPSHOTS").unwrap_or_default();
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "new" | "missing" => Ok(Update::Missing),
        "1" | "true" | "yes" | "all" | "always" => Ok(Update::All),
        "0" | "false" | "no" | "none" | "never" => Ok(Update::Never),
        other => Err(format!(
            "VELT_UPDATE_SNAPSHOTS='{other}' nicht verstanden – 1 (alles übernehmen), new (nur fehlende anlegen, \
             Vorgabe) oder no (nichts schreiben, für CI)"
        )),
    }
}

/// `snapshots/` neben der Testdatei. `file!()` ist relativ zur Workspace-Wurzel oder zum Paket –
/// darum vom Paketordner aufwärts suchen.
fn snapshot_dir(at: Location) -> PathBuf {
    let file = Path::new(at.file);
    let source = if file.is_absolute() {
        file.to_path_buf()
    } else {
        Path::new(at.manifest_dir)
            .ancestors()
            .map(|base| base.join(file))
            .find(|p| p.is_file())
            .unwrap_or_else(|| Path::new(at.manifest_dir).join(file))
    };
    source.parent().unwrap_or(Path::new(at.manifest_dir)).join("snapshots")
}

fn check_name(name: &str) -> Result<(), String> {
    let ok = !name.is_empty()
        && !name.starts_with('.')
        && name.chars().all(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | '.'));
    if ok {
        Ok(())
    } else {
        Err(format!("Name {name:?} – erlaubt sind Buchstaben, Ziffern, '-', '_' und '.' (wird zum Dateinamen)"))
    }
}

fn os_name() -> &'static str {
    std::env::consts::OS
}

/// System mit Version und Architektur, z. B. `macos 15.3 aarch64` – Schriften ändern sich mit der
/// Systemversion, darum gehört sie zum Fingerabdruck eines Goldens.
fn platform() -> String {
    let version = os_version().unwrap_or_default();
    let mut s = os_name().to_string();
    if !version.is_empty() {
        s.push(' ');
        s.push_str(&version);
    }
    s.push(' ');
    s.push_str(std::env::consts::ARCH);
    s
}

fn os_version() -> Option<String> {
    if cfg!(target_os = "macos") {
        let plist = std::fs::read_to_string("/System/Library/CoreServices/SystemVersion.plist").ok()?;
        let rest = &plist[plist.find("<key>ProductVersion</key>")?..];
        let start = rest.find("<string>")? + "<string>".len();
        let end = rest[start..].find("</string>")?;
        Some(rest[start..start + end].trim().to_string())
    } else if cfg!(target_os = "linux") {
        let os = std::fs::read_to_string("/etc/os-release").ok()?;
        let get = |key: &str| {
            os.lines().find_map(|l| l.strip_prefix(key)?.strip_prefix('=').map(|v| v.trim_matches('"').to_string()))
        };
        Some(format!("{} {}", get("ID")?, get("VERSION_ID").unwrap_or_default()).trim().to_string())
    } else {
        None
    }
}

/// Pfad für Meldungen: relativ zum aktuellen Ordner (bei `cargo test` der Paketordner), wenn möglich.
fn shown(p: &Path) -> String {
    std::env::current_dir()
        .ok()
        .and_then(|cwd| p.strip_prefix(cwd).ok().map(|r| r.display().to_string()))
        .unwrap_or_else(|| p.display().to_string())
}

/// Ergebnisse fehlgeschlagener Vergleiche gehören nicht ins Repository.
fn ensure_gitignore(dir: &Path) {
    let path = dir.join(".gitignore");
    if !path.exists() {
        let _ = std::fs::write(
            &path,
            "# velt::testing: Ergebnisse fehlgeschlagener Vergleiche – nicht einchecken\n*.actual.*\n*.diff.png\n",
        );
    }
}

fn remove_stale(paths: &[&Path]) {
    for p in paths {
        if p.exists() {
            let _ = std::fs::remove_file(p);
        }
    }
}

const UPDATE_TIP: &str = "Absichtlich geändert? `VELT_UPDATE_SNAPSHOTS=1 cargo test` übernimmt";

// ====================================================================== Bild

#[track_caller]
pub(crate) fn assert_image(app: &mut TestApp, name: &str, opts: &SnapshotOptions, at: Location) {
    let call = format!("assert_snapshot!({name:?})");
    if let Err(e) = check_name(name).and_then(|_| update_mode().map(|_| ())) {
        panic!("{call}: {e}");
    }
    let mode = update_mode().unwrap_or(Update::Missing);
    app.settle();
    let img = match app.try_screenshot() {
        Ok(img) => img,
        Err(e) if opts.skip_without_gpu => {
            eprintln!("{call}: übersprungen – keine GPU ({})", e.lines().next().unwrap_or(&e));
            return;
        }
        Err(e) => panic!(
            "{call}: kein Bild – {e}\n  Tipp: unter Linux ohne GPU Mesa installieren (lavapipe, z. B. \
             mesa-vulkan-drivers) und VELT_GPU=software setzen; ohne GPU überspringen: skip_without_gpu = true"
        ),
    };
    let renderer = gpu::renderer_info().unwrap_or_default();
    let platform = platform();
    let dir = snapshot_dir(at);
    let stem = if opts.per_os { format!("{name}.{}", os_name()) } else { name.to_string() };
    let golden = dir.join(format!("{stem}.png"));
    let actual = dir.join(format!("{stem}.actual.png"));
    let diff_path = dir.join(format!("{stem}.diff.png"));
    let meta = [
        ("velt-renderer", renderer.clone()),
        ("velt-platform", platform.clone()),
        ("velt-size", format!("{}x{} px", img.width, img.height)),
    ];
    let write = |path: &Path, img: &Image| {
        image::write_png(path, img, &meta).unwrap_or_else(|e| panic!("{call}: {e}"));
    };

    if !golden.exists() {
        if mode == Update::Never {
            write(&actual, &img);
            ensure_gitignore(&dir);
            panic!(
                "{call}: Golden fehlt: {}\n  Aktuelles Bild: {}\n  Anlegen mit `VELT_UPDATE_SNAPSHOTS=1 cargo test` (oder \
                 ohne VELT_UPDATE_SNAPSHOTS=no) und einchecken.",
                shown(&golden),
                shown(&actual)
            );
        }
        write(&golden, &img);
        remove_stale(&[&actual, &diff_path]);
        eprintln!("{call}: neues Golden {} angelegt ({renderer}) – bitte einchecken", shown(&golden));
        return;
    }

    let (old, text) = image::read_png(&golden).unwrap_or_else(|e| panic!("{call}: Golden unlesbar – {e}"));
    let field = |k: &str| text.iter().find(|(key, _)| key == k).map(|(_, v)| v.clone()).unwrap_or_default();
    let (old_renderer, old_platform) = (field("velt-renderer"), field("velt-platform"));
    let same_machine_kind = old_renderer == renderer && old_platform == platform;
    if opts.same_renderer_only && !same_machine_kind {
        eprintln!(
            "{call}: übersprungen (same_renderer_only) – Golden von {old_renderer} · {old_platform}, hier {renderer} · \
             {platform}"
        );
        return;
    }

    let total = img.width as usize * img.height as usize;
    let verdict: Result<(), String> = if (old.width, old.height) != (img.width, img.height) {
        Err(format!(
            "Größe weicht ab: Golden {}×{} px, jetzt {}×{} px (Fenstergröße oder scale geändert?)",
            old.width, old.height, img.width, img.height
        ))
    } else {
        let d = image::compare(&old, &img, opts.threshold);
        let counted = d.different + if opts.count_antialiasing { d.antialiased } else { 0 };
        let allowed = (f64::from(opts.max_diff_ratio.max(0.0)) * total as f64).floor() as usize;
        if counted <= allowed {
            Ok(())
        } else {
            if mode != Update::All {
                image::write_png(&diff_path, &d.image, &[]).unwrap_or_else(|e| panic!("{call}: {e}"));
            }
            let mut m = format!(
                "{counted} von {total} Pixeln anders ({:.3} %), erlaubt {allowed} (max_diff_ratio = {})",
                counted as f64 * 100.0 / total as f64,
                opts.max_diff_ratio
            );
            let _ = write!(
                m,
                "\n  Stärkste Abweichung {:.2} (threshold = {}); nur Kantenglättung: {} Pixel{}",
                d.max_delta,
                opts.threshold,
                d.antialiased,
                if opts.count_antialiasing { " (mitgezählt)" } else { " (ignoriert)" }
            );
            Err(m)
        }
    };

    match verdict {
        Ok(()) => remove_stale(&[&actual, &diff_path]),
        Err(why) if mode == Update::All => {
            write(&golden, &img);
            remove_stale(&[&actual, &diff_path]);
            eprintln!("{call}: Golden {} aktualisiert – {}", shown(&golden), why.lines().next().unwrap_or(""));
        }
        Err(why) => {
            write(&actual, &img);
            ensure_gitignore(&dir);
            let mut m = format!("{call}: Bild weicht vom Golden ab – {why}");
            let _ = write!(m, "\n  Golden: {}   ({old_renderer} · {old_platform})", shown(&golden));
            let _ = write!(m, "\n  Jetzt:  {}   ({renderer} · {platform})", shown(&actual));
            if diff_path.exists() {
                let _ = write!(m, "\n  Diff:   {}   (rot = anders, gelb = nur Kantenglättung)", shown(&diff_path));
            }
            if !same_machine_kind {
                let _ = write!(
                    m,
                    "\n  Hinweis: Das Golden stammt von einem anderen Renderer oder System – Schriften und \
                     Kantenglättung weichen dann ab. Goldens dort erzeugen, wo verglichen wird (z. B. im \
                     CI-Container), oder max_diff_ratio / same_renderer_only setzen."
                );
            }
            let errors = app.errors();
            if !errors.is_empty() {
                let _ = write!(m, "\n  Fehler in der App: {}", errors.join(" | ").replace('\n', " "));
            }
            let _ = write!(m, "\n  {UPDATE_TIP} das neue Bild.");
            panic!("{m}");
        }
    }
}

// ====================================================================== Baum

#[track_caller]
pub(crate) fn assert_tree(app: &mut TestApp, name: &str, at: Location) {
    let call = format!("assert_tree_snapshot!({name:?})");
    if let Err(e) = check_name(name).and_then(|_| update_mode().map(|_| ())) {
        panic!("{call}: {e}");
    }
    let mode = update_mode().unwrap_or(Update::Missing);
    app.settle();
    let text = app.tree_text();
    let dir = snapshot_dir(at);
    let golden = dir.join(format!("{name}.tree.txt"));
    let actual = dir.join(format!("{name}.tree.actual.txt"));
    let write = |path: &Path| {
        if let Some(d) = path.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        std::fs::write(path, &text).unwrap_or_else(|e| panic!("{call}: {} schreiben: {e}", path.display()));
    };

    if !golden.exists() {
        if mode == Update::Never {
            write(&actual);
            ensure_gitignore(&dir);
            panic!(
                "{call}: Golden fehlt: {}\n  Aktueller Baum: {}\n  Anlegen mit `VELT_UPDATE_SNAPSHOTS=1 cargo test` und \
                 einchecken.",
                shown(&golden),
                shown(&actual)
            );
        }
        write(&golden);
        remove_stale(&[&actual]);
        eprintln!("{call}: neues Golden {} angelegt – bitte einchecken", shown(&golden));
        return;
    }

    let old = std::fs::read_to_string(&golden)
        .unwrap_or_else(|e| panic!("{call}: {} lesen: {e}", shown(&golden)))
        .replace("\r\n", "\n");
    if old.trim_end() == text.trim_end() {
        remove_stale(&[&actual]);
        return;
    }
    if mode == Update::All {
        write(&golden);
        remove_stale(&[&actual]);
        eprintln!("{call}: Golden {} aktualisiert", shown(&golden));
        return;
    }
    write(&actual);
    ensure_gitignore(&dir);
    let mut m = format!("{call}: Baum weicht vom Golden ab ({})\n  (- Golden, + jetzt)\n", shown(&golden));
    m.push_str(&line_diff(&old, &text, "  "));
    let _ = write!(m, "\n  Ganzer Baum jetzt: {}", shown(&actual));
    let errors = app.errors();
    if !errors.is_empty() {
        let _ = write!(m, "\n  Fehler in der App: {}", errors.join(" | ").replace('\n', " "));
    }
    let _ = write!(m, "\n  {UPDATE_TIP} den neuen Baum.");
    panic!("{m}");
}

/// Zeilen-Diff (längste gemeinsame Teilfolge) mit zwei Zeilen Kontext, höchstens 80 Zeilen.
pub(crate) fn line_diff(old: &str, new: &str, indent: &str) -> String {
    let a: Vec<&str> = old.trim_end().lines().collect();
    let b: Vec<&str> = new.trim_end().lines().collect();
    let (n, m) = (a.len(), b.len());
    let mut ops: Vec<(char, &str)> = Vec::new();
    if n.saturating_mul(m) <= 4_000_000 {
        let w = m + 1;
        let mut t = vec![0u32; (n + 1) * w];
        for i in (0..n).rev() {
            for j in (0..m).rev() {
                t[i * w + j] =
                    if a[i] == b[j] { t[(i + 1) * w + j + 1] + 1 } else { t[(i + 1) * w + j].max(t[i * w + j + 1]) };
            }
        }
        let (mut i, mut j) = (0, 0);
        while i < n && j < m {
            if a[i] == b[j] {
                ops.push((' ', a[i]));
                i += 1;
                j += 1;
            } else if t[(i + 1) * w + j] >= t[i * w + j + 1] {
                ops.push(('-', a[i]));
                i += 1;
            } else {
                ops.push(('+', b[j]));
                j += 1;
            }
        }
        ops.extend(a[i..].iter().map(|l| ('-', *l)));
        ops.extend(b[j..].iter().map(|l| ('+', *l)));
    } else {
        // Riesige Bäume: alles ab der ersten Abweichung.
        let first = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
        ops.extend(a[..first].iter().map(|l| (' ', *l)));
        ops.extend(a[first..].iter().map(|l| ('-', *l)));
        ops.extend(b[first..].iter().map(|l| ('+', *l)));
    }
    // Nur Änderungen mit zwei Zeilen Kontext zeigen.
    const CONTEXT: usize = 2;
    let changed: Vec<usize> = ops.iter().enumerate().filter(|(_, (k, _))| *k != ' ').map(|(i, _)| i).collect();
    let near = |i: usize| changed.iter().any(|&c| c.abs_diff(i) <= CONTEXT);
    let mut out = String::new();
    let (mut lines, mut skipped) = (0usize, false);
    for (i, (kind, line)) in ops.iter().enumerate() {
        if !near(i) {
            skipped = true;
            continue;
        }
        if skipped && !out.is_empty() {
            let _ = writeln!(out, "{indent}  …");
        }
        skipped = false;
        if lines >= 80 {
            let _ = writeln!(out, "{indent}  … (weitere Änderungen in der .actual-Datei)");
            break;
        }
        let _ = writeln!(out, "{indent}{kind} {line}");
        lines += 1;
    }
    out.trim_end().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_become_file_names() {
        assert!(check_name("start").is_ok());
        assert!(check_name("dialog-open_2.dark").is_ok());
        assert!(check_name("").is_err());
        assert!(check_name("../x").is_err());
        assert!(check_name("a/b").is_err());
        assert!(check_name(".hidden").is_err());
    }

    #[test]
    fn snapshot_dir_is_next_to_the_test_file() {
        let manifest = env!("CARGO_MANIFEST_DIR");
        let dir = snapshot_dir(Location { manifest_dir: manifest, file: file!() });
        assert_eq!(dir, Path::new(manifest).join("src/snapshots"));
        // Workspace-relativer Pfad (so liefert ihn `file!()` im Workspace).
        let dir = snapshot_dir(Location { manifest_dir: manifest, file: "crates/velt-testing/src/snapshot.rs" });
        assert_eq!(dir, Path::new(manifest).join("src/snapshots"));
    }

    #[test]
    fn diff_shows_changes_with_context() {
        let old = "window \"A\" 800x600\n  group\n    label \"0\"\n    button \"+1\"\n  a\n  b\n  c\n  d\n  e\n";
        let new = "window \"A\" 800x600\n  group\n    label \"1\"\n    button \"+1\"\n  a\n  b\n  c\n  d\n  e\n";
        let d = line_diff(old, new, "");
        assert_eq!(
            d,
            "  window \"A\" 800x600\n    group\n-     label \"0\"\n+     label \"1\"\n      button \"+1\"\n    a"
        );
        assert!(line_diff("x\n", "x\ny\n", "").ends_with("+ y"));
    }

    #[test]
    fn platform_names_os_and_arch() {
        let p = platform();
        assert!(p.starts_with(std::env::consts::OS), "{p}");
        assert!(p.ends_with(std::env::consts::ARCH), "{p}");
    }
}
