//! Projekt-Extras: Dateien aus `crates/velt-cli/templates/project-extras/`, die `velt new` in
//! JEDES neue Projekt schreibt (z. B. AGENTS.md, CI-Workflow, Devcontainer). `build.rs` bettet
//! den Ordner beim Bauen ein – neue Dateien brauchen keinen Code, nur einen Neubau.
//!
//! Der Pfad relativ zum Ordner ist der Pfad im Projekt (auch `.github/…`, `.devcontainer/…`).
//! Platzhalter in Pfad und Inhalt (Inhalt nur bei UTF-8-Text; Binärdateien bleiben unverändert):
//!
//! | Platzhalter          | Beispiel `velt new meine-app` | Beispiel Plugin `velt new kpi` |
//! |----------------------|-------------------------------|--------------------------------|
//! | `{{name}}`           | `meine-app`                   | `kpi`                          |
//! | `{{package_name}}`   | `meine-app` (= Binärname)     | `velt-kpi`                     |
//! | `{{crate_name}}`     | `meine_app` (wie in `use …`)  | `velt_kpi`                     |
//! | `{{velt_version}}`   | `0.2.0` (Version dieser CLI)  | `0.2.0`                        |
//! | `{{template}}`       | `minimal`                     | `plugin`                       |
//! | `{{run}}`            | `cargo run`                   | `cargo run --example demo`     |
//!
//! Unbekannte `{{…}}` – etwa `${{ matrix.os }}` in GitHub-Workflows – bleiben unverändert.
//! Regeln: Extras ersetzen gleichnamige Standarddateien (README.md, AGENTS.md); `.gitignore`
//! wird zusammengeführt (Schutzzeilen wie `/keys` bleiben); `Cargo.toml`, `Cargo.lock` und
//! alles unter `src/` erzeugt das Template selbst – solche Extras werden übersprungen.

use std::collections::HashSet;
use std::fs;
use std::path::Path;

/// Eine eingebettete Datei aus `templates/project-extras/`.
pub struct ExtraTemplate {
    /// Pfad im neuen Projekt, mit `/` getrennt (darf Platzhalter enthalten).
    pub path: &'static str,
    pub bytes: &'static [u8],
    /// Unix-Ausführbit übernehmen.
    pub executable: bool,
}

// `pub static EXTRAS: &[ExtraTemplate]` – von build.rs erzeugt.
include!(concat!(env!("OUT_DIR"), "/project_extras.rs"));

/// Werte für die Platzhalter.
pub struct Vars<'a> {
    pub name: &'a str,
    pub package_name: &'a str,
    pub crate_name: &'a str,
    pub velt_version: &'a str,
    pub template: &'a str,
    /// Startbefehl ohne App-Argumente: `cargo run`, bei UI-Paketen `cargo run --example demo`.
    pub run: &'a str,
}

impl Vars<'_> {
    fn pairs(&self) -> [(&'static str, &str); 6] {
        [
            ("name", self.name),
            ("package_name", self.package_name),
            ("crate_name", self.crate_name),
            ("velt_version", self.velt_version),
            ("template", self.template),
            ("run", self.run),
        ]
    }
}

/// Ersetzt die bekannten `{{schlüssel}}` (ohne Leerzeichen); alles andere bleibt stehen.
pub fn substitute(text: &str, vars: &Vars) -> String {
    let mut out = text.to_string();
    for (key, value) in vars.pairs() {
        out = out.replace(&format!("{{{{{key}}}}}"), value);
    }
    out
}

/// Ergebnis von [`apply`]: geschriebene und übersprungene Pfade (projekt-relativ).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Applied {
    pub written: Vec<String>,
    pub skipped: Vec<String>,
}

/// Diese Dateien gehören dem Template – ein Extra darf sie nie ersetzen.
pub fn is_protected(rel: &str) -> bool {
    matches!(rel, "Cargo.toml" | "Cargo.lock" | "src") || rel.starts_with("src/")
}

/// Nur saubere relative Pfade: keine absoluten, kein `..`, keine Laufwerksbuchstaben.
fn is_safe_rel(rel: &str) -> bool {
    !rel.is_empty()
        && !rel.starts_with('/')
        && !rel.contains('\\')
        && !rel.contains(':')
        && rel.split('/').all(|c| !c.is_empty() && c != "." && c != "..")
}

/// Hängt die Zeilen aus `extra` an, die in `existing` noch fehlen.
fn merge_lines(existing: &str, extra: &str) -> String {
    let have: HashSet<&str> = existing.lines().map(str::trim_end).collect();
    let mut out = existing.to_string();
    for line in extra.lines().map(str::trim_end).filter(|l| !l.is_empty() && !have.contains(l)) {
        if !out.is_empty() && !out.ends_with('\n') {
            out.push('\n');
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// Schreibt `files` nach `dir` (das Projekt existiert schon, die Template-Dateien liegen bereits dort).
pub fn apply(dir: &Path, files: &[ExtraTemplate], vars: &Vars) -> Result<Applied, String> {
    let mut report = Applied::default();
    for file in files {
        let rel = substitute(file.path, vars);
        if !is_safe_rel(&rel) || is_protected(&rel) {
            report.skipped.push(rel);
            continue;
        }
        let target = dir.join(&rel);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("{} anlegen: {e}", parent.display()))?;
        }
        let bytes = match std::str::from_utf8(file.bytes) {
            Ok(text) => {
                let text = substitute(text, vars);
                match (rel.as_str(), fs::read_to_string(&target)) {
                    (".gitignore", Ok(existing)) => merge_lines(&existing, &text),
                    _ => text,
                }
                .into_bytes()
            }
            Err(_) => file.bytes.to_vec(),
        };
        fs::write(&target, bytes).map_err(|e| format!("{} schreiben: {e}", target.display()))?;
        if file.executable {
            set_executable(&target);
        }
        report.written.push(rel);
    }
    Ok(report)
}

/// Ausführbit setzen (z. B. Skripte unter `.devcontainer/`); Windows kennt keins.
#[cfg(unix)]
fn set_executable(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o755));
}

#[cfg(not(unix))]
fn set_executable(_path: &Path) {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extras_walk;
    use std::path::PathBuf;

    const VARS: Vars = Vars {
        name: "meine-app",
        package_name: "meine-app",
        crate_name: "meine_app",
        velt_version: "9.8.7",
        template: "dashboard",
        run: "cargo run",
    };

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(tag: &str) -> TempDir {
            let dir = std::env::temp_dir().join(format!("velt-extras-{tag}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            TempDir(dir)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn substitutes_known_placeholders_only() {
        let src = "# {{name}} ({{package_name}}/{{crate_name}}) v{{velt_version}} {{template}}\n\
                   {{run}} -- --dump-tree -\n\
                   os: ${{ matrix.os }} ${{matrix.os}} {{unbekannt}} {{ name }}";
        assert_eq!(
            substitute(src, &VARS),
            "# meine-app (meine-app/meine_app) v9.8.7 dashboard\n\
             cargo run -- --dump-tree -\n\
             os: ${{ matrix.os }} ${{matrix.os}} {{unbekannt}} {{ name }}"
        );
    }

    #[test]
    fn apply_handles_dot_dirs_binaries_protection_and_gitignore() {
        let tmp = TempDir::new("apply");
        fs::write(tmp.0.join(".gitignore"), "/target\n/keys\n").unwrap();
        fs::write(tmp.0.join("README.md"), "Standard-README\n").unwrap();
        fs::create_dir_all(tmp.0.join("src")).unwrap();
        fs::write(tmp.0.join("src/main.rs"), "fn main() {}\n").unwrap();
        let binary: &[u8] = &[0x89, b'P', b'N', b'G', 0xff, 0xfe, 0x00, b'{', b'{'];
        let files = [
            ExtraTemplate {
                path: ".github/workflows/ci.yml",
                bytes: b"name: {{name}} ${{ runner.os }}\n",
                executable: false,
            },
            ExtraTemplate {
                path: ".devcontainer/devcontainer.json",
                bytes: b"{\"name\": \"{{name}}\"}\n",
                executable: false,
            },
            ExtraTemplate {
                path: ".devcontainer/setup.sh",
                bytes: b"#!/bin/sh\necho {{crate_name}}\n",
                executable: true,
            },
            ExtraTemplate { path: "assets/{{crate_name}}.bin", bytes: binary, executable: false },
            ExtraTemplate { path: "README.md", bytes: b"# {{name}}\n", executable: false },
            ExtraTemplate { path: ".gitignore", bytes: b"/target\n.env\n", executable: false },
            ExtraTemplate { path: "src/main.rs", bytes: b"kaputt", executable: false },
            ExtraTemplate { path: "Cargo.toml", bytes: b"kaputt", executable: false },
            ExtraTemplate { path: "../ausbruch.txt", bytes: b"nein", executable: false },
        ];
        let report = apply(&tmp.0, &files, &VARS).unwrap();
        assert_eq!(
            report.written,
            [
                ".github/workflows/ci.yml",
                ".devcontainer/devcontainer.json",
                ".devcontainer/setup.sh",
                "assets/meine_app.bin",
                "README.md",
                ".gitignore"
            ]
        );
        assert_eq!(report.skipped, ["src/main.rs", "Cargo.toml", "../ausbruch.txt"]);
        let read = |rel: &str| fs::read_to_string(tmp.0.join(rel)).unwrap();
        assert_eq!(read(".github/workflows/ci.yml"), "name: meine-app ${{ runner.os }}\n");
        assert_eq!(read(".devcontainer/devcontainer.json"), "{\"name\": \"meine-app\"}\n");
        assert_eq!(fs::read(tmp.0.join("assets/meine_app.bin")).unwrap(), binary, "Binärdatei unverändert");
        assert_eq!(read("README.md"), "# meine-app\n", "Extras ersetzen Standarddateien");
        assert_eq!(read(".gitignore"), "/target\n/keys\n.env\n", "zusammengeführt, /keys bleibt");
        assert_eq!(read("src/main.rs"), "fn main() {}\n", "Template-Code geschützt");
        assert!(!tmp.0.join("Cargo.toml").exists());
        assert!(!tmp.0.parent().unwrap().join("ausbruch.txt").exists());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(tmp.0.join(".devcontainer/setup.sh")).unwrap().permissions().mode();
            assert_eq!(mode & 0o111, 0o111, "Ausführbit übernommen");
        }
    }

    #[test]
    fn walker_finds_dot_dirs_and_skips_placeholders() {
        let tmp = TempDir::new("walk");
        for rel in [".github/workflows/ci.yml", ".devcontainer/devcontainer.json", "AGENTS.md", "docs/ünïcode.md"] {
            let p = tmp.0.join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, rel).unwrap();
        }
        fs::create_dir_all(tmp.0.join("leer")).unwrap();
        fs::write(tmp.0.join("leer/.gitkeep"), "").unwrap();
        fs::write(tmp.0.join(".gitkeep"), "").unwrap();
        fs::write(tmp.0.join(".DS_Store"), "x").unwrap();
        let rels: Vec<String> = extras_walk::collect(&tmp.0).unwrap().into_iter().map(|f| f.rel).collect();
        assert_eq!(
            rels,
            [".devcontainer/devcontainer.json", ".github/workflows/ci.yml", "AGENTS.md", "docs/ünïcode.md"]
        );
        assert!(extras_walk::collect(&tmp.0.join("gibt-es-nicht")).unwrap().is_empty());
    }

    fn extras_dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/project-extras")
    }

    /// build.rs hat genau das eingebettet, was im Ordner liegt (Pfade, Inhalt, Ausführbit).
    #[test]
    fn embedded_extras_match_the_folder() {
        let on_disk = extras_walk::collect(&extras_dir()).unwrap();
        let embedded: Vec<&str> = EXTRAS.iter().map(|e| e.path).collect();
        let expected: Vec<&str> = on_disk.iter().map(|f| f.rel.as_str()).collect();
        assert_eq!(embedded, expected, "Neubau nötig? (`cargo:rerun-if-changed` in build.rs)");
        for (e, f) in EXTRAS.iter().zip(&on_disk) {
            assert_eq!(e.bytes, fs::read(&f.abs).unwrap().as_slice(), "{}", f.rel);
            assert_eq!(e.executable, f.executable, "{}", f.rel);
        }
    }

    /// Jede eingebettete Datei landet wirklich im Projekt – und bricht das Packen nicht.
    #[test]
    fn embedded_extras_are_usable() {
        for e in EXTRAS {
            let rel = substitute(e.path, &VARS);
            assert!(is_safe_rel(&rel), "unsicherer Pfad in project-extras: {rel}");
            assert!(!is_protected(&rel), "{rel} erzeugt das Template selbst – bitte aus project-extras entfernen");
            // Ein Cargo.toml macht den Ordner für `cargo package` zu einem eigenen Paket:
            // er fehlte dann still in der veröffentlichten CLI.
            assert!(!rel.ends_with("Cargo.toml"), "{rel}: Cargo.toml in project-extras bricht `cargo package`");
        }
        let tmp = TempDir::new("roundtrip");
        let report = apply(&tmp.0, EXTRAS, &VARS).unwrap();
        assert_eq!(report.written.len(), EXTRAS.len());
        for rel in &report.written {
            if let Ok(text) = fs::read_to_string(tmp.0.join(rel)) {
                for (key, _) in VARS.pairs() {
                    assert!(!text.contains(&format!("{{{{{key}}}}}")), "{rel}: Platzhalter {key} nicht ersetzt");
                }
            }
        }
    }

    /// Die Extras sind englisch und werben nicht mehr für die alten Spickzettel-Themen
    /// (`velt docs chart` …) – die heißen jetzt `velt docs --quick <thema>`.
    #[test]
    fn extras_advertise_current_commands_only() {
        for e in EXTRAS {
            let Ok(text) = std::str::from_utf8(e.bytes) else { continue };
            for old in ["velt docs [", "velt docs chart", "velt docs theme", "velt docs modal", "velt docs cloud"] {
                assert!(!text.contains(old), "{}: veraltet `{old}`", e.path);
            }
        }
        let agents = EXTRAS.iter().find(|e| e.path == "AGENTS.md").expect("AGENTS.md in project-extras");
        let agents = std::str::from_utf8(agents.bytes).unwrap();
        for want in ["velt docs --search", "velt devtools", ".mcp.json", "{{run}} -- --screenshot"] {
            assert!(agents.contains(want), "AGENTS.md: `{want}` fehlt");
        }
        assert!(EXTRAS.iter().any(|e| e.path == "CLAUDE.md"));
    }
}
