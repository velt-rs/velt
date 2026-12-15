//! `velt doctor` – kann dieser Rechner Velt-Apps bauen und starten? Jede Prüfung sagt bei einem
//! Problem genau, was zu tun ist (Befehl zum Kopieren). `--json` für Werkzeuge und CI.
//! Exit-Code ≠ 0, sobald etwas das Bauen oder Starten blockiert.
//!
//! Alle Prüfungen laufen über [`Probe`] – so lassen sich macOS, Windows und Linux (Ubuntu,
//! Fedora, Arch …) in Tests auf jedem System durchspielen.

use std::env;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::json;

use crate::new;

/// Mindestversion von Rust (aus `rust-version` im Workspace).
pub const MSRV: &str = env!("CARGO_PKG_RUST_VERSION");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Ok,
    /// Geht, aber etwas fehlt (z. B. nur `velt bundle --notarize` betroffen).
    Warn,
    /// Blockiert Bauen oder Starten einer App.
    Error,
}

impl Level {
    fn as_str(self) -> &'static str {
        match self {
            Level::Ok => "ok",
            Level::Warn => "warn",
            Level::Error => "error",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    pub id: &'static str,
    pub title: &'static str,
    pub level: Level,
    pub detail: String,
    /// Was zu tun ist – möglichst ein Befehl zum Kopieren.
    pub fix: Option<String>,
}

impl Check {
    fn ok(id: &'static str, title: &'static str, detail: impl Into<String>) -> Check {
        Check { id, title, level: Level::Ok, detail: detail.into(), fix: None }
    }
    fn warn(id: &'static str, title: &'static str, detail: impl Into<String>, fix: impl Into<String>) -> Check {
        Check { id, title, level: Level::Warn, detail: detail.into(), fix: Some(fix.into()) }
    }
    fn error(id: &'static str, title: &'static str, detail: impl Into<String>, fix: impl Into<String>) -> Check {
        Check { id, title, level: Level::Error, detail: detail.into(), fix: Some(fix.into()) }
    }
}

// ---------------------------------------------------------------- Probe

/// Ergebnis eines Programmaufrufs.
#[derive(Debug, Clone, Default)]
pub struct CmdOut {
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
}

/// Zugriff auf das System – echt ([`SystemProbe`]) oder gespielt (Tests).
pub trait Probe {
    /// `None` = Programm nicht startbar (nicht installiert).
    fn run(&self, program: &str, args: &[&str]) -> Option<CmdOut>;
    fn exists(&self, path: &str) -> bool;
    fn read(&self, path: &str) -> Option<String>;
    /// Dateinamen in einem Ordner (leer, wenn es ihn nicht gibt).
    fn list(&self, dir: &str) -> Vec<String>;
    fn env(&self, key: &str) -> Option<String>;
    /// Windows: Ausgabe von `velt doctor --vulkan-probe` (Vulkan-Grafikkarten) aus einem eigenen
    /// Prozess; `None` = nicht abgefragt.
    fn vulkan_probe(&self) -> Option<CmdOut> {
        None
    }
}

pub struct SystemProbe;

impl Probe for SystemProbe {
    fn run(&self, program: &str, args: &[&str]) -> Option<CmdOut> {
        let out = Command::new(program).args(args).stdin(Stdio::null()).output().ok()?;
        Some(CmdOut {
            success: out.status.success(),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        })
    }
    fn exists(&self, path: &str) -> bool {
        Path::new(path).exists()
    }
    fn read(&self, path: &str) -> Option<String> {
        std::fs::read_to_string(path).ok()
    }
    fn list(&self, dir: &str) -> Vec<String> {
        std::fs::read_dir(dir)
            .map(|rd| rd.flatten().filter_map(|e| e.file_name().into_string().ok()).collect())
            .unwrap_or_default()
    }
    fn env(&self, key: &str) -> Option<String> {
        env::var(key).ok().filter(|v| !v.is_empty())
    }
    fn vulkan_probe(&self) -> Option<CmdOut> {
        if !cfg!(windows) {
            return None;
        }
        // Eigener Prozess mit Frist: ein hängender oder abstürzender Treiber nimmt den Bericht nicht mit.
        let mut child = Command::new(env::current_exe().ok()?)
            .args(["doctor", "--vulkan-probe"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let mut stdout = child.stdout.take()?;
        let reader = std::thread::spawn(move || {
            let mut s = String::new();
            let _ = std::io::Read::read_to_string(&mut stdout, &mut s);
            s
        });
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break Some(status),
                Ok(None) if std::time::Instant::now() < deadline => {
                    std::thread::sleep(std::time::Duration::from_millis(20))
                }
                _ => {
                    let _ = child.kill();
                    let _ = child.wait();
                    break None;
                }
            }
        };
        let stdout = reader.join().unwrap_or_default();
        Some(match status {
            Some(st) => CmdOut {
                success: st.success(),
                stdout,
                stderr: if st.success() { String::new() } else { format!("probe crashed ({st})") },
            },
            None => CmdOut { success: false, stdout, stderr: "no answer after 15 s".into() },
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Os {
    Macos,
    Windows,
    Linux,
    Other,
}

impl Os {
    pub fn current() -> Os {
        if cfg!(target_os = "macos") {
            Os::Macos
        } else if cfg!(windows) {
            Os::Windows
        } else if cfg!(target_os = "linux") {
            Os::Linux
        } else {
            Os::Other
        }
    }
}

// ---------------------------------------------------------------- Rust

/// `(major, minor, patch)` aus `rustc 1.95.0 (…)`.
fn parse_version(text: &str) -> Option<(u32, u32, u32)> {
    let word = text.split_whitespace().find(|w| w.chars().next().is_some_and(|c| c.is_ascii_digit()))?;
    let core = word.split(['-', '+']).next()?;
    let mut it = core.split('.').map(|p| p.parse::<u32>().ok());
    Some((it.next()??, it.next().flatten().unwrap_or(0), it.next().flatten().unwrap_or(0)))
}

fn rustup_install_hint(os: Os) -> String {
    match os {
        Os::Windows => "winget install Rustlang.Rustup   (or https://rustup.rs)".into(),
        _ => "curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh".into(),
    }
}

pub fn check_rust(p: &dyn Probe, os: Os, msrv: &str) -> Vec<Check> {
    let mut out = Vec::new();
    let has_rustup = p.run("rustup", &["--version"]).is_some();
    match p.run("rustc", &["--version"]) {
        Some(o) if o.success => {
            let line = o.stdout.lines().next().unwrap_or("").trim().to_string();
            let need = parse_version(msrv).unwrap_or((0, 0, 0));
            match parse_version(&line) {
                Some(have) if have < need => out.push(Check::error(
                    "rust",
                    "Rust",
                    format!("{line} – Velt needs at least {msrv}"),
                    if has_rustup {
                        "rustup update stable".to_string()
                    } else {
                        format!("install Rust with rustup: {}", rustup_install_hint(os))
                    },
                )),
                _ => out.push(Check::ok("rust", "Rust", format!("{line} (at least {msrv})"))),
            }
        }
        Some(o) => out.push(Check::error(
            "rust",
            "Rust",
            format!("rustc does not start: {}", first_line(&o.stderr)),
            "rustup default stable",
        )),
        None => out.push(Check::error("rust", "Rust", "not installed", rustup_install_hint(os))),
    }
    match p.run("cargo", &["--version"]) {
        Some(o) if o.success => out.push(Check::ok("cargo", "Cargo", first_line(&o.stdout))),
        _ => out.push(Check::error("cargo", "Cargo", "not found", rustup_install_hint(os))),
    }
    if !has_rustup && out.iter().all(|c| c.level == Level::Ok) {
        out.push(Check::warn(
            "rustup",
            "rustup",
            "Rust is not installed with rustup – updates and targets then go through the package manager",
            rustup_install_hint(os),
        ));
    }
    out
}

fn first_line(s: &str) -> String {
    s.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("").to_string()
}

/// Host-Triple von rustc (`rustc -vV` → `host: …`).
fn rust_host(p: &dyn Probe) -> Option<String> {
    let out = p.run("rustc", &["-vV"])?;
    out.stdout.lines().find_map(|l| l.strip_prefix("host:")).map(|h| h.trim().to_string())
}

// ---------------------------------------------------------------- macOS

pub fn check_macos(p: &dyn Probe) -> Vec<Check> {
    let mut out = Vec::new();
    // `xcode-select -p` öffnet – anders als `cc` oder `xcrun` ohne Werkzeuge – keinen Installationsdialog.
    let dev_dir = p.run("xcode-select", &["-p"]).filter(|o| o.success).map(|o| first_line(&o.stdout));
    let clang = dev_dir.as_ref().and_then(|d| {
        [format!("{d}/usr/bin/clang"), format!("{d}/Toolchains/XcodeDefault.xctoolchain/usr/bin/clang")]
            .into_iter()
            .find(|c| p.exists(c))
    });
    match (&dev_dir, clang) {
        (Some(dir), Some(_)) => {
            // Xcode ohne akzeptierte Lizenz: `cc` bricht ab, also auch jeder Rust-Build.
            let cc = p.run("cc", &["--version"]);
            if cc.as_ref().is_some_and(|o| !o.success && format!("{}{}", o.stdout, o.stderr).contains("license")) {
                out.push(Check::error(
                    "xcode-clt",
                    "Xcode tools",
                    "Xcode license not accepted yet – the linker does not start",
                    "sudo xcodebuild -license accept",
                ));
            } else {
                out.push(Check::ok("xcode-clt", "Xcode tools", dir.clone()));
            }
        }
        _ => out.push(Check::error(
            "xcode-clt",
            "Xcode tools",
            "Command Line Tools missing (linker & SDK for every Rust build)",
            "xcode-select --install",
        )),
    }
    let tools_ok = out.iter().all(|c| c.level == Level::Ok);
    // Nur für `velt bundle`: echte Programme unter /usr/bin, keine Xcode-Platzhalter.
    let mut missing = Vec::new();
    for (tool, args, used) in
        [("codesign", &[][..], "signing"), ("iconutil", &[][..], "app icon"), ("hdiutil", &["info"][..], "--dmg")]
    {
        if p.run(tool, args).is_none() {
            missing.push(format!("{tool} ({used})"));
        }
    }
    if tools_ok && p.run("xcrun", &["--find", "notarytool"]).is_none_or(|o| !o.success) {
        missing.push("xcrun notarytool (--notarize)".into());
    }
    out.push(if missing.is_empty() {
        Check::ok("bundle-tools", "velt bundle", "codesign, iconutil, hdiutil, notarytool")
    } else {
        Check::warn(
            "bundle-tools",
            "velt bundle",
            format!("missing: {} – affects only `velt bundle`", missing.join(", ")),
            "xcode-select --install",
        )
    });
    out.push(gpu_macos(p));
    out
}

fn gpu_macos(p: &dyn Probe) -> Check {
    let Some(o) = p.run("system_profiler", &["SPDisplaysDataType", "-json"]).filter(|o| o.success) else {
        return Check::warn(
            "gpu",
            "GPU",
            "cannot be determined (system_profiler)",
            "velt new probe && cd probe && cargo run",
        );
    };
    let parsed: serde_json::Value = serde_json::from_str(&o.stdout).unwrap_or_default();
    let gpus: Vec<String> = parsed["SPDisplaysDataType"]
        .as_array()
        .map(|list| {
            list.iter()
                .map(|g| {
                    let name = g["sppci_model"].as_str().or(g["_name"].as_str()).unwrap_or("GPU").to_string();
                    let metal = g["spdisplays_mtlgpufamilysupport"].as_str().unwrap_or("");
                    match metal.strip_prefix("spdisplays_") {
                        Some(m) if m.starts_with("metal") => {
                            format!("{name} ({})", m.replacen("metal", "Metal ", 1).trim())
                        }
                        _ => name,
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    if gpus.is_empty() {
        Check::warn("gpu", "GPU", "no GPU reported", "Velt needs Metal (every Mac from 2012 on with macOS 13+)")
    } else {
        Check::ok("gpu", "GPU", gpus.join(", "))
    }
}

// ---------------------------------------------------------------- Windows

const VS_BUILD_TOOLS: &str = "winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override \
     \"--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended\"";

pub fn check_windows(p: &dyn Probe) -> Vec<Check> {
    let mut out = Vec::new();
    let host = rust_host(p).unwrap_or_default();
    if host.ends_with("-gnu") {
        out.push(match p.run("gcc", &["--version"]) {
            Some(o) if o.success => Check::ok("msvc", "C toolchain", format!("MinGW: {}", first_line(&o.stdout))),
            _ => Check::error(
                "msvc",
                "C toolchain",
                format!("Rust host {host} needs MinGW gcc"),
                "rustup set default-host x86_64-pc-windows-msvc  (recommended) – then install the Build Tools",
            ),
        });
    } else {
        let program_files = p.env("ProgramFiles(x86)").unwrap_or_else(|| r"C:\Program Files (x86)".into());
        let vswhere = format!(r"{program_files}\Microsoft Visual Studio\Installer\vswhere.exe");
        let component = if host.starts_with("aarch64") {
            "Microsoft.VisualStudio.Component.VC.Tools.ARM64"
        } else {
            "Microsoft.VisualStudio.Component.VC.Tools.x86.x64"
        };
        let found = p
            .run(&vswhere, &["-latest", "-products", "*", "-requires", component, "-property", "installationPath"])
            .filter(|o| o.success)
            .map(|o| first_line(&o.stdout))
            .filter(|s| !s.is_empty());
        out.push(match found {
            Some(path) => Check::ok("msvc", "MSVC Build Tools", path),
            None => Check::error(
                "msvc",
                "MSVC Build Tools",
                "C++ build tools missing (link.exe & Windows SDK for every Rust build)",
                VS_BUILD_TOOLS,
            ),
        });
    }
    out.push(gpu_windows(p));
    out
}

/// Welche Schnittstelle nimmt eine Velt-App auf diesem Rechner – und warum? Spiegelt die Wahl in
/// velt-shell (`backend_order`): Vulkan allein zuerst, DirectX 12 nur ohne nutzbaren Vulkan-Treiber
/// (fehlt, zu alt oder nur Software), `WGPU_BACKEND` legt fest, `VELT_GPU=high` nimmt die dedizierte Karte.
fn gpu_windows(p: &dyn Probe) -> Check {
    use crate::doctor_vulkan::{self as vk, Kind, Vulkan};
    let system_root = p.env("SystemRoot").unwrap_or_else(|| r"C:\Windows".into());
    let has_dx12 = p.exists(&format!(r"{system_root}\System32\d3d12.dll"));
    let forced = p.env("WGPU_BACKEND");
    let (want_vk, want_dx12, want_gl) = forced.as_deref().map_or((true, true, true), wanted_backends);
    let high = p.env("VELT_GPU").as_deref() == Some("high");
    let why_forced = forced.as_ref().map(|v| format!("WGPU_BACKEND={v}"));

    // 1. Vulkan – nur abfragen, wenn die App es auch versucht.
    let vulkan = if want_vk { vk::parse(p.vulkan_probe().as_ref()) } else { Vulkan::Gpus(Vec::new()) };
    if want_vk {
        match &vulkan {
            Vulkan::Gpus(gpus) => {
                if let Some(best) = vk::pick(gpus, high).filter(|g| g.kind != Kind::Cpu) {
                    let why = why_forced.clone().unwrap_or_else(|| "Velt prefers Vulkan on Windows".into());
                    let mut detail = format!("{} – Vulkan {}.{} ({why})", best.name, best.api.0, best.api.1);
                    if !high
                        && best.kind == Kind::Integrated
                        && let Some(d) = gpus.iter().find(|g| g.usable() && g.kind == Kind::Discrete)
                    {
                        detail.push_str(&format!("; {} stays idle (VELT_GPU=high uses it)", d.name));
                    }
                    return Check::ok("gpu", "GPU", detail);
                }
            }
            Vulkan::Failed(e) => {
                return Check::warn(
                    "gpu",
                    "GPU",
                    format!(
                        "Vulkan driver does not respond ({e}) – Velt apps start with Vulkan and may hang \
                         or crash"
                    ),
                    "update the graphics driver – or set WGPU_BACKEND=dx12 (DirectX 12 instead of Vulkan)",
                );
            }
            Vulkan::NoLoader | Vulkan::NoInstance(_) | Vulkan::Unknown => {}
        }
    }
    // Warum nicht Vulkan?
    let no_vulkan = match (&vulkan, &why_forced) {
        (_, Some(f)) if !want_vk => f.clone(),
        (Vulkan::NoLoader, _) => "Vulkan not installed".into(),
        (Vulkan::NoInstance(_), _) => "no Vulkan driver".into(),
        (Vulkan::Gpus(g), _) => match vk::pick(g, high) {
            Some(soft) => format!("Vulkan only in software: {}", soft.name),
            None if g.is_empty() => "no Vulkan device".into(),
            None => "Vulkan driver too old (1.0)".into(),
        },
        (Vulkan::Unknown, _) => "Vulkan not queryable".into(),
        (Vulkan::Failed(_), _) => String::new(),
    };

    // 2. DirectX 12
    if want_dx12 && has_dx12 {
        let names: Vec<String> = p
            .run(
                "powershell",
                &[
                    "-NoProfile",
                    "-NonInteractive",
                    "-Command",
                    "Get-CimInstance Win32_VideoController | ForEach-Object { $_.Name }",
                ],
            )
            .filter(|o| o.success)
            .map(|o| o.stdout.lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect())
            .unwrap_or_default();
        let real: Vec<&String> = names.iter().filter(|n| !n.starts_with("Microsoft Basic")).collect();
        return match (names.is_empty(), real.is_empty()) {
            (true, _) => Check::ok("gpu", "GPU", format!("DirectX 12 ({no_vulkan}; graphics card not queryable)")),
            (false, true) => Check::warn(
                "gpu",
                "GPU",
                format!("only {} – no graphics driver installed", names.join(", ")),
                "install the vendor's graphics driver (Windows Update → Optional updates)",
            ),
            (false, false) => Check::ok(
                "gpu",
                "GPU",
                format!(
                    "{} – DirectX 12 ({no_vulkan})",
                    real.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", ")
                ),
            ),
        };
    }
    // 3. OpenGL bzw. gar nichts
    match &why_forced {
        Some(f) if want_gl => Check::ok("gpu", "GPU", format!("OpenGL ({f})")),
        Some(f) => Check::error(
            "gpu",
            "GPU",
            format!("{f} leaves no usable graphics API ({no_vulkan})"),
            "remove WGPU_BACKEND (or use vulkan, dx12, gl)",
        ),
        None => Check::error(
            "gpu",
            "GPU",
            format!("DirectX 12 missing (d3d12.dll) and {no_vulkan}"),
            "Windows 10 1909 or newer needed – and install the vendor's graphics driver",
        ),
    }
}

/// `WGPU_BACKEND` wie wgpu (`Backends::from_comma_list`): (Vulkan, DirectX 12, OpenGL) erlaubt?
fn wanted_backends(list: &str) -> (bool, bool, bool) {
    let mut w = (false, false, false);
    for b in list.to_lowercase().split(',') {
        match b.trim() {
            "vulkan" | "vk" => w.0 = true,
            "dx12" | "d3d12" => w.1 = true,
            "opengl" | "gles" | "gl" => w.2 = true,
            _ => {}
        }
    }
    w
}

// ---------------------------------------------------------------- Linux

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    Debian,
    Fedora,
    Arch,
    Other,
}

/// Distribution aus `/etc/os-release` (`ID`, `ID_LIKE`).
pub fn linux_family(os_release: &str) -> (Family, String) {
    let field = |key: &str| {
        os_release
            .lines()
            .find_map(|l| l.strip_prefix(key).and_then(|r| r.strip_prefix('=')))
            .map(|v| v.trim().trim_matches('"').to_string())
            .unwrap_or_default()
    };
    let pretty = field("PRETTY_NAME");
    let ids = format!("{} {}", field("ID"), field("ID_LIKE")).to_lowercase();
    let has = |id: &str| ids.split_whitespace().any(|w| w == id);
    let family = if has("debian") || has("ubuntu") {
        Family::Debian
    } else if has("fedora") || has("rhel") || has("centos") {
        Family::Fedora
    } else if has("arch") {
        Family::Arch
    } else {
        Family::Other
    };
    (family, if pretty.is_empty() { "Linux".into() } else { pretty })
}

/// Eine Laufzeit-Bibliothek, die Velt-Fenster brauchen (winit/wgpu laden sie per dlopen).
struct Lib {
    soname: &'static str,
    apt: &'static str,
    dnf: &'static str,
    pacman: &'static str,
}

const XKB: Lib = Lib { soname: "libxkbcommon.so.0", apt: "libxkbcommon0", dnf: "libxkbcommon", pacman: "libxkbcommon" };
const WAYLAND: Lib =
    Lib { soname: "libwayland-client.so.0", apt: "libwayland-client0", dnf: "libwayland-client", pacman: "wayland" };
const X11: [Lib; 6] = [
    Lib { soname: "libX11.so.6", apt: "libx11-6", dnf: "libX11", pacman: "libx11" },
    Lib { soname: "libX11-xcb.so.1", apt: "libx11-xcb1", dnf: "libX11-xcb", pacman: "libx11" },
    Lib { soname: "libXcursor.so.1", apt: "libxcursor1", dnf: "libXcursor", pacman: "libxcursor" },
    Lib { soname: "libXrandr.so.2", apt: "libxrandr2", dnf: "libXrandr", pacman: "libxrandr" },
    Lib { soname: "libXi.so.6", apt: "libxi6", dnf: "libXi", pacman: "libxi" },
    Lib {
        soname: "libxkbcommon-x11.so.0",
        apt: "libxkbcommon-x11-0",
        dnf: "libxkbcommon-x11",
        pacman: "libxkbcommon-x11",
    },
];
const VULKAN: Lib =
    Lib { soname: "libvulkan.so.1", apt: "libvulkan1", dnf: "vulkan-loader", pacman: "vulkan-icd-loader" };
const EGL: Lib = Lib { soname: "libEGL.so.1", apt: "libegl1", dnf: "libglvnd-egl", pacman: "libglvnd" };

const LIB_DIRS: [&str; 10] = [
    "/usr/lib",
    "/usr/lib64",
    "/lib",
    "/lib64",
    "/usr/lib/x86_64-linux-gnu",
    "/usr/lib/aarch64-linux-gnu",
    "/lib/x86_64-linux-gnu",
    "/lib/aarch64-linux-gnu",
    "/usr/local/lib",
    "/usr/lib/wsl/lib",
];

const ICD_DIRS: [&str; 3] = ["/usr/share/vulkan/icd.d", "/etc/vulkan/icd.d", "/usr/local/share/vulkan/icd.d"];

fn package_name(lib: &Lib, family: Family) -> &'static str {
    match family {
        Family::Debian => lib.apt,
        Family::Fedora => lib.dnf,
        Family::Arch => lib.pacman,
        Family::Other => lib.soname,
    }
}

/// Fertiger Installationsbefehl (doppelte Pakete nur einmal).
pub fn install_command(family: Family, packages: &[&str]) -> String {
    let mut unique: Vec<&str> = Vec::new();
    for p in packages {
        if !unique.contains(p) {
            unique.push(p);
        }
    }
    let list = unique.join(" ");
    match family {
        Family::Debian => format!("sudo apt install {list}"),
        Family::Fedora => format!("sudo dnf install {list}"),
        Family::Arch => format!("sudo pacman -S --needed {list}"),
        Family::Other => format!("install with your package manager: {list}"),
    }
}

pub fn check_linux(p: &dyn Probe) -> Vec<Check> {
    let mut out = Vec::new();
    let (family, distro) = linux_family(&p.read("/etc/os-release").unwrap_or_default());
    let ldconfig = ["ldconfig", "/sbin/ldconfig", "/usr/sbin/ldconfig"]
        .iter()
        .find_map(|cmd| p.run(cmd, &["-p"]).filter(|o| o.success))
        .map(|o| o.stdout)
        .unwrap_or_default();
    let has_lib = |lib: &Lib| {
        ldconfig.contains(&format!("{} (", lib.soname))
            || LIB_DIRS.iter().any(|d| p.exists(&format!("{d}/{}", lib.soname)))
    };

    // C-Linker: rustc linkt unter Linux über `cc`.
    let has_cc = ["cc", "gcc", "clang"].iter().any(|c| p.run(c, &["--version"]).is_some_and(|o| o.success));
    out.push(if has_cc {
        Check::ok("linker", "C linker (cc)", "present")
    } else {
        let pkg = match family {
            Family::Debian => "build-essential",
            Family::Fedora => "gcc",
            Family::Arch => "base-devel",
            Family::Other => "gcc",
        };
        Check::error(
            "linker",
            "C linker (cc)",
            "missing – rustc cannot link without `cc`",
            install_command(family, &[pkg]),
        )
    });

    // Fenster-Bibliotheken passend zur Sitzung (Wayland, X11 oder beides).
    let wayland = p.env("WAYLAND_DISPLAY").is_some();
    let x11 = p.env("DISPLAY").is_some();
    let mut needed: Vec<&Lib> = vec![&XKB];
    if wayland || !x11 {
        needed.push(&WAYLAND);
    }
    if x11 || !wayland {
        needed.extend(X11.iter());
    }
    let missing: Vec<&Lib> = needed.into_iter().filter(|l| !has_lib(l)).collect();
    // NixOS & Co. legen Bibliotheken nicht in die Standardordner – dort nur ein Hinweis.
    let unsure = family == Family::Other && ldconfig.is_empty();
    out.push(if missing.is_empty() {
        Check::ok("linux-libs", "Window libraries", format!("{distro}: xkbcommon, Wayland/X11 present"))
    } else {
        let names: Vec<&str> = missing.iter().map(|l| l.soname).collect();
        let pkgs: Vec<&str> = missing.iter().map(|l| package_name(l, family)).collect();
        let detail = format!("{distro}: missing {}", names.join(", "));
        if unsure {
            Check::warn("linux-libs", "Window libraries", detail, install_command(family, &pkgs))
        } else {
            Check::error("linux-libs", "Window libraries", detail, install_command(family, &pkgs))
        }
    });

    // GPU: Vulkan (Loader + Treiber) oder ersatzweise OpenGL ES über EGL.
    let icds: usize = ICD_DIRS.iter().map(|d| p.list(d).iter().filter(|f| f.ends_with(".json")).count()).sum();
    let vulkan = has_lib(&VULKAN);
    let egl = has_lib(&EGL);
    let driver_pkg = match family {
        Family::Debian | Family::Fedora => "mesa-vulkan-drivers",
        Family::Arch => "vulkan-radeon",
        Family::Other => "a Vulkan driver (Mesa)",
    };
    let wsl = p.read("/proc/version").is_some_and(|v| v.to_lowercase().contains("microsoft"));
    out.push(match (vulkan && icds > 0, egl) {
        (true, _) => {
            Check::ok("gpu", "GPU", format!("Vulkan ({icds} {})", if icds == 1 { "driver" } else { "drivers" }))
        }
        (false, true) => Check::warn(
            "gpu",
            "GPU",
            if wsl {
                "no Vulkan driver – Velt draws with OpenGL ES (WSLg)".to_string()
            } else {
                "no Vulkan driver – Velt falls back to OpenGL ES".to_string()
            },
            if family == Family::Arch {
                "sudo pacman -S --needed vulkan-icd-loader vulkan-radeon   (Intel: vulkan-intel, NVIDIA: nvidia-utils)"
                    .to_string()
            } else {
                install_command(family, &[package_name(&VULKAN, family), driver_pkg])
            },
        ),
        (false, false) => Check::error(
            "gpu",
            "GPU",
            "neither Vulkan nor EGL found – Velt cannot draw",
            install_command(family, &[package_name(&VULKAN, family), driver_pkg, package_name(&EGL, family)]),
        ),
    });

    if !wayland && !x11 {
        out.push(Check::warn(
            "display",
            "Display",
            "neither WAYLAND_DISPLAY nor DISPLAY is set – no windows (headless `--screenshot` works)",
            "start it in a graphical session (or over SSH: ssh -X)",
        ));
    }
    let bus_socket = p.env("XDG_RUNTIME_DIR").is_some_and(|d| p.exists(&format!("{d}/bus")));
    if p.env("DBUS_SESSION_BUS_ADDRESS").is_none() && !bus_socket {
        out.push(Check::warn(
            "dbus",
            "D-Bus",
            "no session bus address – screen readers & `velt::secrets` will not work",
            "start it in a desktop session (dbus-run-session)",
        ));
    }
    out
}

// ---------------------------------------------------------------- velt bundle (Windows, Linux)

/// Was `velt bundle` außer dem eigenen Code nutzt: Windows Inno Setup (Installer), Linux
/// appimagetool (AppImage). ZIP, tar.gz und .deb baut velt selbst. macOS: in [`check_macos`].
pub fn check_bundle_tools(p: &dyn Probe, os: Os) -> Option<Check> {
    match os {
        Os::Windows => {
            let in_path = p.run("iscc", &["/?"]).is_some();
            let found = in_path || crate::bundle::iscc_candidates(|k| p.env(k)).iter().any(|c| p.exists(c));
            Some(if found {
                Check::ok("bundle-tools", "velt bundle", ".zip and installer (Inno Setup)")
            } else {
                Check::warn(
                    "bundle-tools",
                    "velt bundle",
                    "Inno Setup missing – `velt bundle` builds only the portable .zip, no installer",
                    "winget install JRSoftware.InnoSetup",
                )
            })
        }
        Os::Linux => Some(if p.run("appimagetool", &["--version"]).is_some() {
            Check::ok("bundle-tools", "velt bundle", ".tar.gz, .deb and AppImage (appimagetool)")
        } else {
            Check::warn(
                "bundle-tools",
                "velt bundle",
                "appimagetool missing – `velt bundle` builds .tar.gz and .deb, but no AppImage",
                "download it from https://github.com/AppImage/appimagetool/releases, make it executable, put it on the PATH",
            )
        }),
        Os::Macos | Os::Other => None,
    }
}

// ---------------------------------------------------------------- Allgemein

fn check_git(p: &dyn Probe, os: Os) -> Check {
    match p.run("git", &["--version"]) {
        Some(o) if o.success => Check::ok("git", "git", first_line(&o.stdout)),
        _ => Check::warn(
            "git",
            "git",
            "not found – `velt new` will not create a repository",
            match os {
                Os::Macos => "xcode-select --install",
                Os::Windows => "winget install --id Git.Git -e",
                _ => "install it with your package manager (package git)",
            },
        ),
    }
}

/// Liegt diese `velt` im PATH – und ist sie die, die `velt` startet?
fn check_path(p: &dyn Probe, os: Os, current_exe: Option<PathBuf>) -> Check {
    let exe_name = if os == Os::Windows { "velt.exe" } else { "velt" };
    let sep = if os == Os::Windows { ';' } else { ':' };
    let path_var = p.env("PATH").or_else(|| p.env("Path")).unwrap_or_default();
    let first = path_var
        .split(sep)
        .filter(|d| !d.is_empty())
        .map(|d| Path::new(d).join(exe_name))
        .find(|c| p.exists(&c.to_string_lossy()));
    let canon = |pb: &Path| std::fs::canonicalize(pb).unwrap_or_else(|_| pb.to_path_buf());
    let Some(exe) = current_exe else {
        return Check::ok("path", "velt on the PATH", first.map(|f| f.display().to_string()).unwrap_or_default());
    };
    let dir = exe.parent().map(|d| d.display().to_string()).unwrap_or_default();
    match first {
        Some(f) if canon(&f) == canon(&exe) => Check::ok("path", "velt on the PATH", f.display().to_string()),
        Some(f) => Check::warn(
            "path",
            "velt on the PATH",
            format!("`velt` starts {} – not this one ({})", f.display(), exe.display()),
            format!("remove the old version or change the PATH order ({dir} first)"),
        ),
        None => Check::warn(
            "path",
            "velt on the PATH",
            format!("{dir} is not on the PATH"),
            match os {
                Os::Windows => format!(
                    "[Environment]::SetEnvironmentVariable('Path', \"{dir};\" + [Environment]::GetEnvironmentVariable('Path','User'), 'User')"
                ),
                _ => format!("export PATH=\"{dir}:$PATH\"   (add it to ~/.zshrc or ~/.bashrc)"),
            },
        ),
    }
}

fn check_disk(p: &dyn Probe, os: Os) -> Option<Check> {
    if os == Os::Windows {
        return None;
    }
    let out = p.run("df", &["-Pk", "."]).filter(|o| o.success)?;
    let avail_kb: u64 = out.stdout.lines().nth(1)?.split_whitespace().nth(3)?.parse().ok()?;
    let gb = avail_kb as f64 / 1024.0 / 1024.0;
    Some(if gb < 3.0 {
        Check::warn(
            "disk",
            "Disk space",
            format!("{gb:.1} GB free – the first build needs about 2–3 GB"),
            "free up space, e.g. delete old target/ folders (cargo clean)",
        )
    } else {
        Check::ok("disk", "Disk space", format!("{gb:.0} GB free"))
    })
}

fn check_source(p: &dyn Probe) -> Check {
    let cwd = env::current_dir().unwrap_or_default();
    match new::resolve_source(None, p.env(new::SOURCE_ENV), &cwd, option_env!("VELT_BUILD_CHECKOUT")) {
        Ok(r) => Check::ok("velt-source", "New projects", format!("{} – {}", r.source.describe(), r.origin)),
        Err(e) => Check::error("velt-source", "New projects", e, format!("fix or remove {}", new::SOURCE_ENV)),
    }
}

/// Alle Prüfungen für `os`.
pub fn run_checks(p: &dyn Probe, os: Os) -> Vec<Check> {
    let mut checks = check_rust(p, os, MSRV);
    match os {
        Os::Macos => checks.extend(check_macos(p)),
        Os::Windows => checks.extend(check_windows(p)),
        Os::Linux => checks.extend(check_linux(p)),
        Os::Other => {}
    }
    checks.extend(check_bundle_tools(p, os));
    checks.push(check_git(p, os));
    checks.push(check_path(p, os, env::current_exe().ok()));
    checks.extend(check_disk(p, os));
    checks.push(check_source(p));
    checks
}

fn os_label(p: &dyn Probe, os: Os) -> String {
    let arch = env::consts::ARCH;
    match os {
        Os::Macos => {
            let v = p.run("sw_vers", &["-productVersion"]).map(|o| first_line(&o.stdout)).unwrap_or_default();
            format!("macOS {v} ({arch})")
        }
        Os::Linux => format!("{} ({arch})", linux_family(&p.read("/etc/os-release").unwrap_or_default()).1),
        Os::Windows => format!("Windows ({arch})"),
        Os::Other => format!("{} ({arch})", env::consts::OS),
    }
}

pub fn to_json(checks: &[Check], os: &str) -> serde_json::Value {
    let blockers = checks.iter().filter(|c| c.level == Level::Error).count();
    let warnings = checks.iter().filter(|c| c.level == Level::Warn).count();
    json!({
        "velt": env!("CARGO_PKG_VERSION"),
        "os": os,
        "ready": blockers == 0,
        "blockers": blockers,
        "warnings": warnings,
        "checks": checks.iter().map(|c| json!({
            "id": c.id,
            "title": c.title,
            "status": c.level.as_str(),
            "detail": c.detail,
            "fix": c.fix,
        })).collect::<Vec<_>>(),
    })
}

/// Hilfe für `velt doctor --help`.
pub fn print_help() {
    println!(
        r#"velt doctor – check whether this system can build and run Velt apps

USAGE:
  velt doctor [--json]

  --json   report as JSON (for scripts and AI agents)

Checks Rust (at least {MSRV}) and Cargo, the C toolchain and linker (Xcode Command Line Tools,
MSVC Build Tools), system libraries on Linux, GPU or software rendering, git, free disk space,
PATH and where `velt new` takes the velt crate from – plus the tools for `velt bundle` (macOS:
codesign, iconutil, hdiutil, notarytool; Windows: Inno Setup; Linux: appimagetool). Every
warning names the fix.

Exit code: 0 ready (warnings possible) · 1 something blocks building or running"#
    );
}

pub fn cmd_doctor(args: &[String]) -> Result<(), String> {
    let json = match args {
        [] => false,
        [a] if a == "--json" => true,
        // Child process of `velt doctor` on Windows (see `Probe::vulkan_probe`).
        [a] if a == "--vulkan-probe" => {
            crate::doctor_vulkan::print_probe();
            return Ok(());
        }
        _ => return Err(format!("unknown option '{}' – allowed: --json", args.join(" "))),
    };
    let probe = SystemProbe;
    let os = Os::current();
    let label = os_label(&probe, os);
    let checks = run_checks(&probe, os);
    let blockers = checks.iter().filter(|c| c.level == Level::Error).count();
    let warnings = checks.iter().filter(|c| c.level == Level::Warn).count();
    if json {
        println!("{}", serde_json::to_string_pretty(&to_json(&checks, &label)).map_err(|e| e.to_string())?);
    } else {
        println!("velt doctor – {label}, velt {}\n", env!("CARGO_PKG_VERSION"));
        for c in &checks {
            let mark = match c.level {
                Level::Ok => "✓",
                Level::Warn => "!",
                Level::Error => "✗",
            };
            println!("  {mark} {:<22} {}", c.title, c.detail);
            if let Some(fix) = c.fix.as_ref().filter(|_| c.level != Level::Ok) {
                println!("    {:<22} → {fix}", "");
            }
        }
        println!();
        if blockers == 0 {
            let hint = if warnings == 0 { String::new() } else { format!(" ({warnings} note(s) above, marked !)") };
            println!("Ready{hint}: velt new my-app && cd my-app && cargo run");
        }
    }
    if blockers > 0 {
        return Err(format!("Not ready – {blockers} problem(s) block building or running (✗, the fix follows →)"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    /// Gespieltes System: Programme mit Ausgabe, vorhandene Dateien, Umgebung.
    #[derive(Default)]
    struct Fake {
        cmds: HashMap<String, CmdOut>,
        files: Vec<String>,
        texts: HashMap<String, String>,
        dirs: HashMap<String, Vec<String>>,
        env: HashMap<String, String>,
        vulkan: Option<CmdOut>,
    }

    impl Fake {
        fn cmd(mut self, line: &str, stdout: &str) -> Fake {
            self.cmds.insert(line.into(), CmdOut { success: true, stdout: stdout.into(), stderr: String::new() });
            self
        }
        fn failing(mut self, line: &str, stderr: &str) -> Fake {
            self.cmds.insert(line.into(), CmdOut { success: false, stdout: String::new(), stderr: stderr.into() });
            self
        }
        fn file(mut self, path: &str) -> Fake {
            self.files.push(path.into());
            self
        }
        fn text(mut self, path: &str, body: &str) -> Fake {
            self.texts.insert(path.into(), body.into());
            self
        }
        fn dir(mut self, path: &str, entries: &[&str]) -> Fake {
            self.dirs.insert(path.into(), entries.iter().map(|s| s.to_string()).collect());
            self
        }
        fn var(mut self, k: &str, v: &str) -> Fake {
            self.env.insert(k.into(), v.into());
            self
        }
        /// Ausgabe von `velt doctor --vulkan-probe`.
        fn vulkan(mut self, stdout: &str) -> Fake {
            self.vulkan = Some(CmdOut { success: true, stdout: stdout.into(), stderr: String::new() });
            self
        }
    }

    impl Probe for Fake {
        fn run(&self, program: &str, args: &[&str]) -> Option<CmdOut> {
            let line = std::iter::once(program).chain(args.iter().copied()).collect::<Vec<_>>().join(" ");
            self.cmds.get(&line).or_else(|| self.cmds.get(program)).cloned()
        }
        fn exists(&self, path: &str) -> bool {
            self.files.iter().any(|f| f == path) || self.texts.contains_key(path)
        }
        fn read(&self, path: &str) -> Option<String> {
            self.texts.get(path).cloned()
        }
        fn list(&self, dir: &str) -> Vec<String> {
            self.dirs.get(dir).cloned().unwrap_or_default()
        }
        fn env(&self, key: &str) -> Option<String> {
            self.env.get(key).cloned()
        }
        fn vulkan_probe(&self) -> Option<CmdOut> {
            self.vulkan.clone()
        }
    }

    fn find<'a>(checks: &'a [Check], id: &str) -> &'a Check {
        checks.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("Prüfung {id} fehlt: {checks:#?}"))
    }

    #[test]
    fn versions_are_compared_numerically() {
        assert_eq!(parse_version("rustc 1.95.0 (59807616e 2026-04-14)"), Some((1, 95, 0)));
        assert_eq!(parse_version("rustc 1.90.0-nightly (abc 2025-01-01)"), Some((1, 90, 0)));
        assert_eq!(parse_version("1.89"), Some((1, 89, 0)));
        assert!(parse_version("1.100.0") > parse_version("1.89"), "keine Textvergleiche");
        assert_eq!(parse_version("rustc"), None);
    }

    #[test]
    fn rust_missing_old_and_fine() {
        let none = Fake::default();
        let c = check_rust(&none, Os::Linux, MSRV);
        assert_eq!(find(&c, "rust").level, Level::Error);
        assert!(find(&c, "rust").fix.as_ref().unwrap().contains("sh.rustup.rs"));
        assert!(check_rust(&none, Os::Windows, MSRV)[0].fix.as_ref().unwrap().contains("winget"));

        let old = Fake::default()
            .cmd("rustc --version", "rustc 1.80.1 (3f5fd8dd4 2024-08-06)\n")
            .cmd("cargo --version", "cargo 1.80.1\n")
            .cmd("rustup --version", "rustup 1.27.1\n");
        let c = check_rust(&old, Os::Macos, MSRV);
        assert_eq!(find(&c, "rust").level, Level::Error);
        assert_eq!(find(&c, "rust").fix.as_deref(), Some("rustup update stable"));

        // Eine Minor-Version unter der MSRV ist zu alt (cosmic-text 0.19 braucht 1.89).
        let (_, minor, _) = parse_version(MSRV).expect("MSRV lesbar");
        assert!(minor >= 89, "cosmic-text 0.19 braucht Rust 1.89, rust-version sagt {MSRV}");
        let below = format!("rustc 1.{}.0 (0000000 2025-01-01)\n", minor - 1);
        let just_below = Fake::default()
            .cmd("rustc --version", &below)
            .cmd("cargo --version", "cargo\n")
            .cmd("rustup --version", "rustup 1.28.2\n");
        assert_eq!(find(&check_rust(&just_below, Os::Macos, MSRV), "rust").level, Level::Error);

        let fine = Fake::default()
            .cmd("rustc --version", "rustc 1.95.0 (59807616e 2026-04-14)\n")
            .cmd("cargo --version", "cargo 1.95.0\n");
        let c = check_rust(&fine, Os::Macos, MSRV);
        assert_eq!(find(&c, "rust").level, Level::Ok);
        assert_eq!(find(&c, "rustup").level, Level::Warn, "Rust ohne rustup ist ein Hinweis");
    }

    /// Installer, Cloud-Setup und Doku nennen dieselbe MSRV wie `rust-version` in Cargo.toml
    /// (den Guide prüft `docs::tests::quickstart_names_the_msrv`). Im veröffentlichten Paket
    /// fehlen die Dateien – dort gibt es nichts zu vergleichen.
    #[test]
    fn msrv_is_the_same_everywhere() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        if !root.join("install.sh").is_file() {
            return;
        }
        let wanted = [
            ("install.sh", format!("MSRV=\"{MSRV}\"")),
            ("install.ps1", format!("$msrv = '{MSRV}'")),
            ("scripts/cloud-setup.sh", format!("MSRV=\"{MSRV}\"")),
            ("AGENTS.md", format!("MSRV {MSRV}")),
            ("docs/ai/cloud-agents.md", format!("stable ≥ {MSRV}")),
        ];
        for (file, needle) in wanted {
            let text = std::fs::read_to_string(root.join(file)).unwrap_or_else(|e| panic!("{file}: {e}"));
            assert!(text.contains(&needle), "{file} nennt nicht „{needle}“ – MSRV überall mitziehen");
        }
    }

    #[test]
    fn macos_without_command_line_tools_is_blocked() {
        let c = check_macos(&Fake::default().failing("xcode-select -p", "unable to get active developer directory"));
        let clt = find(&c, "xcode-clt");
        assert_eq!(clt.level, Level::Error);
        assert_eq!(clt.fix.as_deref(), Some("xcode-select --install"));

        let ok = Fake::default()
            .cmd("xcode-select -p", "/Library/Developer/CommandLineTools\n")
            .file("/Library/Developer/CommandLineTools/usr/bin/clang")
            .cmd("cc --version", "Apple clang version 17\n")
            .cmd("codesign", "")
            .cmd("iconutil", "")
            .cmd("hdiutil info", "")
            .cmd("xcrun --find notarytool", "/x/notarytool\n")
            .cmd(
                "system_profiler SPDisplaysDataType -json",
                r#"{"SPDisplaysDataType":[{"sppci_model":"Apple M1","spdisplays_mtlgpufamilysupport":"spdisplays_metal3"}]}"#,
            );
        let c = check_macos(&ok);
        assert!(c.iter().all(|c| c.level == Level::Ok), "{c:#?}");
        assert_eq!(find(&c, "gpu").detail, "Apple M1 (Metal 3)");

        let license = Fake::default()
            .cmd("xcode-select -p", "/Applications/Xcode.app/Contents/Developer\n")
            .file("/Applications/Xcode.app/Contents/Developer/Toolchains/XcodeDefault.xctoolchain/usr/bin/clang")
            .failing("cc --version", "You have not agreed to the Xcode license agreements.");
        assert_eq!(find(&check_macos(&license), "xcode-clt").fix.as_deref(), Some("sudo xcodebuild -license accept"));
    }

    #[test]
    fn windows_needs_msvc_build_tools() {
        let vswhere = r"C:\Program Files (x86)\Microsoft Visual Studio\Installer\vswhere.exe";
        let base = || {
            Fake::default()
                .cmd("rustc -vV", "rustc 1.95.0\nhost: x86_64-pc-windows-msvc\n")
                .file(r"C:\Windows\System32\d3d12.dll")
                .vulkan("loader\tmissing\n")
        };
        let c = check_windows(&base());
        let msvc = find(&c, "msvc");
        assert_eq!(msvc.level, Level::Error);
        assert!(msvc.fix.as_ref().unwrap().contains("Microsoft.VisualStudio.Workload.VCTools"));

        let with_tools = base().cmd(vswhere, "C:\\BuildTools\n").cmd("powershell", "NVIDIA GeForce RTX 4070\n");
        let c = check_windows(&with_tools);
        assert_eq!(find(&c, "msvc").level, Level::Ok);
        assert_eq!(find(&c, "gpu").detail, "NVIDIA GeForce RTX 4070 – DirectX 12 (Vulkan not installed)");

        let basic = base().cmd(vswhere, "C:\\BuildTools\n").cmd("powershell", "Microsoft Basic Display Adapter\n");
        assert_eq!(find(&check_windows(&basic), "gpu").level, Level::Warn);
    }

    /// `doctor` meldet die Schnittstelle, die velt-shell wirklich nimmt: Vulkan zuerst.
    #[test]
    fn windows_gpu_matches_the_apps_backend_choice() {
        let gpu = |f: Fake| find(&check_windows(&f), "gpu").clone();
        let base = || {
            Fake::default()
                .cmd("rustc -vV", "rustc 1.95.0\nhost: x86_64-pc-windows-msvc\n")
                .file(r"C:\Windows\System32\d3d12.dll")
                .cmd("powershell", "AMD Radeon(TM) Graphics\nNVIDIA GeForce RTX 4070\n")
        };
        let both = "gpu\tdiscrete\t1.3.277\tNVIDIA GeForce RTX 4070\ngpu\tintegrated\t1.3.260\tAMD Radeon(TM) Graphics\ndone\n";
        let c = gpu(base().vulkan(both));
        assert_eq!(c.level, Level::Ok);
        assert_eq!(
            c.detail,
            "AMD Radeon(TM) Graphics – Vulkan 1.3 (Velt prefers Vulkan on Windows); \
             NVIDIA GeForce RTX 4070 stays idle (VELT_GPU=high uses it)"
        );
        assert!(
            gpu(base().vulkan(both).var("VELT_GPU", "high")).detail.starts_with("NVIDIA GeForce RTX 4070 – Vulkan 1.3")
        );
        // WGPU_BACKEND legt fest.
        assert_eq!(
            gpu(base().vulkan(both).var("WGPU_BACKEND", "dx12")).detail,
            "AMD Radeon(TM) Graphics, NVIDIA GeForce RTX 4070 – DirectX 12 (WGPU_BACKEND=dx12)"
        );
        assert!(
            gpu(base().vulkan(both).var("WGPU_BACKEND", "vulkan")).detail.contains("Vulkan 1.3 (WGPU_BACKEND=vulkan)")
        );
        assert_eq!(gpu(base().vulkan(both).var("WGPU_BACKEND", "metal")).level, Level::Error);
        // Ohne brauchbaren Vulkan-Treiber: DirectX 12 mit Grund.
        let soft = gpu(base().vulkan("gpu\tcpu\t1.3.0\tllvmpipe\ndone\n"));
        assert_eq!(
            soft.detail,
            "AMD Radeon(TM) Graphics, NVIDIA GeForce RTX 4070 – DirectX 12 (Vulkan only in software: llvmpipe)"
        );
        assert!(gpu(base().vulkan("instance\t-9\n")).detail.ends_with("DirectX 12 (no Vulkan driver)"));
        assert!(
            gpu(base().vulkan("gpu\tintegrated\t1.0.5\tIntel HD 4000\ndone\n"))
                .detail
                .ends_with("(Vulkan driver too old (1.0))")
        );
        // Abfrage abgestürzt: Warnung mit Ausweg.
        let crashed = Fake {
            vulkan: Some(CmdOut { success: false, stdout: String::new(), stderr: "no answer after 15 s".into() }),
            ..base()
        };
        let c = gpu(crashed);
        assert_eq!(c.level, Level::Warn);
        assert!(c.fix.unwrap().contains("WGPU_BACKEND=dx12"));
    }

    const UBUNTU: &str = "PRETTY_NAME=\"Ubuntu 24.04.1 LTS\"\nID=ubuntu\nID_LIKE=debian\n";

    fn ubuntu_desktop() -> Fake {
        Fake::default()
            .text("/etc/os-release", UBUNTU)
            .cmd("cc --version", "cc (Ubuntu 13.2.0) 13.2.0\n")
            .var("WAYLAND_DISPLAY", "wayland-0")
            .var("DISPLAY", ":0")
            .var("DBUS_SESSION_BUS_ADDRESS", "unix:path=/run/user/1000/bus")
    }

    #[test]
    fn linux_lists_exactly_the_missing_packages() {
        // Nur xkbcommon und Wayland sind da: X11-Teile, Vulkan und EGL fehlen.
        let p = ubuntu_desktop().cmd(
            "ldconfig -p",
            "\tlibxkbcommon.so.0 (libc6,x86-64) => /lib/x86_64-linux-gnu/libxkbcommon.so.0\n\
             \tlibwayland-client.so.0 (libc6,x86-64) => /lib/x86_64-linux-gnu/libwayland-client.so.0\n",
        );
        let c = check_linux(&p);
        assert_eq!(find(&c, "linker").level, Level::Ok);
        let libs = find(&c, "linux-libs");
        assert_eq!(libs.level, Level::Error);
        assert_eq!(
            libs.fix.as_deref(),
            Some("sudo apt install libx11-6 libx11-xcb1 libxcursor1 libxrandr2 libxi6 libxkbcommon-x11-0")
        );
        let gpu = find(&c, "gpu");
        assert_eq!(gpu.level, Level::Error);
        assert_eq!(gpu.fix.as_deref(), Some("sudo apt install libvulkan1 mesa-vulkan-drivers libegl1"));
    }

    #[test]
    fn linux_complete_desktop_is_ready() {
        let all = [XKB.soname, WAYLAND.soname, VULKAN.soname, EGL.soname]
            .into_iter()
            .chain(X11.iter().map(|l| l.soname))
            .map(|s| format!("\t{s} (libc6,x86-64) => /usr/lib/{s}\n"))
            .collect::<String>();
        let p = ubuntu_desktop().cmd("ldconfig -p", &all).dir("/usr/share/vulkan/icd.d", &["radeon_icd.x86_64.json"]);
        let c = check_linux(&p);
        assert!(c.iter().all(|c| c.level == Level::Ok), "{c:#?}");
        assert_eq!(find(&c, "gpu").detail, "Vulkan (1 driver)");
    }

    #[test]
    fn linux_package_names_per_distribution() {
        let fedora = "NAME=Fedora\nID=fedora\nPRETTY_NAME=\"Fedora Linux 41\"\n";
        let arch = "NAME=\"Arch Linux\"\nID=arch\n";
        let mint = "ID=linuxmint\nID_LIKE=\"ubuntu debian\"\n";
        assert_eq!(linux_family(fedora), (Family::Fedora, "Fedora Linux 41".into()));
        assert_eq!(linux_family(UBUNTU), (Family::Debian, "Ubuntu 24.04.1 LTS".into()));
        assert_eq!(linux_family(arch).0, Family::Arch);
        assert_eq!(linux_family(mint).0, Family::Debian);
        assert_eq!(linux_family("ID=nixos\n").0, Family::Other);

        // Kein Compiler, X11-Sitzung, gar keine Bibliotheken – Fedora und Arch.
        let bare = |os_release: &str| {
            Fake::default()
                .text("/etc/os-release", os_release)
                .var("DISPLAY", ":0")
                .var("DBUS_SESSION_BUS_ADDRESS", "x")
        };
        let c = check_linux(&bare(fedora));
        assert_eq!(find(&c, "linker").fix.as_deref(), Some("sudo dnf install gcc"));
        assert_eq!(
            find(&c, "linux-libs").fix.as_deref(),
            Some("sudo dnf install libxkbcommon libX11 libX11-xcb libXcursor libXrandr libXi libxkbcommon-x11")
        );
        let c = check_linux(&bare(arch));
        assert_eq!(find(&c, "linker").fix.as_deref(), Some("sudo pacman -S --needed base-devel"));
        assert_eq!(
            find(&c, "linux-libs").fix.as_deref(),
            Some("sudo pacman -S --needed libxkbcommon libx11 libxcursor libxrandr libxi libxkbcommon-x11"),
            "libx11 nur einmal"
        );
        // Unbekannte Distribution ohne ldconfig (z. B. NixOS): nur ein Hinweis statt Blocker.
        assert_eq!(find(&check_linux(&bare("ID=nixos\n")), "linux-libs").level, Level::Warn);
        // Ohne Bildschirm: Warnung, Bibliotheken für beide Sitzungsarten.
        let headless = check_linux(&Fake::default().text("/etc/os-release", UBUNTU));
        assert_eq!(find(&headless, "display").level, Level::Warn);
        assert!(find(&headless, "linux-libs").detail.contains("libwayland-client.so.0"));
    }

    #[test]
    fn egl_without_vulkan_is_a_warning() {
        let p = ubuntu_desktop()
            .cmd("ldconfig -p", "\tlibEGL.so.1 (libc6,x86-64) => /usr/lib/x86_64-linux-gnu/libEGL.so.1\n");
        let gpu = check_linux(&p).into_iter().find(|c| c.id == "gpu").unwrap();
        assert_eq!(gpu.level, Level::Warn);
        assert_eq!(gpu.fix.as_deref(), Some("sudo apt install libvulkan1 mesa-vulkan-drivers"));
    }

    #[test]
    fn bundle_tools_per_system() {
        let none = Fake::default()
            .var("ProgramFiles(x86)", r"C:\Program Files (x86)")
            .var("LOCALAPPDATA", r"C:\Users\a\AppData\Local");
        let w = check_bundle_tools(&none, Os::Windows).unwrap();
        assert_eq!(w.level, Level::Warn);
        assert_eq!(w.fix.as_deref(), Some("winget install JRSoftware.InnoSetup"));
        let winget = none.file(r"C:\Users\a\AppData\Local\Programs\Inno Setup 6\ISCC.exe");
        assert_eq!(check_bundle_tools(&winget, Os::Windows).unwrap().level, Level::Ok);
        let in_path = Fake::default().cmd("iscc /?", "Inno Setup 6 Command-Line Compiler");
        assert_eq!(check_bundle_tools(&in_path, Os::Windows).unwrap().level, Level::Ok);

        let l = check_bundle_tools(&Fake::default(), Os::Linux).unwrap();
        assert_eq!(l.level, Level::Warn);
        assert!(l.detail.contains(".deb"), "{}", l.detail);
        let tool = Fake::default().cmd("appimagetool --version", "appimagetool, continuous build");
        assert_eq!(check_bundle_tools(&tool, Os::Linux).unwrap().level, Level::Ok);
        assert!(check_bundle_tools(&Fake::default(), Os::Macos).is_none(), "macOS prüft check_macos");
    }

    #[test]
    fn json_report_shape() {
        let checks = vec![
            Check::ok("rust", "Rust", "rustc 1.95.0"),
            Check::error("gpu", "GPU", "kaputt", "reparieren"),
            Check::warn("git", "git", "fehlt", "installieren"),
        ];
        let v = to_json(&checks, "Testsystem");
        assert_eq!(v["ready"], false);
        assert_eq!(v["blockers"], 1);
        assert_eq!(v["warnings"], 1);
        assert_eq!(v["checks"][1]["status"], "error");
        assert_eq!(v["checks"][1]["fix"], "reparieren");
        assert_eq!(v["checks"][0]["fix"], serde_json::Value::Null);
        assert_eq!(v["velt"], env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn path_check_spots_shadowing_binaries() {
        let tmp = env::temp_dir().join(format!("velt-doctor-path-{}", std::process::id()));
        let (os, exe, sep) = if cfg!(windows) { (Os::Windows, "velt.exe", ";") } else { (Os::Linux, "velt", ":") };
        let (a, b) = (tmp.join("a"), tmp.join("b"));
        std::fs::create_dir_all(&a).unwrap();
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(a.join(exe), "").unwrap();
        std::fs::write(b.join(exe), "").unwrap();
        let probe = SystemProbeWithPath(format!("{}{sep}{}", a.display(), b.display()));
        assert_eq!(check_path(&probe, os, Some(a.join(exe))).level, Level::Ok);
        let shadowed = check_path(&probe, os, Some(b.join(exe)));
        assert_eq!(shadowed.level, Level::Warn);
        assert!(shadowed.detail.contains(&a.join(exe).display().to_string()));
        assert_eq!(check_path(&probe, os, Some(tmp.join("c").join(exe))).level, Level::Warn);
        let _ = std::fs::remove_dir_all(&tmp);
    }

    /// Echtes Dateisystem, aber eigener PATH.
    struct SystemProbeWithPath(String);

    impl Probe for SystemProbeWithPath {
        fn run(&self, program: &str, args: &[&str]) -> Option<CmdOut> {
            SystemProbe.run(program, args)
        }
        fn exists(&self, path: &str) -> bool {
            SystemProbe.exists(path)
        }
        fn read(&self, path: &str) -> Option<String> {
            SystemProbe.read(path)
        }
        fn list(&self, dir: &str) -> Vec<String> {
            SystemProbe.list(dir)
        }
        fn env(&self, key: &str) -> Option<String> {
            (key == "PATH").then(|| self.0.clone())
        }
    }
}
