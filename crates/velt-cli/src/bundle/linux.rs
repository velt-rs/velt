//! Linux: `.tar.gz` (Programm, `.desktop`-Eintrag, hicolor-Icons, `install.sh`/`uninstall.sh` für
//! `~/.local`), `.deb` in reinem Rust (ar + tar.gz, Abhängigkeiten aus dem ELF des Programms) und –
//! wenn `appimagetool` im PATH ist – ein AppImage.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::archive::{self, Entry, Kind};
use super::{Ctx, Meta, find_in_path, icon, write};

/// Debian-Architektur zur Rust-Architektur.
pub fn deb_arch(arch: &str) -> &str {
    match arch {
        "x86_64" => "amd64",
        "aarch64" => "arm64",
        "x86" | "i686" => "i386",
        "arm" => "armhf",
        "powerpc64" => "ppc64el",
        "loongarch64" => "loong64",
        other => other,
    }
}

/// Paketname nach Debian-Regeln: `a-z 0-9 + - .`, mindestens zwei Zeichen, Buchstabe/Ziffer vorn.
pub fn deb_package(bin: &str) -> String {
    let s: String = bin
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c == '_' { '-' } else { c })
        .filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '+' | '-' | '.'))
        .collect();
    let s = s.trim_start_matches(['+', '-', '.']).to_string();
    match s.len() {
        0 => "velt-app".into(),
        1 => format!("{s}-app"),
        _ => s,
    }
}

/// Debian-Version: Vorabversionen mit `~`, damit `1.0.0~beta.1` vor `1.0.0` einsortiert wird.
pub fn deb_version(v: &str) -> String {
    v.replace('-', "~")
}

pub fn tarball_name(meta: &Meta) -> String {
    format!("{}-{}-linux-{}.tar.gz", meta.file_name(), meta.version, meta.arch)
}

pub fn deb_name(meta: &Meta) -> String {
    format!("{}_{}_{}.deb", deb_package(&meta.bin), deb_version(&meta.version), deb_arch(&meta.arch))
}

pub fn appimage_name(meta: &Meta) -> String {
    format!("{}-{}-{}.AppImage", meta.file_name(), meta.version, meta.arch)
}

// ====================================================================== .desktop

/// Ein Argument im `Exec`-Feld quoten (Desktop-Entry-Spezifikation, wie `velt-shell`) – die
/// Rust-Fassung der Shell-Funktion `exec_quote` in install.sh; die Tests vergleichen beide.
#[cfg(test)]
fn exec_quote(arg: &str) -> String {
    let plain = arg.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '.' | '_' | '-' | '+' | ','));
    if plain {
        return arg.to_string();
    }
    let mut out = String::from("\"");
    for c in arg.chars() {
        match c {
            '"' | '`' | '$' => {
                out.push_str("\\\\");
                out.push(c);
            }
            '\\' => out.push_str("\\\\\\\\"),
            '%' => out.push_str("%%"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Zeichenketten-Wert einer `.desktop`-Datei (Escapes `\\ \n \t \r`).
fn desktop_value(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\n', "\\n").replace('\t', "\\t").replace('\r', "\\r")
}

/// `.desktop`-Eintrag. `exec` ist das (schon gequotete) Programm; mit URL-Schema kommt `%u` dazu.
pub fn desktop_entry(meta: &Meta, exec: &str) -> String {
    let mut s = String::from("[Desktop Entry]\nType=Application\nVersion=1.5\n");
    s += &format!("Name={}\n", desktop_value(&meta.name));
    if !meta.description.is_empty() {
        s += &format!("Comment={}\n", desktop_value(&meta.description));
    }
    let arg = if meta.url_scheme.is_some() { " %u" } else { "" };
    s += &format!("Exec={exec}{arg}\n");
    s += &format!("Icon={}\n", meta.id);
    s += "Terminal=false\nCategories=Utility;\nStartupNotify=true\n";
    // X11: winit setzt WM_CLASS auf den Programmnamen – so findet die Taskleiste den Eintrag.
    s += &format!("StartupWMClass={}\n", meta.bin);
    if let Some(scheme) = &meta.url_scheme {
        s += &format!("MimeType=x-scheme-handler/{scheme};\n");
    }
    s
}

/// hicolor-Icons aus einem Bild: (Kantenlänge, PNG).
pub fn hicolor_pngs(img: &icon::Image) -> Result<Vec<(u32, Vec<u8>)>, String> {
    icon::HICOLOR_SIZES.iter().map(|&s| Ok((s, img.resized(s).png()?))).collect()
}

/// `<share>/icons/hicolor/<n>x<n>/apps/<id>.png` je Größe.
fn hicolor_entries(share: &str, meta: &Meta, pngs: &[(u32, Vec<u8>)]) -> Vec<Entry> {
    pngs.iter()
        .map(|(s, png)| Entry::file(format!("{share}/icons/hicolor/{s}x{s}/apps/{}.png", meta.id), 0o644, png.clone()))
        .collect()
}

fn sh_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

// ====================================================================== tar.gz

/// Inhalt des Archivs, alles unter `<Name>-<version>/`.
pub fn tarball_entries(meta: &Meta, exe: &[u8], pngs: &[(u32, Vec<u8>)]) -> Vec<Entry> {
    let root = tarball_root(meta);
    let mut v = vec![
        Entry::file(format!("{root}/{}", meta.bin), 0o755, exe.to_vec()),
        Entry::file(format!("{root}/install.sh"), 0o755, install_sh(meta).into_bytes()),
        Entry::file(format!("{root}/uninstall.sh"), 0o755, uninstall_sh(meta).into_bytes()),
        Entry::file(
            format!("{root}/share/applications/{}.desktop", meta.id),
            0o644,
            desktop_entry(meta, &meta.bin).into_bytes(),
        ),
    ];
    v.extend(hicolor_entries(&format!("{root}/share"), meta, pngs));
    for (name, data) in &meta.docs {
        v.push(Entry::file(format!("{root}/{name}"), 0o644, data.clone()));
    }
    archive::with_parent_dirs(v)
}

fn tarball_root(meta: &Meta) -> String {
    format!("{}-{}", meta.file_name(), meta.version)
}

/// Kopf beider Skripte: Werte der App und die Ordner (Benutzer: ~/.local, sonst PREFIX).
fn script_head(meta: &Meta) -> String {
    format!(
        "set -eu\nID={}\nBIN={}\nNAME={}\nSCHEME={}\nHERE=$(CDPATH= cd -- \"$(dirname -- \"$0\")\" && pwd)\n",
        sh_quote(&meta.id),
        sh_quote(&meta.bin),
        sh_quote(&meta.name),
        sh_quote(meta.url_scheme.as_deref().unwrap_or(""))
    )
}

const SCRIPT_DIRS: &str = r#"PREFIX=${PREFIX:-$HOME/.local}
if [ "$PREFIX" = "$HOME/.local" ]; then DATA=${XDG_DATA_HOME:-$HOME/.local/share}; else DATA=$PREFIX/share; fi
LIB=$PREFIX/lib/$ID
"#;

fn install_sh(meta: &Meta) -> String {
    let mut s = format!(
        "#!/bin/sh\n# {} {} installieren – für diesen Benutzer, ohne root:\n\
         #   Programm   ~/.local/lib/<id>/ (Verknüpfung in ~/.local/bin)\n\
         #   Startmenü  ~/.local/share/applications/<id>.desktop, Icons in ~/.local/share/icons\n\
         # Systemweit: sudo PREFIX=/usr/local ./install.sh – entfernen mit uninstall.sh\n",
        meta.name.replace('\n', " "),
        meta.version
    );
    s += &script_head(meta);
    s += SCRIPT_DIRS;
    s += r#"
# Programmpfad fürs Exec-Feld quoten (Desktop-Entry-Spezifikation).
exec_quote() {
    case $1 in
        *[!A-Za-z0-9/._+,-]*) printf '"%s"' "$(printf '%s' "$1" | sed -e 's/\\/\\\\\\\\/g' -e 's/["`$]/\\\\&/g' -e 's/%/%%/g')" ;;
        *) printf '%s' "$1" ;;
    esac
}

mkdir -p "$LIB" "$PREFIX/bin" "$DATA/applications" "$DATA/icons"
# Über eine neue Datei + mv: ersetzt auch ein gerade laufendes Programm.
cp "$HERE/$BIN" "$LIB/$BIN.new" && chmod 0755 "$LIB/$BIN.new" && mv -f "$LIB/$BIN.new" "$LIB/$BIN"
cp "$HERE/uninstall.sh" "$LIB/uninstall.sh" && chmod 0755 "$LIB/uninstall.sh"
"#;
    if !meta.docs.is_empty() {
        let docs: Vec<String> = meta.docs.iter().map(|(n, _)| sh_quote(n)).collect();
        s += &format!("for doc in {}; do cp \"$HERE/$doc\" \"$LIB/\"; done\n", docs.join(" "));
    }
    s += r#"ln -sf "$LIB/$BIN" "$PREFIX/bin/$BIN"
cp -R "$HERE/share/icons/." "$DATA/icons/"
URL_ARG=''
if [ -n "$SCHEME" ]; then URL_ARG=' %u'; fi
{ grep -v '^Exec=' "$HERE/share/applications/$ID.desktop"; printf 'Exec=%s%s\n' "$(exec_quote "$LIB/$BIN")" "$URL_ARG"; } >"$DATA/applications/$ID.desktop.new"
mv -f "$DATA/applications/$ID.desktop.new" "$DATA/applications/$ID.desktop"
touch "$DATA/icons/hicolor" 2>/dev/null || true
if command -v update-desktop-database >/dev/null 2>&1; then update-desktop-database -q "$DATA/applications" || true; fi
if [ -n "$SCHEME" ] && command -v xdg-mime >/dev/null 2>&1; then xdg-mime default "$ID.desktop" "x-scheme-handler/$SCHEME" || true; fi
echo "✓ $NAME installiert: $LIB/$BIN"
case ":$PATH:" in
    *":$PREFIX/bin:"*) ;;
    *) echo "  $PREFIX/bin ist nicht im PATH – Start über das Startmenü oder mit vollem Pfad" ;;
esac
echo "  Entfernen: $LIB/uninstall.sh"
"#;
    s
}

fn uninstall_sh(meta: &Meta) -> String {
    let mut s = format!(
        "#!/bin/sh\n# {} entfernen – Gegenstück zu install.sh (mit demselben PREFIX, falls dort gesetzt).\n",
        meta.name.replace('\n', " ")
    );
    s += &script_head(meta);
    s += r#"# Aus <prefix>/lib/<id>/ gestartet (die installierte Kopie): dieses Präfix nehmen.
if [ -z "${PREFIX:-}" ] && [ "$(basename "$HERE")" = "$ID" ] && [ "$(basename "$(dirname "$HERE")")" = lib ]; then
    PREFIX=$(dirname "$(dirname "$HERE")")
fi
"#;
    s += SCRIPT_DIRS;
    s += r#"if [ -L "$PREFIX/bin/$BIN" ] && [ "$(readlink "$PREFIX/bin/$BIN")" = "$LIB/$BIN" ]; then rm -f "$PREFIX/bin/$BIN"; fi
rm -f "$DATA/applications/$ID.desktop"
for f in "$DATA"/icons/hicolor/*/apps/"$ID".png; do rm -f "$f"; done
# URL-Schemata, die die App selbst angemeldet hat (os::register_url_scheme)
for f in "${XDG_DATA_HOME:-$HOME/.local/share}/applications/$ID"-url-*.desktop; do rm -f "$f"; done
rm -rf "$LIB"
touch "$DATA/icons/hicolor" 2>/dev/null || true
if command -v update-desktop-database >/dev/null 2>&1; then update-desktop-database -q "$DATA/applications" || true; fi
echo "✓ $NAME entfernt"
"#;
    s
}

// ====================================================================== ELF

/// Was das Programm vom System braucht: `DT_NEEDED`-Bibliotheken und die höchste glibc-Version.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct ElfInfo {
    pub needed: Vec<String>,
    pub glibc: Option<(u32, u32)>,
}

/// Liest ein ELF64 (little endian) über die Section-Header: `.dynamic` und `.gnu.version_r`.
pub fn elf_info(b: &[u8]) -> Option<ElfInfo> {
    if b.len() < 64 || &b[..4] != b"\x7fELF" || b[4] != 2 || b[5] != 1 {
        return None;
    }
    let u16_at = |o: usize| b.get(o..o.checked_add(2)?).map(|s| u16::from_le_bytes([s[0], s[1]]));
    let u32_at = |o: usize| b.get(o..o.checked_add(4)?).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]));
    let u64_at = |o: usize| {
        b.get(o..o.checked_add(8)?).map(|s| u64::from_le_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]]))
    };
    let shoff = usize::try_from(u64_at(0x28)?).ok()?;
    let (shentsize, shnum) = (usize::from(u16_at(0x3a)?), usize::from(u16_at(0x3c)?));
    if shentsize < 64 {
        return None;
    }
    struct Sec {
        typ: u32,
        off: usize,
        size: usize,
        link: usize,
        info: u32,
    }
    let secs: Vec<Sec> = (0..shnum)
        .filter_map(|i| {
            let o = shoff.checked_add(i.checked_mul(shentsize)?)?;
            Some(Sec {
                typ: u32_at(o.saturating_add(4))?,
                off: usize::try_from(u64_at(o.saturating_add(24))?).ok()?,
                size: usize::try_from(u64_at(o.saturating_add(32))?).ok()?,
                link: u32_at(o.saturating_add(40))? as usize,
                info: u32_at(o.saturating_add(44))?,
            })
        })
        .collect();
    let cstr = |strtab: &Sec, at: usize| -> Option<String> {
        let end = strtab.off.checked_add(strtab.size)?.min(b.len());
        let s = b.get(strtab.off.checked_add(at)?..end)?;
        let n = s.iter().position(|&c| c == 0)?;
        String::from_utf8(s[..n].to_vec()).ok()
    };
    let mut info = ElfInfo::default();
    for sec in secs.iter().filter(|s| s.typ == 6) {
        // SHT_DYNAMIC: (d_tag, d_val) je 16 Byte; DT_NEEDED = 1, DT_NULL = 0 beendet.
        let Some(strtab) = secs.get(sec.link) else { continue };
        for i in 0..sec.size / 16 {
            let at = sec.off.saturating_add(i * 16);
            let (Some(tag), Some(val)) = (u64_at(at), u64_at(at.saturating_add(8))) else { break };
            match tag {
                0 => break,
                1 => info.needed.extend(cstr(strtab, val as usize)),
                _ => {}
            }
        }
    }
    for sec in secs.iter().filter(|s| s.typ == 0x6fff_fffe) {
        // SHT_GNU_verneed: Verneed { version, cnt, file, aux, next } → Vernaux { hash, flags, other, name, next }
        let Some(strtab) = secs.get(sec.link) else { continue };
        let mut at = sec.off;
        for _ in 0..sec.info.min(1024) {
            let (Some(cnt), Some(aux), Some(next)) =
                (u16_at(at.saturating_add(2)), u32_at(at.saturating_add(8)), u32_at(at.saturating_add(12)))
            else {
                break;
            };
            let mut a = at.saturating_add(aux as usize);
            for _ in 0..cnt {
                let (Some(name), Some(anext)) = (u32_at(a.saturating_add(8)), u32_at(a.saturating_add(12))) else {
                    break;
                };
                if let Some(v) = cstr(strtab, name as usize).as_deref().and_then(glibc_version) {
                    info.glibc = info.glibc.max(Some(v));
                }
                if anext == 0 {
                    break;
                }
                a = a.saturating_add(anext as usize);
            }
            if next == 0 {
                break;
            }
            at = at.saturating_add(next as usize);
        }
    }
    Some(info)
}

/// `GLIBC_2.34` → `(2, 34)`; `GLIBC_PRIVATE` → `None`.
fn glibc_version(s: &str) -> Option<(u32, u32)> {
    let mut it = s.strip_prefix("GLIBC_")?.split('.');
    let major = it.next()?.parse().ok()?;
    let minor = match it.next() {
        Some(m) => m.parse().ok()?,
        None => 0,
    };
    Some((major, minor))
}

/// Debian-Pakete der üblichen Bibliotheken (Ubuntu 22.04+/Debian 12+; die t64-Pakete stellen
/// auf 64-Bit-Systemen die alten Namen bereit).
const SONAME_PACKAGES: &[(&str, &str)] = &[
    ("libc.so.6", "libc6"),
    ("libm.so.6", "libc6"),
    ("libpthread.so.0", "libc6"),
    ("libdl.so.2", "libc6"),
    ("librt.so.1", "libc6"),
    ("libutil.so.1", "libc6"),
    ("ld-linux-x86-64.so.2", "libc6"),
    ("ld-linux-aarch64.so.1", "libc6"),
    ("libgcc_s.so.1", "libgcc-s1"),
    ("libstdc++.so.6", "libstdc++6"),
    ("libz.so.1", "zlib1g"),
    ("libdbus-1.so.3", "libdbus-1-3"),
    ("libfontconfig.so.1", "libfontconfig1"),
    ("libfreetype.so.6", "libfreetype6"),
    ("libxkbcommon.so.0", "libxkbcommon0"),
    ("libxkbcommon-x11.so.0", "libxkbcommon-x11-0"),
    ("libwayland-client.so.0", "libwayland-client0"),
    ("libX11.so.6", "libx11-6"),
    ("libX11-xcb.so.1", "libx11-xcb1"),
    ("libxcb.so.1", "libxcb1"),
    ("libvulkan.so.1", "libvulkan1"),
    ("libEGL.so.1", "libegl1"),
    ("libGL.so.1", "libgl1"),
    ("libasound.so.2", "libasound2"),
    ("libssl.so.3", "libssl3"),
    ("libcrypto.so.3", "libssl3"),
    ("libudev.so.1", "libudev1"),
];

/// Was Velt-Apps zur Laufzeit per dlopen laden (steht daher nicht im ELF): Tastatur und GPU.
const RUNTIME_DEPENDS: &[&str] = &["libxkbcommon0", "libvulkan1 | libegl1"];
/// X11/Wayland und ein Vulkan-Treiber – ohne geht es (Software-Rendering, nur eins der beiden).
const RECOMMENDS: &str = "libwayland-client0, libx11-6, libx11-xcb1, libxcursor1, libxrandr2, libxi6, \
                          libxkbcommon-x11-0, mesa-vulkan-drivers | vulkan-icd";

/// `Depends:` aus dem ELF plus Laufzeit-Bibliotheken; dazu Bibliotheken ohne bekanntes Paket.
pub fn deb_depends(info: Option<&ElfInfo>) -> (Vec<String>, Vec<String>) {
    let libc = match info.and_then(|i| i.glibc) {
        Some((ma, mi)) => format!("libc6 (>= {ma}.{mi})"),
        None => "libc6".to_string(),
    };
    let mut deps = vec![libc];
    let mut unknown = Vec::new();
    for lib in info.map(|i| i.needed.as_slice()).unwrap_or_default() {
        match SONAME_PACKAGES.iter().find(|(so, _)| *so == lib.as_str()) {
            Some((_, "libc6")) => {}
            Some((_, pkg)) => {
                if !deps.iter().any(|d| d.as_str() == *pkg) {
                    deps.push(pkg.to_string());
                }
            }
            None => unknown.push(lib.clone()),
        }
    }
    for d in RUNTIME_DEPENDS {
        if !deps.iter().any(|x| x.as_str() == *d) {
            deps.push(d.to_string());
        }
    }
    (deps, unknown)
}

// ====================================================================== .deb

/// Dateien des Pakets (Pfade mit `./`, wie dpkg-deb sie schreibt).
pub fn deb_data_entries(meta: &Meta, exe: &[u8], pngs: &[(u32, Vec<u8>)]) -> Vec<Entry> {
    let pkg = deb_package(&meta.bin);
    let mut v = vec![
        Entry::file(format!("./usr/bin/{}", meta.bin), 0o755, exe.to_vec()),
        Entry::file(
            format!("./usr/share/applications/{}.desktop", meta.id),
            0o644,
            desktop_entry(meta, &meta.bin).into_bytes(),
        ),
    ];
    v.extend(hicolor_entries("./usr/share", meta, pngs));
    v.push(Entry::file(format!("./usr/share/doc/{pkg}/copyright"), 0o644, copyright(meta).into_bytes()));
    for (name, data) in meta.docs.iter().filter(|(n, _)| n.to_ascii_uppercase().starts_with("README")) {
        v.push(Entry::file(format!("./usr/share/doc/{pkg}/{name}"), 0o644, data.clone()));
    }
    archive::with_parent_dirs(v)
}

/// `copyright` (Pflicht in jedem Paket): Kopf plus Lizenztext des Projekts.
fn copyright(meta: &Meta) -> String {
    let mut s = format!("{} {}\n", meta.name, meta.version);
    if !meta.authors.is_empty() {
        s += &format!("Copyright: {}\n", meta.authors.join(", "));
    }
    if let Some(l) = &meta.license {
        s += &format!("License: {l}\n");
    }
    if let Some(h) = &meta.homepage {
        s += &format!("Homepage: {h}\n");
    }
    for (name, data) in meta.docs.iter().filter(|(n, _)| !n.to_ascii_uppercase().starts_with("README")) {
        s += &format!("\n----- {name} -----\n\n{}\n", String::from_utf8_lossy(data).trim_end());
    }
    s
}

/// Maintainer: erster Autor mit Mailadresse, sonst ein Platzhalter.
fn maintainer(meta: &Meta) -> String {
    match meta.authors.first() {
        Some(a) if a.contains('<') && a.ends_with('>') => a.clone(),
        Some(a) => format!("{} <noreply@example.com>", a.trim()),
        None => format!("{} <noreply@example.com>", meta.name),
    }
}

/// `control`-Datei. `installed_kib` = Summe der Dateigrößen in KiB.
pub fn deb_control(meta: &Meta, installed_kib: u64, depends: &[String]) -> String {
    let one_line = |s: &str| s.replace(['\r', '\n'], " ");
    let summary =
        if meta.description.is_empty() { format!("{} (Velt app)", meta.name) } else { one_line(&meta.description) };
    let mut s = format!(
        "Package: {}\nVersion: {}\nArchitecture: {}\nMaintainer: {}\nInstalled-Size: {installed_kib}\n",
        deb_package(&meta.bin),
        deb_version(&meta.version),
        deb_arch(&meta.arch),
        one_line(&maintainer(meta)),
    );
    s += &format!("Depends: {}\nRecommends: {RECOMMENDS}\nSection: utils\nPriority: optional\n", depends.join(", "));
    if let Some(h) = &meta.homepage {
        s += &format!("Homepage: {}\n", one_line(h));
    }
    s += &format!("Description: {summary}\n {} – desktop app built with Velt.\n", one_line(&meta.name));
    s
}

pub fn installed_kib(entries: &[Entry]) -> u64 {
    entries.iter().map(|e| if let Kind::File(d) = &e.kind { (d.len() as u64).div_ceil(1024) } else { 1 }).sum()
}

/// Das `.deb`: ar mit `debian-binary`, `control.tar.gz` (control, md5sums) und `data.tar.gz`.
pub fn deb_bytes(control: &str, data: &[Entry], mtime: u64) -> Result<Vec<u8>, String> {
    let md5sums: String = data
        .iter()
        .filter_map(|e| match &e.kind {
            Kind::File(d) => Some(format!("{}  {}\n", archive::md5_hex(d), e.path.trim_start_matches("./"))),
            _ => None,
        })
        .collect();
    let control_tar = archive::tar_gz(
        &archive::with_parent_dirs(vec![
            Entry::file("./control", 0o644, control.as_bytes().to_vec()),
            Entry::file("./md5sums", 0o644, md5sums.into_bytes()),
        ]),
        mtime,
    )?;
    let data_tar = archive::tar_gz(data, mtime)?;
    archive::ar(&[("debian-binary", b"2.0\n"), ("control.tar.gz", &control_tar), ("data.tar.gz", &data_tar)], mtime)
}

// ====================================================================== AppImage

/// AppDir für `appimagetool`: `AppRun` → Programm, `.desktop` und Icon oben, `.DirIcon`.
pub fn appdir_entries(meta: &Meta, exe: &[u8], pngs: &[(u32, Vec<u8>)]) -> Vec<Entry> {
    let desktop = desktop_entry(meta, &meta.bin).into_bytes();
    let top_icon = pngs.iter().find(|(s, _)| *s == 256).or(pngs.last()).map(|(_, p)| p.clone()).unwrap_or_default();
    let mut v = vec![
        Entry::file(format!("usr/bin/{}", meta.bin), 0o755, exe.to_vec()),
        Entry::file(format!("usr/share/applications/{}.desktop", meta.id), 0o644, desktop.clone()),
        Entry::file(format!("{}.desktop", meta.id), 0o644, desktop),
        Entry::file(format!("{}.png", meta.id), 0o644, top_icon),
        Entry::symlink(".DirIcon", format!("{}.png", meta.id)),
        Entry::symlink("AppRun", format!("usr/bin/{}", meta.bin)),
    ];
    v.extend(hicolor_entries("usr/share", meta, pngs));
    archive::with_parent_dirs(v)
}

/// Einträge als Dateien unter `base` anlegen (Rechte und Symlinks wie im Archiv).
fn write_tree(base: &Path, entries: &[Entry]) -> Result<(), String> {
    for e in entries {
        let p = base.join(&e.path);
        match &e.kind {
            Kind::Dir => fs::create_dir_all(&p).map_err(|err| format!("{}: {err}", p.display()))?,
            Kind::File(data) => {
                write(&p, data)?;
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    fs::set_permissions(&p, fs::Permissions::from_mode(e.mode))
                        .map_err(|err| format!("{}: {err}", p.display()))?;
                }
            }
            Kind::Symlink(target) => {
                #[cfg(unix)]
                std::os::unix::fs::symlink(target, &p).map_err(|err| format!("{}: {err}", p.display()))?;
                #[cfg(not(unix))]
                return Err(format!("Symlink {} → {target} geht nur unter Unix", p.display()));
            }
        }
    }
    Ok(())
}

fn fresh_dir(p: &Path) -> Result<(), String> {
    if p.exists() {
        fs::remove_dir_all(p).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    fs::create_dir_all(p).map_err(|e| format!("{}: {e}", p.display()))
}

// ====================================================================== Ablauf

pub fn bundle(ctx: &Ctx) -> Result<Vec<PathBuf>, String> {
    let meta = ctx.meta;
    let exe = fs::read(ctx.exe).map_err(|e| format!("{}: {e}", ctx.exe.display()))?;
    let pngs = hicolor_pngs(&ctx.icon.image)?;
    let linux_dir = ctx.dist.join("linux");

    println!("2/3 tar.gz und .deb …");
    let tar_entries = tarball_entries(meta, &exe, &pngs);
    let tgz = ctx.dist.join(tarball_name(meta));
    write(&tgz, archive::tar_gz(&tar_entries, ctx.mtime)?)?;

    let elf = elf_info(&exe);
    let (depends, unknown) = deb_depends(elf.as_ref());
    if !unknown.is_empty() {
        eprintln!(
            "  Hinweis: kein Debian-Paket bekannt für {} – fehlt in Depends, bei Bedarf selbst nachtragen",
            unknown.join(", ")
        );
    }
    if !meta.authors.iter().any(|a| a.contains('<')) {
        eprintln!(
            "  Hinweis: kein `authors = [\"Name <mail>\"]` in Cargo.toml – Maintainer im .deb ist ein Platzhalter"
        );
    }
    let data = deb_data_entries(meta, &exe, &pngs);
    let control = deb_control(meta, installed_kib(&data), &depends);
    let deb = ctx.dist.join(deb_name(meta));
    write(&deb, deb_bytes(&control, &data, ctx.mtime)?)?;
    let mut outputs = vec![tgz, deb];

    println!("3/3 AppImage …");
    match find_in_path(&["appimagetool", "appimagetool-x86_64.AppImage", "appimagetool-aarch64.AppImage"]) {
        Some(tool) => {
            let appdir = linux_dir.join(format!("{}.AppDir", meta.file_name()));
            fresh_dir(&appdir)?;
            write_tree(&appdir, &appdir_entries(meta, &exe, &pngs))?;
            let out = ctx.dist.join(appimage_name(meta));
            let _ = fs::remove_file(&out);
            // Ohne FUSE (Container, CI) entpackt sich appimagetool selbst.
            let ok = Command::new(&tool)
                .arg(&appdir)
                .arg(&out)
                .env("ARCH", &meta.arch)
                .env("APPIMAGE_EXTRACT_AND_RUN", "1")
                .status()
                .map(|s| s.success())
                .unwrap_or(false);
            if ok && out.is_file() {
                outputs.push(out);
            } else {
                eprintln!("  ⚠ appimagetool ist gescheitert – AppDir zum Nachsehen: {}", appdir.display());
            }
        }
        None => {
            eprintln!("  Hinweis: kein AppImage – appimagetool fehlt im PATH");
            eprintln!(
                "    (https://github.com/AppImage/appimagetool/releases, ausführbar machen, erneut `velt bundle`)"
            );
        }
    }

    if ctx.install {
        // Genau das, was Nutzer mit dem Archiv tun: entpacken und install.sh ausführen.
        let unpacked = linux_dir.join(tarball_root(meta));
        fresh_dir(&unpacked)?;
        write_tree(&linux_dir, &tar_entries)?;
        println!("+ Installiere {} für diesen Benutzer (install.sh) …", meta.name);
        let ok = Command::new("sh").arg(unpacked.join("install.sh")).status().map(|s| s.success()).unwrap_or(false);
        if !ok {
            return Err(format!("install.sh fehlgeschlagen ({})", unpacked.display()));
        }
    }
    Ok(outputs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bundle::archive::tests::untar;
    use std::io::Read;

    fn meta() -> Meta {
        Meta {
            name: "Notes".into(),
            bin: "notes_app".into(),
            version: "1.2.0-beta.1".into(),
            id: "com.example.notes".into(),
            description: "Notizen\nmit Zeilenumbruch".into(),
            authors: vec!["Ada Lovelace <ada@example.com>".into()],
            license: Some("MIT".into()),
            homepage: Some("https://example.com/notes".into()),
            url_scheme: Some("notes".into()),
            update: None,
            auto_update: false,
            docs: vec![("LICENSE".into(), b"MIT License".to_vec()), ("README.md".into(), b"# Notes".to_vec())],
            arch: "x86_64".into(),
        }
    }

    fn pngs() -> Vec<(u32, Vec<u8>)> {
        vec![(16, b"p16".to_vec()), (256, b"p256".to_vec())]
    }

    #[test]
    fn names() {
        let m = meta();
        assert_eq!(tarball_name(&m), "Notes-1.2.0-beta.1-linux-x86_64.tar.gz");
        assert_eq!(deb_name(&m), "notes-app_1.2.0~beta.1_amd64.deb");
        assert_eq!(appimage_name(&m), "Notes-1.2.0-beta.1-x86_64.AppImage");
        assert_eq!(deb_package("X"), "x-app");
        assert_eq!(deb_package("_Tool+2"), "tool+2");
        assert_eq!(deb_arch("aarch64"), "arm64");
    }

    #[test]
    fn desktop_entry_and_exec_quoting() {
        let d = desktop_entry(&meta(), "notes_app");
        assert!(d.starts_with("[Desktop Entry]\nType=Application\n"));
        for line in [
            "Name=Notes\n",
            "Comment=Notizen\\nmit Zeilenumbruch\n",
            "Exec=notes_app %u\n",
            "Icon=com.example.notes\n",
            "StartupWMClass=notes_app\n",
            "MimeType=x-scheme-handler/notes;\n",
        ] {
            assert!(d.contains(line), "fehlt {line:?} in\n{d}");
        }
        let plain = desktop_entry(&Meta { url_scheme: None, ..meta() }, "notes_app");
        assert!(plain.contains("Exec=notes_app\n") && !plain.contains("MimeType"));
        assert_eq!(exec_quote("/home/ada/.local/lib/x/notes"), "/home/ada/.local/lib/x/notes");
        assert_eq!(exec_quote("/home/a b/$x\"%"), "\"/home/a b/\\\\$x\\\\\"%%\"");
        assert_eq!(exec_quote("C:\\x"), "\"C:\\\\\\\\x\"");
    }

    #[test]
    fn tarball_layout() {
        let entries = tarball_entries(&meta(), b"\x7fELF", &pngs());
        let back = untar(&archive::tar(&entries, 1_700_000_000).unwrap());
        let files: Vec<(&str, u32)> = back.iter().filter(|e| e.1 == b'0').map(|e| (e.0.as_str(), e.2)).collect();
        assert_eq!(
            files,
            [
                ("Notes-1.2.0-beta.1/notes_app", 0o755),
                ("Notes-1.2.0-beta.1/install.sh", 0o755),
                ("Notes-1.2.0-beta.1/uninstall.sh", 0o755),
                ("Notes-1.2.0-beta.1/share/applications/com.example.notes.desktop", 0o644),
                ("Notes-1.2.0-beta.1/share/icons/hicolor/16x16/apps/com.example.notes.png", 0o644),
                ("Notes-1.2.0-beta.1/share/icons/hicolor/256x256/apps/com.example.notes.png", 0o644),
                ("Notes-1.2.0-beta.1/LICENSE", 0o644),
                ("Notes-1.2.0-beta.1/README.md", 0o644),
            ]
        );
        assert_eq!(back[0].0, "Notes-1.2.0-beta.1/", "Wurzelordner zuerst");
    }

    #[test]
    fn scripts_quote_values() {
        let m = Meta { name: "Ada's Notes".into(), ..meta() };
        let i = install_sh(&m);
        assert!(i.starts_with("#!/bin/sh\n"));
        assert!(i.contains("NAME='Ada'\\''s Notes'\n"));
        assert!(i.contains("ID='com.example.notes'\nBIN='notes_app'\n"));
        assert!(i.contains("for doc in 'LICENSE' 'README.md'; do"));
        let u = uninstall_sh(&m);
        assert!(u.contains("rm -rf \"$LIB\"") && u.contains("LIB=$PREFIX/lib/$ID"));
        let no_docs = install_sh(&Meta { docs: vec![], ..meta() });
        assert!(!no_docs.contains("for doc in"), "leere for-Liste vermeiden");
    }

    /// Echte Shell: install.sh in ein Test-HOME, Exec-Zeile prüfen, uninstall.sh räumt alles weg.
    #[cfg(unix)]
    #[test]
    fn install_and_uninstall_scripts_work() {
        let base = std::env::temp_dir().join(format!("velt-linux-sh-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let home = base.join("home dir"); // Leerzeichen: Exec muss gequotet werden
        fs::create_dir_all(&home).unwrap();
        let m = meta();
        write_tree(&base, &tarball_entries(&m, b"#!/bin/sh\necho hi\n", &pngs())).unwrap();
        let root = base.join(tarball_root(&m));
        let run = |script: &str| {
            Command::new("sh")
                .arg(root.join(script))
                .env("HOME", &home)
                .env_remove("PREFIX")
                .env_remove("XDG_DATA_HOME")
                .env("PATH", "/usr/bin:/bin")
                .output()
                .unwrap()
        };
        let out = run("install.sh");
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        let lib = home.join(".local/lib/com.example.notes");
        assert!(lib.join("notes_app").is_file() && lib.join("uninstall.sh").is_file() && lib.join("LICENSE").is_file());
        let link = fs::read_link(home.join(".local/bin/notes_app")).unwrap();
        assert_eq!(link, lib.join("notes_app"));
        let desktop = fs::read_to_string(home.join(".local/share/applications/com.example.notes.desktop")).unwrap();
        let exec = format!("Exec={} %u\n", exec_quote(lib.join("notes_app").to_str().unwrap()));
        assert!(desktop.contains(&exec), "{exec:?} fehlt in\n{desktop}");
        assert_eq!(desktop.matches("Exec=").count(), 1);
        assert!(home.join(".local/share/icons/hicolor/256x256/apps/com.example.notes.png").is_file());
        // Die installierte Kopie von uninstall.sh findet ihr Präfix selbst.
        let out = Command::new("sh")
            .arg(lib.join("uninstall.sh"))
            .env("HOME", &home)
            .env_remove("PREFIX")
            .env_remove("XDG_DATA_HOME")
            .env("PATH", "/usr/bin:/bin")
            .output()
            .unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        assert!(!lib.exists());
        assert!(fs::symlink_metadata(home.join(".local/bin/notes_app")).is_err());
        assert!(!home.join(".local/share/applications/com.example.notes.desktop").exists());
        assert!(!home.join(".local/share/icons/hicolor/16x16/apps/com.example.notes.png").exists());
        let _ = fs::remove_dir_all(&base);
    }

    /// Kleinstes ELF64 mit `.dynstr`, `.dynamic` und `.gnu.version_r`.
    fn fake_elf(needed: &[&str], versions: &[&str]) -> Vec<u8> {
        let mut strtab = vec![0u8];
        let mut add = |s: &str| {
            let o = strtab.len() as u64;
            strtab.extend_from_slice(s.as_bytes());
            strtab.push(0);
            o
        };
        let needed_offs: Vec<u64> = needed.iter().map(|n| add(n)).collect();
        let libc = add("libc.so.6");
        let ver_offs: Vec<u64> = versions.iter().map(|v| add(v)).collect();
        let mut dynamic = Vec::new();
        for o in &needed_offs {
            dynamic.extend_from_slice(&1u64.to_le_bytes());
            dynamic.extend_from_slice(&o.to_le_bytes());
        }
        dynamic.extend_from_slice(&[0u8; 16]);
        let mut vn = Vec::new();
        vn.extend_from_slice(&1u16.to_le_bytes());
        vn.extend_from_slice(&(versions.len() as u16).to_le_bytes());
        vn.extend_from_slice(&(libc as u32).to_le_bytes());
        vn.extend_from_slice(&16u32.to_le_bytes());
        vn.extend_from_slice(&0u32.to_le_bytes());
        for (i, o) in ver_offs.iter().enumerate() {
            vn.extend_from_slice(&[0u8; 8]);
            vn.extend_from_slice(&(*o as u32).to_le_bytes());
            vn.extend_from_slice(&(if i + 1 < ver_offs.len() { 16u32 } else { 0 }).to_le_bytes());
        }
        let mut b = vec![0u8; 64];
        b[..4].copy_from_slice(b"\x7fELF");
        b[4] = 2;
        b[5] = 1;
        let parts = [(3u32, strtab, 0u32, 0u32), (6, dynamic, 1, 0), (0x6fff_fffe, vn, 1, 1)];
        let mut headers = vec![vec![0u8; 64]];
        for (typ, data, link, info) in parts {
            let mut h = vec![0u8; 64];
            h[4..8].copy_from_slice(&typ.to_le_bytes());
            h[24..32].copy_from_slice(&(b.len() as u64).to_le_bytes());
            h[32..40].copy_from_slice(&(data.len() as u64).to_le_bytes());
            h[40..44].copy_from_slice(&link.to_le_bytes());
            h[44..48].copy_from_slice(&info.to_le_bytes());
            headers.push(h);
            b.extend_from_slice(&data);
        }
        let shoff = b.len() as u64;
        b[0x28..0x30].copy_from_slice(&shoff.to_le_bytes());
        b[0x3a..0x3c].copy_from_slice(&64u16.to_le_bytes());
        b[0x3c..0x3e].copy_from_slice(&(headers.len() as u16).to_le_bytes());
        for h in headers {
            b.extend_from_slice(&h);
        }
        b
    }

    #[test]
    fn elf_dependencies() {
        let elf = fake_elf(
            &["libgcc_s.so.1", "libc.so.6", "libm.so.6", "libfoo.so.3"],
            &["GLIBC_2.17", "GLIBC_2.34", "GLIBC_PRIVATE", "GLIBC_2.4"],
        );
        let info = elf_info(&elf).unwrap();
        assert_eq!(info.needed, ["libgcc_s.so.1", "libc.so.6", "libm.so.6", "libfoo.so.3"]);
        assert_eq!(info.glibc, Some((2, 34)));
        let (deps, unknown) = deb_depends(Some(&info));
        assert_eq!(deps, ["libc6 (>= 2.34)", "libgcc-s1", "libxkbcommon0", "libvulkan1 | libegl1"]);
        assert_eq!(unknown, ["libfoo.so.3"]);
        assert_eq!(elf_info(b"MZ not an elf"), None);
        assert_eq!(elf_info(&elf[..40]), None, "abgeschnitten");
        let mut broken = elf.clone();
        broken[0x28..0x30].copy_from_slice(&u64::MAX.to_le_bytes());
        assert_eq!(elf_info(&broken).map(|i| i.needed.len()), Some(0), "kaputte Header: leer statt Panik");
        assert_eq!(deb_depends(None).0[0], "libc6");
    }

    /// Unter Linux: das eigene Testprogramm ist ein echtes ELF mit libc.
    #[cfg(target_os = "linux")]
    #[test]
    fn real_elf_has_libc() {
        let exe = fs::read(std::env::current_exe().unwrap()).unwrap();
        let info = elf_info(&exe).unwrap();
        assert!(info.needed.iter().any(|n| n == "libc.so.6"), "{:?}", info.needed);
        assert!(info.glibc.is_some_and(|v| v >= (2, 17)), "{:?}", info.glibc);
    }

    #[test]
    fn deb_is_a_valid_package() {
        let m = meta();
        let data = deb_data_entries(&m, b"\x7fELF-binary", &pngs());
        let (deps, _) = deb_depends(None);
        let control = deb_control(&m, installed_kib(&data), &deps);
        for line in [
            "Package: notes-app\n",
            "Version: 1.2.0~beta.1\n",
            "Architecture: amd64\n",
            "Maintainer: Ada Lovelace <ada@example.com>\n",
            "Depends: libc6, libxkbcommon0, libvulkan1 | libegl1\n",
            "Description: Notizen mit Zeilenumbruch\n Notes – desktop app built with Velt.\n",
        ] {
            assert!(control.contains(line), "fehlt {line:?} in\n{control}");
        }
        let deb = deb_bytes(&control, &data, 1_700_000_000).unwrap();
        // ar: debian-binary zuerst, dann control.tar.gz, dann data.tar.gz
        assert!(deb.starts_with(b"!<arch>\ndebian-binary   "));
        let mut members = Vec::new();
        let mut at = 8;
        while at + 60 <= deb.len() {
            let name = String::from_utf8_lossy(&deb[at..at + 16]).trim_end().to_string();
            let size: usize = String::from_utf8_lossy(&deb[at + 48..at + 58]).trim().parse().unwrap();
            members.push((name, deb[at + 60..at + 60 + size].to_vec()));
            at += 60 + size + size % 2;
        }
        assert_eq!(
            members.iter().map(|m| m.0.as_str()).collect::<Vec<_>>(),
            ["debian-binary", "control.tar.gz", "data.tar.gz"]
        );
        assert_eq!(members[0].1, b"2.0\n");
        let gunzip = |d: &[u8]| {
            let mut v = Vec::new();
            flate2::read::GzDecoder::new(d).read_to_end(&mut v).unwrap();
            v
        };
        let ctl = untar(&gunzip(&members[1].1));
        assert_eq!(ctl.iter().map(|e| e.0.as_str()).collect::<Vec<_>>(), ["./", "./control", "./md5sums"]);
        let md5sums = String::from_utf8(ctl[2].3.clone()).unwrap();
        assert!(md5sums.contains(&format!("{}  usr/bin/notes_app\n", archive::md5_hex(b"\x7fELF-binary"))));
        let data_back = untar(&gunzip(&members[2].1));
        let paths: Vec<&str> = data_back.iter().map(|e| e.0.as_str()).collect();
        for p in [
            "./",
            "./usr/bin/notes_app",
            "./usr/share/applications/com.example.notes.desktop",
            "./usr/share/icons/hicolor/256x256/apps/com.example.notes.png",
            "./usr/share/doc/notes-app/copyright",
            "./usr/share/doc/notes-app/README.md",
        ] {
            assert!(paths.contains(&p), "{p} fehlt: {paths:?}");
        }
        let bin = data_back.iter().find(|e| e.0 == "./usr/bin/notes_app").unwrap();
        assert_eq!(bin.2, 0o755);
        let copyright = data_back.iter().find(|e| e.0.ends_with("/copyright")).unwrap();
        assert!(String::from_utf8_lossy(&copyright.3).contains("MIT License"));
        // Jede md5sums-Zeile gehört zu einer Datei im Paket.
        for line in md5sums.lines() {
            let path = format!("./{}", &line[34..]);
            assert!(paths.contains(&path.as_str()), "{path}");
        }
    }

    #[test]
    fn appdir_layout() {
        let e = appdir_entries(&meta(), b"\x7fELF", &pngs());
        let find = |p: &str| e.iter().find(|x| x.path == p).map(|x| x.kind.clone());
        assert_eq!(find("AppRun"), Some(Kind::Symlink("usr/bin/notes_app".into())));
        assert_eq!(find(".DirIcon"), Some(Kind::Symlink("com.example.notes.png".into())));
        assert_eq!(find("com.example.notes.png"), Some(Kind::File(b"p256".to_vec())));
        assert!(
            matches!(find("com.example.notes.desktop"), Some(Kind::File(d)) if String::from_utf8_lossy(&d).contains("Exec=notes_app %u"))
        );
    }
}
