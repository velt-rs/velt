//! Dateisystem rund um App-Bundles: einlesen (mit Prüfsummen), klonen, atomar tauschen.

use std::fs;
use std::path::{Component, Path, PathBuf};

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
        let mode = mode_of(&meta);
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
    parts.map(|p| p.join("/")).ok_or_else(|| Error::Config(format!("Dateiname ist kein UTF-8: {}", path.display())))
}

/// Manifest-Pfad (`a/b/c`) unter `root` auflösen. Nur für Pfade aus einem *lokalen* Scan –
/// Pfade aus einem Manifest gehen über [`join_checked`].
pub(crate) fn join(root: &Path, rel: &str) -> PathBuf {
    let mut p = root.to_path_buf();
    p.extend(rel.split('/'));
    p
}

/// Manifest-Pfad sicher unter `root` auflösen. Prüft (zusätzlich zu `Manifest::validate`),
/// dass jeder Teil ein ganz normaler Name ist: kein `..`, kein absoluter Pfad, kein
/// Laufwerks-/UNC-Präfix, kein `\` als versteckter Trenner unter Windows.
pub(crate) fn join_checked(root: &Path, rel: &str) -> Result<PathBuf> {
    crate::manifest::check_rel_path(rel)?;
    let mut p = root.to_path_buf();
    for part in rel.split('/') {
        let mut comps = Path::new(part).components();
        match (comps.next(), comps.next()) {
            (Some(Component::Normal(n)), None) if n == std::ffi::OsStr::new(part) => p.push(n),
            _ => return Err(Error::Manifest(format!("unsicherer Pfad im Manifest: {rel:?}"))),
        }
    }
    Ok(p)
}

/// Stellt sicher, dass zwischen `root` und `path` nur echte Ordner liegen – kein Symlink,
/// über den ein Schreibzugriff aus dem Bundle heraus umgeleitet werden könnte.
pub(crate) fn check_no_symlink_parents(root: &Path, path: &Path) -> Result<()> {
    let Ok(rel) = path.strip_prefix(root) else {
        return Err(Error::Install(format!("{} liegt nicht unter {}", path.display(), root.display())));
    };
    let mut cur = root.to_path_buf();
    let parts: Vec<_> = rel.components().collect();
    for c in parts.iter().take(parts.len().saturating_sub(1)) {
        cur.push(c.as_os_str());
        let ft = fs::symlink_metadata(&cur).ctx("Ordner prüfen", &cur)?.file_type();
        if !ft.is_dir() {
            return Err(Error::Install(format!("{} ist kein echter Ordner – Schreiben verweigert", cur.display())));
        }
    }
    Ok(())
}

/// Neue Datei anlegen, die es noch nicht geben darf (`O_CREAT | O_EXCL`). Folgt keinem
/// Symlink am Ziel und überschreibt nie etwas Vorhandenes.
pub(crate) fn create_new_file(path: &Path) -> std::io::Result<fs::File> {
    fs::OpenOptions::new().write(true).create_new(true).open(path)
}

/// Unix-Rechte eines Eintrags (`0o7777`-Anteil). Windows kennt keine Unix-Rechte: Ordner
/// gelten als `755`, Dateien als `644` (ohne Schreibrecht, wenn schreibgeschützt).
pub(crate) fn mode_of(meta: &fs::Metadata) -> u32 {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.permissions().mode() & 0o7777
    }
    #[cfg(not(unix))]
    {
        let base = if meta.is_dir() { 0o755 } else { 0o644 };
        if meta.permissions().readonly() { base & !0o222 } else { base }
    }
}

/// Symlink anlegen (Ziel relativ, mit `/` getrennt). Unter Windows braucht das
/// Entwicklermodus oder Admin-Rechte; Ordner- und Datei-Links werden unterschieden.
pub(crate) fn symlink(target: &str, link: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(target, link)
    }
    #[cfg(windows)]
    {
        let native = target.replace('/', "\\");
        let is_dir = link.parent().is_some_and(|p| p.join(&native).is_dir());
        if is_dir {
            std::os::windows::fs::symlink_dir(&native, link)
        } else {
            std::os::windows::fs::symlink_file(&native, link)
        }
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (target, link);
        Err(std::io::Error::new(std::io::ErrorKind::Unsupported, "Symlinks werden auf diesem System nicht unterstützt"))
    }
}

#[cfg(target_os = "macos")]
fn cstr(p: &Path) -> std::io::Result<std::ffi::CString> {
    use std::os::unix::ffi::OsStrExt;
    std::ffi::CString::new(p.as_os_str().as_bytes()).map_err(|_| std::io::Error::other("Pfad enthält NUL"))
}

/// Datei kopieren – auf APFS als Copy-on-Write-Klon (sofort, kein Extra-Platz). `dst` darf
/// noch nicht existieren; ein Symlink an seiner Stelle wird nie verfolgt.
pub(crate) fn clone_file(src: &Path, dst: &Path) -> std::io::Result<()> {
    #[cfg(target_os = "macos")]
    {
        let (s, d) = (cstr(src)?, cstr(dst)?);
        // SAFETY: zwei gültige, NUL-terminierte Pfade. CLONE_NOFOLLOW: ist `src` ein Symlink,
        // wird der Link selbst geklont; `dst` darf laut clonefile(2) ohnehin nicht existieren.
        const CLONE_NOFOLLOW: u32 = 0x0001; // <sys/clonefile.h>, fehlt im libc-Crate
        if unsafe { libc::clonefile(s.as_ptr(), d.as_ptr(), CLONE_NOFOLLOW) } == 0 {
            return Ok(());
        }
    }
    // Kein `fs::copy`: das öffnet das Ziel mit O_TRUNC und folgt dort einem Symlink.
    let mut r = fs::File::open(src)?;
    let mut w = create_new_file(dst)?;
    std::io::copy(&mut r, &mut w)?;
    Ok(())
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
            let mode = mode_of(&fs::metadata(join(src, rel)).ctx("Datei lesen", &join(src, rel))?);
            set_mode(&join(dst, rel), mode)?;
        }
    }
    let mode = mode_of(&fs::metadata(src).ctx("Ordner lesen", src)?);
    set_mode(dst, mode)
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

/// Unix-Rechte setzen. Unter Windows bewusst ohne Wirkung (keine Unix-Rechte).
pub(crate) fn set_mode(path: &Path, mode: u32) -> Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).ctx("Rechte setzen", path)
    }
    #[cfg(not(unix))]
    {
        let _ = (path, mode);
        Ok(())
    }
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

fn make_writable(path: &Path) {
    let Ok(m) = fs::symlink_metadata(path) else { return };
    if m.file_type().is_symlink() {
        return;
    }
    #[cfg(unix)]
    if m.is_dir() {
        let _ = set_mode(path, (mode_of(&m) | 0o700) & 0o7777);
    }
    #[cfg(not(unix))]
    {
        // Windows: schreibgeschützte Dateien lassen sich nicht löschen.
        let mut p = m.permissions();
        #[allow(clippy::permissions_set_readonly_false)]
        p.set_readonly(false);
        let _ = fs::set_permissions(path, p);
    }
    if m.is_dir()
        && let Ok(rd) = fs::read_dir(path)
    {
        for e in rd.flatten() {
            make_writable(&e.path());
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
            return Err(Error::Install(format!(
                "atomarer Tausch {} ⇄ {} fehlgeschlagen: {e}",
                a.display(),
                b.display()
            )));
        }
        Ok(())
    }
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::ffi::OsStrExt;
        let c = |p: &Path| {
            std::ffi::CString::new(p.as_os_str().as_bytes()).map_err(|_| std::io::Error::other("Pfad enthält NUL"))
        };
        let (ca, cb) = (c(a).ctx("Tauschen", a)?, c(b).ctx("Tauschen", b)?);
        // SAFETY: gültige C-Strings; renameat2(RENAME_EXCHANGE) tauscht atomar (ab Linux 3.15).
        let r =
            unsafe { libc::renameat2(libc::AT_FDCWD, ca.as_ptr(), libc::AT_FDCWD, cb.as_ptr(), libc::RENAME_EXCHANGE) };
        if r == 0 {
            return Ok(());
        }
        // Dateisystem/Kernel ohne RENAME_EXCHANGE → nicht-atomarer Weg unten.
    }
    #[cfg(not(target_os = "macos"))]
    {
        // Nicht atomar (Fallback für andere Systeme): über einen Zwischennamen.
        let tmp = sibling(b, ".velt-swap");
        fs::rename(b, &tmp).ctx("Umbenennen", b)?;
        if let Err(e) = fs::rename(a, b) {
            // Ursprungszustand wiederherstellen, damit `b` nicht verschwindet.
            let _ = fs::rename(&tmp, b);
            return Err(Error::Io { context: format!("Umbenennen: {}", a.display()), source: e });
        }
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
        assert_eq!(
            bundle_of_exe(Path::new("/Applications/Demo.app/Contents/MacOS/demo")),
            Some(PathBuf::from("/Applications/Demo.app"))
        );
        assert_eq!(bundle_of_exe(Path::new("/usr/local/bin/demo")), None);
        assert_eq!(sibling(Path::new("/A/Demo.app"), ".velt-new"), PathBuf::from("/A/Demo.app.velt-new"));
    }
}
