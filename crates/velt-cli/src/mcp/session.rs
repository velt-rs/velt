//! Die App hinter `velt mcp`: an ein laufendes Fenster des Projekts (`velt dev`) andocken oder
//! selbst eine Instanz starten – mit Fenster oder headless – und deren Ausgabe mitschreiben.

use std::collections::VecDeque;
use std::io::{BufReader, Read};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::devtools_cli::{self, AppInfo, Client};

/// So lange darf eine frisch gestartete App bis zu ihrem Devtools-Endpunkt brauchen.
const START_TIMEOUT: Duration = Duration::from_secs(120);
/// Mitgeschriebene Ausgabezeilen (stdout + stderr) einer selbst gestarteten App.
const OUTPUT_LINES: usize = 2000;

#[derive(Default)]
struct OutputBuf {
    lines: VecDeque<(u64, String)>,
    next: u64,
}

pub(crate) struct Session {
    pub client: Client,
    child: Option<Child>,
    output: Arc<Mutex<OutputBuf>>,
    /// Bis hierhin hat `velt_logs` die Prozessausgabe schon gezeigt.
    shown: u64,
}

/// Ist ein Bildschirm da? (Linux ohne X11/Wayland → headless)
pub(crate) fn display_available() -> bool {
    if cfg!(any(target_os = "macos", windows)) {
        return true;
    }
    ["DISPLAY", "WAYLAND_DISPLAY"].iter().any(|v| std::env::var_os(v).is_some_and(|s| !s.is_empty()))
}

impl Session {
    /// Eine laufende App dieses Projekts (z. B. das `velt dev`-Fenster) – bevorzugt `velt dev`.
    pub fn attach(project: &Path, bin: Option<&str>) -> Result<Option<Session>, String> {
        let mut apps: Vec<AppInfo> = devtools_cli::discover()?
            .into_iter()
            .filter(|a| a.belongs_to(project))
            .filter(|a| bin.is_none_or(|b| exe_name(&a.exe) == b))
            .collect();
        apps.sort_by_key(|a| (!a.dev, std::cmp::Reverse(a.started)));
        for app in apps {
            if let Ok(mut client) = Client::connect(app)
                && client.call(json!({"cmd": "ping"}), Some(Duration::from_secs(5))).is_ok()
            {
                return Ok(Some(Session { client, child: None, output: Arc::default(), shown: 0 }));
            }
        }
        Ok(None)
    }

    /// Startet `exe` mit Devtools (headless ohne Fenster) und verbindet sich.
    pub fn start(project: &Path, exe: &Path, args: &[String], headless: bool) -> Result<Session, String> {
        let mut cmd = Command::new(exe);
        cmd.args(args)
            .current_dir(project)
            .env("VELT_DEVTOOLS", "1")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if headless {
            cmd.env("VELT_HEADLESS", "1");
        } else {
            cmd.env_remove("VELT_HEADLESS");
        }
        let mut child = cmd.spawn().map_err(|e| format!("{} not startable: {e}", exe.display()))?;
        let output: Arc<Mutex<OutputBuf>> = Arc::default();
        if let Some(out) = child.stdout.take() {
            capture(out, output.clone(), "");
        }
        if let Some(err) = child.stderr.take() {
            capture(err, output.clone(), "");
        }
        let pid = child.id();
        let info = {
            let mut check = || match child.try_wait() {
                Ok(Some(status)) => Err(format!("the app exited during startup ({status}).{}", tail_text(&output, 40))),
                _ => Ok(()),
            };
            devtools_cli::wait_for_pid(pid, START_TIMEOUT, &mut check)
        };
        let info = match info {
            Ok(i) => i,
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(e);
            }
        };
        let client = match Client::connect(info) {
            Ok(c) => c,
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(e);
            }
        };
        Ok(Session { client, child: Some(child), output, shown: 0 })
    }

    pub fn started_by_us(&self) -> bool {
        self.child.is_some()
    }

    /// `Err` mit Exit-Code und letzter Ausgabe, wenn die selbst gestartete App nicht mehr läuft.
    pub fn check_alive(&mut self) -> Result<(), String> {
        if let Some(child) = &mut self.child
            && let Ok(Some(status)) = child.try_wait()
        {
            return Err(format!("the app is no longer running ({status}).{}", tail_text(&self.output, 40)));
        }
        Ok(())
    }

    /// Befehl schicken. `Err` = Verbindung/Prozess weg (Text erklärt warum).
    pub fn call(&mut self, req: Value, timeout: Option<Duration>) -> Result<Value, String> {
        match self.client.call(req, timeout) {
            Ok(v) => Ok(v),
            Err(e) => {
                // Kurz warten: ein abstürzender Prozess braucht einen Moment bis zum Exit.
                std::thread::sleep(Duration::from_millis(150));
                self.check_alive()?;
                Err(e)
            }
        }
    }

    /// Neue Prozessausgabe seit dem letzten Aufruf (höchstens `max` Zeilen, die neuesten).
    pub fn new_output(&mut self, max: usize) -> (Vec<String>, usize) {
        let buf = self.output.lock().unwrap_or_else(|e| e.into_inner());
        let fresh: Vec<&(u64, String)> = buf.lines.iter().filter(|(n, _)| *n >= self.shown).collect();
        let skipped = fresh.len().saturating_sub(max);
        let lines = fresh.iter().skip(skipped).map(|(_, l)| l.clone()).collect();
        self.shown = buf.next;
        (lines, skipped)
    }

    /// Beenden (selbst gestartet) bzw. abkoppeln (angedockt; mit `quit` auch beenden).
    pub fn stop(mut self, quit_attached: bool) -> String {
        let ours = self.child.is_some();
        if !ours && !quit_attached {
            return format!(
                "detached from '{}' (PID {}); the window keeps running",
                self.client.app.app, self.client.app.pid
            );
        }
        let _ = self.client.call(json!({"cmd": "quit"}), Some(Duration::from_secs(3)));
        if let Some(mut child) = self.child.take() {
            let t0 = Instant::now();
            loop {
                match child.try_wait() {
                    Ok(Some(_)) => break,
                    _ if t0.elapsed() > Duration::from_secs(3) => {
                        let _ = child.kill();
                        let _ = child.wait();
                        break;
                    }
                    _ => std::thread::sleep(Duration::from_millis(50)),
                }
            }
        }
        format!("stopped '{}' (PID {})", self.client.app.app, self.client.app.pid)
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        // Selbst gestartete Apps nicht verwaist zurücklassen.
        if let Some(mut child) = self.child.take() {
            let _ = self.client.call(json!({"cmd": "quit"}), Some(Duration::from_secs(2)));
            let t0 = Instant::now();
            while t0.elapsed() < Duration::from_secs(2) {
                if let Ok(Some(_)) = child.try_wait() {
                    return;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

fn capture(stream: impl Read + Send + 'static, buf: Arc<Mutex<OutputBuf>>, prefix: &'static str) {
    std::thread::spawn(move || {
        let mut reader = BufReader::new(stream);
        let mut raw = Vec::new();
        while let Ok(Some(_)) = crate::limit::read_line_limited(&mut reader, &mut raw, 64 << 10) {
            let line = String::from_utf8_lossy(&raw);
            let line = line.trim_end_matches(['\r', '\n']);
            let mut b = buf.lock().unwrap_or_else(|e| e.into_inner());
            let n = b.next;
            b.next += 1;
            b.lines.push_back((n, format!("{prefix}{line}")));
            if b.lines.len() > OUTPUT_LINES {
                b.lines.pop_front();
            }
        }
    });
}

/// Die letzten `n` Ausgabezeilen als Anhang für Fehlermeldungen.
fn tail_text(buf: &Arc<Mutex<OutputBuf>>, n: usize) -> String {
    let b = buf.lock().unwrap_or_else(|e| e.into_inner());
    if b.lines.is_empty() {
        return String::new();
    }
    let skip = b.lines.len().saturating_sub(n);
    let lines: Vec<&str> = b.lines.iter().skip(skip).map(|(_, l)| l.as_str()).collect();
    format!("\nLast output:\n{}", lines.join("\n"))
}

fn exe_name(exe: &str) -> String {
    Path::new(exe).file_stem().and_then(|s| s.to_str()).unwrap_or("").to_string()
}
