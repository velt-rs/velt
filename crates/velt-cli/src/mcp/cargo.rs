//! Cargo für `velt mcp`: bauen und testen mit knappen, maschinenlesbaren Ergebnissen
//! (Fehler als `datei:zeile:spalte`, ausführbare Datei, Test-Zusammenfassung).

use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;

use serde_json::Value;

/// Ein Compiler-Befund.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Diag {
    pub level: String,
    pub message: String,
    /// `src/main.rs:12:5`
    pub at: Option<String>,
    /// Vollständige Compiler-Ausgabe mit Codeausschnitt.
    pub rendered: String,
}

#[derive(Debug, Default)]
pub(crate) struct Report {
    /// Kompilieren gelungen (`build-finished`).
    pub ok: bool,
    /// Cargo mit Exit-Code 0 beendet (bei `cargo test`: auch alle Tests grün).
    pub exit_ok: bool,
    pub errors: Vec<Diag>,
    pub warnings: Vec<Diag>,
    /// (Ziel-Name, ausführbare Datei)
    pub executables: Vec<(String, PathBuf)>,
    pub secs: f32,
    /// Zeilen, die kein Cargo-JSON waren (Test-Ausgabe, Cargo-Fehler auf stderr).
    pub text: Vec<String>,
}

/// Eine Zeile `--message-format=json` auswerten.
fn take_message(v: &Value, r: &mut Report) {
    match v.get("reason").and_then(Value::as_str) {
        Some("compiler-message") => {
            let Some(m) = v.get("message") else { return };
            let level = m.get("level").and_then(Value::as_str).unwrap_or("").to_string();
            let message = m.get("message").and_then(Value::as_str).unwrap_or("").to_string();
            let spans = m.get("spans").and_then(Value::as_array);
            let primary = spans.and_then(|s| {
                s.iter().find(|sp| sp.get("is_primary").and_then(Value::as_bool) == Some(true)).or(s.first())
            });
            let at = primary.map(|sp| {
                format!(
                    "{}:{}:{}",
                    sp.get("file_name").and_then(Value::as_str).unwrap_or("?"),
                    sp.get("line_start").and_then(Value::as_u64).unwrap_or(0),
                    sp.get("column_start").and_then(Value::as_u64).unwrap_or(0)
                )
            });
            // Sammelmeldungen ohne Ort („aborting due to …“, „3 warnings emitted“) bringen nichts.
            if at.is_none() && (message.starts_with("aborting due to") || message.contains("warnings emitted")) {
                return;
            }
            if at.is_none() && message.contains("warning emitted") {
                return;
            }
            let rendered = m.get("rendered").and_then(Value::as_str).unwrap_or(&message).trim_end().to_string();
            let d = Diag { level: level.clone(), message, at, rendered };
            // Derselbe Befund kommt bei mehreren Zielen (lib + bin + test) mehrfach.
            let list = match level.as_str() {
                "error" | "error: internal compiler error" => &mut r.errors,
                "warning" => &mut r.warnings,
                _ => return,
            };
            if !list.contains(&d) {
                list.push(d);
            }
        }
        Some("compiler-artifact") => {
            if let Some(exe) = v.get("executable").and_then(Value::as_str) {
                let name = v.pointer("/target/name").and_then(Value::as_str).unwrap_or("").to_string();
                r.executables.push((name, PathBuf::from(exe)));
            }
        }
        Some("build-finished") => r.ok = v.get("success").and_then(Value::as_bool).unwrap_or(false),
        _ => {}
    }
}

/// `cargo <args> --message-format=json-render-diagnostics` im Ordner `dir` ausführen.
pub(crate) fn run(dir: &Path, args: &[String]) -> Result<Report, String> {
    let t0 = Instant::now();
    let mut cmd = Command::new(cargo_bin());
    cmd.args(args)
        .current_dir(dir)
        .env("CARGO_TERM_COLOR", "never")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().map_err(|e| spawn_error("cargo", e))?;
    let stderr = child.stderr.take();
    // stderr parallel lesen, sonst blockiert Cargo bei vollem Puffer.
    let err_reader = std::thread::spawn(move || {
        let mut s = String::new();
        if let Some(mut e) = stderr {
            let _ = e.read_to_string(&mut s);
        }
        s
    });
    let mut r = Report::default();
    let mut build_finished = false;
    if let Some(out) = child.stdout.take() {
        let mut reader = BufReader::new(out);
        let mut raw = Vec::new();
        while let Ok(Some(_)) = crate::limit::read_line_limited(&mut reader, &mut raw, 1 << 20) {
            let line = String::from_utf8_lossy(&raw);
            let line = line.trim_end_matches(['\r', '\n']);
            match serde_json::from_str::<Value>(line) {
                Ok(v) if v.get("reason").is_some() => {
                    build_finished |= v.get("reason").and_then(Value::as_str) == Some("build-finished");
                    take_message(&v, &mut r);
                }
                _ => r.text.push(line.to_string()),
            }
        }
    }
    let status = child.wait().map_err(|e| e.to_string())?;
    let err_text = err_reader.join().unwrap_or_default();
    for l in err_text.lines() {
        let t = l.trim();
        // Fortschritt („Compiling …“) ist nur Lärm.
        if t.is_empty()
            || [
                "Compiling ",
                "Checking ",
                "Finished ",
                "Running ",
                "Blocking ",
                "Fresh ",
                "Locking ",
                "Updating ",
                "Downloaded ",
                "Downloading ",
            ]
            .iter()
            .any(|p| t.starts_with(p))
        {
            continue;
        }
        r.text.push(l.to_string());
    }
    r.exit_ok = status.success();
    if !build_finished {
        r.ok = r.exit_ok;
    }
    r.secs = t0.elapsed().as_secs_f32();
    Ok(r)
}

/// `$CARGO`, sonst `cargo` aus dem PATH, sonst `~/.cargo/bin/cargo` (MCP-Clients starten Server
/// oft mit schmalem PATH).
fn cargo_bin() -> PathBuf {
    if let Some(c) = std::env::var_os("CARGO").filter(|c| !c.is_empty()) {
        return PathBuf::from(c);
    }
    let exe = if cfg!(windows) { "cargo.exe" } else { "cargo" };
    let on_path = std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(exe).is_file()));
    if !on_path {
        let home = std::env::var_os("CARGO_HOME").map(PathBuf::from).or_else(|| {
            std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
                .map(|h| PathBuf::from(h).join(".cargo"))
        });
        if let Some(c) = home.map(|h| h.join("bin").join(exe)).filter(|c| c.is_file()) {
            return c;
        }
    }
    PathBuf::from("cargo")
}

fn spawn_error(what: &str, e: std::io::Error) -> String {
    if e.kind() == std::io::ErrorKind::NotFound {
        format!("{what}: cargo not found – install Rust (https://rustup.rs) or set CARGO=/path/to/cargo for velt mcp")
    } else {
        format!("{what}: {e}")
    }
}

/// Kurzfassung der Befunde: Fehler mit Codeausschnitt, Warnungen einzeilig.
pub(crate) fn summarize(r: &Report, max_errors: usize, max_warnings: usize) -> String {
    let mut s = String::new();
    for d in r.errors.iter().take(max_errors) {
        s.push_str(&clip(&d.rendered, 2000));
        s.push_str("\n\n");
    }
    if r.errors.len() > max_errors {
        s.push_str(&format!("… {} more errors\n", r.errors.len() - max_errors));
    }
    if !r.warnings.is_empty() {
        s.push_str(&format!("{} warning(s):\n", r.warnings.len()));
        for d in r.warnings.iter().take(max_warnings) {
            s.push_str(&format!("  {} {}\n", d.at.as_deref().unwrap_or("?"), d.message));
        }
        if r.warnings.len() > max_warnings {
            s.push_str(&format!("  … {} more\n", r.warnings.len() - max_warnings));
        }
    }
    s
}

pub(crate) fn clip(s: &str, max: usize) -> String {
    if s.len() <= max {
        return s.to_string();
    }
    let mut end = max;
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}…", &s[..end])
}

/// Ergebnis von `cargo test`, aus der Textausgabe der Test-Binaries gelesen.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct TestSummary {
    pub passed: u64,
    pub failed: u64,
    pub ignored: u64,
    pub failing: Vec<String>,
    /// Abschnitte `---- name stdout ----` (Panic-Meldungen der fehlgeschlagenen Tests).
    pub details: Vec<String>,
}

pub(crate) fn parse_tests(lines: &[String]) -> TestSummary {
    let mut t = TestSummary::default();
    let mut section: Option<String> = None;
    for line in lines {
        let l = line.trim_end();
        if let Some(rest) = l.strip_prefix("test result: ") {
            let count = |what: &str| -> u64 {
                // „FAILED. 2 passed; 1 failed; …“ – die Zahl steht direkt vor dem Wort.
                rest.split(';')
                    .find_map(|p| {
                        p.trim().strip_suffix(what).and_then(|n| n.split_whitespace().last()?.parse::<u64>().ok())
                    })
                    .unwrap_or(0)
            };
            t.passed += count(" passed");
            t.failed += count(" failed");
            t.ignored += count(" ignored");
            continue;
        }
        if let Some(name) = l.strip_prefix("test ").and_then(|r| r.strip_suffix(" ... FAILED")) {
            t.failing.push(name.to_string());
            continue;
        }
        if l.starts_with("---- ") && l.ends_with(" ----") {
            if let Some(s) = section.take() {
                t.details.push(s);
            }
            section = Some(format!("{l}\n"));
            continue;
        }
        if let Some(s) = section.as_mut() {
            if l == "failures:" || l.starts_with("test result:") {
                t.details.push(section.take().unwrap_or_default());
                continue;
            }
            if s.len() < 4000 {
                s.push_str(l);
                s.push('\n');
            }
        }
    }
    if let Some(s) = section {
        t.details.push(s);
    }
    t
}

/// Ein startbares Ziel: ein Binary – oder bei UI-Paketen ohne Binary (`velt new --template
/// plugin`) ein Beispiel wie `examples/demo.rs`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Runnable {
    pub package: String,
    pub name: String,
    pub example: bool,
}

impl Runnable {
    /// `-p <paket> --bin <name>` bzw. `-p <paket> --example <name>`.
    pub fn cargo_args(&self) -> [String; 4] {
        let kind = if self.example { "--example" } else { "--bin" };
        ["-p".into(), self.package.clone(), kind.into(), self.name.clone()]
    }
}

/// Binaries und Beispiele des Projekts (`cargo metadata`).
pub(crate) fn runnables(dir: &Path) -> Result<Vec<Runnable>, String> {
    let out = Command::new(cargo_bin())
        .args(["metadata", "--no-deps", "--format-version", "1"])
        .current_dir(dir)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| spawn_error("cargo metadata", e))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(format!("cargo metadata in {} fehlgeschlagen: {}", dir.display(), err.trim()));
    }
    let v: Value = serde_json::from_slice(&out.stdout).map_err(|e| format!("cargo metadata: {e}"))?;
    Ok(runnables_in(&v))
}

fn runnables_in(metadata: &Value) -> Vec<Runnable> {
    let mut out = Vec::new();
    for p in metadata.get("packages").and_then(Value::as_array).into_iter().flatten() {
        let pkg = p.get("name").and_then(Value::as_str).unwrap_or("");
        for t in p.get("targets").and_then(Value::as_array).into_iter().flatten() {
            let kind = |k: &str| t.get("kind").and_then(Value::as_array).is_some_and(|ks| ks.iter().any(|x| x == k));
            let (bin, example) = (kind("bin"), kind("example"));
            if (bin || example)
                && let Some(name) = t.get("name").and_then(Value::as_str)
            {
                out.push(Runnable { package: pkg.to_string(), name: name.to_string(), example: !bin });
            }
        }
    }
    out
}

/// Welches Ziel? `want` (Binary-, Paket- oder Beispielname), sonst das Binary des Pakets im
/// Ordner, sonst das einzige Binary – und ohne jedes Binary die Demo (`examples/demo.rs`).
pub(crate) fn pick_binary(dir: &Path, want: Option<&str>) -> Result<Runnable, String> {
    choose(&runnables(dir)?, package_name(dir).as_deref(), want, dir)
}

fn choose(all: &[Runnable], pkg: Option<&str>, want: Option<&str>, dir: &Path) -> Result<Runnable, String> {
    let (bins, examples): (Vec<&Runnable>, Vec<&Runnable>) = all.iter().partition(|r| !r.example);
    let names = || bins.iter().map(|r| r.name.as_str()).collect::<Vec<_>>().join(", ");
    if let Some(w) = want {
        return bins
            .iter()
            .find(|r| r.name == w)
            .or_else(|| bins.iter().find(|r| r.package == w))
            .or_else(|| examples.iter().find(|r| r.name == w))
            .map(|r| (*r).clone())
            .ok_or_else(|| format!("no binary '{w}' in {} – available: {}", dir.display(), names()));
    }
    if let Some(pkg) = pkg
        && let Some(found) =
            bins.iter().find(|r| r.package == pkg && r.name == pkg).or_else(|| bins.iter().find(|r| r.package == pkg))
    {
        return Ok((*found).clone());
    }
    match bins.as_slice() {
        [one] => Ok((*one).clone()),
        [] => {
            // UI-Paket ohne Binary: die Demo, sonst das einzige Beispiel.
            let demo = examples.iter().find(|r| r.name == "demo").or(match examples.as_slice() {
                [one] => Some(one),
                _ => None,
            });
            demo.map(|r| (*r).clone())
                .ok_or_else(|| format!("no binary target in {} – is this a Velt app?", dir.display()))
        }
        _ => Err(format!("several apps in {} – choose one with \"bin\": {}", dir.display(), names())),
    }
}

/// `[package] name` aus `dir/Cargo.toml`.
fn package_name(dir: &Path) -> Option<String> {
    let src = std::fs::read_to_string(dir.join("Cargo.toml")).ok()?;
    let mut in_pkg = false;
    for line in src.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            in_pkg = t == "[package]";
            continue;
        }
        if in_pkg && let Some(rest) = t.strip_prefix("name") {
            let v = rest.trim_start().strip_prefix('=')?.trim().trim_matches('"');
            return (!v.is_empty()).then(|| v.to_string());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn compiler_messages_and_artifacts() {
        let mut r = Report::default();
        take_message(
            &json!({"reason":"compiler-message","message":{"level":"error","message":"cannot find value `x`",
                "spans":[{"file_name":"src/main.rs","line_start":3,"column_start":9,"is_primary":true}],
                "rendered":"error[E0425]: cannot find value `x`\n --> src/main.rs:3:9\n"}}),
            &mut r,
        );
        take_message(
            &json!({"reason":"compiler-message","message":{"level":"error","message":"aborting due to 1 previous error","spans":[]}}),
            &mut r,
        );
        take_message(
            &json!({"reason":"compiler-artifact","target":{"name":"demo"},"executable":"/p/target/debug/demo"}),
            &mut r,
        );
        take_message(&json!({"reason":"build-finished","success":false}), &mut r);
        assert_eq!(r.errors.len(), 1);
        assert_eq!(r.errors[0].at.as_deref(), Some("src/main.rs:3:9"));
        assert_eq!(r.executables, vec![("demo".to_string(), PathBuf::from("/p/target/debug/demo"))]);
        assert!(!r.ok);
        assert!(summarize(&r, 5, 5).contains("E0425"));
    }

    #[test]
    fn test_output() {
        let lines: Vec<String> =
            "running 3 tests\ntest a ... ok\ntest b::c ... FAILED\n\nfailures:\n\n---- b::c stdout ----\n\
             thread 'b::c' panicked at src/lib.rs:9:5:\nassertion failed\n\nfailures:\n    b::c\n\n\
             test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out\n\
             test result: ok. 4 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out"
                .lines()
                .map(String::from)
                .collect();
        let t = parse_tests(&lines);
        assert_eq!((t.passed, t.failed, t.ignored), (6, 1, 1));
        assert_eq!(t.failing, vec!["b::c".to_string()]);
        assert_eq!(t.details.len(), 1);
        assert!(t.details[0].contains("assertion failed"), "{:?}", t.details);
    }

    #[test]
    fn clipping_respects_char_boundaries() {
        assert_eq!(clip("äöü", 3), "ä…");
        assert_eq!(clip("abc", 10), "abc");
    }

    #[test]
    fn apps_first_then_the_demo_of_a_ui_package() {
        let meta = |targets: Value| json!({"packages": [{"name": "velt-kpi", "targets": targets}]});
        let dir = Path::new("/p");
        // UI-Paket (`velt new --template plugin`): nur lib + examples/demo.rs.
        let plugin = runnables_in(&meta(json!([
            {"name": "velt_kpi", "kind": ["lib"]},
            {"name": "demo", "kind": ["example"]},
            {"name": "other", "kind": ["example"]}
        ])));
        let demo = choose(&plugin, Some("velt-kpi"), None, dir).unwrap();
        assert_eq!(demo, Runnable { package: "velt-kpi".into(), name: "demo".into(), example: true });
        assert_eq!(demo.cargo_args(), ["-p", "velt-kpi", "--example", "demo"]);
        assert_eq!(choose(&plugin, None, Some("other"), dir).unwrap().name, "other");
        // Mit Binary gewinnt das Binary; Beispiele nur auf ausdrücklichen Wunsch.
        let app = runnables_in(&meta(json!([
            {"name": "velt-kpi", "kind": ["bin"]},
            {"name": "demo", "kind": ["example"]}
        ])));
        let bin = choose(&app, Some("velt-kpi"), None, dir).unwrap();
        assert!(!bin.example && bin.cargo_args()[2] == "--bin");
        assert!(choose(&app, None, Some("demo"), dir).unwrap().example);
        assert!(choose(&[], None, None, dir).unwrap_err().contains("no binary target"));
    }
}
