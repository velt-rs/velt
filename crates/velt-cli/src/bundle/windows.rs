//! Windows: portables `.zip` (Ordner mit `<bin>.exe`, Lizenz, Lies-mich) und – wenn Inno Setup
//! installiert ist – ein Installer pro Benutzer (`-setup.exe`, ohne Administratorrechte).
//!
//! Icon und Versionsinfo der `.exe` kommen nicht von hier, sondern beim Bauen aus `velt-build`
//! (build.rs der App): `velt bundle` schreibt vorher das `.ico` ([`write_ico`]) und reicht Pfad,
//! Name und Version über `VELT_BUNDLE_*` an den Build weiter.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::archive::{self, Entry};
use super::{Ctx, Meta, find_in_path, icon, write};

/// Architektur so, wie Windows-Downloads sie nennen.
pub fn win_arch(arch: &str) -> &str {
    match arch {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        "x86" | "i686" => "x86",
        other => other,
    }
}

/// `.ico` (16–256 px) nach `dist/windows/<Name>.ico` – als absoluter Pfad für velt-build.
pub fn write_ico(dist: &Path, meta: &Meta, icon: &icon::AppIcon) -> Result<PathBuf, String> {
    let dir = std::path::absolute(dist.join("windows")).map_err(|e| format!("{}: {e}", dist.display()))?;
    let path = dir.join(format!("{}.ico", meta.file_name()));
    write(&path, icon::ico(&icon.image)?)?;
    Ok(path)
}

/// Ordnername für Startmenü und Installationsziel: wie der App-Name, nur ohne verbotene Zeichen.
pub fn dir_name(meta: &Meta) -> String {
    let s: String = meta
        .name
        .chars()
        .filter(|c| !matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') && !c.is_control())
        .collect();
    let s = s.trim().trim_end_matches('.').trim().to_string();
    if s.is_empty() { meta.bin.clone() } else { s }
}

/// Dokumente ohne Endung bekommen `.txt` – sonst öffnet Windows sie nicht per Doppelklick.
fn doc_name(name: &str) -> String {
    if Path::new(name).extension().is_some() { name.to_string() } else { format!("{name}.txt") }
}

pub fn zip_name(meta: &Meta) -> String {
    format!("{}-{}-windows-{}.zip", meta.file_name(), meta.version, win_arch(&meta.arch))
}

/// Dateiname des Installers ohne `.exe` (Inno: `OutputBaseFilename`).
pub fn setup_base_name(meta: &Meta) -> String {
    format!("{}-{}-windows-{}-setup", meta.file_name(), meta.version, win_arch(&meta.arch))
}

/// Inhalt des portablen Ordners: `<Name>/<bin>.exe` und die Dokumente des Projekts.
pub fn portable_entries(meta: &Meta, exe: Vec<u8>) -> Vec<Entry> {
    let root = meta.file_name();
    let mut v = vec![Entry::file(format!("{root}/{}.exe", meta.bin), 0o755, exe)];
    for (name, data) in &meta.docs {
        v.push(Entry::file(format!("{root}/{}", doc_name(name)), 0o644, data.clone()));
    }
    archive::with_parent_dirs(v)
}

/// Versionsnummer in vier Zahlen (`1.2.0-beta.1` → `1.2.0.0`), wie Windows-Versionsinfos sie wollen.
pub fn numeric_version(v: &str) -> String {
    let core = v.split(['-', '+']).next().unwrap_or("");
    let mut parts: Vec<u16> = core
        .split('.')
        .take(3)
        .map(|p| p.chars().take_while(char::is_ascii_digit).collect::<String>().parse().unwrap_or(0))
        .collect();
    parts.resize(4, 0);
    parts.iter().map(u16::to_string).collect::<Vec<_>>().join(".")
}

// ====================================================================== Inno Setup

/// Wert einer `[Setup]`-Direktive: Konstanten-Klammern verdoppeln, keine Zeilenumbrüche.
fn iss_value(s: &str) -> String {
    s.replace(['\r', '\n'], " ").replace('{', "{{")
}

/// Parameter in Anführungszeichen (`Name: "…"`): `"` verdoppeln, `{` verdoppeln.
fn iss_quoted(s: &str) -> String {
    format!("\"{}\"", iss_value(s).replace('"', "\"\""))
}

/// Herausgeber aus `authors` ohne Mailadresse: `Ada Lovelace <ada@x>` → `Ada Lovelace`.
fn publisher(meta: &Meta) -> Option<String> {
    let a = meta.authors.first()?;
    let name = a.split('<').next().unwrap_or(a).trim();
    (!name.is_empty()).then(|| name.to_string())
}

/// Inno-Setup-Skript (Inno Setup 6.3+). Pfade relativ zum Skriptordner `dist/windows/`:
/// `stage` = Ordner mit den Programmdateien, `ico` = Icon-Datei; der Installer landet in `dist/`.
pub fn inno_script(meta: &Meta, stage: &str, ico: &str) -> String {
    let name = &meta.name;
    let exe = format!("{{app}}\\{}.exe", meta.bin);
    let mut s = String::new();
    s += "; Erzeugt von `velt bundle` – Inno Setup 6.3 oder neuer (https://jrsoftware.org/isinfo.php).\n";
    s += "; Neu bauen: iscc <diese Datei>. Installiert pro Benutzer ohne Administratorrechte nach\n";
    s += "; %LOCALAPPDATA%\\Programs (im Dialog wahlweise für alle Benutzer).\n\n";
    s += "[Setup]\n";
    s += &format!("AppId={}\n", iss_value(&meta.id));
    s += &format!("AppName={}\n", iss_value(name));
    s += &format!("AppVersion={}\n", iss_value(&meta.version));
    s += &format!("AppVerName={}\n", iss_value(&format!("{name} {}", meta.version)));
    if let Some(p) = publisher(meta) {
        s += &format!("AppPublisher={}\n", iss_value(&p));
    }
    if let Some(h) = &meta.homepage {
        s += &format!("AppPublisherURL={0}\nAppSupportURL={0}\n", iss_value(h));
    }
    s += &format!("VersionInfoVersion={}\n", numeric_version(&meta.version));
    s += &format!("VersionInfoProductName={}\n", iss_value(name));
    s += &format!("DefaultDirName={{autopf}}\\{}\n", iss_value(&dir_name(meta)));
    s += &format!("DefaultGroupName={}\n", iss_value(&dir_name(meta)));
    s += "DisableProgramGroupPage=yes\n";
    s += "PrivilegesRequired=lowest\n";
    s += "PrivilegesRequiredOverridesAllowed=commandline dialog\n";
    s += "OutputDir=..\n";
    s += &format!("OutputBaseFilename={}\n", iss_value(&setup_base_name(meta)));
    s += &format!("SetupIconFile={}\n", iss_value(ico));
    s += &format!("UninstallDisplayIcon={exe}\n");
    s += &format!("UninstallDisplayName={}\n", iss_value(name));
    s += "Compression=lzma2/max\nSolidCompression=yes\nWizardStyle=modern\nShowLanguageDialog=auto\n";
    match win_arch(&meta.arch) {
        "x64" => s += "ArchitecturesAllowed=x64compatible\nArchitecturesInstallIn64BitMode=x64compatible\n",
        "arm64" => s += "ArchitecturesAllowed=arm64\nArchitecturesInstallIn64BitMode=arm64\n",
        _ => {}
    }
    s += "\n[Languages]\n";
    s += "Name: \"english\"; MessagesFile: \"compiler:Default.isl\"\n";
    for (id, file) in [("german", "German"), ("french", "French"), ("spanish", "Spanish"), ("italian", "Italian")] {
        s += &format!("Name: \"{id}\"; MessagesFile: \"compiler:Languages\\{file}.isl\"\n");
    }
    s += "\n[Tasks]\n";
    s += "Name: \"desktopicon\"; Description: \"{cm:CreateDesktopIcon}\"; GroupDescription: \"{cm:AdditionalIcons}\"; Flags: unchecked\n";
    s += "\n[Files]\n";
    s += &format!(
        "Source: {}; DestDir: \"{{app}}\"; Flags: ignoreversion recursesubdirs createallsubdirs\n",
        iss_quoted(&format!("{stage}\\*"))
    );
    // Ohne AppUserModelID: Velt setzt keine eigene Prozess-ID, die Taskleiste ordnet Fenster und
    // angeheftete Verknüpfung dann über den Programmpfad zu – auch beim Start ohne Verknüpfung.
    s += "\n[Icons]\n";
    s += &format!("Name: {}; Filename: \"{exe}\"\n", iss_quoted_const("{autoprograms}\\", &dir_name(meta)));
    s += &format!(
        "Name: {}; Filename: \"{exe}\"; Tasks: desktopicon\n",
        iss_quoted_const("{autodesktop}\\", &dir_name(meta))
    );
    if let Some(scheme) = &meta.url_scheme {
        // Dieselben Schlüssel wie os::register_url_scheme – unter HKA (pro Benutzer: HKCU).
        let key = format!("Software\\Classes\\{scheme}");
        s += "\n[Registry]\n";
        s += &format!(
            "Root: HKA; Subkey: \"{key}\"; ValueType: string; ValueName: \"\"; ValueData: {}; Flags: uninsdeletekey\n",
            iss_quoted(&format!("URL:{name}"))
        );
        s +=
            &format!("Root: HKA; Subkey: \"{key}\"; ValueType: string; ValueName: \"URL Protocol\"; ValueData: \"\"\n");
        s += &format!(
            "Root: HKA; Subkey: \"{key}\\DefaultIcon\"; ValueType: string; ValueName: \"\"; ValueData: \"\"\"{exe}\"\",0\"\n"
        );
        s += &format!(
            "Root: HKA; Subkey: \"{key}\\shell\\open\\command\"; ValueType: string; ValueName: \"\"; ValueData: \"\"\"{exe}\"\" \"\"%1\"\"\"\n"
        );
    }
    s += "\n[Run]\n";
    // Sonderzeichen im Namen vertragen sich nicht mit {cm:…} – dann ein fester Text auf Englisch,
    // der ersten Sprache des Installers.
    let launch = if name.contains(['{', '}', '"', ',', '%']) {
        iss_quoted(&format!("Launch {name}"))
    } else {
        format!("\"{{cm:LaunchProgram,{name}}}\"")
    };
    s += &format!("Filename: \"{exe}\"; Description: {launch}; Flags: nowait postinstall skipifsilent\n");
    s
}

/// Wie [`iss_quoted`], aber mit einer Inno-Konstante (`{autoprograms}\`) vorn, die nicht maskiert wird.
fn iss_quoted_const(constant: &str, rest: &str) -> String {
    format!("\"{constant}{}\"", iss_value(rest).replace('"', "\"\""))
}

/// Übliche Orte von `ISCC.exe` außerhalb des PATH (Installer: Programme, winget: pro Benutzer).
pub fn iscc_candidates(env: impl Fn(&str) -> Option<String>) -> Vec<String> {
    let mut v = Vec::new();
    for var in ["ProgramFiles(x86)", "ProgramFiles"] {
        if let Some(root) = env(var) {
            v.push(format!("{root}\\Inno Setup 6\\ISCC.exe"));
        }
    }
    if let Some(local) = env("LOCALAPPDATA") {
        v.push(format!("{local}\\Programs\\Inno Setup 6\\ISCC.exe"));
    }
    v
}

/// `iscc.exe`: im PATH oder an einem der [`iscc_candidates`].
pub fn find_iscc() -> Option<PathBuf> {
    find_in_path(&["iscc", "ISCC"]).or_else(|| {
        iscc_candidates(|k| env::var(k).ok().filter(|v| !v.is_empty()))
            .into_iter()
            .map(PathBuf::from)
            .find(|p| p.is_file())
    })
}

// ====================================================================== Ablauf

fn sign(signer: &Path, file: &Path) -> Result<(), String> {
    let status =
        Command::new(signer).arg(file).status().map_err(|e| format!("Signierprogramm {}: {e}", signer.display()))?;
    if !status.success() {
        return Err(format!("Signieren von {} fehlgeschlagen ({status})", file.display()));
    }
    Ok(())
}

pub fn bundle(ctx: &Ctx) -> Result<Vec<PathBuf>, String> {
    let meta = ctx.meta;
    let signer = env::var_os("VELT_WINDOWS_SIGNER").map(PathBuf::from);
    let win_dir = ctx.dist.join("windows");
    let root = meta.file_name();

    println!("2/3 Portables ZIP …");
    let mut exe = fs::read(ctx.exe).map_err(|e| format!("{}: {e}", ctx.exe.display()))?;
    if let Some(program) = &signer {
        if !program.is_absolute() {
            return Err("VELT_WINDOWS_SIGNER muss ein absoluter Programmpfad sein".into());
        }
        // Nur eine Kopie signieren. ZIP, install und Inno Setup bekommen dieselben Bytes.
        let copy = win_dir.join(format!("{}.sign-{}.exe", meta.bin, std::process::id()));
        write(&copy, &exe)?;
        let result = sign(program, &copy).and_then(|()| fs::read(&copy).map_err(|e| e.to_string()));
        let _ = fs::remove_file(&copy);
        exe = result?;
    }
    let entries = portable_entries(meta, exe);
    let zip = ctx.dist.join(zip_name(meta));
    write(&zip, archive::zip(&entries, ctx.mtime)?)?;
    let mut outputs = vec![zip];

    // Programmordner auch auf Platte: Quelle für Inno Setup und `velt install`.
    let stage = win_dir.join(&root);
    if stage.exists() {
        fs::remove_dir_all(&stage).map_err(|e| format!("{}: {e}", stage.display()))?;
    }
    for e in &entries {
        let rel = e.path.strip_prefix(&format!("{root}/")).unwrap_or(&e.path);
        let target = stage.join(rel);
        match &e.kind {
            archive::Kind::Dir => fs::create_dir_all(&target).map_err(|e| e.to_string())?,
            archive::Kind::File(data) => write(&target, data)?,
            archive::Kind::Symlink(_) => {}
        }
    }

    println!("3/3 Installer (Inno Setup) …");
    let iss = win_dir.join(format!("{root}.iss"));
    write(&iss, inno_script(meta, &root, &format!("{root}.ico")))?;
    let mut setup = None;
    match find_iscc() {
        Some(iscc) => {
            let ok = Command::new(&iscc).arg("/Q").arg(&iss).status().map(|s| s.success()).unwrap_or(false);
            let out = ctx.dist.join(format!("{}.exe", setup_base_name(meta)));
            if ok && out.is_file() {
                if let Some(program) = &signer {
                    sign(program, &out)?;
                }
                outputs.push(out.clone());
                setup = Some(out);
            } else {
                eprintln!("  ⚠ Inno Setup ist gescheitert – Skript prüfen: {}", iss.display());
            }
        }
        None => {
            eprintln!("  Hinweis: kein Installer – Inno Setup fehlt (`winget install JRSoftware.InnoSetup`).");
            eprintln!("    Danach erneut `velt bundle` oder direkt: iscc \"{}\"", iss.display());
        }
    }
    if signer.is_none() {
        eprintln!("  Hinweis: unsigniert – SmartScreen warnt beim ersten Start. Signieren mit signtool, siehe");
        eprintln!("    `velt docs packaging` (Windows).");
    }
    if meta.url_scheme.is_some() && setup.is_none() {
        eprintln!("  Hinweis: --url-scheme trägt der Installer ein; die portable App meldet es selbst an");
        eprintln!("    (os::register_url_scheme beim Start).");
    }

    if ctx.install {
        install(meta, &stage, setup.as_deref())?;
    }
    Ok(outputs)
}

/// `velt install`: mit Installer still installieren, sonst den Ordner nach
/// `%LOCALAPPDATA%\Programs\<Name>` kopieren.
fn install(meta: &Meta, stage: &Path, setup: Option<&Path>) -> Result<(), String> {
    if let Some(setup) = setup {
        println!("+ Installiere {} (Installer, pro Benutzer) …", meta.name);
        let status = Command::new(setup)
            .args(["/SILENT", "/SUPPRESSMSGBOXES", "/NORESTART"])
            .status()
            .map_err(|e| format!("{}: {e}", setup.display()))?;
        if !status.success() {
            return Err(format!("Installer beendet mit {status}"));
        }
        println!("✓ Installiert – Startmenü: {}", meta.name);
        return Ok(());
    }
    let base = env::var_os("LOCALAPPDATA").map(PathBuf::from).ok_or("LOCALAPPDATA ist nicht gesetzt")?;
    let target = base.join("Programs").join(dir_name(meta));
    println!("+ Installiere {} nach {} …", meta.name, target.display());
    if target.exists() {
        fs::remove_dir_all(&target).map_err(|e| format!("{}: {e} – läuft die App noch?", target.display()))?;
    }
    copy_dir(stage, &target)?;
    println!("✓ Installiert: {}", target.join(format!("{}.exe", meta.bin)).display());
    println!("  (ohne Startmenü-Eintrag – den legt der Installer an: Inno Setup installieren)");
    Ok(())
}

fn copy_dir(from: &Path, to: &Path) -> Result<(), String> {
    fs::create_dir_all(to).map_err(|e| format!("{}: {e}", to.display()))?;
    for e in fs::read_dir(from).map_err(|e| format!("{}: {e}", from.display()))?.flatten() {
        let (src, dst) = (e.path(), to.join(e.file_name()));
        if src.is_dir() {
            copy_dir(&src, &dst)?;
        } else {
            fs::copy(&src, &dst).map_err(|e| format!("{}: {e}", dst.display()))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bundle::archive::tests::unzip;

    fn meta() -> Meta {
        Meta {
            name: "Notes {Pro}".into(),
            bin: "notes".into(),
            version: "1.2.0-beta.1".into(),
            id: "com.example.notes".into(),
            description: "Notizen".into(),
            authors: vec!["Ada Lovelace <ada@example.com>".into()],
            license: Some("MIT".into()),
            homepage: Some("https://example.com/notes".into()),
            url_scheme: Some("notes".into()),
            update: None,
            docs: vec![("LICENSE".into(), b"MIT".to_vec()), ("README.md".into(), b"# Notes".to_vec())],
            arch: "x86_64".into(),
        }
    }

    #[test]
    fn names_and_versions() {
        let m = meta();
        assert_eq!(zip_name(&m), "Notes-{Pro}-1.2.0-beta.1-windows-x64.zip");
        assert_eq!(setup_base_name(&m), "Notes-{Pro}-1.2.0-beta.1-windows-x64-setup");
        assert_eq!(dir_name(&Meta { name: "A: B?".into(), ..meta() }), "A B");
        assert_eq!(dir_name(&Meta { name: "???".into(), ..meta() }), "notes");
        assert_eq!(numeric_version("1.2.0-beta.1"), "1.2.0.0");
        assert_eq!(numeric_version("10.4"), "10.4.0.0");
        assert_eq!(numeric_version("3.0.7+build.5"), "3.0.7.0");
        assert_eq!(win_arch("aarch64"), "arm64");
        assert_eq!(doc_name("LICENSE"), "LICENSE.txt");
        assert_eq!(doc_name("README.md"), "README.md");
    }

    #[test]
    fn portable_zip_layout() {
        let m = Meta { name: "Notes".into(), ..meta() };
        let z = archive::zip(&portable_entries(&m, b"MZ\x90\x00".to_vec()), 1_765_000_000).unwrap();
        let back = unzip(&z);
        let names: Vec<&str> = back.iter().map(|e| e.0.as_str()).collect();
        assert_eq!(names, ["Notes/", "Notes/notes.exe", "Notes/LICENSE.txt", "Notes/README.md"]);
        assert_eq!(back[1].3, b"MZ\x90\x00");
    }

    #[test]
    fn inno_script_is_per_user_and_escaped() {
        let s = inno_script(&meta(), "Notes-{Pro}", "Notes-{Pro}.ico");
        for line in [
            "AppId=com.example.notes\n",
            "AppName=Notes {{Pro}\n",
            "AppVersion=1.2.0-beta.1\n",
            "AppPublisher=Ada Lovelace\n",
            "VersionInfoVersion=1.2.0.0\n",
            "DefaultDirName={autopf}\\Notes {{Pro}\n",
            "PrivilegesRequired=lowest\n",
            "OutputDir=..\n",
            "OutputBaseFilename=Notes-{{Pro}-1.2.0-beta.1-windows-x64-setup\n",
            "SetupIconFile=Notes-{{Pro}.ico\n",
            "UninstallDisplayIcon={app}\\notes.exe\n",
            "ArchitecturesAllowed=x64compatible\n",
            "Source: \"Notes-{{Pro}\\*\"; DestDir: \"{app}\"; Flags: ignoreversion recursesubdirs createallsubdirs\n",
            "Name: \"{autoprograms}\\Notes {{Pro}\"; Filename: \"{app}\\notes.exe\"\n",
            "Root: HKA; Subkey: \"Software\\Classes\\notes\"; ValueType: string; ValueName: \"\"; ValueData: \"URL:Notes {{Pro}\"; Flags: uninsdeletekey\n",
            "Root: HKA; Subkey: \"Software\\Classes\\notes\\shell\\open\\command\"; ValueType: string; ValueName: \"\"; ValueData: \"\"\"{app}\\notes.exe\"\" \"\"%1\"\"\"\n",
            // Name mit Klammern: kein {cm:…}, sondern Klartext
            "Filename: \"{app}\\notes.exe\"; Description: \"Launch Notes {{Pro}\"; Flags: nowait postinstall skipifsilent\n",
        ] {
            assert!(s.contains(line), "fehlt: {line}\n---\n{s}");
        }
        let plain = inno_script(
            &Meta { name: "Notes".into(), url_scheme: None, arch: "aarch64".into(), ..meta() },
            "Notes",
            "Notes.ico",
        );
        assert!(!plain.contains("[Registry]"));
        assert!(plain.contains("ArchitecturesAllowed=arm64\n"));
        assert!(plain.contains("Description: \"{cm:LaunchProgram,Notes}\""));
        // Jede Zeile außerhalb von Kommentaren ist entweder Abschnitt, Direktive oder Eintrag.
        for line in plain.lines().filter(|l| !l.is_empty() && !l.starts_with(';')) {
            assert!(line.starts_with('[') || line.contains('=') || line.contains(": "), "{line}");
        }
    }
}
