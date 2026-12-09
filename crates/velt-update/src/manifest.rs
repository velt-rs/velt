//! Das Release-Manifest: vollständige Dateiliste eines Bundles mit Prüfsummen,
//! Download-Pfaden (inhaltsadressiert) und Patches von älteren Versionen.
//!
//! ```json
//! {
//!   "format": 1,
//!   "app_id": "com.example.demo",
//!   "version": "0.1.1",
//!   "pub_date": "2026-12-08T20:15:00Z",
//!   "notes": "Neuer Startbildschirm",
//!   "bundle": "Demo.app",
//!   "files": [
//!     { "path": "Contents", "kind": "dir", "mode": "755" },
//!     { "path": "Contents/MacOS/demo", "kind": "file", "mode": "755",
//!       "size": 9437184, "sha256": "…", "url": "files/…",
//!       "patches": [ { "from_version": "0.1.0", "from_sha256": "…",
//!                      "url": "patches/….bsdiff", "sha256": "…", "size": 412345 } ] },
//!     { "path": "Contents/Frameworks/X.framework/X", "kind": "symlink", "mode": "755",
//!       "target": "Versions/Current/X" }
//!   ]
//! }
//! ```

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::util::is_sha256_hex;

/// Aktuelle Formatversion. Ältere Updater lehnen neuere Formate ab, statt zu raten.
pub const FORMAT: u32 = 1;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Manifest {
    pub format: u32,
    /// Bundle-ID der App – muss zur laufenden App passen.
    pub app_id: String,
    pub version: String,
    /// Veröffentlichung, RFC 3339 (UTC).
    pub pub_date: String,
    #[serde(default)]
    pub notes: String,
    /// Name des Bundle-Ordners, z. B. `Demo.app` (nur zur Information).
    pub bundle: String,
    /// Alle Einträge des Bundles, sortiert (Eltern vor Kindern).
    pub files: Vec<FileEntry>,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum EntryKind {
    File,
    Dir,
    Symlink,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct FileEntry {
    /// Relativer Pfad im Bundle, mit `/` getrennt (ohne `Demo.app/` davor).
    pub path: String,
    pub kind: EntryKind,
    /// Unix-Rechte, im JSON als Oktal-String (`"755"`).
    #[serde(with = "octal")]
    pub mode: u32,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub size: u64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub sha256: String,
    /// Ziel eines Symlinks (relativ, muss im Bundle bleiben).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    /// Download der ganzen Datei, relativ zur Manifest-URL (inhaltsadressiert: `files/<sha256>`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Binär-Patches von älteren Ständen dieser Datei.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub patches: Vec<PatchEntry>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct PatchEntry {
    /// Version, aus der dieser Patch stammt (nur Info – maßgeblich ist `from_sha256`).
    pub from_version: String,
    /// SHA-256 der alten Datei, auf die der Patch passt.
    pub from_sha256: String,
    /// Relativ zur Manifest-URL, z. B. `patches/<from>-<to>.bsdiff`.
    pub url: String,
    /// SHA-256 der Patch-Datei selbst (wird *vor* dem Anwenden geprüft).
    pub sha256: String,
    pub size: u64,
}

fn is_zero(n: &u64) -> bool {
    *n == 0
}

mod octal {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(mode: &u32, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&format!("{mode:o}"))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<u32, D::Error> {
        let s = String::deserialize(d)?;
        u32::from_str_radix(&s, 8).map_err(|_| serde::de::Error::custom(format!("ungültige Rechte '{s}' (oktal erwartet)")))
    }
}

impl FileEntry {
    pub fn dir(path: impl Into<String>, mode: u32) -> FileEntry {
        FileEntry { path: path.into(), kind: EntryKind::Dir, mode, size: 0, sha256: String::new(), target: None, url: None, patches: Vec::new() }
    }

    pub fn file(path: impl Into<String>, mode: u32, size: u64, sha256: String) -> FileEntry {
        FileEntry { path: path.into(), kind: EntryKind::File, mode, size, sha256, target: None, url: None, patches: Vec::new() }
    }

    pub fn symlink(path: impl Into<String>, target: impl Into<String>) -> FileEntry {
        FileEntry {
            path: path.into(),
            kind: EntryKind::Symlink,
            mode: 0o755,
            size: 0,
            sha256: String::new(),
            target: Some(target.into()),
            url: None,
            patches: Vec::new(),
        }
    }
}

impl Manifest {
    pub fn to_json(&self) -> Vec<u8> {
        let mut v = serde_json::to_vec_pretty(self).expect("Manifest ist immer serialisierbar");
        v.push(b'\n');
        v
    }

    /// Parst die (bereits signaturgeprüften!) Bytes und prüft die Struktur.
    pub fn parse(bytes: &[u8]) -> Result<Manifest> {
        let m: Manifest = serde_json::from_slice(bytes).map_err(|e| Error::Manifest(format!("kein gültiges JSON: {e}")))?;
        m.validate()?;
        Ok(m)
    }

    /// Strukturprüfung: Format, eindeutige und sichere Pfade, Prüfsummen, Symlink-Ziele.
    pub fn validate(&self) -> Result<()> {
        if self.format != FORMAT {
            return Err(Error::Manifest(format!(
                "Format {} wird nicht unterstützt (dieser Updater kann Format {FORMAT}) – App manuell aktualisieren",
                self.format
            )));
        }
        if self.app_id.trim().is_empty() || self.version.trim().is_empty() {
            return Err(Error::Manifest("app_id oder version fehlt".into()));
        }
        let mut seen = std::collections::HashSet::new();
        for e in &self.files {
            check_rel_path(&e.path)?;
            if !seen.insert(e.path.as_str()) {
                return Err(Error::Manifest(format!("Pfad doppelt: {}", e.path)));
            }
            if e.mode > 0o7777 {
                return Err(Error::Manifest(format!("ungültige Rechte bei {}", e.path)));
            }
            match e.kind {
                EntryKind::Dir => {}
                EntryKind::File => {
                    if !is_sha256_hex(&e.sha256) {
                        return Err(Error::Manifest(format!("SHA-256 fehlt/ungültig bei {}", e.path)));
                    }
                    if e.url.as_deref().is_none_or(str::is_empty) {
                        return Err(Error::Manifest(format!("Download-URL fehlt bei {}", e.path)));
                    }
                    for p in &e.patches {
                        if !is_sha256_hex(&p.from_sha256) || !is_sha256_hex(&p.sha256) || p.url.is_empty() {
                            return Err(Error::Manifest(format!("Patch-Eintrag unvollständig bei {}", e.path)));
                        }
                    }
                }
                EntryKind::Symlink => {
                    let t = e.target.as_deref().unwrap_or("");
                    check_symlink_target(&e.path, t)?;
                }
            }
        }
        Ok(())
    }

    /// Summe aller Dateigrößen (= Voll-Download des Bundles).
    pub fn total_size(&self) -> u64 {
        self.files.iter().filter(|e| e.kind == EntryKind::File).map(|e| e.size).sum()
    }
}

/// Relativer Pfad ohne `..`, `.`, leere Teile oder absolute Anteile.
pub(crate) fn check_rel_path(p: &str) -> Result<()> {
    let bad = p.is_empty()
        || p.len() > 1024
        || p.starts_with('/')
        || p.contains('\0')
        || p.split('/').any(|c| c.is_empty() || c == "." || c == "..");
    if bad { Err(Error::Manifest(format!("unsicherer Pfad im Manifest: {p:?}"))) } else { Ok(()) }
}

/// Symlink-Ziel muss relativ sein und darf das Bundle nicht verlassen
/// (Apple-Codesignatur verlangt das ohnehin).
pub(crate) fn check_symlink_target(link: &str, target: &str) -> Result<()> {
    let err = || Error::Manifest(format!("Symlink {link:?} zeigt aus dem Bundle heraus: {target:?}"));
    if target.is_empty() || target.starts_with('/') || target.contains('\0') {
        return Err(err());
    }
    // Lexikalisch auflösen: Start im Ordner des Links.
    let mut depth = link.split('/').count() as i64 - 1;
    for c in target.split('/') {
        match c {
            "" | "." => {}
            ".." => {
                depth -= 1;
                if depth < 0 {
                    return Err(err());
                }
            }
            _ => depth += 1,
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Manifest {
        let sha = crate::util::sha256_hex(b"x");
        let mut f = FileEntry::file("Contents/MacOS/demo", 0o755, 1, sha.clone());
        f.url = Some(format!("files/{sha}"));
        Manifest {
            format: FORMAT,
            app_id: "com.example.demo".into(),
            version: "1.0.0".into(),
            pub_date: "2026-12-08T00:00:00Z".into(),
            notes: String::new(),
            bundle: "Demo.app".into(),
            files: vec![
                FileEntry::dir("Contents", 0o755),
                FileEntry::dir("Contents/MacOS", 0o755),
                f,
                FileEntry::symlink("Contents/MacOS/link", "demo"),
            ],
        }
    }

    #[test]
    fn json_roundtrip() {
        let m = sample();
        let json = m.to_json();
        assert!(String::from_utf8_lossy(&json).contains("\"mode\": \"755\""));
        assert_eq!(Manifest::parse(&json).unwrap(), m);
    }

    #[test]
    fn rejects_unsafe_paths() {
        for p in ["", "/etc/passwd", "../x", "Contents/../../x", "a//b", "a/./b"] {
            assert!(check_rel_path(p).is_err(), "{p}");
        }
        assert!(check_rel_path("Contents/Resources/a b.txt").is_ok());
        let mut m = sample();
        m.files.push(FileEntry::symlink("Contents/evil", "../../../etc"));
        assert!(matches!(m.validate(), Err(Error::Manifest(_))));
    }

    #[test]
    fn symlink_targets() {
        assert!(check_symlink_target("A.framework/Versions/Current", "A").is_ok());
        assert!(check_symlink_target("A.framework/A", "Versions/Current/A").is_ok());
        assert!(check_symlink_target("Contents/x", "../Info.plist").is_ok());
        assert!(check_symlink_target("Contents/x", "../../outside").is_err());
        assert!(check_symlink_target("x", "/abs").is_err());
    }

    #[test]
    fn rejects_unknown_format_and_bad_hash() {
        let mut m = sample();
        m.format = 99;
        assert!(m.validate().is_err());
        let mut m = sample();
        m.files[2].sha256 = "nope".into();
        assert!(m.validate().is_err());
    }
}
