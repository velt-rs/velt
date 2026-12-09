//! Dateiliste von `templates/project-extras/` – gemeinsam für `build.rs` (bettet die Dateien
//! in die CLI ein) und die Tests (prüfen, dass das Eingebettete dem Ordner entspricht).
//!
//! Bewusst ohne Abhängigkeiten: `build.rs` bindet diese Datei per `#[path]` ein.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Eine Datei unter `templates/project-extras/`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtraFile {
    /// Pfad relativ zum Extras-Ordner, immer mit `/` getrennt – genau so landet er im neuen Projekt.
    pub rel: String,
    /// Absoluter Pfad auf der Platte (für `include_bytes!`).
    pub abs: PathBuf,
    /// Unix-Ausführbit gesetzt (z. B. ein Skript unter `.devcontainer/`).
    pub executable: bool,
}

/// Platzhalter und Systemmüll, der nie in ein Projekt kopiert wird.
pub fn is_ignored(name: &str) -> bool {
    matches!(name, ".gitkeep" | ".keep" | ".DS_Store" | "Thumbs.db" | "desktop.ini")
        || name.ends_with('~')
        || name.ends_with(".swp")
}

/// Alle Dateien unter `root` (rekursiv, inklusive Punkt-Ordner wie `.github/`), sortiert nach Pfad.
/// Fehlt der Ordner, ist die Liste leer.
pub fn collect(root: &Path) -> io::Result<Vec<ExtraFile>> {
    let mut out = Vec::new();
    if root.is_dir() {
        walk(root, "", &mut out)?;
    }
    out.sort_by(|a, b| a.rel.cmp(&b.rel));
    Ok(out)
}

fn walk(dir: &Path, prefix: &str, out: &mut Vec<ExtraFile>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().into_string().map_err(|n| {
            io::Error::new(io::ErrorKind::InvalidData, format!("Dateiname ist kein UTF-8: {}", n.to_string_lossy()))
        })?;
        if is_ignored(&name) {
            continue;
        }
        let path = entry.path();
        let rel = if prefix.is_empty() { name } else { format!("{prefix}/{name}") };
        // `metadata` folgt Symlinks: verlinkte Dateien werden mit ihrem Inhalt eingebettet.
        let meta = fs::metadata(&path)?;
        if meta.is_dir() {
            walk(&path, &rel, out)?;
        } else if meta.is_file() {
            out.push(ExtraFile { rel, abs: path, executable: is_executable(&meta) });
        }
    }
    Ok(())
}

#[cfg(unix)]
fn is_executable(meta: &fs::Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    meta.permissions().mode() & 0o111 != 0
}

#[cfg(not(unix))]
fn is_executable(_meta: &fs::Metadata) -> bool {
    false
}
