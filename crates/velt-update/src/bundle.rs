//! Dateisystem rund um App-Bundles: einlesen (mit Prüfsummen), klonen, atomar tauschen.

use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};

use crate::error::{Error, IoContext, Result};
use crate::manifest::{EntryKind, FileEntry};
use crate::util::sha256_file;

/// Liest ein Bundle rekursiv ein: Ordner, Dateien (mit SHA-256 und Größe), Symlinks.
/// Pfade sind relativ zum Bundle und sortiert (Eltern vor Kindern).
pub fn scan_bundle(root: &Path) -> Result<Vec<FileEntry>> {
    let meta = fs::metadata(root).ctx("Bundle lesen", root)?;
    if !meta.is_dir() {
        return Err(Error::Config(format!("{} ist kein Ordner", root.display())));
    }
    let mut out = Vec::new();
    walk(root, root, &mut out)?;
    out.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(out)
}

fn walk(root: &Path, dir: &Path, out: &mut Vec<FileEntry>) -> Result<()> {
    for item in fs::read_dir(dir).ctx("Ordner lesen", dir)? {
        let item = item.ctx("Ordner lesen", dir)?;
        let path = item.path();
        let meta = fs::symlink_metadata(&path).ctx("Datei lesen", &path)?;
        let rel = rel_string(root, &path)?;
        let mode = meta.permissions().mode() & 0o7777;
        let ft = meta.file_type();
        if ft.is_symlink() {
            let target = fs::read_link(&path).ctx("Symlink lesen", &path)?;
            let target = target
                .to_str()
                .ok_or_else(|| Error::Config(format!("Symlink-Ziel ist kein UTF-8: {}", path.display())))?;
            out.push(FileEntry::symlink(rel, target));
        } else if ft.is_dir() {
            out.push(FileEntry::dir(rel, mode));
            walk(root, &path, out)?;
        } else if ft.is_file() {
            let (sha, size) = sha256_file(&path).ctx("Prüfsumme bilden", &path)?;
            out.push(FileEntry::file(rel, mode, size, sha));
        } else {
            return Err(Error::Config(format!("Sonderdatei im Bundle nicht erlaubt: {}", path.display())));
        }
    }
    Ok(())
}

fn rel_string(root: &Path, path: &Path) -> Result<String> {
    let rel = path.strip_prefix(root).expect("liegt unter root");
    let parts: Option<Vec<&str>> = rel.components().map(|c| c.as_os_str().to_str()).collect();
    parts
        .map(|p| p.join("/"))
        .ok_or_else(|| Error::Config(format!("Dateiname ist kein UTF-8: {}", path.display())))
}

/// Manifest-Pfad (`a/b/c`) unter `root` auflösen.
pub(crate) fn join(root: &Path, rel: &str) -> PathBuf {
    let mut p = root.to_path_buf();
    p.extend(rel.split('/'));
    p
}

#[cfg(target_os = "macos")]
fn cstr(p: &Path) -> std::io::Result<std::ffi::CString> {
    use std::os::unix::ffi::OsStrExt;
    std::ffi::CString::new(p.as_os_str().as_bytes()).map_err(|_| std::io::Error::other("Pfad enthält NUL"))
}

/// Datei kopieren – auf APFS als Copy-on-Write-Klon (sofort, kein Extra-Platz).
pub(crate) fn clone_file(src: &Path, dst: &Path) -> std::io::Result<()> {
    #[cfg(target_os = "macos")]
    {
        let (s, d) = (cstr(src)?, cstr(dst)?);
        // SAFETY: zwei gültige, NUL-terminierte Pfade; Flags 0 = Symlinks folgen ist hier egal (nur Dateien).
        if unsafe { libc::clonefile(s.as_ptr(), d.as_ptr(), 0) } == 0 {
            return Ok(());
        }
    }
    fs::copy(src, dst).map(|_| ())
}

/// Ganzen Baum kopieren (Ordner, Dateien als Klon, Symlinks, Rechte).
pub fn copy_tree(src: &Path, dst: &Path) -> Result<()> {
    let entries = scan_shallow(src)?;
    fs::create_dir(dst).ctx("Ordner anlegen", dst)?;
    for (rel, kind, target) in &entries {
        let (s, d) = (join(src, rel), join(dst, rel));
        match kind {
            EntryKind::Dir => fs::create_dir(&d).ctx("Ordner anlegen", &d)?,
            EntryKind::File => clone_file(&s, &d).ctx("Datei kopieren", &d)?,
            EntryKind::Symlink => symlink(target.as_deref().unwrap_or(""), &d).ctx("Symlink anlegen", &d)?,
        }
    }
    // Rechte am Schluss, damit schreibgeschützte Ordner das Befüllen nicht blockieren.
    for (rel, kind, _) in entries.iter().rev() {
        if *kind != EntryKind::Symlink {
            let mode = fs::metadata(join(src, rel)).ctx("Datei lesen", &join(src, rel))?.permissions().mode();
            set_mode(&join(dst, rel), mode & 0o7777)?;
        }
    }
    let mode = fs::metadata(src).ctx("Ordner lesen", src)?.permissions().mode();
    set_mode(dst, mode & 0o7777)
}

/// Wie `scan_bundle`, aber ohne Prüfsummen (schnell, nur Struktur).
fn scan_shallow(root: &Path) -> Result<Vec<(String, EntryKind, Option<String>)>> {
    fn rec(root: &Path, dir: &Path, out: &mut Vec<(String, EntryKind, Option<String>)>) -> Result<()> {
        for item in fs::read_dir(dir).ctx("Ordner lesen", dir)? {
            let path = item.ctx("Ordner lesen", dir)?.path();
            let ft = fs::symlink_metadata(&path).ctx("Datei lesen", &path)?.file_type();
            let rel = rel_string(root, &path)?;
            if ft.is_symlink() {
                let t = fs::read_link(&path).ctx("Symlink lesen", &path)?;
                out.push((rel, EntryKind::Symlink, Some(t.to_string_lossy().into_owned())));
            } else if ft.is_dir() {
                out.push((rel, EntryKind::Dir, None));
                rec(root, &path, out)?;
            } else {
                out.push((rel, EntryKind::File, None));
            }
        }
        Ok(())
    }
    let mut out = Vec::new();
    rec(root, root, &mut out)?;
    out.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(out)
}

pub(crate) fn set_mode(path: &Path, mode: u32) -> Result<()> {
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).ctx("Rechte setzen", path)
}

/// Ordner rekursiv löschen; „gibt es nicht“ ist kein Fehler. Schreibgeschützte Ordner
/// werden vorher wieder beschreibbar gemacht.
pub(crate) fn remove_tree(path: &Path) -> Result<()> {
    match fs::symlink_metadata(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(Error::Io { context: format!("Löschen: {}", path.display()), source: e }),
        Ok(m) if !m.is_dir() => return fs::remove_file(path).ctx("Löschen", path),
        Ok(_) => {}
    }
    if fs::remove_dir_all(path).is_ok() {
        return Ok(());
    }
    make_writable(path);
    fs::remove_dir_all(path).ctx("Löschen", path)
}

fn make_writable(dir: &Path) {
    if let Ok(m) = fs::symlink_metadata(dir)
        && m.is_dir()
    {
        let _ = fs::set_permissions(dir, fs::Permissions::from_mode((m.permissions().mode() | 0o700) & 0o7777));
        if let Ok(rd) = fs::read_dir(dir) {
            for e in rd.flatten() {
                make_writable(&e.path());
            }
        }
    }
}

/// Tauscht zwei Ordner atomar (macOS: `renamex_np(…, RENAME_SWAP)`). Beide müssen existieren
/// und auf demselben Volume liegen. Danach liegt der Inhalt von `a` unter `b` und umgekehrt.
pub(crate) fn swap(a: &Path, b: &Path) -> Result<()> {
    #[cfg(target_os = "macos")]
    {
        let (ca, cb) = (cstr(a).ctx("Tauschen", a)?, cstr(b).ctx("Tauschen", b)?);
        // SAFETY: gültige C-Strings; renamex_np ist ein reiner Systemaufruf.
        let r = unsafe { libc::renamex_np(ca.as_ptr(), cb.as_ptr(), libc::RENAME_SWAP) };
        if r != 0 {
            let e = std::io::Error::last_os_error();
            return Err(Error::Install(format!("atomarer Tausch {} ⇄ {} fehlgeschlagen: {e}", a.display(), b.display())));
        }
        Ok(())
    }
    #[cfg(not(target_os = "macos"))]
    {
        // Nicht atomar (Fallback für andere Systeme): über einen Zwischennamen.
        let tmp = sibling(b, ".velt-swap");
        fs::rename(b, &tmp).ctx("Umbenennen", b)?;
        fs::rename(a, b).ctx("Umbenennen", a)?;
        fs::rename(&tmp, a).ctx("Umbenennen", &tmp)
    }
}

/// `Demo.app` + `.velt-new` → `Demo.app.velt-new` (gleicher Ordner, gleiches Volume).
pub(crate) fn sibling(bundle: &Path, suffix: &str) -> PathBuf {
    let mut s = bundle.as_os_str().to_os_string();
    s.push(suffix);
    PathBuf::from(s)
}

/// Bundle eines Programms: `X.app/Contents/MacOS/bin` → `X.app`.
pub fn bundle_of_exe(exe: &Path) -> Option<PathBuf> {
    let macos = exe.parent()?;
    let contents = macos.parent()?;
    let app = contents.parent()?;
    let ok = macos.file_name()? == "MacOS" && contents.file_name()? == "Contents" && app.extension()? == "app";
    ok.then(|| app.to_path_buf())
}

/// Programmdatei eines Bundles (laut `CFBundleExecutable`, sonst die einzige in `Contents/MacOS`).
pub(crate) fn bundle_executable(bundle: &Path) -> Option<PathBuf> {
    let macos = bundle.join("Contents/MacOS");
    if let Ok(xml) = fs::read_to_string(bundle.join("Contents/Info.plist"))
        && let Some(name) = crate::util::plist_string(&xml, "CFBundleExecutable")
    {
        return Some(macos.join(name));
    }
    let mut files = fs::read_dir(&macos).ok()?.flatten().map(|e| e.path());
    let first = files.next()?;
    files.next().is_none().then_some(first)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exe_to_bundle() {
        assert_eq!(bundle_of_exe(Path::new("/Applications/Demo.app/Contents/MacOS/demo")), Some(PathBuf::from("/Applications/Demo.app")));
        assert_eq!(bundle_of_exe(Path::new("/usr/local/bin/demo")), None);
        assert_eq!(sibling(Path::new("/A/Demo.app"), ".velt-new"), PathBuf::from("/A/Demo.app.velt-new"));
    }
}
