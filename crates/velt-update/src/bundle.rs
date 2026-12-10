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

#[cfg(any(target_os = "macos", target_os = "linux"))]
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

/// Zwischenname für den alten Inhalt von `b`, wenn das System nicht atomar tauschen kann.
const SWAP_TMP: &str = ".velt-swap";
/// Journal dieses Tauschs: nennt beide Partner, damit [`recover_swap`] ihn reparieren kann.
const SWAP_JOURNAL: &str = ".velt-swap.json";

#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq, Eq)]
struct SwapJournal {
    /// Partner, dessen Inhalt nach `b` wandert.
    a: String,
    /// Der Platz, der nie dauerhaft fehlen darf (das installierte Bundle).
    b: String,
}

/// Tauscht zwei Ordner: danach liegt der Inhalt von `a` unter `b` und umgekehrt. Beide müssen
/// existieren und auf demselben Volume liegen.
///
/// - In einem atomaren Schritt, wo das Dateisystem es kann: macOS `renamex_np(RENAME_SWAP)`
///   (APFS, HFS+), Linux `renameat2(RENAME_EXCHANGE)` (ab Linux 3.15: ext4, btrfs, xfs, tmpfs …).
/// - Sonst (Windows, FAT/exFAT, manche Netzlaufwerke) drei Umbenennungen über
///   `<b>.velt-swap`, abgesichert durch ein Journal `<b>.velt-swap.json`, das vorher auf der Platte
///   steht. Scheitert ein Schritt, nimmt `swap` die erledigten zurück. Endet der Prozess
///   mittendrin, repariert [`recover_swap`] den Zustand beim nächsten Tausch und beim nächsten
///   Start (`startup_guard`): `b` fehlt höchstens bis dahin, und der alte Inhalt bleibt nicht unter
///   dem Zwischennamen liegen.
pub(crate) fn swap(a: &Path, b: &Path) -> Result<()> {
    recover_swap(b)?;
    for p in [a, b] {
        fs::symlink_metadata(p).ctx("Tauschen", p)?;
    }
    match exchange(a, b) {
        Ok(()) => Ok(()),
        Err(e) if exchange_unsupported(&e) => swap_journaled(a, b, &mut |from, to| fs::rename(from, to)),
        Err(e) => Err(Error::Install(format!("atomarer Tausch {} ⇄ {} fehlgeschlagen: {e}", a.display(), b.display()))),
    }
}

/// Der Systemaufruf, der zwei Namen atomar tauscht; `Unsupported` auf Systemen ohne.
fn exchange(a: &Path, b: &Path) -> std::io::Result<()> {
    #[cfg(target_os = "macos")]
    {
        let (ca, cb) = (cstr(a)?, cstr(b)?);
        // SAFETY: zwei gültige, NUL-terminierte Pfade; renamex_np ist ein reiner Systemaufruf.
        let r = unsafe { libc::renamex_np(ca.as_ptr(), cb.as_ptr(), libc::RENAME_SWAP) };
        if r == 0 { Ok(()) } else { Err(std::io::Error::last_os_error()) }
    }
    #[cfg(target_os = "linux")]
    {
        let (ca, cb) = (cstr(a)?, cstr(b)?);
        // SAFETY: zwei gültige, NUL-terminierte Pfade relativ zum Arbeitsordner (AT_FDCWD);
        // renameat2 ist ein reiner Systemaufruf.
        let r =
            unsafe { libc::renameat2(libc::AT_FDCWD, ca.as_ptr(), libc::AT_FDCWD, cb.as_ptr(), libc::RENAME_EXCHANGE) };
        if r == 0 { Ok(()) } else { Err(std::io::Error::last_os_error()) }
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    {
        let _ = (a, b);
        Err(std::io::Error::from(std::io::ErrorKind::Unsupported))
    }
}

/// Kann das Dateisystem (oder der Kernel) nicht atomar tauschen? Dann der Weg mit Journal –
/// andere Fehler (Rechte, fehlender Ordner, anderes Volume) gelten auch für ihn.
fn exchange_unsupported(e: &std::io::Error) -> bool {
    #[cfg(unix)]
    let os_says_unsupported = matches!(e.raw_os_error(), Some(c) if [libc::EINVAL, libc::ENOSYS, libc::ENOTSUP, libc::EOPNOTSUPP].contains(&c));
    #[cfg(not(unix))]
    let os_says_unsupported = false;
    e.kind() == std::io::ErrorKind::Unsupported || os_says_unsupported
}

/// Tausch ohne Systemunterstützung (siehe [`swap`]): `b` → Zwischenname, `a` → `b`,
/// Zwischenname → `a`. `rename` ist austauschbar, damit Tests jeden Schritt scheitern lassen.
pub(crate) fn swap_journaled(
    a: &Path,
    b: &Path,
    rename: &mut dyn FnMut(&Path, &Path) -> std::io::Result<()>,
) -> Result<()> {
    let tmp = sibling(b, SWAP_TMP);
    let journal = sibling(b, SWAP_JOURNAL);
    if fs::symlink_metadata(&tmp).is_ok() {
        return Err(Error::Install(format!(
            "{} liegt noch von einem unterbrochenen Tausch da – bitte von Hand prüfen",
            tmp.display()
        )));
    }
    write_journal(&journal, a, b)?;
    let failed =
        |what: &Path, e: std::io::Error| Error::Io { context: format!("Umbenennen: {}", what.display()), source: e };
    if let Err(e) = rename(b, &tmp) {
        drop_journal(&journal);
        return Err(failed(b, e));
    }
    if let Err(e) = rename(a, b) {
        // `b` sofort zurück; misslingt selbst das, repariert recover_swap es über das Journal.
        if rename(&tmp, b).is_ok() {
            drop_journal(&journal);
        }
        return Err(failed(a, e));
    }
    if let Err(e) = rename(&tmp, a) {
        // Ganz zurück auf den Anfang, statt den alten Inhalt unter dem Zwischennamen zu lassen.
        if rename(b, a).is_ok() && rename(&tmp, b).is_ok() {
            drop_journal(&journal);
        }
        return Err(failed(&tmp, e));
    }
    drop_journal(&journal);
    Ok(())
}

/// Repariert einen unterbrochenen Tausch ohne Systemunterstützung (siehe [`swap`]) am Bundle `b`;
/// ohne Zwischennamen gibt es nichts zu tun.
///
/// - `b` fehlt (Abbruch nach dem ersten Schritt) → Zwischenname → `b`: wie vor dem Tausch.
/// - `b` ist da, der Partner `a` aus dem Journal fehlt (Abbruch nach dem zweiten Schritt) →
///   Zwischenname → `a`: der Tausch ist fertig.
/// - Sonst ist unklar, was wohin gehört: nichts anfassen, Fehler.
pub(crate) fn recover_swap(b: &Path) -> Result<()> {
    let tmp = sibling(b, SWAP_TMP);
    let journal = sibling(b, SWAP_JOURNAL);
    let exists = |p: &Path| fs::symlink_metadata(p).is_ok();
    if !exists(&tmp) {
        // Journal ohne Zwischenname: vor dem ersten oder nach dem letzten Schritt unterbrochen.
        if exists(&journal) {
            drop_journal(&journal);
        }
        return Ok(());
    }
    let partner = fs::read(&journal)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<SwapJournal>(&bytes).ok())
        .filter(|j| Path::new(&j.b) == b)
        .map(|j| PathBuf::from(j.a));
    if !exists(b) {
        fs::rename(&tmp, b).ctx("Unterbrochenen Tausch zurücknehmen", &tmp)?;
        eprintln!("velt-update: unterbrochenen Tausch zurückgenommen – {} ist wieder da", b.display());
    } else if let Some(a) = partner.filter(|a| !exists(a)) {
        fs::rename(&tmp, &a).ctx("Unterbrochenen Tausch beenden", &tmp)?;
        eprintln!(
            "velt-update: unterbrochenen Tausch beendet – alter Inhalt von {} unter {}",
            b.display(),
            a.display()
        );
    } else {
        return Err(Error::Install(format!(
            "{} stammt von einem unterbrochenen Tausch, aber {} ist da – bitte von Hand aufräumen",
            tmp.display(),
            b.display()
        )));
    }
    drop_journal(&journal);
    Ok(())
}

/// Journal schreiben und samt Ordnereintrag auf die Platte bringen, *bevor* umbenannt wird.
fn write_journal(path: &Path, a: &Path, b: &Path) -> Result<()> {
    use std::io::Write;
    let utf8 = |p: &Path| {
        p.to_str().map(str::to_string).ok_or_else(|| Error::Install(format!("Pfad ist kein UTF-8: {}", p.display())))
    };
    let json = serde_json::to_vec(&SwapJournal { a: utf8(a)?, b: utf8(b)? }).expect("Journal serialisierbar");
    // Ein altes Journal (auch ein Symlink an seiner Stelle) wird entfernt, nie überschrieben.
    let _ = fs::remove_file(path);
    let mut f = create_new_file(path).ctx("Tausch-Journal schreiben", path)?;
    f.write_all(&json).ctx("Tausch-Journal schreiben", path)?;
    f.sync_all().ctx("Tausch-Journal schreiben", path)?;
    sync_parent(path);
    Ok(())
}

fn drop_journal(path: &Path) {
    let _ = fs::remove_file(path);
    sync_parent(path);
}

/// Umbenennungen im Ordner von `path` dauerhaft machen (Unix: fsync auf den Ordner).
fn sync_parent(path: &Path) {
    #[cfg(unix)]
    if let Some(dir) = path.parent()
        && let Ok(d) = fs::File::open(dir)
    {
        let _ = d.sync_all();
    }
    #[cfg(not(unix))]
    let _ = path;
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

    /// Frischer Testordner mit `Demo.app` („alt“) und `Demo.app.velt-old` („neu“) – so liegt es
    /// beim Installieren direkt vor dem Tausch.
    fn two_dirs(name: &str) -> (PathBuf, PathBuf, PathBuf) {
        let root = std::env::temp_dir().join(format!("velt-swap-{name}-{}", std::process::id()));
        let _ = remove_tree(&root);
        let (a, b) = (root.join("Demo.app.velt-old"), root.join("Demo.app"));
        for (dir, what) in [(&a, "neu"), (&b, "alt")] {
            fs::create_dir_all(dir.join("Contents")).unwrap();
            fs::write(dir.join("Contents/was"), what).unwrap();
        }
        (root, a, b)
    }

    fn what(dir: &Path) -> Option<String> {
        fs::read_to_string(dir.join("Contents/was")).ok()
    }

    fn pair(a: &Path, b: &Path) -> (Option<String>, Option<String>) {
        (what(a), what(b))
    }

    fn both(a: &str, b: &str) -> (Option<String>, Option<String>) {
        (Some(a.to_string()), Some(b.to_string()))
    }

    /// Zwischenname und Journal neben dem Bundle.
    fn leftovers(b: &Path) -> Vec<PathBuf> {
        [SWAP_TMP, SWAP_JOURNAL].iter().map(|s| sibling(b, s)).filter(|p| fs::symlink_metadata(p).is_ok()).collect()
    }

    #[test]
    fn swap_exchanges_contents() {
        let (root, a, b) = two_dirs("ok");
        swap(&a, &b).unwrap();
        assert_eq!(pair(&a, &b), both("alt", "neu"));
        swap(&a, &b).unwrap();
        assert_eq!(pair(&a, &b), both("neu", "alt"), "und zurück");
        assert!(swap(&root.join("fehlt"), &b).is_err());
        assert_eq!(what(&b).as_deref(), Some("alt"), "ohne Partner bleibt das Bundle, wie es ist");
        assert!(leftovers(&b).is_empty());
        let _ = remove_tree(&root);
    }

    /// Der Systemaufruf tauscht – oder meldet sauber, dass das Dateisystem es nicht kann.
    #[test]
    fn system_exchange_or_unsupported() {
        let (root, a, b) = two_dirs("sys");
        match exchange(&a, &b) {
            Ok(()) => assert_eq!(pair(&a, &b), both("alt", "neu")),
            // macOS: der Testordner liegt auf APFS, das immer tauschen kann.
            Err(e) if cfg!(target_os = "macos") => panic!("APFS kann tauschen: {e}"),
            Err(e) => {
                assert!(exchange_unsupported(&e), "{e}");
                assert_eq!(pair(&a, &b), both("neu", "alt"));
            }
        }
        let _ = remove_tree(&root);
    }

    #[test]
    fn journaled_swap_without_system_support() {
        let (root, a, b) = two_dirs("journal");
        let mut steps = 0;
        swap_journaled(&a, &b, &mut |from, to| {
            steps += 1;
            assert!(sibling(&b, SWAP_JOURNAL).is_file(), "Journal steht vor jedem Schritt");
            fs::rename(from, to)
        })
        .unwrap();
        assert_eq!(steps, 3);
        assert_eq!(pair(&a, &b), both("alt", "neu"));
        assert!(leftovers(&b).is_empty());
        let _ = remove_tree(&root);
    }

    /// Jeder der drei Schritte scheitert einmal: danach ist alles wie vorher, und weder der
    /// Zwischenname noch das Journal bleiben liegen – auch nicht nach dem letzten Schritt.
    #[test]
    fn failed_step_is_undone() {
        for fail_at in 1..=3 {
            let (root, a, b) = two_dirs(&format!("fail{fail_at}"));
            let mut n = 0;
            let r = swap_journaled(&a, &b, &mut |from, to| {
                n += 1;
                if n == fail_at { Err(std::io::Error::other("simuliert")) } else { fs::rename(from, to) }
            });
            assert!(r.is_err(), "Schritt {fail_at}");
            assert_eq!(pair(&a, &b), both("neu", "alt"), "Schritt {fail_at}");
            assert!(leftovers(&b).is_empty(), "Schritt {fail_at}: {:?}", leftovers(&b));
            let _ = remove_tree(&root);
        }
    }

    /// Der Prozess endet nach dem ersten bzw. zweiten Schritt (simuliert: danach wirkt keine
    /// Umbenennung mehr, auch kein Zurücknehmen). recover_swap stellt das Bundle wieder her bzw.
    /// bringt den Tausch zu Ende; `swap` repariert so etwas selbst, bevor es tauscht.
    #[test]
    fn interrupted_swap_is_recovered() {
        for stop_after in 1..=2 {
            let (root, a, b) = two_dirs(&format!("cut{stop_after}"));
            let mut n = 0;
            let r = swap_journaled(&a, &b, &mut |from, to| {
                n += 1;
                if n <= stop_after { fs::rename(from, to) } else { Err(std::io::Error::other("Prozess beendet")) }
            });
            assert!(r.is_err());
            assert_eq!(leftovers(&b).len(), 2, "Zwischenname und Journal bleiben für die Reparatur");
            if stop_after == 1 {
                assert!(!b.exists(), "genau der Fall: das Bundle fehlt");
                recover_swap(&b).unwrap();
                assert_eq!(pair(&a, &b), both("neu", "alt"), "zurückgenommen");
            } else {
                assert!(!a.exists());
                recover_swap(&b).unwrap();
                assert_eq!(pair(&a, &b), both("alt", "neu"), "zu Ende gebracht, Backup am Platz");
            }
            assert!(leftovers(&b).is_empty());
            recover_swap(&b).unwrap();
            let _ = remove_tree(&root);
        }
        // Über `swap`: erst reparieren, dann tauschen.
        let (root, a, b) = two_dirs("cut-swap");
        let mut n = 0;
        let _ = swap_journaled(&a, &b, &mut |from, to| {
            n += 1;
            if n == 1 { fs::rename(from, to) } else { Err(std::io::Error::other("Prozess beendet")) }
        });
        swap(&a, &b).unwrap();
        assert_eq!(pair(&a, &b), both("alt", "neu"));
        assert!(leftovers(&b).is_empty());
        let _ = remove_tree(&root);
    }

    /// Reste, bei denen unklar ist, was wohin gehört, bleiben unangetastet.
    #[test]
    fn unclear_leftovers_are_not_touched() {
        let (root, a, b) = two_dirs("unklar");
        let tmp = sibling(&b, SWAP_TMP);
        fs::create_dir_all(tmp.join("Contents")).unwrap();
        fs::write(tmp.join("Contents/was"), "dritter").unwrap();
        assert!(recover_swap(&b).is_err());
        assert!(swap(&a, &b).is_err(), "kein Tausch über unklare Reste hinweg");
        assert_eq!((what(&a), what(&b), what(&tmp)), (Some("neu".into()), Some("alt".into()), Some("dritter".into())));
        // Zwischenname ohne Journal (älterer Updater) und kein Bundle: zurück an seinen Platz.
        remove_tree(&b).unwrap();
        recover_swap(&b).unwrap();
        assert_eq!(what(&b).as_deref(), Some("dritter"));
        // Journal ohne Zwischennamen: nur aufräumen.
        fs::write(sibling(&b, SWAP_JOURNAL), "{}").unwrap();
        recover_swap(&b).unwrap();
        assert!(leftovers(&b).is_empty());
        let _ = remove_tree(&root);
    }
}
