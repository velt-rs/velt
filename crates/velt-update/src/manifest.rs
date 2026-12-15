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

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::util::is_sha256_hex;

/// Aktuelle Formatversion. Ältere Updater lehnen neuere Formate ab, statt zu raten.
pub const FORMAT: u32 = 1;

/// Obergrenzen gegen OOM/Overflow aus einem fehlerhaften (wenn auch signierten) Manifest.
const MAX_FILES: usize = 100_000;
const MAX_FILE_SIZE: u64 = 2 << 30;
const MAX_PATCH_SIZE: u64 = 512 << 20;
const MAX_TOTAL_SIZE: u64 = 8 << 30;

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
        u32::from_str_radix(&s, 8)
            .map_err(|_| serde::de::Error::custom(format!("ungültige Rechte '{s}' (oktal erwartet)")))
    }
}

impl FileEntry {
    pub fn dir(path: impl Into<String>, mode: u32) -> FileEntry {
        FileEntry {
            path: path.into(),
            kind: EntryKind::Dir,
            mode,
            size: 0,
            sha256: String::new(),
            target: None,
            url: None,
            patches: Vec::new(),
        }
    }

    pub fn file(path: impl Into<String>, mode: u32, size: u64, sha256: String) -> FileEntry {
        FileEntry {
            path: path.into(),
            kind: EntryKind::File,
            mode,
            size,
            sha256,
            target: None,
            url: None,
            patches: Vec::new(),
        }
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
        let m: Manifest =
            serde_json::from_slice(bytes).map_err(|e| Error::Manifest(format!("kein gültiges JSON: {e}")))?;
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
        if self.files.len() > MAX_FILES {
            return Err(Error::Manifest(format!(
                "zu viele Dateien im Manifest ({}, max {MAX_FILES})",
                self.files.len()
            )));
        }
        // Pfad → Art aller bisher gesehenen Einträge (Eltern stehen immer vor ihren Kindern).
        let mut seen: HashMap<&str, EntryKind> = HashMap::new();
        let mut total = 0u64;
        for e in &self.files {
            check_rel_path(&e.path)?;
            if seen.contains_key(e.path.as_str()) {
                return Err(Error::Manifest(format!("Pfad doppelt: {}", e.path)));
            }
            // Jeder Elternordner muss vorher als echter Ordner im Manifest stehen – so kann kein
            // Eintrag *durch* einen Symlink hindurch geschrieben werden.
            if let Some((parent, _)) = e.path.rsplit_once('/') {
                match seen.get(parent) {
                    Some(EntryKind::Dir) => {}
                    Some(_) => {
                        return Err(Error::Manifest(format!(
                            "{} liegt unter einem Symlink oder einer Datei ({parent})",
                            e.path
                        )));
                    }
                    None => return Err(Error::Manifest(format!("Elternordner fehlt oder steht zu spät: {}", e.path))),
                }
            }
            seen.insert(e.path.as_str(), e.kind);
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
                    if e.size > MAX_FILE_SIZE {
                        return Err(Error::Manifest(format!(
                            "Datei {} ist zu groß ({} Bytes, max {MAX_FILE_SIZE})",
                            e.path, e.size
                        )));
                    }
                    total = total
                        .checked_add(e.size)
                        .filter(|t| *t <= MAX_TOTAL_SIZE)
                        .ok_or_else(|| Error::Manifest(format!("Gesamtgröße überschreitet {MAX_TOTAL_SIZE} Bytes")))?;
                    for p in &e.patches {
                        if !is_sha256_hex(&p.from_sha256) || !is_sha256_hex(&p.sha256) || p.url.is_empty() {
                            return Err(Error::Manifest(format!("Patch-Eintrag unvollständig bei {}", e.path)));
                        }
                        if p.size > MAX_PATCH_SIZE {
                            return Err(Error::Manifest(format!(
                                "Patch für {} ist zu groß ({} Bytes, max {MAX_PATCH_SIZE})",
                                e.path, p.size
                            )));
                        }
                    }
                }
                EntryKind::Symlink => {
                    let t = e.target.as_deref().unwrap_or("");
                    check_symlink_target(&e.path, t)?;
                }
            }
        }
        check_symlink_chains(&self.files)
    }

    /// Summe aller Dateigrößen (= Voll-Download des Bundles).
    pub fn total_size(&self) -> u64 {
        self.files.iter().filter(|e| e.kind == EntryKind::File).fold(0u64, |total, e| total.saturating_add(e.size))
    }
}

/// Relativer Pfad, nur mit `/` getrennt, aus lauter gewöhnlichen Namen. Abgelehnt werden:
/// leere Pfade/Teile, `.`, `..` (und Namen nur aus Punkten/Leerzeichen, die Windows zu `..`
/// kürzt), absolute Pfade, `\` (Windows-Trenner), `:` (Laufwerk `C:`, NTFS-Streams),
/// Steuerzeichen, zu lange Pfade – unter Windows zusätzlich reservierte Gerätenamen
/// (`CON`, `NUL`, `COM1` …) und Namen mit Punkt/Leerzeichen am Ende.
pub(crate) fn check_rel_path(p: &str) -> Result<()> {
    let bad = p.is_empty()
        || p.len() > 1024
        || p.starts_with('/')
        || p.chars().any(|c| c.is_control() || c == '\\' || c == ':')
        || p.split('/').any(|c| !is_plain_name(c));
    if bad { Err(Error::Manifest(format!("unsicherer Pfad im Manifest: {p:?}"))) } else { Ok(()) }
}

/// Ein einzelner, harmloser Datei-/Ordnername.
fn is_plain_name(c: &str) -> bool {
    if c.is_empty() || c.len() > 255 || c.chars().all(|ch| ch == '.' || ch == ' ') {
        return false;
    }
    if cfg!(windows) {
        if c.ends_with('.') || c.ends_with(' ') {
            return false;
        }
        let stem = c.split('.').next().unwrap_or(c).trim_end().to_ascii_uppercase();
        let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$")
            || ((stem.starts_with("COM") || stem.starts_with("LPT"))
                && stem.len() == 4
                && stem.as_bytes()[3].is_ascii_digit());
        if reserved {
            return false;
        }
    }
    true
}

/// Symlink-Ziel muss relativ sein und darf das Bundle nicht verlassen
/// (Apple-Codesignatur verlangt das ohnehin).
pub(crate) fn check_symlink_target(link: &str, target: &str) -> Result<()> {
    let err = || Error::Manifest(format!("Symlink {link:?} zeigt aus dem Bundle heraus: {target:?}"));
    if target.is_empty()
        || target.len() > 1024
        || target.starts_with('/')
        || target.chars().any(|c| c.is_control() || c == '\\' || c == ':')
    {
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

/// Löst jedes Symlink-Ziel so auf, wie es das Dateisystem täte – *einschließlich* anderer
/// Symlinks aus demselben Manifest – und prüft, dass keine Kette das Bundle verlässt.
/// Rein lexikalisch reicht nicht: `A/B/tief → ../..` ist harmlos, `x → A/B/tief/../..`
/// aber landet über den ersten Link außerhalb.
fn check_symlink_chains(files: &[FileEntry]) -> Result<()> {
    let links: HashMap<&str, &str> = files
        .iter()
        .filter(|e| e.kind == EntryKind::Symlink)
        .map(|e| (e.path.as_str(), e.target.as_deref().unwrap_or("")))
        .collect();
    for (&link, &target) in &links {
        resolve_in_bundle(&links, link, target)?;
    }
    Ok(())
}

/// Höchstzahl aufgelöster Symlinks je Pfad (wie `MAXSYMLINKS`) – fängt Schleifen ab.
const MAX_SYMLINK_HOPS: usize = 32;

fn resolve_in_bundle(links: &HashMap<&str, &str>, link: &str, target: &str) -> Result<()> {
    let escape =
        || Error::Manifest(format!("Symlink {link:?} → {target:?} führt (über andere Symlinks) aus dem Bundle heraus"));
    // Start im Ordner des Links (Pfad relativ zum Bundle, leer = Bundle-Wurzel).
    let mut cur: Vec<&str> = link.split('/').collect();
    cur.pop();
    let mut todo: std::collections::VecDeque<&str> = target.split('/').collect();
    let mut hops = 0;
    while let Some(c) = todo.pop_front() {
        match c {
            "" | "." => {}
            ".." => {
                if cur.pop().is_none() {
                    return Err(escape());
                }
            }
            name => {
                cur.push(name);
                if let Some(next) = links.get(cur.join("/").as_str()) {
                    hops += 1;
                    if hops > MAX_SYMLINK_HOPS {
                        return Err(Error::Manifest(format!("Symlink-Schleife bei {link:?}")));
                    }
                    if next.starts_with('/') {
                        return Err(escape());
                    }
                    // Den Link durch sein Ziel ersetzen (relativ zu *seinem* Ordner).
                    cur.pop();
                    for part in next.split('/').rev() {
                        todo.push_front(part);
                    }
                }
            }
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
    fn rejects_declared_sizes_above_the_budget() {
        let mut m = sample();
        m.files[2].size = MAX_FILE_SIZE + 1;
        assert!(matches!(m.validate(), Err(Error::Manifest(_))));
        let mut m = sample();
        m.files[2].size = MAX_FILE_SIZE;
        let sha = m.files[2].sha256.clone();
        m.files[2].patches.push(PatchEntry {
            from_version: "0.9.0".into(),
            from_sha256: sha,
            url: "patches/x.bsdiff".into(),
            sha256: crate::util::sha256_hex(b"p"),
            size: MAX_PATCH_SIZE + 1,
        });
        assert!(matches!(m.validate(), Err(Error::Manifest(_))));
        let mut m = sample();
        m.files[2].size = u64::MAX;
        assert!(matches!(m.validate(), Err(Error::Manifest(_))));
        assert_eq!(sample().total_size(), 1);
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
    fn rejects_traversal_and_platform_tricks() {
        for p in [
            "..",
            "a/..",
            "Contents/../../../etc/passwd",
            "/abs",
            "//server/share/x",
            "\\\\server\\share\\x",
            "..\\..\\evil",
            "Contents\\..\\..\\x",
            "C:\\Windows\\evil.dll",
            "C:/Windows/evil.dll",
            "C:evil",
            "Contents/file:stream",
            "...",
            ". .",
            ".. ",
            "Contents/a\nb",
            "Contents/a\u{0}b",
            "a/",
            "/",
        ] {
            assert!(check_rel_path(p).is_err(), "{p:?} hätte abgelehnt werden müssen");
        }
        let long = "a".repeat(256);
        assert!(check_rel_path(&long).is_err());
        for p in ["Contents/MacOS/demo", "Contents/Resources/de.lproj/Localizable.strings", "x/.hidden", "a..b"] {
            assert!(check_rel_path(p).is_ok(), "{p:?}");
        }
    }

    #[test]
    fn rejects_symlink_targets_with_platform_tricks() {
        for t in ["..\\..\\x", "C:\\x", "C:x", "/etc", "a\u{0}b", ""] {
            assert!(check_symlink_target("Contents/x", t).is_err(), "{t:?}");
        }
    }

    #[test]
    fn rejects_symlink_chain_escape() {
        // Jeder Link einzeln lexikalisch harmlos – zusammen landen sie außerhalb des Bundles.
        let mut m = sample();
        m.files.push(FileEntry::dir("Contents/A", 0o755));
        m.files.push(FileEntry::dir("Contents/A/B", 0o755));
        m.files.push(FileEntry::symlink("Contents/A/B/tief", "../.."));
        m.files.push(FileEntry::symlink("Contents/raus", "A/B/tief/../.."));
        m.files.sort_by(|a, b| a.path.cmp(&b.path));
        assert!(check_symlink_target("Contents/raus", "A/B/tief/../..").is_ok(), "lexikalisch unauffällig");
        let err = m.validate().unwrap_err().to_string();
        assert!(err.contains("Bundle"), "{err}");

        // Schleifen werden erkannt statt endlos aufgelöst.
        let mut m = sample();
        m.files.push(FileEntry::symlink("Contents/p", "q"));
        m.files.push(FileEntry::symlink("Contents/q", "p"));
        m.files.sort_by(|a, b| a.path.cmp(&b.path));
        assert!(m.validate().is_err());

        // Harmlose Framework-Struktur bleibt erlaubt.
        let mut m = sample();
        for d in ["Contents/Frameworks", "Contents/Frameworks/X.framework", "Contents/Frameworks/X.framework/Versions"]
        {
            m.files.push(FileEntry::dir(d, 0o755));
        }
        m.files.push(FileEntry::dir("Contents/Frameworks/X.framework/Versions/A", 0o755));
        m.files.push(FileEntry::symlink("Contents/Frameworks/X.framework/Versions/Current", "A"));
        m.files.push(FileEntry::symlink("Contents/Frameworks/X.framework/X", "Versions/Current/X"));
        m.files.sort_by(|a, b| a.path.cmp(&b.path));
        m.validate().unwrap();
    }

    #[test]
    fn rejects_entries_below_symlinks_or_without_parent() {
        // Datei *durch* einen Symlink-Ordner hindurch → abgelehnt.
        let mut m = sample();
        m.files.push(FileEntry::symlink("Contents/Lnk", "MacOS"));
        let sha = crate::util::sha256_hex(b"y");
        let mut f = FileEntry::file("Contents/Lnk/evil", 0o644, 1, sha.clone());
        f.url = Some(format!("files/{sha}"));
        m.files.push(f);
        m.files.sort_by(|a, b| a.path.cmp(&b.path));
        assert!(m.validate().unwrap_err().to_string().contains("Symlink"));

        // Elternordner fehlt.
        let mut m = sample();
        m.files.remove(1); // "Contents/MacOS"
        assert!(m.validate().is_err());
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
