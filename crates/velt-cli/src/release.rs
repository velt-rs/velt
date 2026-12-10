//! `velt release`: signiertes Update-Verzeichnis für den Updater bauen.
//!
//! - macOS: das `.app` als Dateiliste mit bsdiff-Patches gegen die Vorversion (`files/`, `patches/`).
//! - Windows: der Installer aus `velt bundle` (`installers/`), im Manifest unter
//!   `installers["windows-<arch>"]` mit Größe und SHA-256.
//!
//! Beides geht in einem Lauf (`--app` + `--windows-installer`), nur Windows (ohne `--app`) oder
//! nachträglich: `--add-to <release-ordner>` ergänzt ein schon gebautes Release (z. B. auf dem Mac
//! gebaut) um den Windows-Installer und signiert neu.
//!
//! Die Bausteine ([`bundle_entries`], [`copy_installer`], [`write_signed`]) nutzt auch
//! `velt publish` – dort mit flachem Layout ([`Layout::Flat`]) für GitHub Releases und mit der
//! Vorversion aus dem letzten veröffentlichten Manifest ([`Prev::from_manifest`]).

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use velt_update::{
    EntryKind, FORMAT, FileEntry, INSTALLER_INNO_SETUP, InstallerEntry, Manifest, PatchEntry, SigningKey,
    diff_patch_bytes, format_bytes, plist_string, rfc3339, scan_bundle, sha256_hex,
};

use crate::{flag_val, has_flag};

pub fn print_help() {
    println!(
        r#"velt release – signiertes Update-Verzeichnis für den eingebauten Updater bauen

AUFRUF:
  velt release --app <Neu.app> --version <v> --key <datei> [optionen]
  velt release --windows-installer <setup.exe> --version <v> --key <datei> --id <app.id> [optionen]
  velt release --add-to <release-ordner> --windows-installer <setup.exe> --key <datei>

  --app <Neu.app>      die neue macOS-App (z. B. aus `velt bundle`): Delta-Updates
  --windows-installer <setup.exe>
                       der Installer aus `velt bundle` unter Windows (…-windows-x64-setup.exe):
                       die App lädt ihn, prüft ihn und führt ihn nach dem Beenden still aus
  --windows-arch <a>   x86_64 oder aarch64 (Vorgabe: aus dem Dateinamen, sonst x86_64)
  --add-to <ordner>    ein vorhandenes Release (z. B. auf dem Mac gebaut) um den Installer
                       ergänzen und neu signieren – Version, App-Kennung und Dateien bleiben
  --version <v>        Version dieses Releases, z. B. 1.1.0
  --key <datei>        geheimer Schlüssel aus `velt keygen`
  --prev <Alt.app>     die zuletzt ausgelieferte App: geänderte Dateien kommen als bsdiff-Patch,
                       unveränderte gar nicht (ohne: nur volle Dateien)
  --out <ordner>       Ziel (Vorgabe: dist/release-<v>)
  --notes <text>       Release-Notes, die die App im Update-Dialog zeigt
  --id <app.id>        App-Kennung (Vorgabe: CFBundleIdentifier aus der Info.plist der App)
  --force              Installer annehmen, obwohl die Version nicht im Dateinamen steht

Ergebnis: manifest.json + manifest.json.sig (Ed25519), files/ und patches/ (macOS),
installers/ (Windows) – alles relativ, also auf jeden statischen Host hochladen, sodass
manifest.json unter der Feed-URL liegt.

BEISPIELE:
  velt release --app dist/Notes.app --prev releases/1.0.0/Notes.app \
    --version 1.1.0 --key keys/velt-signing.key --notes "Schnellere Suche"
  velt release --add-to dist/release-1.1.0 --key keys/velt-signing.key \
    --windows-installer Notes-1.1.0-windows-x64-setup.exe"#
    );
}

pub fn cmd_release(args: &[String]) -> Result<(), String> {
    let key_path = PathBuf::from(flag_val(args, "--key").ok_or("Fehlt: --key <velt-signing.key>")?);
    let sk_str = fs::read_to_string(&key_path).map_err(|e| format!("Key lesen: {e}"))?;
    let sk = SigningKey::from_key_file(&sk_str).map_err(|e| e.to_string())?;
    let installer = flag_val(args, "--windows-installer").map(PathBuf::from);
    let arch = flag_val(args, "--windows-arch");
    let force = has_flag(args, "--force");

    if let Some(dir) = flag_val(args, "--add-to") {
        let installer = installer.ok_or("--add-to braucht --windows-installer <setup.exe>")?;
        for f in ["--app", "--prev", "--notes", "--id"] {
            if has_flag(args, f) {
                return Err(format!("{f} passt nicht zu --add-to (das Release bleibt, wie es ist)"));
            }
        }
        let m = add_installer_to_release(
            Path::new(&dir),
            &sk,
            &installer,
            arch.as_deref(),
            flag_val(args, "--version").as_deref(),
            force,
        )?;
        println!("✓ Windows-Installer zu Release v{} hinzugefügt: {dir}", m.version);
        print_installers(&m);
        println!("  Signatur:   Ed25519 (manifest.json.sig, neu signiert)");
        return Ok(());
    }

    let version = flag_val(args, "--version").ok_or("Fehlt: --version <z.B. 0.2.0>")?;
    let out = PathBuf::from(flag_val(args, "--out").unwrap_or_else(|| format!("dist/release-{version}")));
    let notes = flag_val(args, "--notes").unwrap_or_default();
    let app = flag_val(args, "--app").map(PathBuf::from);
    if app.is_none() && installer.is_none() {
        return Err("Fehlt: --app <Pfad/zur/App.app> und/oder --windows-installer <setup.exe>".into());
    }
    let plist_xml =
        app.as_ref().and_then(|a| fs::read_to_string(a.join("Contents/Info.plist")).ok()).unwrap_or_default();
    let app_id = flag_val(args, "--id").or_else(|| plist_string(&plist_xml, "CFBundleIdentifier")).ok_or(
        "Keine App-Kennung: `--id <bundle.id>` angeben (wie `velt bundle --id`) oder eine App mit CFBundleIdentifier wählen",
    )?;
    fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;

    let mut manifest = Manifest {
        format: FORMAT,
        app_id,
        version: version.clone(),
        pub_date: rfc3339(SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)),
        notes,
        // Ohne `.app` bleiben beide leer, stehen aber im JSON: Updater aus Velt 0.2 verlangen sie.
        bundle: String::new(),
        files: Vec::new(),
        installers: Default::default(),
    };
    let mut stats = None;
    if let Some(app) = &app {
        let prev = flag_val(args, "--prev").map(PathBuf::from);
        let prev = prev.as_deref().map(Prev::from_app).transpose()?;
        let (bundle_name, files, s) = bundle_entries(app, prev.as_ref(), &out, &Layout::Dirs, &|_| Err(String::new()))?;
        manifest.bundle = bundle_name;
        manifest.files = files;
        stats = Some((s, prev.is_some()));
    } else if has_flag(args, "--prev") {
        return Err("--prev gehört zu --app (Delta gegen die vorige macOS-App)".into());
    }
    if let Some(installer) = &installer {
        let (platform, entry) = copy_installer(&out, installer, arch.as_deref(), &version, force, &Layout::Dirs)?;
        manifest.installers.insert(platform, entry);
    }
    write_signed(&out, &manifest, &sk)?;

    println!("✓ Release v{version} erstellt in {}", out.display());
    if let Some(((full, delta), with_prev)) = stats {
        println!("  macOS:      {} (Vollgröße)", format_bytes(full));
        if with_prev {
            let saved = if full > 0 { 100.0 * (1.0 - delta as f64 / full as f64) } else { 0.0 };
            println!("  Delta-Size: {} ({saved:.1} % gespart)", format_bytes(delta));
        }
    } else {
        println!("  macOS:      – (kein --app; macOS-Apps sehen dieses Release nicht als Update)");
    }
    print_installers(&manifest);
    println!("  Signatur:   Ed25519 (manifest.json.sig)");
    Ok(())
}

fn print_installers(m: &Manifest) {
    for (platform, i) in &m.installers {
        println!("  {platform}: {} ({}, {})", i.url, i.kind, format_bytes(i.size));
    }
}

/// macOS-Teil eines Releases: Bundle-Name, Einträge und (Vollgröße, Delta-Größe).
pub type BundlePart = (String, Vec<FileEntry>, (u64, u64));

/// Wo die Dateien eines Releases liegen und wie das Manifest auf sie zeigt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Layout {
    /// `files/<sha256>`, `patches/<name>`, `installers/<name>` – relativ zur Manifest-URL, für jeden
    /// statischen Host (`velt release`, `velt publish` mit `url = …`).
    Dirs,
    /// Alles flach in einem Ordner (GitHub-Release-Assets kennen keine Unterordner), im Manifest
    /// als absolute URL unter dieser Basis (`https://github.com/o/r/releases/download/v1.1.0`):
    /// `update-<sha256>`, `patch-<alt>-to-<neu>.bsdiff`, der Installer unter seinem Namen.
    Flat(String),
}

impl Layout {
    /// (Ziel auf Platte relativ zu `out`, URL im Manifest) einer Datei.
    fn place(&self, kind: &str, name: &str) -> (String, String) {
        match self {
            Layout::Dirs => {
                let rel = format!("{kind}/{name}");
                (rel.clone(), rel)
            }
            Layout::Flat(base) => {
                let asset = match kind {
                    "files" => format!("update-{name}"),
                    "patches" => format!("patch-{name}"),
                    _ => name.to_string(),
                };
                (asset.clone(), format!("{}/{asset}", base.trim_end_matches('/')))
            }
        }
    }
}

/// Die zuletzt ausgelieferte macOS-App: Version und je Pfad die Prüfsumme samt Quelle der Bytes –
/// geladen wird eine alte Datei nur, wenn sie sich geändert hat (für den Patch).
pub struct Prev {
    pub version: String,
    files: HashMap<String, (String, PrevSrc)>,
}

enum PrevSrc {
    Local(PathBuf),
    Url(String),
}

impl Prev {
    /// Aus einem `.app` auf Platte (`velt release --prev`).
    pub fn from_app(app: &Path) -> Result<Prev, String> {
        let version = fs::read_to_string(app.join("Contents/Info.plist"))
            .ok()
            .and_then(|xml| plist_string(&xml, "CFBundleShortVersionString"))
            .unwrap_or_else(|| "0.0.0".into());
        let files = scan_bundle(app)
            .map_err(|e| e.to_string())?
            .into_iter()
            .filter(|e| e.kind == EntryKind::File)
            .map(|e| {
                let src = PrevSrc::Local(app.join(&e.path));
                (e.path, (e.sha256, src))
            })
            .collect();
        Ok(Prev { version, files })
    }

    /// Aus dem (signaturgeprüften) Manifest des letzten Releases: die Dateien kommen bei Bedarf
    /// von dort, wo die ausgelieferten Apps sie auch geholt haben – niemand muss alte `.app`
    /// aufheben. `manifest_url` löst relative URLs auf.
    pub fn from_manifest(m: &Manifest, manifest_url: &str) -> Prev {
        let files = m
            .files
            .iter()
            .filter(|e| e.kind == EntryKind::File)
            .filter_map(|e| {
                let url = resolve_url(manifest_url, e.url.as_deref()?);
                Some((e.path.clone(), (e.sha256.clone(), PrevSrc::Url(url))))
            })
            .collect();
        Prev { version: m.version.clone(), files }
    }

    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }

    /// Prüfsumme und Bytes der alten Datei unter `path` (geprüft); `None`, wenn es sie nicht gab
    /// oder sie nicht zu laden war (dann eben kein Patch).
    fn bytes(&self, path: &str, fetch: &dyn Fn(&str) -> Result<Vec<u8>, String>) -> Option<Vec<u8>> {
        let (sha, src) = self.files.get(path)?;
        let bytes = match src {
            PrevSrc::Local(p) => fs::read(p).ok()?,
            PrevSrc::Url(u) => match fetch(u) {
                Ok(b) => b,
                Err(e) => {
                    eprintln!("  Hinweis: {path} der Vorversion nicht geladen ({e}) – ohne Patch");
                    return None;
                }
            },
        };
        if sha256_hex(&bytes) != *sha {
            eprintln!("  Hinweis: {path} der Vorversion hat nicht die erwartete Prüfsumme – ohne Patch");
            return None;
        }
        Some(bytes)
    }
}

/// Manifest-relative URL auflösen (wie der Updater): absolute bleiben, wie sie sind.
pub fn resolve_url(manifest_url: &str, rel: &str) -> String {
    if rel.contains("://") {
        return rel.to_string();
    }
    let base = manifest_url.split(['?', '#']).next().unwrap_or(manifest_url);
    match base.rfind('/') {
        Some(i) => format!("{}{}", &base[..=i], rel.trim_start_matches('/')),
        None => rel.to_string(),
    }
}

/// Dateiliste des `.app` (mit Patches gegen `prev`); Dateien und Patches nach `out` im `layout`.
/// `fetch` lädt alte Dateien der Vorversion, wenn sie nur als URL bekannt sind.
pub fn bundle_entries(
    app: &Path,
    prev: Option<&Prev>,
    out: &Path,
    layout: &Layout,
    fetch: &dyn Fn(&str) -> Result<Vec<u8>, String>,
) -> Result<BundlePart, String> {
    let bundle_name = app.file_name().and_then(|n| n.to_str()).unwrap_or("App.app").to_string();
    let scanned = scan_bundle(app).map_err(|e| e.to_string())?;
    let write_to = |rel: &str, data: &[u8]| -> Result<(), String> {
        let p = out.join(rel);
        if let Some(d) = p.parent() {
            fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
        }
        fs::write(&p, data).map_err(|e| format!("{}: {e}", p.display()))
    };
    if *layout == Layout::Dirs {
        // Auch leer anlegen – so sieht jedes Release gleich aus.
        fs::create_dir_all(out.join("files")).map_err(|e| e.to_string())?;
        fs::create_dir_all(out.join("patches")).map_err(|e| e.to_string())?;
    }

    let mut entries: Vec<FileEntry> = Vec::new();
    let mut total_full = 0u64;
    let mut total_delta = 0u64;

    for mut e in scanned {
        if e.kind == EntryKind::File {
            let new_bytes = fs::read(app.join(&e.path)).map_err(|err| err.to_string())?;
            let hash = if e.sha256.is_empty() { sha256_hex(&new_bytes) } else { e.sha256.clone() };
            e.sha256 = hash.clone();
            let (rel, url) = layout.place("files", &hash);
            e.url = Some(url);
            write_to(&rel, &new_bytes)?;
            total_full += new_bytes.len() as u64;

            let old = prev.and_then(|p| p.files.get(&e.path).map(|(sha, _)| (p, sha.clone())));
            match old {
                // Unverändert → 0 Bytes Transfer (die alte Datei wird nicht einmal geladen).
                Some((_, old_hash)) if old_hash == hash => {}
                Some((p, old_hash)) => {
                    let patch = p
                        .bytes(&e.path, fetch)
                        .and_then(|old_bytes| diff_patch_bytes(&old_bytes, &new_bytes).ok())
                        .filter(|patch| (patch.len() as u64) * 4 < (new_bytes.len() as u64) * 3);
                    if let Some(patch_bytes) = patch {
                        let p_hash = sha256_hex(&patch_bytes);
                        let p_name = format!("{}-to-{}.bsdiff", &old_hash[..12], &hash[..12]);
                        let (rel, url) = layout.place("patches", &p_name);
                        write_to(&rel, &patch_bytes)?;
                        total_delta += patch_bytes.len() as u64;
                        e.patches.push(PatchEntry {
                            from_version: p.version.clone(),
                            from_sha256: old_hash,
                            url,
                            sha256: p_hash,
                            size: patch_bytes.len() as u64,
                        });
                    } else {
                        total_delta += new_bytes.len() as u64;
                    }
                }
                None => total_delta += new_bytes.len() as u64,
            }
        }
        entries.push(e);
    }
    Ok((bundle_name, entries, (total_full, total_delta)))
}

/// Plattform aus `--windows-arch` oder dem Dateinamen von `velt bundle`
/// (`…-windows-x64-setup.exe` → `windows-x86_64`, `…-windows-arm64-…` → `windows-aarch64`).
fn windows_platform(file_name: &str, arch: Option<&str>) -> Result<String, String> {
    let arch = match arch {
        Some("x86_64" | "x64" | "amd64") => "x86_64",
        Some("aarch64" | "arm64") => "aarch64",
        Some("x86" | "i686") => "x86",
        Some(other) => return Err(format!("--windows-arch {other}: erwartet x86_64 oder aarch64")),
        None => {
            let n = file_name.to_ascii_lowercase();
            if n.contains("-windows-arm64") || n.contains("-arm64-") {
                "aarch64"
            } else if n.contains("-windows-x86-") {
                "x86"
            } else {
                "x86_64"
            }
        }
    };
    Ok(format!("windows-{arch}"))
}

/// Dateiname, der als relative URL taugt (keine Leerzeichen, nichts zum Maskieren).
pub fn url_safe_name(name: &str) -> String {
    let s: String =
        name.chars().map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') { c } else { '-' }).collect();
    let s = s.trim_matches(['-', '.']).to_string();
    if s.is_empty() { "setup.exe".into() } else { s }
}

/// Prüft den Installer, kopiert ihn nach `out/installers/` (flach: nach `out/`) und liefert den
/// Manifest-Eintrag.
pub fn copy_installer(
    out: &Path,
    installer: &Path,
    arch: Option<&str>,
    version: &str,
    force: bool,
    layout: &Layout,
) -> Result<(String, InstallerEntry), String> {
    let bytes = fs::read(installer).map_err(|e| format!("{}: {e}", installer.display()))?;
    if !bytes.starts_with(b"MZ") {
        return Err(format!("{} ist kein Windows-Programm (.exe)", installer.display()));
    }
    let name = installer.file_name().and_then(|n| n.to_str()).unwrap_or("setup.exe");
    // Ein Installer mit falscher Version wäre ein Downgrade unter neuem Namen – oder eine
    // Endlosschleife (die App installiert ihn, startet als alte Version und sieht das Update wieder).
    if !name.contains(&format!("-{version}-")) && !force {
        return Err(format!(
            "{name}: die Version {version} steht nicht im Dateinamen (velt bundle schreibt <Name>-{version}-windows-…-setup.exe). \
             Mit `velt bundle --version {version}` bauen – oder bewusst mit --force"
        ));
    }
    let platform = windows_platform(name, arch)?;
    let (rel, url) = layout.place("installers", &url_safe_name(name));
    let dst = out.join(&rel);
    if let Some(dir) = dst.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    fs::write(&dst, &bytes).map_err(|e| format!("{}: {e}", dst.display()))?;
    let entry =
        InstallerEntry { kind: INSTALLER_INNO_SETUP.into(), url, sha256: sha256_hex(&bytes), size: bytes.len() as u64 };
    Ok((platform, entry))
}

/// `manifest.json` (geprüft) und `manifest.json.sig` nach `out`.
pub fn write_signed(out: &Path, m: &Manifest, sk: &SigningKey) -> Result<(), String> {
    m.validate().map_err(|e| e.to_string())?;
    let json = m.to_json();
    fs::write(out.join("manifest.json"), &json).map_err(|e| e.to_string())?;
    fs::write(out.join("manifest.json.sig"), sk.sign_to_file_contents(&json)).map_err(|e| e.to_string())
}

/// `--add-to`: vorhandenes Release lesen, Signatur mit *diesem* Schlüssel prüfen (nichts Fremdes
/// neu signieren), Installer ergänzen bzw. ersetzen, neu signieren.
fn add_installer_to_release(
    dir: &Path,
    sk: &SigningKey,
    installer: &Path,
    arch: Option<&str>,
    version: Option<&str>,
    force: bool,
) -> Result<Manifest, String> {
    let path = dir.join("manifest.json");
    let json = fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let sig = fs::read(dir.join("manifest.json.sig")).map_err(|e| format!("{}.sig: {e}", path.display()))?;
    sk.public_key().verify(&json, &sig).map_err(|e| {
        format!(
            "{}: Signatur passt nicht zu diesem Schlüssel ({e}) – anderes Release oder anderer Schlüssel?",
            path.display()
        )
    })?;
    let mut m = Manifest::parse(&json).map_err(|e| e.to_string())?;
    if let Some(v) = version
        && v != m.version
    {
        return Err(format!("--version {v}, das Release in {} ist aber v{}", dir.display(), m.version));
    }
    let (platform, entry) = copy_installer(dir, installer, arch, &m.version.clone(), force, &Layout::Dirs)?;
    if let Some(old) = m.installers.insert(platform, entry)
        && !m.installers.values().any(|i| i.url == old.url)
    {
        let _ = fs::remove_file(dir.join(&old.url));
    }
    write_signed(dir, &m, sk)?;
    Ok(m)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("velt-cli-release-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn args(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    fn key(dir: &Path, seed: u8) -> PathBuf {
        let p = dir.join(format!("k{seed}.key"));
        fs::write(&p, SigningKey::from_seed([seed; 32]).to_key_file("com.example.notes")).unwrap();
        p
    }

    fn read_manifest(dir: &Path, seed: u8) -> Manifest {
        let json = fs::read(dir.join("manifest.json")).unwrap();
        let sig = fs::read(dir.join("manifest.json.sig")).unwrap();
        SigningKey::from_seed([seed; 32]).public_key().verify(&json, &sig).expect("gültig signiert");
        Manifest::parse(&json).unwrap()
    }

    #[test]
    fn platform_from_name_or_flag() {
        assert_eq!(windows_platform("Notes-1.1.0-windows-x64-setup.exe", None).unwrap(), "windows-x86_64");
        assert_eq!(windows_platform("Notes-1.1.0-windows-arm64-setup.exe", None).unwrap(), "windows-aarch64");
        assert_eq!(windows_platform("setup.exe", Some("arm64")).unwrap(), "windows-aarch64");
        assert!(windows_platform("setup.exe", Some("mips")).is_err());
        assert_eq!(url_safe_name("My Notes {Pro}-1.1.0-setup.exe"), "My-Notes--Pro--1.1.0-setup.exe");
    }

    #[test]
    fn windows_only_release() {
        let d = tmp("win");
        let setup = d.join("Notes-1.1.0-windows-x64-setup.exe");
        fs::write(&setup, b"MZ installer").unwrap();
        let out = d.join("out");
        let k = key(&d, 3);
        let a = |extra: &[&str]| {
            let mut v = args(&["--version", "1.1.0", "--key", k.to_str().unwrap(), "--out", out.to_str().unwrap()]);
            v.extend(args(extra));
            v
        };
        // Ohne App-Kennung geht es nicht (kein Info.plist zum Nachsehen).
        assert!(cmd_release(&a(&["--windows-installer", setup.to_str().unwrap()])).unwrap_err().contains("--id"));
        cmd_release(&a(&["--windows-installer", setup.to_str().unwrap(), "--id", "com.example.notes"])).unwrap();
        let m = read_manifest(&out, 3);
        assert_eq!((m.bundle.as_str(), m.files.len()), ("", 0));
        let i = m.installer("windows-x86_64").expect("Installer im Manifest");
        assert_eq!((i.kind.as_str(), i.size), (INSTALLER_INNO_SETUP, 12));
        assert_eq!(fs::read(out.join(&i.url)).unwrap(), b"MZ installer");
        let text = fs::read_to_string(out.join("manifest.json")).unwrap();
        assert!(text.contains("\"files\": []"), "0.2-Updater brauchen das Feld: {text}");

        // Falsche Version im Namen → abgelehnt (außer --force); kein MZ → abgelehnt.
        let old = d.join("Notes-1.0.0-windows-x64-setup.exe");
        fs::write(&old, b"MZ alt").unwrap();
        let e = cmd_release(&a(&["--windows-installer", old.to_str().unwrap(), "--id", "x.y"])).unwrap_err();
        assert!(e.contains("1.1.0"), "{e}");
        let txt = d.join("Notes-1.1.0-windows-x64-setup.txt");
        fs::write(&txt, b"hallo").unwrap();
        assert!(cmd_release(&a(&["--windows-installer", txt.to_str().unwrap(), "--id", "x.y"])).is_err());
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn add_installer_to_existing_release() {
        let d = tmp("add");
        // Ein Release mit macOS-Bundle (wie auf dem Mac gebaut).
        let app = d.join("Notes.app");
        fs::create_dir_all(app.join("Contents/MacOS")).unwrap();
        fs::write(app.join("Contents/MacOS/notes"), b"programm v2").unwrap();
        fs::write(
            app.join("Contents/Info.plist"),
            "<plist><dict><key>CFBundleIdentifier</key><string>com.example.notes</string></dict></plist>",
        )
        .unwrap();
        let out = d.join("release-1.1.0");
        let k = key(&d, 4);
        cmd_release(&args(&[
            "--app",
            app.to_str().unwrap(),
            "--version",
            "1.1.0",
            "--key",
            k.to_str().unwrap(),
            "--out",
            out.to_str().unwrap(),
        ]))
        .unwrap();
        let before = read_manifest(&out, 4);
        assert!(before.installers.is_empty() && before.has_bundle());

        let setup = d.join("Notes-1.1.0-windows-x64-setup.exe");
        fs::write(&setup, b"MZ v1.1.0").unwrap();
        let add = |key: &Path, version: Option<&str>| {
            let mut v = args(&[
                "--add-to",
                out.to_str().unwrap(),
                "--windows-installer",
                setup.to_str().unwrap(),
                "--key",
                key.to_str().unwrap(),
            ]);
            if let Some(ver) = version {
                v.extend(args(&["--version", ver]));
            }
            cmd_release(&v)
        };
        // Fremder Schlüssel: nichts neu signieren.
        let e = add(&key(&d, 5), None).unwrap_err();
        assert!(e.contains("Signatur"), "{e}");
        assert!(add(&k, Some("1.2.0")).unwrap_err().contains("1.1.0"));
        add(&k, Some("1.1.0")).unwrap();
        let after = read_manifest(&out, 4);
        assert_eq!(after.files, before.files, "macOS-Teil unverändert");
        assert_eq!((after.version.as_str(), after.pub_date.as_str()), ("1.1.0", before.pub_date.as_str()));
        assert_eq!(after.installer("windows-x86_64").unwrap().sha256, sha256_hex(b"MZ v1.1.0"));
        // Ein zweites Mal ersetzt den Eintrag, statt ihn zu verdoppeln.
        fs::write(&setup, b"MZ v1.1.0 neu gebaut").unwrap();
        add(&k, None).unwrap();
        let again = read_manifest(&out, 4);
        assert_eq!(again.installers.len(), 1);
        assert_eq!(again.installer("windows-x86_64").unwrap().sha256, sha256_hex(b"MZ v1.1.0 neu gebaut"));
        fs::remove_dir_all(&d).unwrap();
    }
}
