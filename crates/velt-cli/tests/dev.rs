//! `velt dev` räumt hinter sich auf: nach Strg+C (SIGINT), SIGTERM und wenn die App sich selbst
//! beendet, ist die App weg und die Patch-Datei unter `$TMPDIR/velt-devtools/hot/` gelöscht. Getestet mit einer
//! winzigen App ohne Abhängigkeiten (eigener Cargo-Workspace im Temp-Ordner, baut in Sekunden).
#![cfg(unix)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

/// Schreibt ihre PID nach `$TINY_PID_FILE`; mit `TINY_EXIT=1` endet sie sofort (Exit 0),
/// sonst läuft sie, bis sie beendet wird.
const MAIN_RS: &str = r#"fn main() {
    let pid_file = std::env::var("TINY_PID_FILE").expect("TINY_PID_FILE");
    std::fs::write(pid_file, std::process::id().to_string()).expect("PID schreiben");
    if std::env::var_os("TINY_EXIT").is_some() {
        return;
    }
    loop {
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}
"#;

struct Scratch(PathBuf);

impl Scratch {
    fn new(tag: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!("velt-dev-it-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("app/src")).unwrap();
        fs::create_dir_all(dir.join("tmp")).unwrap();
        fs::write(
            dir.join("app/Cargo.toml"),
            "[package]\nname = \"tiny\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n",
        )
        .unwrap();
        fs::write(dir.join("app/src/main.rs"), MAIN_RS).unwrap();
        Scratch(dir)
    }

    fn velt_dev(&self, exit_at_once: bool) -> Child {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_velt"));
        cmd.arg("dev")
            .current_dir(self.0.join("app"))
            .env("TMPDIR", self.0.join("tmp"))
            .env("VELT_DEVTOOLS_DIR", self.0.join("tmp/velt-devtools"))
            .env("TINY_PID_FILE", self.pid_file())
            .env_remove("XDG_RUNTIME_DIR")
            .env_remove("CARGO_TARGET_DIR")
            .env_remove("TINY_EXIT")
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        if exit_at_once {
            cmd.env("TINY_EXIT", "1");
        }
        cmd.spawn().expect("velt dev starten")
    }

    fn pid_file(&self) -> PathBuf {
        self.0.join("app.pid")
    }

    /// Patch-Dateien, die `velt dev` im Temp-Ordner angelegt und nicht gelöscht hat.
    fn leftovers(&self) -> Vec<String> {
        let hot = self.0.join("tmp/velt-devtools/hot");
        let mut out: Vec<String> = fs::read_dir(&hot)
            .map(|rd| {
                rd.flatten()
                    .map(|e| e.file_name().to_string_lossy().into_owned())
                    .filter(|n| n.starts_with("velt-hot-"))
                    .collect()
            })
            .unwrap_or_default();
        // Auch alte Patch-Dateien direkt im Temp-Ordner dürfen nicht liegen bleiben.
        out.extend(
            fs::read_dir(self.0.join("tmp"))
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| n.starts_with("velt-hot-")),
        );
        out
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn wait_for(what: &str, limit: Duration, mut ok: impl FnMut() -> bool) {
    let t0 = Instant::now();
    while !ok() {
        assert!(t0.elapsed() < limit, "Zeitüberschreitung: {what}");
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn wait_exit(child: &mut Child, limit: Duration) -> ExitStatus {
    let t0 = Instant::now();
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            return status;
        }
        if t0.elapsed() > limit {
            let _ = child.kill();
            panic!("velt dev endet nicht");
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn alive(pid: &str) -> bool {
    Command::new("kill").args(["-0", pid]).stderr(Stdio::null()).status().is_ok_and(|s| s.success())
}

fn app_pid(pid_file: &Path) -> String {
    fs::read_to_string(pid_file).unwrap().trim().to_string()
}

#[test]
fn ctrl_c_and_sigterm_stop_the_app_and_remove_the_patch_file() {
    let s = Scratch::new("signal");
    for signal in ["INT", "TERM"] {
        let _ = fs::remove_file(s.pid_file());
        let mut dev = s.velt_dev(false);
        // Erster Lauf baut die App (Sekunden), danach startet sie sofort.
        wait_for("App gestartet", Duration::from_secs(180), || {
            s.pid_file().is_file() && !app_pid(&s.pid_file()).is_empty()
        });
        let patch = s.0.join("tmp/velt-devtools/hot").join(format!("velt-hot-{}.patch", dev.id()));
        assert!(patch.is_file(), "velt dev legt {} an", patch.display());
        let app = app_pid(&s.pid_file());
        assert!(alive(&app));

        Command::new("kill").args([format!("-{signal}"), dev.id().to_string()]).status().unwrap();
        let status = wait_exit(&mut dev, Duration::from_secs(20));
        assert!(status.success(), "SIG{signal}: velt dev endet sauber ({status})");
        assert!(s.leftovers().is_empty(), "SIG{signal}: übrig im Temp-Ordner: {:?}", s.leftovers());
        wait_for("App beendet", Duration::from_secs(5), || !alive(&app));
    }
}

#[test]
fn closing_the_app_ends_velt_dev_and_removes_the_patch_file() {
    let s = Scratch::new("exit");
    let mut dev = s.velt_dev(true);
    let status = wait_exit(&mut dev, Duration::from_secs(180));
    assert!(status.success(), "velt dev endet mit der App ({status})");
    assert!(s.pid_file().is_file(), "die App lief");
    assert!(s.leftovers().is_empty(), "übrig im Temp-Ordner: {:?}", s.leftovers());
}
