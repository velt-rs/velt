//! # velt-build
//!
//! Build-Helfer für Velt-Apps: bettet unter Windows App-Icon und Versionsinfo in die `.exe` ein
//! (Explorer, Taskleiste, „Eigenschaften → Details“) – in reinem Rust, ohne `rc.exe`, `windres`
//! oder Windows SDK. Für macOS und Linux tut er nichts; der Build bleibt dort unverändert.
//!
//! ```no_run
//! // In `fn main()` von build.rs – so legt `velt new` es an:
//! velt_build::windows_resources().compile();
//! ```
//!
//! Woher die Werte kommen (das Erste gewinnt):
//!
//! | | gesetzt im build.rs | `velt bundle` | sonst |
//! |---|---|---|---|
//! | Name | [`WindowsResources::name`] | `VELT_BUNDLE_NAME` (`--name`) | Paketname, z. B. `my-app` → `My App` |
//! | Version | [`WindowsResources::version`] | `VELT_BUNDLE_VERSION` (`--version`) | `version` aus Cargo.toml |
//! | Icon (`.ico`) | [`WindowsResources::icon`] | `VELT_BUNDLE_ICON` (`--icon`, als `.ico`) | `assets/icon.ico`, `icon.ico` |
//!
//! `velt bundle` rechnet jedes Icon (PNG, `.icns`, `.ico`) vorher in ein `.ico` um. Ohne
//! `velt bundle` (`cargo build --release`) braucht es ein `.ico` im Projekt oder im build.rs.
//!
//! Gelinkt wird die Ressourcendatei (`.res`) über `cargo:rustc-link-arg-bins` – das verstehen
//! `link.exe` und `lld-link`, also alle `*-windows-msvc`-Ziele (auch per `cargo xwin` von macOS
//! oder Linux aus). Für `*-windows-gnu` gibt es eine Build-Warnung und keine Ressourcen.
//!
//! Hinweis: Sobald ein build.rs eine `cargo:rerun-if-…`-Zeile ausgibt, läuft es nur noch bei
//! diesen Änderungen neu. velt-build meldet auf jedem Ziel `build.rs`, für Windows-Ziele dazu die
//! drei Variablen und die Icon-Datei – wer im selben build.rs Dateien liest, meldet sie selbst mit
//! `cargo:rerun-if-changed=…`.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

/// Anzeigename, gesetzt von `velt bundle`.
pub const NAME_ENV: &str = "VELT_BUNDLE_NAME";
/// Pfad zu einem `.ico`, gesetzt von `velt bundle`.
pub const ICON_ENV: &str = "VELT_BUNDLE_ICON";
/// Version, gesetzt von `velt bundle`.
pub const VERSION_ENV: &str = "VELT_BUNDLE_VERSION";

/// Icon-Dateien, die ohne Angabe im Projekt gesucht werden (relativ zur Cargo.toml).
pub const PROJECT_ICONS: [&str; 3] = ["assets/icon.ico", "icon.ico", "assets/app-icon.ico"];

const RT_ICON: u16 = 3;
const RT_GROUP_ICON: u16 = 14;
const RT_VERSION: u16 = 16;
/// Englisch (USA) – passt zur Übersetzungstabelle `040904B0` der Versionsinfo.
const LANG_EN_US: u16 = 0x0409;

/// Windows-Ressourcen (Icon + Versionsinfo) für das build.rs einer App.
pub fn windows_resources() -> WindowsResources {
    WindowsResources::default()
}

/// Einstellungen für [`windows_resources`]; alles optional.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WindowsResources {
    name: Option<String>,
    version: Option<String>,
    icon: Option<PathBuf>,
    description: Option<String>,
    company: Option<String>,
    copyright: Option<String>,
}

impl WindowsResources {
    /// Produktname (`ProductName`), z. B. „Notes“.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Version, z. B. `1.2.0` (Vorabversionen wie `1.2.0-beta.1` stehen als Text drin, die
    /// Zahlen sind `1.2.0.0`).
    pub fn version(mut self, version: impl Into<String>) -> Self {
        self.version = Some(version.into());
        self
    }

    /// `.ico`-Datei, relativ zur Cargo.toml oder absolut.
    pub fn icon(mut self, path: impl Into<PathBuf>) -> Self {
        self.icon = Some(path.into());
        self
    }

    /// Beschreibung (`FileDescription`, im Task-Manager sichtbar). Vorgabe: `description` aus
    /// Cargo.toml, sonst der Name.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// Hersteller (`CompanyName`). Vorgabe: erster Eintrag in `authors` ohne Mailadresse.
    pub fn company(mut self, company: impl Into<String>) -> Self {
        self.company = Some(company.into());
        self
    }

    /// Copyright-Zeile (`LegalCopyright`), z. B. „© 2026 Firma GmbH“.
    pub fn copyright(mut self, text: impl Into<String>) -> Self {
        self.copyright = Some(text.into());
        self
    }

    /// Aus build.rs aufrufen: Ressourcen schreiben und dem Linker übergeben. Ein Fehler (z. B. ein
    /// kaputtes `.ico`) wird als Build-Warnung gemeldet – die App baut trotzdem, nur ohne Icon.
    pub fn compile(self) {
        if let Err(e) = self.try_compile() {
            println!("cargo:warning=velt-build: {e}");
        }
    }

    /// Wie [`compile`](Self::compile), aber mit Fehler. `Ok(None)`: kein Windows-Ziel, nichts zu tun.
    pub fn try_compile(self) -> Result<Option<PathBuf>, String> {
        let var = |k: &str| env::var(k).ok().filter(|v| !v.trim().is_empty());
        // Auf jedem Ziel: sonst führt Cargo das build.rs nach jeder Dateiänderung im Paket neu aus,
        // und das Verhalten hinge vom Zielsystem ab.
        println!("cargo:rerun-if-changed=build.rs");
        if var("CARGO_CFG_TARGET_OS").as_deref() != Some("windows") {
            return Ok(None);
        }
        for k in [NAME_ENV, ICON_ENV, VERSION_ENV] {
            println!("cargo:rerun-if-env-changed={k}");
        }
        if var("CARGO_CFG_TARGET_ENV").as_deref() != Some("msvc") {
            return Err("Icon und Versionsinfo gibt es nur für *-windows-msvc (die Vorgabe unter Windows) – \
                        dieses Ziel bleibt ohne"
                .into());
        }
        let manifest_dir = PathBuf::from(var("CARGO_MANIFEST_DIR").unwrap_or_default());
        let res = self.resolve(&var, &manifest_dir)?;
        if let Some(p) = &res.icon_path {
            println!("cargo:rerun-if-changed={}", p.display());
        }
        let out_dir = PathBuf::from(var("OUT_DIR").ok_or("OUT_DIR fehlt – velt-build nur aus build.rs aufrufen")?);
        let path = out_dir.join("velt-resources.res");
        fs::write(&path, res.to_res()?).map_err(|e| format!("{}: {e}", path.display()))?;
        println!("cargo:rustc-link-arg-bins={}", path.display());
        Ok(Some(path))
    }

    /// Endgültige Werte: build.rs vor `velt bundle` vor den Angaben aus Cargo.toml.
    fn resolve(self, var: &dyn Fn(&str) -> Option<String>, manifest_dir: &Path) -> Result<Resources, String> {
        let package = var("CARGO_PKG_NAME").unwrap_or_else(|| "app".into());
        let name = self.name.or_else(|| var(NAME_ENV)).unwrap_or_else(|| title_case(&package));
        let version = self
            .version
            .or_else(|| var(VERSION_ENV))
            .or_else(|| var("CARGO_PKG_VERSION"))
            .unwrap_or_else(|| "0.0.0".into());
        let description = self.description.or_else(|| var("CARGO_PKG_DESCRIPTION")).unwrap_or_else(|| name.clone());
        let company = self.company.or_else(|| var("CARGO_PKG_AUTHORS").and_then(|a| first_author(&a)));
        let icon_path = match self.icon {
            Some(p) => Some(manifest_dir.join(p)),
            None => var(ICON_ENV)
                .map(PathBuf::from)
                .or_else(|| PROJECT_ICONS.iter().map(|p| manifest_dir.join(p)).find(|p| p.is_file())),
        };
        let icon = match &icon_path {
            Some(p) => Some(fs::read(p).map_err(|e| format!("Icon {}: {e}", p.display()))?),
            None => None,
        };
        Ok(Resources {
            numeric: numeric_version(&version),
            name,
            version,
            description,
            company,
            copyright: self.copyright,
            internal_name: package,
            icon,
            icon_path,
        })
    }
}

/// Alles, was in die `.res` kommt.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Resources {
    name: String,
    version: String,
    numeric: [u16; 4],
    description: String,
    company: Option<String>,
    copyright: Option<String>,
    internal_name: String,
    /// Inhalt der `.ico`-Datei.
    icon: Option<Vec<u8>>,
    icon_path: Option<PathBuf>,
}

/// `my-cool_app` → `My Cool App` (wie `velt bundle`).
fn title_case(s: &str) -> String {
    s.split(['-', '_'])
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut ch = w.chars();
            match ch.next() {
                Some(first) => format!("{}{}", first.to_uppercase(), ch.as_str()),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// `Ada Lovelace <ada@example.com>:Bob` → `Ada Lovelace`.
fn first_author(authors: &str) -> Option<String> {
    let first = authors.split(':').next()?;
    let name = first.split('<').next().unwrap_or(first).trim();
    (!name.is_empty()).then(|| name.to_string())
}

/// `1.2.3-beta.1` → `[1, 2, 3, 0]`.
fn numeric_version(v: &str) -> [u16; 4] {
    let core = v.split(['-', '+']).next().unwrap_or("");
    let mut out = [0u16; 4];
    for (slot, part) in out.iter_mut().zip(core.split('.').take(3)) {
        *slot = part.chars().take_while(char::is_ascii_digit).collect::<String>().parse().unwrap_or(0);
    }
    out
}

// ====================================================================== .res-Format

/// Ein Bild aus einer `.ico`-Datei.
#[derive(Debug, Clone, PartialEq, Eq)]
struct IcoImage<'a> {
    width: u8,
    height: u8,
    colors: u8,
    planes: u16,
    bit_count: u16,
    data: &'a [u8],
}

fn le16(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes([*b.get(at)?, *b.get(at + 1)?]))
}

fn le32(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes([*b.get(at)?, *b.get(at + 1)?, *b.get(at + 2)?, *b.get(at + 3)?]))
}

/// ICONDIR + ICONDIRENTRY lesen; die Bilddaten (BMP oder PNG) bleiben, wie sie sind.
fn parse_ico(b: &[u8]) -> Result<Vec<IcoImage<'_>>, String> {
    let bad = || "Icon ist keine gültige .ico-Datei".to_string();
    if le16(b, 0) != Some(0) || le16(b, 2) != Some(1) {
        return Err(bad());
    }
    let count = le16(b, 4).ok_or_else(bad)? as usize;
    if count == 0 {
        return Err("Icon enthält keine Bilder".into());
    }
    (0..count)
        .map(|i| {
            let e = 6 + 16 * i;
            let size = le32(b, e + 8).ok_or_else(bad)? as usize;
            let offset = le32(b, e + 12).ok_or_else(bad)? as usize;
            let data = b.get(offset..offset.checked_add(size).ok_or_else(bad)?).ok_or_else(bad)?;
            // PNG-Einträge tragen oft 0 Ebenen/0 Bit – Windows erwartet in der Gruppe 1/32.
            let planes = le16(b, e + 4).ok_or_else(bad)?.max(1);
            let bit_count = match le16(b, e + 6).ok_or_else(bad)? {
                0 => 32,
                n => n,
            };
            Ok(IcoImage { width: b[e], height: b[e + 1], colors: b[e + 2], planes, bit_count, data })
        })
        .collect()
}

/// Ein Eintrag der `.res`-Datei (RESOURCEHEADER mit Ordinal-Typ und -Name, auf 4 Byte aufgefüllt).
fn push_resource(out: &mut Vec<u8>, typ: u16, name: u16, flags: u16, lang: u16, data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    out.extend_from_slice(&32u32.to_le_bytes()); // HeaderSize
    out.extend_from_slice(&[0xFF, 0xFF]);
    out.extend_from_slice(&typ.to_le_bytes());
    out.extend_from_slice(&[0xFF, 0xFF]);
    out.extend_from_slice(&name.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes()); // DataVersion
    out.extend_from_slice(&flags.to_le_bytes()); // MemoryFlags
    out.extend_from_slice(&lang.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes()); // Version
    out.extend_from_slice(&0u32.to_le_bytes()); // Characteristics
    out.extend_from_slice(data);
    pad4(out);
}

fn pad4(b: &mut Vec<u8>) {
    while !b.len().is_multiple_of(4) {
        b.push(0);
    }
}

/// Block der Versionsinfo: wLength, wValueLength, wType, Schlüssel (UTF-16), Wert, Kinder.
fn version_block(key: &str, value: &[u8], value_len: u16, text: bool, children: &[Vec<u8>]) -> Vec<u8> {
    let mut b = vec![0, 0];
    b.extend_from_slice(&value_len.to_le_bytes());
    b.extend_from_slice(&u16::from(text).to_le_bytes());
    for unit in key.encode_utf16().chain([0]) {
        b.extend_from_slice(&unit.to_le_bytes());
    }
    pad4(&mut b);
    b.extend_from_slice(value);
    for child in children {
        pad4(&mut b);
        b.extend_from_slice(child);
    }
    let len = u16::try_from(b.len()).unwrap_or(u16::MAX);
    b[..2].copy_from_slice(&len.to_le_bytes());
    b
}

fn utf16z(s: &str) -> Vec<u8> {
    s.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect()
}

impl Resources {
    /// VS_VERSIONINFO mit VS_FIXEDFILEINFO, StringFileInfo (040904B0) und VarFileInfo.
    fn version_info(&self) -> Vec<u8> {
        let [a, b, c, d] = self.numeric.map(u32::from);
        let (ms, ls) = ((a << 16) | b, (c << 16) | d);
        // Signatur, Strukturversion, Datei-/Produktversion, Flags-Maske, Flags, VOS_NT_WINDOWS32,
        // VFT_APP, Subtyp, Datum.
        let fixed: Vec<u8> = [0xFEEF_04BD, 0x0001_0000, ms, ls, ms, ls, 0x3F, 0, 0x0004_0004, 1, 0, 0, 0]
            .iter()
            .flat_map(|w: &u32| w.to_le_bytes())
            .collect();
        let one_line = |s: &str| s.replace(['\r', '\n'], " ");
        let strings: Vec<(&str, String)> = [
            ("CompanyName", self.company.clone()),
            ("FileDescription", Some(self.description.clone())),
            ("FileVersion", Some(self.version.clone())),
            ("InternalName", Some(self.internal_name.clone())),
            ("LegalCopyright", self.copyright.clone()),
            ("ProductName", Some(self.name.clone())),
            ("ProductVersion", Some(self.version.clone())),
        ]
        .into_iter()
        .filter_map(|(k, v)| v.map(|v| one_line(&v)).filter(|v| !v.trim().is_empty()).map(|v| (k, v)))
        .collect();
        let entries: Vec<Vec<u8>> = strings
            .iter()
            .map(|(k, v)| {
                let units = v.encode_utf16().count() + 1;
                version_block(k, &utf16z(v), u16::try_from(units).unwrap_or(u16::MAX), true, &[])
            })
            .collect();
        let table = version_block("040904B0", &[], 0, true, &entries);
        let string_info = version_block("StringFileInfo", &[], 0, true, &[table]);
        // Sprache 0x0409, Codepage 1200 (UTF-16).
        let translation = version_block("Translation", &[0x09, 0x04, 0xB0, 0x04], 4, false, &[]);
        let var_info = version_block("VarFileInfo", &[], 0, true, &[translation]);
        version_block("VS_VERSION_INFO", &fixed, fixed.len() as u16, false, &[string_info, var_info])
    }

    /// Die ganze `.res`-Datei: leerer Kopf, Icon-Bilder, Icon-Gruppe 1, Versionsinfo 1.
    fn to_res(&self) -> Result<Vec<u8>, String> {
        let mut out = Vec::new();
        push_resource(&mut out, 0, 0, 0, 0, &[]);
        if let Some(ico) = &self.icon {
            let images = parse_ico(ico)?;
            let mut group = Vec::with_capacity(6 + 14 * images.len());
            group.extend_from_slice(&[0, 0, 1, 0]);
            group.extend_from_slice(&(images.len() as u16).to_le_bytes());
            for (i, img) in images.iter().enumerate() {
                let id = u16::try_from(i + 1).map_err(|_| "Icon hat zu viele Bilder".to_string())?;
                // MOVEABLE | DISCARDABLE wie bei rc.exe
                push_resource(&mut out, RT_ICON, id, 0x1010, LANG_EN_US, img.data);
                group.extend_from_slice(&[img.width, img.height, img.colors, 0]);
                group.extend_from_slice(&img.planes.to_le_bytes());
                group.extend_from_slice(&img.bit_count.to_le_bytes());
                group.extend_from_slice(&(img.data.len() as u32).to_le_bytes());
                group.extend_from_slice(&id.to_le_bytes());
            }
            push_resource(&mut out, RT_GROUP_ICON, 1, 0x1030, LANG_EN_US, &group);
        }
        push_resource(&mut out, RT_VERSION, 1, 0x0030, LANG_EN_US, &self.version_info());
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    /// Kleine `.ico` mit zwei „Bildern“ (Inhalt egal, das Format wird nicht dekodiert).
    fn ico() -> Vec<u8> {
        let images: [(u8, &[u8]); 2] = [(16, b"bmp-16-bytes...."), (0, b"\x89PNG-256")];
        let mut out = vec![0, 0, 1, 0, 2, 0];
        let mut offset = 6 + 16 * 2;
        for (dim, data) in images {
            out.extend_from_slice(&[dim, dim, 0, 0]);
            out.extend_from_slice(&(if dim == 0 { 0u16 } else { 1 }).to_le_bytes());
            out.extend_from_slice(&(if dim == 0 { 0u16 } else { 32 }).to_le_bytes());
            out.extend_from_slice(&(data.len() as u32).to_le_bytes());
            out.extend_from_slice(&(offset as u32).to_le_bytes());
            offset += data.len();
        }
        for (_, data) in images {
            out.extend_from_slice(data);
        }
        out
    }

    fn vars(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let map: HashMap<String, String> = pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        move |k: &str| map.get(k).cloned()
    }

    fn resources(icon: Option<Vec<u8>>) -> Resources {
        Resources {
            name: "Notes".into(),
            version: "1.2.3-beta.1".into(),
            numeric: numeric_version("1.2.3-beta.1"),
            description: "Notizen".into(),
            company: Some("Ada Lovelace".into()),
            copyright: None,
            internal_name: "notes".into(),
            icon,
            icon_path: None,
        }
    }

    /// `.res` zurücklesen: (Typ, Name, Flags, Sprache, Daten) je Eintrag; prüft Kopf und Ausrichtung.
    fn parse_res(b: &[u8]) -> Vec<(u16, u16, u16, u16, Vec<u8>)> {
        let mut out = Vec::new();
        let mut at = 0;
        while at < b.len() {
            assert_eq!(at % 4, 0, "Einträge beginnen auf 4 Byte");
            let size = le32(b, at).unwrap() as usize;
            assert_eq!(le32(b, at + 4), Some(32), "HeaderSize");
            assert_eq!((le16(b, at + 8), le16(b, at + 12)), (Some(0xFFFF), Some(0xFFFF)), "Ordinale");
            let (typ, name) = (le16(b, at + 10).unwrap(), le16(b, at + 14).unwrap());
            let (flags, lang) = (le16(b, at + 20).unwrap(), le16(b, at + 22).unwrap());
            out.push((typ, name, flags, lang, b[at + 32..at + 32 + size].to_vec()));
            at += 32 + size.div_ceil(4) * 4;
        }
        assert_eq!(at, b.len());
        out
    }

    /// VS_VERSIONINFO-Baum zurücklesen: (Schlüssel, Wert, Kinder).
    #[derive(Debug)]
    struct Block {
        key: String,
        text: bool,
        value: Vec<u8>,
        children: Vec<Block>,
    }

    fn parse_block(b: &[u8]) -> Block {
        let len = le16(b, 0).unwrap() as usize;
        let value_len = le16(b, 2).unwrap() as usize;
        let text = le16(b, 4).unwrap() == 1;
        let mut at = 6;
        let mut key = Vec::new();
        loop {
            let u = le16(b, at).unwrap();
            at += 2;
            if u == 0 {
                break;
            }
            key.push(u);
        }
        at = at.div_ceil(4) * 4;
        let value_bytes = if text { value_len * 2 } else { value_len };
        let value = b[at..at + value_bytes].to_vec();
        at += value_bytes;
        let mut children = Vec::new();
        loop {
            at = at.div_ceil(4) * 4;
            if at >= len {
                break;
            }
            let child = parse_block(&b[at..]);
            at += le16(b, at).unwrap() as usize;
            children.push(child);
        }
        assert_eq!(at.div_ceil(4) * 4, len.div_ceil(4) * 4, "Länge von {}", String::from_utf16_lossy(&key));
        Block { key: String::from_utf16(&key).unwrap(), text, value, children }
    }

    fn text(value: &[u8]) -> String {
        let units: Vec<u16> = value.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        String::from_utf16(units.strip_suffix(&[0]).expect("mit Null am Ende")).unwrap()
    }

    #[test]
    fn values_come_from_build_rs_then_velt_bundle_then_cargo() {
        let dir = PathBuf::from("/nicht/da");
        let cargo = [
            ("CARGO_PKG_NAME", "my-notes_app"),
            ("CARGO_PKG_VERSION", "0.3.0"),
            ("CARGO_PKG_AUTHORS", "Ada Lovelace <ada@example.com>:Bob"),
        ];
        let r = windows_resources().resolve(&vars(&cargo), &dir).unwrap();
        assert_eq!((r.name.as_str(), r.version.as_str()), ("My Notes App", "0.3.0"));
        assert_eq!(r.description, "My Notes App");
        assert_eq!(r.company.as_deref(), Some("Ada Lovelace"));
        assert_eq!(r.numeric, [0, 3, 0, 0]);
        assert_eq!(r.icon, None);

        let bundle = [cargo.as_slice(), &[(NAME_ENV, "Notizen Pro"), (VERSION_ENV, "1.0.0-rc.1")][..]].concat();
        let r = windows_resources().resolve(&vars(&bundle), &dir).unwrap();
        assert_eq!((r.name.as_str(), r.version.as_str(), r.numeric), ("Notizen Pro", "1.0.0-rc.1", [1, 0, 0, 0]));

        let r = windows_resources().name("Eigen").version("2.0.0").resolve(&vars(&bundle), &dir).unwrap();
        assert_eq!((r.name.as_str(), r.version.as_str()), ("Eigen", "2.0.0"), "build.rs gewinnt");

        let missing = [cargo.as_slice(), &[(ICON_ENV, "/nicht/da/x.ico")][..]].concat();
        assert!(windows_resources().resolve(&vars(&missing), &dir).unwrap_err().contains("x.ico"));
    }

    #[test]
    fn project_icon_is_found() {
        let dir = env::temp_dir().join(format!("velt-build-icon-{}", std::process::id()));
        fs::create_dir_all(dir.join("assets")).unwrap();
        fs::write(dir.join("assets/icon.ico"), ico()).unwrap();
        let r = windows_resources().resolve(&vars(&[("CARGO_PKG_NAME", "x")]), &dir).unwrap();
        assert_eq!(r.icon.as_deref(), Some(ico().as_slice()));
        assert_eq!(r.icon_path, Some(dir.join("assets/icon.ico")));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn res_has_icons_group_and_version() {
        let res = resources(Some(ico())).to_res().unwrap();
        let entries = parse_res(&res);
        let kinds: Vec<(u16, u16, u16)> = entries.iter().map(|e| (e.0, e.1, e.2)).collect();
        assert_eq!(
            kinds,
            [(0, 0, 0), (RT_ICON, 1, 0x1010), (RT_ICON, 2, 0x1010), (RT_GROUP_ICON, 1, 0x1030), (RT_VERSION, 1, 0x30)]
        );
        assert!(entries[1..].iter().all(|e| e.3 == LANG_EN_US));
        assert_eq!(entries[1].4, b"bmp-16-bytes....");
        assert_eq!(entries[2].4, b"\x89PNG-256");
        // GRPICONDIR: 0, 1, Anzahl – dann je Bild 14 Byte mit der ID statt des Offsets.
        let g = &entries[3].4;
        assert_eq!(&g[..6], &[0, 0, 1, 0, 2, 0]);
        assert_eq!(&g[6..14], &[16, 16, 0, 0, 1, 0, 32, 0]);
        assert_eq!(le32(g, 14), Some(16));
        assert_eq!(le16(g, 18), Some(1));
        assert_eq!(&g[20..28], &[0, 0, 0, 0, 1, 0, 32, 0], "PNG-Eintrag: 0 Ebenen/Bit → 1/32");
        assert_eq!(le16(g, 32), Some(2));
        // Ohne Icon nur Kopf und Versionsinfo.
        let plain = parse_res(&resources(None).to_res().unwrap());
        assert_eq!(plain.iter().map(|e| e.0).collect::<Vec<_>>(), [0, RT_VERSION]);
        assert!(resources(Some(b"kein ico".to_vec())).to_res().is_err());
    }

    #[test]
    fn version_info_reads_back() {
        let info = parse_block(&resources(None).version_info());
        assert_eq!(info.key, "VS_VERSION_INFO");
        assert!(!info.text);
        assert_eq!(le32(&info.value, 0), Some(0xFEEF_04BD));
        assert_eq!(le32(&info.value, 8), Some((1 << 16) | 2), "FileVersionMS");
        assert_eq!(le32(&info.value, 12), Some(3 << 16), "FileVersionLS");
        assert_eq!(le32(&info.value, 36), Some(1), "VFT_APP");
        assert_eq!(info.children.len(), 2);
        let table = &info.children[0].children[0];
        assert_eq!((info.children[0].key.as_str(), table.key.as_str()), ("StringFileInfo", "040904B0"));
        let strings: HashMap<&str, String> = table.children.iter().map(|c| (c.key.as_str(), text(&c.value))).collect();
        assert_eq!(strings["ProductName"], "Notes");
        assert_eq!(strings["FileVersion"], "1.2.3-beta.1");
        assert_eq!(strings["CompanyName"], "Ada Lovelace");
        assert_eq!(strings["InternalName"], "notes");
        assert!(!strings.contains_key("LegalCopyright"), "leere Werte fehlen ganz");
        let var = &info.children[1];
        assert_eq!((var.key.as_str(), var.children[0].key.as_str()), ("VarFileInfo", "Translation"));
        assert_eq!(var.children[0].value, [0x09, 0x04, 0xB0, 0x04]);
    }

    #[test]
    fn helpers() {
        assert_eq!(numeric_version("10.20.30"), [10, 20, 30, 0]);
        assert_eq!(numeric_version("7"), [7, 0, 0, 0]);
        assert_eq!(numeric_version("1.2.3+build.9"), [1, 2, 3, 0]);
        assert_eq!(title_case("notes"), "Notes");
        assert_eq!(first_author("Firma GmbH"), Some("Firma GmbH".into()));
        assert_eq!(first_author(""), None);
    }

    /// Außerhalb eines Windows-Builds (hier: Testlauf ohne CARGO_CFG_TARGET_OS) passiert nichts.
    #[test]
    fn other_targets_do_nothing() {
        if env::var_os("CARGO_CFG_TARGET_OS").is_none() {
            assert_eq!(windows_resources().try_compile(), Ok(None));
        }
    }

    /// `rust-lld` aus der Rust-Installation (gibt es auf allen Tier-1-Hosts), sonst `None`.
    fn rust_lld() -> Option<PathBuf> {
        let rustc = env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
        let run = |arg: &str| {
            std::process::Command::new(&rustc)
                .arg(arg)
                .output()
                .ok()
                .filter(|o| o.status.success())
                .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        };
        let sysroot = run("--print=sysroot")?;
        let host = run("-vV")?.lines().find_map(|l| l.strip_prefix("host: ").map(str::to_string))?;
        let exe = if cfg!(windows) { "rust-lld.exe" } else { "rust-lld" };
        let p = Path::new(sysroot.trim()).join("lib/rustlib").join(host).join("bin").join(exe);
        p.is_file().then_some(p)
    }

    /// Gegenprobe mit dem echten Linker: `lld-link` (wie `link.exe` unter Windows) baut aus der
    /// `.res` eine Ressourcen-DLL; deren `.rsrc`-Verzeichnis enthält genau unsere Einträge.
    #[test]
    fn lld_link_accepts_the_res() {
        let Some(lld) = rust_lld() else {
            eprintln!("rust-lld nicht gefunden – Test übersprungen");
            return;
        };
        let dir = env::temp_dir().join(format!("velt-build-lld-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let res = resources(Some(ico()));
        fs::write(dir.join("app.res"), res.to_res().unwrap()).unwrap();
        let out = std::process::Command::new(&lld)
            .args(["-flavor", "link", "/dll", "/noentry", "/machine:x64", "/nodefaultlib"])
            .arg(format!("/out:{}", dir.join("app.dll").display()))
            .arg(dir.join("app.res"))
            .output()
            .unwrap();
        assert!(out.status.success(), "lld-link: {}", String::from_utf8_lossy(&out.stderr));
        let dll = fs::read(dir.join("app.dll")).unwrap();
        let _ = fs::remove_dir_all(&dir);

        // PE: e_lfanew → COFF-Kopf → Abschnitte → .rsrc
        let pe = le32(&dll, 0x3C).unwrap() as usize;
        assert_eq!(&dll[pe..pe + 4], b"PE\0\0");
        let sections = le16(&dll, pe + 6).unwrap() as usize;
        let table = pe + 24 + le16(&dll, pe + 20).unwrap() as usize;
        let rsrc = (0..sections).map(|i| table + 40 * i).find(|&s| dll[s..s + 8].starts_with(b".rsrc")).unwrap();
        let (va, raw) = (le32(&dll, rsrc + 12).unwrap() as usize, le32(&dll, rsrc + 20).unwrap() as usize);
        // Verzeichnis: Einträge (ID, Ziel) – hohes Bit im Ziel = Unterverzeichnis.
        let dir_entries = |off: usize| -> Vec<(u32, u32)> {
            let at = raw + off;
            let n = (le16(&dll, at + 12).unwrap() + le16(&dll, at + 14).unwrap()) as usize;
            (0..n).map(|i| (le32(&dll, at + 16 + 8 * i).unwrap(), le32(&dll, at + 20 + 8 * i).unwrap())).collect()
        };
        let mut found = Vec::new();
        for (typ, t_off) in dir_entries(0) {
            for (name, n_off) in dir_entries((t_off & 0x7FFF_FFFF) as usize) {
                for (lang, d_off) in dir_entries((n_off & 0x7FFF_FFFF) as usize) {
                    let entry = raw + d_off as usize;
                    let (rva, size) = (le32(&dll, entry).unwrap() as usize, le32(&dll, entry + 4).unwrap() as usize);
                    let data = dll[rva - va + raw..rva - va + raw + size].to_vec();
                    found.push((typ as u16, name as u16, lang as u16, data));
                }
            }
        }
        let ids: Vec<(u16, u16, u16)> = found.iter().map(|f| (f.0, f.1, f.2)).collect();
        assert_eq!(
            ids,
            [
                (RT_ICON, 1, LANG_EN_US),
                (RT_ICON, 2, LANG_EN_US),
                (RT_GROUP_ICON, 1, LANG_EN_US),
                (RT_VERSION, 1, LANG_EN_US)
            ]
        );
        assert_eq!(found[1].3, b"\x89PNG-256");
        assert_eq!(found[3].3, res.version_info());
    }
}
