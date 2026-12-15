//! Devtools-Entdeckung – das gemeinsame Wissen von App (`velt-shell`) und Werkzeugen
//! (`velt devtools`, `velt mcp`), ohne eine einzige Dependency.
//!
//! Eine App mit eingeschalteten Devtools (`VELT_DEVTOOLS=1` oder unter `velt dev`) legt in einem
//! **privaten Verzeichnis pro Benutzer** zwei Dateien an:
//!
//! - `<pid>.json` – Entdeckungsdatei (Rechte `0600`): PID, Endpunkt, Token, App-Name, Arbeitsverzeichnis
//! - `<pid>.sock` – Unix-Socket (macOS/Linux); unter Windows lauscht die App stattdessen auf
//!   `127.0.0.1:<zufälliger Port>` und verlangt das Token
//!
//! Das Verzeichnis ist `$VELT_DEVTOOLS_DIR`, sonst `$TMPDIR/velt-devtools` (macOS, pro Benutzer),
//! `$XDG_RUNTIME_DIR/velt-devtools` bzw. `/tmp/velt-devtools-<uid>` (Linux) und
//! `%LOCALAPPDATA%\velt\devtools` (Windows).

use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// Version des Zeilen-Protokolls (steht in der Entdeckungsdatei und in `info`).
pub const PROTOCOL: u32 = 1;
/// `VELT_DEVTOOLS=1` schaltet den Endpunkt ein, `VELT_DEVTOOLS=0` erzwingt „aus“.
pub const ENV_ENABLE: &str = "VELT_DEVTOOLS";
/// Eigenes Entdeckungsverzeichnis (Tests, mehrere Benutzerprofile).
pub const ENV_DIR: &str = "VELT_DEVTOOLS_DIR";
/// `VELT_HEADLESS=1`: App läuft ohne Fenster (offscreen) und bedient nur den Devtools-Endpunkt.
pub const ENV_HEADLESS: &str = "VELT_HEADLESS";

/// Privates Verzeichnis für Entdeckungsdateien und Sockets dieses Benutzers.
pub fn discovery_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os(ENV_DIR).filter(|d| !d.is_empty()) {
        return PathBuf::from(dir);
    }
    default_dir()
}

#[cfg(target_os = "macos")]
fn default_dir() -> PathBuf {
    // $TMPDIR liegt unter /var/folders/…/T/ und gehört nur diesem Benutzer.
    std::env::temp_dir().join("velt-devtools")
}

#[cfg(all(unix, not(target_os = "macos")))]
fn default_dir() -> PathBuf {
    match std::env::var_os("XDG_RUNTIME_DIR").filter(|d| !d.is_empty()) {
        Some(run) => PathBuf::from(run).join("velt-devtools"),
        None => std::env::temp_dir().join(format!("velt-devtools-{}", own_uid().unwrap_or(0))),
    }
}

#[cfg(windows)]
fn default_dir() -> PathBuf {
    match std::env::var_os("LOCALAPPDATA").filter(|d| !d.is_empty()) {
        Some(local) => PathBuf::from(local).join("velt").join("devtools"),
        None => std::env::temp_dir().join("velt-devtools"),
    }
}

#[cfg(not(any(unix, windows)))]
fn default_dir() -> PathBuf {
    std::env::temp_dir().join("velt-devtools")
}

/// Eigene Benutzer-ID (ohne libc): Besitzer einer frisch angelegten Datei.
#[cfg(unix)]
fn own_uid() -> Option<u32> {
    use std::os::unix::fs::MetadataExt;
    if let Ok(m) = std::fs::metadata("/proc/self") {
        return Some(m.uid());
    }
    let probe = std::env::temp_dir().join(format!(".velt-uid-{}-{}", std::process::id(), nanos()));
    let file = std::fs::OpenOptions::new().write(true).create_new(true).open(&probe).ok()?;
    let uid = file.metadata().ok().map(|m| m.uid());
    drop(file);
    let _ = std::fs::remove_file(&probe);
    uid
}

fn nanos() -> u128 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0)
}

/// Legt `dir` privat an (Unix: `0700`) und prüft, dass niemand sonst es untergeschoben hat:
/// kein Symlink, gehört uns, keine Rechte für Gruppe/andere.
pub fn ensure_private_dir(dir: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};
        if let Err(e) = std::fs::DirBuilder::new().recursive(true).mode(0o700).create(dir)
            && e.kind() != io::ErrorKind::AlreadyExists
        {
            return Err(e);
        }
        let meta = std::fs::symlink_metadata(dir)?;
        if !meta.is_dir() {
            return Err(io::Error::other(format!("{} ist kein Verzeichnis (Symlink?)", dir.display())));
        }
        if let Some(uid) = own_uid()
            && meta.uid() != uid
        {
            return Err(io::Error::other(format!(
                "{} gehört einem anderen Benutzer (uid {}) – Devtools bleiben aus",
                dir.display(),
                meta.uid()
            )));
        }
        if meta.mode() & 0o077 != 0 {
            std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))?;
        }
        Ok(())
    }
    #[cfg(not(unix))]
    {
        // Windows: %LOCALAPPDATA% ist per ACL nur für diesen Benutzer lesbar.
        std::fs::create_dir_all(dir)
    }
}

/// `<dir>/<pid>.json`
pub fn discovery_file(dir: &Path, pid: u32) -> PathBuf {
    dir.join(format!("{pid}.json"))
}

/// `<dir>/<pid>.sock` (nur Unix).
pub fn socket_path(dir: &Path, pid: u32) -> PathBuf {
    dir.join(format!("{pid}.sock"))
}

/// Schreibt eine Datei nur für den eigenen Benutzer lesbar (`0600`) und atomar (temp + rename).
pub fn write_private_file(path: &Path, contents: &str) -> io::Result<()> {
    // `create_new` folgt keinem vorbereiteten Symlink und überschreibt keine fremde Temp-Datei.
    let tmp = path.with_extension(format!("tmp{}-{}", std::process::id(), nanos()));
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    {
        let mut f = opts.open(&tmp)?;
        f.write_all(contents.as_bytes())?;
        f.sync_all()?;
    }
    if let Err(e) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    Ok(())
}

/// Zufälliges Token (128 Bit, hex). Quelle: der Zufallsgenerator des Betriebssystems
/// (`/dev/urandom`, unter Windows `RtlGenRandom`); nur falls der versagt, die vom Betriebssystem
/// geseedeten SipHash-Schlüssel der Standardbibliothek (`RandomState`).
pub fn new_token() -> String {
    let mut bytes = [0u8; 16];
    #[cfg(unix)]
    let filled = {
        use std::io::Read;
        std::fs::File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut bytes)).is_ok()
    };
    #[cfg(windows)]
    let filled = os_random_windows(&mut bytes);
    #[cfg(not(any(unix, windows)))]
    let filled = false;
    if !filled {
        use std::collections::hash_map::RandomState;
        use std::hash::{BuildHasher, Hasher};
        for (i, chunk) in bytes.chunks_mut(8).enumerate() {
            let mut h = RandomState::new().build_hasher();
            h.write_usize(i);
            h.write_u128(nanos());
            h.write_u32(std::process::id());
            chunk.copy_from_slice(&h.finish().to_le_bytes()[..chunk.len()]);
        }
    }
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Kryptografischer Zufall unter Windows: `RtlGenRandom` (Export `SystemFunction036` aus
/// advapi32, seit Windows XP vorhanden, ohne zusätzliche Crate).
#[cfg(windows)]
fn os_random_windows(buf: &mut [u8]) -> bool {
    #[link(name = "advapi32")]
    unsafe extern "system" {
        #[link_name = "SystemFunction036"]
        fn rtl_gen_random(buffer: *mut u8, length: u32) -> u8;
    }
    // SAFETY: `buf` ist gültiger, beschreibbarer Speicher genau der übergebenen Länge.
    unsafe { rtl_gen_random(buf.as_mut_ptr(), buf.len() as u32) != 0 }
}

/// Vergleich in konstanter Zeit (verrät über die Antwortzeit nichts über das Token).
pub fn tokens_equal(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// Sind Devtools per Umgebung gewünscht? `VELT_DEVTOOLS=1` → ja, `=0` → nein,
/// ungesetzt → nur im Debug-Build unter `velt dev` (erkennbar an `VELT_HOT_PATCH`).
pub fn wanted_by_env(debug_build: bool) -> bool {
    forced_by_env().unwrap_or_else(|| debug_build && std::env::var_os("VELT_HOT_PATCH").is_some())
}

/// Ausdrücklich gesetztes `VELT_DEVTOOLS`: `Some(true)` = an, `Some(false)` = aus, `None` = ungesetzt.
pub fn forced_by_env() -> Option<bool> {
    match std::env::var(ENV_ENABLE).ok().as_deref().map(str::trim) {
        Some("1" | "true" | "on" | "yes") => Some(true),
        Some("0" | "false" | "off" | "no") => Some(false),
        _ => None,
    }
}

/// `VELT_HEADLESS=1` gesetzt?
pub fn headless_by_env() -> bool {
    matches!(std::env::var(ENV_HEADLESS).ok().as_deref().map(str::trim), Some("1" | "true" | "on" | "yes"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_are_random_hex_and_compare_in_constant_time() {
        let a = new_token();
        let b = new_token();
        assert_eq!(a.len(), 32);
        assert!(a.chars().all(|c| c.is_ascii_hexdigit()));
        assert_ne!(a, b);
        assert!(tokens_equal(&a, &a.clone()));
        assert!(!tokens_equal(&a, &b));
        assert!(!tokens_equal(&a, &a[..31]));
    }

    #[test]
    fn private_dir_and_file() {
        let dir = std::env::temp_dir().join(format!("velt-dt-test-{}", std::process::id()));
        ensure_private_dir(&dir).unwrap();
        ensure_private_dir(&dir).unwrap();
        let f = discovery_file(&dir, 42);
        write_private_file(&f, "{\"pid\":42}").unwrap();
        assert_eq!(std::fs::read_to_string(&f).unwrap(), "{\"pid\":42}");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(&f).unwrap().permissions().mode() & 0o777, 0o600);
            assert_eq!(std::fs::metadata(&dir).unwrap().permissions().mode() & 0o777, 0o700);
        }
        assert!(socket_path(&dir, 42).ends_with("42.sock"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
