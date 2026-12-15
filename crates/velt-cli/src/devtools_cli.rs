//! `velt devtools <befehl>` – eine laufende Velt-App sehen und steuern (Fenster oder headless).
//!
//! Die App braucht eingeschaltete Devtools: `velt dev`, `VELT_DEVTOOLS=1` oder `VELT_HEADLESS=1`.
//! Gefunden wird sie über ihre Entdeckungsdatei (PID, Endpunkt, Token) im privaten Verzeichnis
//! aus [`velt_core::devtools::discovery_dir`]. Derselbe Client dient `velt mcp`.
//!
//! Exit-Codes: `0` erledigt, `1` Befehl fehlgeschlagen (Element fehlt, Zeitlimit …),
//! `2` Aufruf- oder Verbindungsfehler (keine App gefunden, falsche Argumente).

use std::io::{self, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use serde_json::{Map, Value, json};
use velt_core::devtools as disc;

// ====================================================================== Entdeckung

/// Eine laufende App mit Devtools (aus ihrer Entdeckungsdatei).
#[derive(Clone, Debug)]
pub(crate) struct AppInfo {
    pub pid: u32,
    pub app: String,
    pub exe: String,
    pub cwd: String,
    pub endpoint: String,
    token: String,
    pub headless: bool,
    /// Gestartet von `velt dev` (Hot-Patch aktiv).
    pub dev: bool,
    pub started: u64,
    file: PathBuf,
}

impl AppInfo {
    fn parse(file: &Path, text: &str) -> Option<AppInfo> {
        let v: Value = serde_json::from_str(text).ok()?;
        let s = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or_default().to_string();
        Some(AppInfo {
            pid: u32::try_from(v.get("pid")?.as_u64()?).ok()?,
            app: s("app"),
            exe: s("exe"),
            cwd: s("cwd"),
            endpoint: v.get("endpoint")?.as_str()?.to_string(),
            token: v.get("token")?.as_str()?.to_string(),
            headless: v.get("headless").and_then(Value::as_bool).unwrap_or(false),
            dev: v.get("dev").and_then(Value::as_bool).unwrap_or(false),
            started: v.get("started").and_then(Value::as_u64).unwrap_or(0),
            file: file.to_path_buf(),
        })
    }

    /// Für Ausgaben – ohne Token.
    pub fn to_json(&self) -> Value {
        json!({
            "pid": self.pid,
            "app": self.app,
            "mode": if self.headless { "headless" } else { "window" },
            "dev": self.dev,
            "endpoint": self.endpoint,
            "exe": self.exe,
            "cwd": self.cwd,
        })
    }

    /// Gehört die App zum Projekt `dir`? (dort gestartet oder Binary unter `dir`)
    pub fn belongs_to(&self, dir: &Path) -> bool {
        // Wörtlich und aufgelöst vergleichen (macOS: /var → /private/var, Symlinks).
        let forms = |p: &Path| [p.to_path_buf(), p.canonicalize().unwrap_or_else(|_| p.to_path_buf())];
        let dirs = forms(dir);
        let cwd = (!self.cwd.is_empty()).then(|| forms(Path::new(&self.cwd)));
        let exe = (!self.exe.is_empty()).then(|| forms(Path::new(&self.exe)));
        dirs.iter().any(|d| {
            cwd.as_ref().is_some_and(|c| c.iter().any(|c| c == d))
                || exe.as_ref().is_some_and(|e| e.iter().any(|e| e.starts_with(d)))
        })
    }
}

/// Alle erreichbaren Apps, neueste zuerst. Verwaiste Dateien (Prozess weg) werden aufgeräumt.
pub(crate) fn discover() -> Result<Vec<AppInfo>, String> {
    let dir = disc::discovery_dir();
    if !dir.exists() {
        return Ok(Vec::new());
    }
    // Fremdes oder offenes Verzeichnis: lieber nichts lesen als einem untergeschobenen Socket Befehle schicken.
    disc::ensure_private_dir(&dir).map_err(|e| format!("Devtools-Verzeichnis {}: {e}", dir.display()))?;
    let mut apps = Vec::new();
    let entries = std::fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let Some(info) = std::fs::read_to_string(&path).ok().and_then(|t| AppInfo::parse(&path, &t)) else {
            continue;
        };
        match Stream::connect(&info.endpoint) {
            Ok(_) => apps.push(info),
            Err(e) if matches!(e.kind(), io::ErrorKind::ConnectionRefused | io::ErrorKind::NotFound) => {
                remove_stale(&info)
            }
            Err(_) => apps.push(info),
        }
    }
    apps.sort_by_key(|a| std::cmp::Reverse(a.started));
    Ok(apps)
}

fn remove_stale(info: &AppInfo) {
    let _ = std::fs::remove_file(&info.file);
    if let Some(sock) = info.endpoint.strip_prefix("unix:") {
        let _ = std::fs::remove_file(sock);
    }
}

/// Wartet, bis die App mit `pid` ihren Endpunkt meldet (frisch gestartet).
pub(crate) fn wait_for_pid(
    pid: u32,
    timeout: Duration,
    mut alive: impl FnMut() -> Result<(), String>,
) -> Result<AppInfo, String> {
    let start = std::time::Instant::now();
    loop {
        alive()?;
        let file = disc::discovery_file(&disc::discovery_dir(), pid);
        if let Some(info) = std::fs::read_to_string(&file).ok().and_then(|t| AppInfo::parse(&file, &t)) {
            return Ok(info);
        }
        if start.elapsed() > timeout {
            return Err(format!(
                "Die App (PID {pid}) hat nach {} s keinen Devtools-Endpunkt gemeldet",
                timeout.as_secs()
            ));
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

// ====================================================================== Verbindung

enum Stream {
    #[cfg(unix)]
    Unix(std::os::unix::net::UnixStream),
    Tcp(std::net::TcpStream),
}

impl Stream {
    fn connect(endpoint: &str) -> io::Result<Stream> {
        if let Some(path) = endpoint.strip_prefix("unix:") {
            #[cfg(unix)]
            return std::os::unix::net::UnixStream::connect(path).map(Stream::Unix);
            #[cfg(not(unix))]
            return Err(io::Error::new(io::ErrorKind::Unsupported, format!("Unix-Socket {path} hier nicht nutzbar")));
        }
        if let Some(addr) = endpoint.strip_prefix("tcp:") {
            let addr: std::net::SocketAddr =
                addr.parse().map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "Endpunkt ungültig"))?;
            // Nur lokal – eine Entdeckungsdatei darf uns nie ins Netz schicken.
            if !addr.ip().is_loopback() {
                return Err(io::Error::new(io::ErrorKind::PermissionDenied, "nur lokale Endpunkte (127.0.0.1)"));
            }
            return std::net::TcpStream::connect_timeout(&addr, Duration::from_secs(3)).map(Stream::Tcp);
        }
        Err(io::Error::new(io::ErrorKind::InvalidInput, format!("unbekannter Endpunkt '{endpoint}'")))
    }

    fn try_clone(&self) -> io::Result<Stream> {
        match self {
            #[cfg(unix)]
            Stream::Unix(s) => s.try_clone().map(Stream::Unix),
            Stream::Tcp(s) => s.try_clone().map(Stream::Tcp),
        }
    }

    fn set_read_timeout(&self, d: Option<Duration>) -> io::Result<()> {
        match self {
            #[cfg(unix)]
            Stream::Unix(s) => s.set_read_timeout(d),
            Stream::Tcp(s) => s.set_read_timeout(d),
        }
    }
}

impl Read for Stream {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        match self {
            #[cfg(unix)]
            Stream::Unix(s) => s.read(buf),
            Stream::Tcp(s) => s.read(buf),
        }
    }
}

impl Write for Stream {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match self {
            #[cfg(unix)]
            Stream::Unix(s) => s.write(buf),
            Stream::Tcp(s) => s.write(buf),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match self {
            #[cfg(unix)]
            Stream::Unix(s) => s.flush(),
            Stream::Tcp(s) => s.flush(),
        }
    }
}

/// Eine Verbindung zu einer App. Anfragen laufen nacheinander (eine Zeile hin, eine zurück).
pub(crate) struct Client {
    reader: BufReader<Stream>,
    writer: Stream,
    pub app: AppInfo,
    next: u64,
}

impl Client {
    pub fn connect(app: AppInfo) -> Result<Client, String> {
        let stream = Stream::connect(&app.endpoint)
            .map_err(|e| format!("Verbindung zu '{}' (PID {}) fehlgeschlagen: {e}", app.app, app.pid))?;
        let read = stream.try_clone().map_err(|e| e.to_string())?;
        Ok(Client { reader: BufReader::new(read), writer: stream, app, next: 1 })
    }

    /// Schickt einen Befehl; liefert die Antwort (`"ok": true` oder `false` mit `error`, `code`, `hint`).
    /// `Err` nur, wenn die Verbindung selbst nicht mehr geht (App beendet?).
    pub fn call(&mut self, mut req: Value, timeout: Option<Duration>) -> Result<Value, String> {
        let id = self.next;
        self.next += 1;
        if let Some(o) = req.as_object_mut() {
            o.insert("token".into(), Value::from(self.app.token.clone()));
            o.insert("req".into(), Value::from(id));
        }
        let mut line = req.to_string();
        line.push('\n');
        let lost = |e: &dyn std::fmt::Display| format!("Verbindung zur App verloren ({e}) – beendet oder abgestürzt?");
        self.writer.write_all(line.as_bytes()).and_then(|_| self.writer.flush()).map_err(|e| lost(&e))?;
        let _ = self.reader.get_ref().set_read_timeout(timeout);
        const MAX_REPLY: usize = 16 * 1024 * 1024;
        let mut buf = Vec::new();
        match crate::limit::read_line_limited(&mut self.reader, &mut buf, MAX_REPLY) {
            Ok(None) => Err(lost(&"Verbindung geschlossen")),
            Ok(Some(true)) => Err(format!("Antwort der App zu groß (mehr als {} MiB)", MAX_REPLY >> 20)),
            Ok(Some(false)) => {
                let text = String::from_utf8_lossy(&buf);
                serde_json::from_str(text.trim()).map_err(|e| format!("Antwort der App unlesbar: {e}"))
            }
            Err(e) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) => {
                Err("Die App hat nicht rechtzeitig geantwortet (UI-Thread blockiert?)".into())
            }
            Err(e) => Err(lost(&e)),
        }
    }
}

/// Fehlerantwort als Klartext: Meldung, Hinweis, Vorschläge.
pub(crate) fn describe_error(resp: &Value) -> String {
    let mut s = resp.get("error").and_then(Value::as_str).unwrap_or("unbekannter Fehler").to_string();
    if let Some(code) = resp.get("code").and_then(Value::as_str) {
        s.push_str(&format!(" [{code}]"));
    }
    if let Some(h) = resp.get("hint").and_then(Value::as_str) {
        s.push_str(&format!("\n  Hinweis: {h}"));
    }
    if let Some(list) = resp.get("suggestions").and_then(Value::as_array).filter(|l| !l.is_empty()) {
        let items: Vec<&str> = list.iter().filter_map(Value::as_str).collect();
        s.push_str(&format!("\n  Vorschläge: {}", items.join(", ")));
    }
    s
}

// ====================================================================== Ziele

/// Ziel-Schreibweise der Kommandozeile → Selektor-Felder:
/// `#save` (test_id) · `120,300` (Punkt in pt) · `node:42` · `role:button` bzw. `role:button:Speichern`
/// · `text:…` · sonst sichtbarer Text.
pub(crate) fn parse_target(s: &str) -> Map<String, Value> {
    let mut m = Map::new();
    let s = s.trim();
    if let Some(id) = s.strip_prefix('#').filter(|r| !r.is_empty()) {
        m.insert("id".into(), id.into());
    } else if let Some((x, y)) = parse_point(s) {
        m.insert("x".into(), x.into());
        m.insert("y".into(), y.into());
    } else if let Some(n) =
        s.strip_prefix("node:").or_else(|| s.strip_prefix("node=")).and_then(|n| n.parse::<u64>().ok())
    {
        m.insert("node".into(), n.into());
    } else if let Some(rest) = s.strip_prefix("role:") {
        match rest.split_once(':') {
            Some((role, name)) => {
                m.insert("role".into(), role.into());
                m.insert("text".into(), name.into());
            }
            None => {
                m.insert("role".into(), rest.into());
            }
        }
    } else {
        m.insert("text".into(), s.strip_prefix("text:").unwrap_or(s).into());
    }
    m
}

fn parse_point(s: &str) -> Option<(f64, f64)> {
    let (x, y) = s.split_once(',')?;
    let (x, y) = (x.trim().parse::<f64>().ok()?, y.trim().parse::<f64>().ok()?);
    (x.is_finite() && y.is_finite()).then_some((x, y))
}

// ====================================================================== Kommandozeile

pub(crate) fn print_help() {
    println!(
        r#"velt devtools – eine laufende Velt-App sehen und steuern (Fenster oder headless)

Die App braucht Devtools: `velt dev` (automatisch), `VELT_DEVTOOLS=1 cargo run` oder
`VELT_HEADLESS=1 cargo run` (ohne Fenster). Nur lokal, mit Token aus der Entdeckungsdatei.

AUFRUF:
  velt devtools [--pid <pid> | --app <name>] [--window <fenster>] [--json] [--no-settle] <befehl> …

BEFEHLE:
  list                              Laufende Apps mit Devtools und ihren Fenstern
  info | ping                       App, Version, Fenster, Fenstergröße, Sprache
  tree [--json] [--max <n>]         Sichtbarer UI-Baum (Rollen, Namen, #test_id, Koordinaten in pt)
  screenshot [datei.png] [--max-width <px>] [--of <ziel>]
                                    Bildschirmfoto (Vorgabe: ./velt-screenshot.png)
  click <ziel> [--right | --double] Klicken (wartet danach, bis die UI ruhig ist)
  hover <ziel>                      Maus darüber (Tooltips, Hover-Zustände)
  type <text> [--into <ziel>] [--clear] [--submit]
                                    Tippen (ins fokussierte bzw. angegebene Feld)
  press <taste> [mods]              Taste: enter, escape, tab, down, cmd+s, primary+z …
  scroll [<ziel>] <dy> [--dx <n>]   Scrollen (positiv = nach unten, in pt)
  drag <von> <nach>                 Ziehen
  focus <ziel>                      Fokus setzen
  wait <ms> | wait <ziel> [--gone] [--timeout <ms>]
                                    Warten (Zeit, bis etwas erscheint bzw. verschwindet)
  assert <ziel> [--gone]            Prüfen (Exit-Code 1, wenn nicht erfüllt)
  inspect <ziel>                    Layout, Stil, Handler, Zustände eines Elements
  state [--limit <n>]               Signals und Hook-Zustand
  perf [--reset] [--ms <n>]         Frame-Zeiten, Neubauten, GPU-Zahlen
  logs [--since <n>] [--level <l>] [--follow]
                                    Log-Einträge der App (Fehler mit Element-Pfad)
  resize <b> <h> | theme light|dark|system | locale <tag> | reload | quit
  script <script | @datei>          Headless-Script-Schritte live ausführen (`;` oder Zeilen)
  raw '<json>'                      Beliebiger Befehl, z. B. '{{"cmd":"tree","format":"json"}}'

ZIELE:
  #save            test_id (am stabilsten)       "Speichern"     sichtbarer Text / Name
  120,300          Punkt in pt                   node:42         Knoten-ID aus `tree`
  role:button      Rolle                         role:button:OK  Rolle + Name

FENSTER (Apps mit mehreren Fenstern, `list` zeigt sie):
  --window settings                 Kennung aus `Window::id(..)`, Titel (oder ein eindeutiger
                                    Teil davon), Nummer (`#1`) oder `main`. Ohne: das zuletzt
                                    fokussierte Fenster. In Scripts: Schritt `window settings`.

Exit-Codes: 0 erledigt · 1 Befehl fehlgeschlagen · 2 Aufruf-/Verbindungsfehler"#
    );
}

/// Aufruf- oder Verbindungsfehler: melden, Exit-Code 2.
fn usage(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("velt devtools: {msg}");
    ExitCode::from(2)
}

struct Args {
    rest: Vec<String>,
}

impl Args {
    /// Optionen mit Wert herausnehmen (`--name wert`).
    fn take(&mut self, name: &str) -> Option<String> {
        let i = self.rest.iter().position(|a| a == name)?;
        if i + 1 >= self.rest.len() {
            self.rest.remove(i);
            return Some(String::new());
        }
        let v = self.rest.remove(i + 1);
        self.rest.remove(i);
        Some(v)
    }

    fn flag(&mut self, name: &str) -> bool {
        match self.rest.iter().position(|a| a == name) {
            Some(i) => {
                self.rest.remove(i);
                true
            }
            None => false,
        }
    }
}

pub(crate) fn run(args: &[String]) -> ExitCode {
    let mut a = Args { rest: args.to_vec() };
    let pid = a.take("--pid");
    let app_name = a.take("--app");
    let window = a.take("--window");
    let raw_json = a.flag("--json");
    let no_settle = a.flag("--no-settle");
    if a.rest.is_empty() {
        print_help();
        return ExitCode::SUCCESS;
    }
    let cmd = a.rest.remove(0);
    let apps = match discover() {
        Ok(apps) => apps,
        Err(e) => return usage(e),
    };
    if cmd == "list" {
        return list(&apps, raw_json);
    }
    let req = match build_request(&cmd, &mut a, raw_json) {
        Ok(r) => r,
        Err(e) => return usage(format!("{e} – Hilfe: velt devtools --help")),
    };
    let app = match pick_app(apps, pid.as_deref(), app_name.as_deref()) {
        Ok(app) => app,
        Err(e) => return usage(e),
    };
    let mut client = match Client::connect(app) {
        Ok(c) => c,
        Err(e) => return usage(e),
    };
    let mut req = req;
    if let Some(o) = req.as_object_mut() {
        if no_settle {
            o.insert("settle".into(), false.into());
        }
        // Zielfenster; bei `raw` gilt ein eigenes "window" im JSON.
        if let Some(w) = window.filter(|w| !w.trim().is_empty()) {
            o.entry("window").or_insert_with(|| w.trim().into());
        }
    }
    if cmd == "logs" && a.flag("--follow") {
        return follow_logs(&mut client, req);
    }
    let resp = match client.call(req, None) {
        Ok(r) => r,
        Err(e) => return usage(e),
    };
    print_response(&cmd, &resp, raw_json)
}

fn list(apps: &[AppInfo], raw_json: bool) -> ExitCode {
    // Fenster je App über `info` (kurze Frist: eine hängende App hält die Liste nicht auf).
    let windows: Vec<Result<Vec<Value>, String>> = apps.iter().map(app_windows).collect();
    if raw_json {
        let all = apps
            .iter()
            .zip(&windows)
            .map(|(a, w)| {
                let mut j = a.to_json();
                if let (Some(o), Ok(w)) = (j.as_object_mut(), w) {
                    o.insert("windows".into(), Value::Array(w.clone()));
                }
                j
            })
            .collect();
        println!("{}", Value::Array(all));
        return ExitCode::SUCCESS;
    }
    if apps.is_empty() {
        println!(
            "Keine laufende App mit Devtools. Starten mit `velt dev`, `VELT_DEVTOOLS=1 cargo run` oder `VELT_HEADLESS=1 cargo run`."
        );
        return ExitCode::SUCCESS;
    }
    for (a, w) in apps.iter().zip(&windows) {
        let mode = match (a.headless, a.dev) {
            (true, _) => "headless",
            (false, true) => "Fenster (velt dev)",
            (false, false) => "Fenster",
        };
        println!("{:>7}  {:<24} {:<20} {}", a.pid, a.app, mode, a.cwd);
        match w {
            Ok(w) => {
                for line in w.iter().map(window_line) {
                    println!("{:>9}{line}", "");
                }
            }
            Err(e) => println!("{:>9}(Fenster unbekannt: {e})", ""),
        }
    }
    ExitCode::SUCCESS
}

/// Die offenen Fenster einer App (`info` → `windows`).
fn app_windows(app: &AppInfo) -> Result<Vec<Value>, String> {
    let mut client = Client::connect(app.clone())?;
    let resp = client.call(json!({"cmd": "info"}), Some(Duration::from_millis(1500)))?;
    if resp.get("ok").and_then(Value::as_bool) != Some(true) {
        return Err(describe_error(&resp));
    }
    // Ältere Apps kennen nur ein Fenster: aus `app` und `viewport` zusammensetzen.
    Ok(match resp.pointer("/result/windows").and_then(Value::as_array) {
        Some(w) => w.clone(),
        None => vec![json!({
            "handle": 0, "title": app.app, "main": true, "selected": true,
            "size": resp.pointer("/result/viewport").cloned().unwrap_or(Value::Null),
        })],
    })
}

/// `#1 „Einstellungen“ 480×360 pt · Kennung settings · fokussiert · Ziel`
fn window_line(w: &Value) -> String {
    let n = w.get("handle").and_then(Value::as_u64).unwrap_or(0);
    let title = w.get("title").and_then(Value::as_str).unwrap_or("");
    let mut line = format!("#{n} „{title}“");
    if let Some([w, h]) = w.get("size").and_then(Value::as_array).map(Vec::as_slice) {
        let pt = |v: &Value| v.as_f64().unwrap_or(0.0).round();
        line.push_str(&format!(" {}×{} pt", pt(w), pt(h)));
    }
    let flag = |k: &str| w.get(k).and_then(Value::as_bool).unwrap_or(false);
    if flag("main") {
        line.push_str(" · Hauptfenster");
    }
    if let Some(id) = w.get("id").and_then(Value::as_str) {
        line.push_str(&format!(" · Kennung {id}"));
    }
    if flag("focused") {
        line.push_str(" · fokussiert");
    }
    if w.get("visible").and_then(Value::as_bool) == Some(false) {
        line.push_str(" · versteckt");
    }
    if flag("selected") {
        line.push_str(" · Ziel ohne --window");
    }
    line
}

/// Welche App? `--pid`, `--app` (Teil des Namens), sonst die des aktuellen Ordners bzw. die neueste.
fn pick_app(apps: Vec<AppInfo>, pid: Option<&str>, name: Option<&str>) -> Result<AppInfo, String> {
    if apps.is_empty() {
        return Err("keine laufende App mit Devtools gefunden – starten mit `velt dev`, `VELT_DEVTOOLS=1 cargo run` \
                    oder `VELT_HEADLESS=1 cargo run`"
            .into());
    }
    if let Some(p) = pid {
        let p: u32 = p.parse().map_err(|_| format!("--pid '{p}' ist keine Zahl"))?;
        return apps
            .into_iter()
            .find(|a| a.pid == p)
            .ok_or_else(|| format!("keine App mit PID {p} (siehe `velt devtools list`)"));
    }
    if let Some(n) = name {
        let n = n.to_lowercase();
        return apps
            .into_iter()
            .find(|a| a.app.to_lowercase().contains(&n))
            .ok_or_else(|| format!("keine App namens '{n}' (siehe `velt devtools list`)"));
    }
    let here = std::env::current_dir().unwrap_or_default();
    let count = apps.len();
    let mut apps = apps;
    let i = apps.iter().position(|a| a.belongs_to(&here)).unwrap_or(0);
    if count > 1 {
        eprintln!(
            "velt devtools: {count} Apps laufen – nehme '{}' (PID {}); andere mit --pid wählen",
            apps[i].app, apps[i].pid
        );
    }
    Ok(apps.swap_remove(i))
}

fn num(s: &str, what: &str) -> Result<f64, String> {
    s.trim().parse::<f64>().ok().filter(|v| v.is_finite()).ok_or_else(|| format!("{what}: '{s}' ist keine Zahl"))
}

/// Dauer: `500`, `500ms`, `1.5s`.
fn parse_ms(s: &str) -> Option<u64> {
    let s = s.trim();
    let (n, k) = if let Some(v) = s.strip_suffix("ms") {
        (v, 1.0)
    } else if let Some(v) = s.strip_suffix('s') {
        (v, 1000.0)
    } else {
        (s, 1.0)
    };
    let v = n.trim().parse::<f64>().ok().filter(|v| v.is_finite() && *v >= 0.0)?;
    Some((v * k).round() as u64)
}

fn with_target(mut req: Map<String, Value>, target: &str) -> Value {
    req.extend(parse_target(target));
    Value::Object(req)
}

fn build_request(cmd: &str, a: &mut Args, raw_json: bool) -> Result<Value, String> {
    let mut req = Map::new();
    req.insert("cmd".into(), cmd.replace('-', "_").into());
    let first = |a: &Args, what: &str| -> Result<String, String> {
        a.rest.first().cloned().ok_or_else(|| format!("`{cmd}` braucht {what}"))
    };
    Ok(match cmd {
        "info" | "ping" | "reload" | "quit" => Value::Object(req),
        "tree" => {
            if raw_json || a.flag("--json") {
                req.insert("format".into(), "json".into());
            }
            if let Some(n) = a.take("--max") {
                req.insert("max_nodes".into(), (num(&n, "--max")? as u64).into());
            }
            Value::Object(req)
        }
        "screenshot" => {
            if let Some(w) = a.take("--max-width") {
                req.insert("max_width".into(), (num(&w, "--max-width")? as u64).into());
            }
            if let Some(t) = a.take("--of") {
                req.extend(parse_target(&t));
            }
            let file = a.rest.first().cloned().unwrap_or_else(|| "velt-screenshot.png".into());
            // Absolut: die App schreibt die Datei, ihr Arbeitsordner kann ein anderer sein.
            let path = std::path::absolute(&file).map_err(|e| format!("{file}: {e}"))?;
            req.insert("path".into(), path.display().to_string().into());
            Value::Object(req)
        }
        "click" => {
            if a.flag("--right") {
                req.insert("button".into(), "right".into());
            }
            if a.flag("--double") {
                req.insert("count".into(), 2.into());
            }
            with_target(req, &first(a, "ein Ziel (#id, Text oder x,y)")?)
        }
        "hover" | "focus" | "inspect" => with_target(req, &first(a, "ein Ziel (#id, Text oder x,y)")?),
        "assert" => {
            if a.flag("--gone") {
                req.insert("gone".into(), true.into());
            }
            with_target(req, &first(a, "ein Ziel (#id, Text oder x,y)")?)
        }
        "type" => {
            if let Some(t) = a.take("--into") {
                req.insert("target".into(), Value::Object(parse_target(&t)));
            }
            if a.flag("--clear") {
                req.insert("clear".into(), true.into());
            }
            if a.flag("--submit") {
                req.insert("submit".into(), true.into());
            }
            req.insert("text".into(), a.rest.join(" ").into());
            if a.rest.is_empty() {
                return Err("`type` braucht Text".into());
            }
            Value::Object(req)
        }
        "press" => {
            req.insert("key".into(), first(a, "eine Taste")?.into());
            if let Some(m) = a.rest.get(1) {
                req.insert("mods".into(), m.clone().into());
            }
            Value::Object(req)
        }
        "scroll" => {
            if let Some(dx) = a.take("--dx") {
                req.insert("dx".into(), num(&dx, "--dx")?.into());
            }
            match a.rest.as_slice() {
                [dy] => {
                    req.insert("dy".into(), num(dy, "dy")?.into());
                }
                [target, dy] => {
                    req.extend(parse_target(target));
                    req.insert("dy".into(), num(dy, "dy")?.into());
                }
                [] if req.contains_key("dx") => {}
                _ => return Err("`scroll` braucht [<ziel>] <dy>".into()),
            }
            Value::Object(req)
        }
        "drag" => match a.rest.as_slice() {
            [from, to] => {
                req.insert("from".into(), Value::Object(parse_target(from)));
                req.insert("to".into(), Value::Object(parse_target(to)));
                Value::Object(req)
            }
            _ => return Err("`drag` braucht <von> <nach>, z. B. drag 100,200 400,200".into()),
        },
        "wait" => {
            if let Some(t) = a.take("--timeout") {
                req.insert("timeout_ms".into(), parse_ms(&t).ok_or("--timeout: Dauer wie 5000 oder 5s")?.into());
            }
            if a.flag("--gone") {
                req.insert("gone".into(), true.into());
            }
            let arg = first(a, "eine Dauer (500ms) oder ein Ziel")?;
            match parse_ms(&arg) {
                Some(ms) if !arg.contains(',') => {
                    req.insert("ms".into(), ms.into());
                    Value::Object(req)
                }
                _ => with_target(req, &a.rest.join(" ")),
            }
        }
        "resize" => {
            let (w, h) = match a.rest.as_slice() {
                [wh] if wh.contains('x') => {
                    let (w, h) = wh.split_once('x').unwrap_or_default();
                    (num(w, "Breite")?, num(h, "Höhe")?)
                }
                [w, h] => (num(w, "Breite")?, num(h, "Höhe")?),
                _ => return Err("`resize` braucht <breite> <höhe> in pt".into()),
            };
            req.insert("w".into(), w.into());
            req.insert("h".into(), h.into());
            Value::Object(req)
        }
        "theme" => {
            req.insert("mode".into(), first(a, "light, dark oder system")?.into());
            Value::Object(req)
        }
        "locale" => {
            req.insert("locale".into(), first(a, "eine Sprache, z. B. en-US")?.into());
            Value::Object(req)
        }
        "logs" => {
            if let Some(s) = a.take("--since") {
                req.insert("since".into(), (num(&s, "--since")? as u64).into());
            }
            if let Some(l) = a.take("--level") {
                req.insert("level".into(), l.into());
            }
            if let Some(l) = a.take("--limit") {
                req.insert("limit".into(), (num(&l, "--limit")? as u64).into());
            }
            Value::Object(req)
        }
        "perf" => {
            if a.flag("--reset") {
                req.insert("reset".into(), true.into());
            }
            if let Some(ms) = a.take("--ms") {
                req.insert("ms".into(), parse_ms(&ms).ok_or("--ms: Dauer wie 1000")?.into());
            }
            Value::Object(req)
        }
        "state" => {
            if let Some(l) = a.take("--limit") {
                req.insert("limit".into(), (num(&l, "--limit")? as u64).into());
            }
            Value::Object(req)
        }
        "script" => {
            let src = a.rest.join(" ");
            let src = match src.strip_prefix('@') {
                Some(file) => std::fs::read_to_string(file).map_err(|e| format!("Script-Datei '{file}': {e}"))?,
                None => src,
            };
            if src.trim().is_empty() {
                return Err("`script` braucht Schritte, z. B. script \"click-id save; wait-text Gespeichert\"".into());
            }
            req.insert("script".into(), src.into());
            Value::Object(req)
        }
        "raw" => {
            let v: Value = serde_json::from_str(&a.rest.join(" ")).map_err(|e| format!("kein gültiges JSON: {e}"))?;
            if !v.is_object() {
                return Err("`raw` braucht ein JSON-Objekt mit \"cmd\"".into());
            }
            v
        }
        other => return Err(format!("unbekannter Befehl '{other}'")),
    })
}

fn print_response(cmd: &str, resp: &Value, raw_json: bool) -> ExitCode {
    let ok = resp.get("ok").and_then(Value::as_bool).unwrap_or(false);
    if raw_json {
        println!("{resp}");
        return if ok { ExitCode::SUCCESS } else { ExitCode::from(1) };
    }
    if !ok {
        eprintln!("velt devtools: {}", describe_error(resp));
        return ExitCode::from(1);
    }
    let result = resp.get("result").cloned().unwrap_or(Value::Null);
    match cmd {
        "tree" => match result.get("text").and_then(Value::as_str) {
            Some(t) => print!("{t}"),
            None => println!("{}", serde_json::to_string_pretty(&result).unwrap_or_default()),
        },
        "screenshot" => println!(
            "Screenshot: {} ({}×{} px, {} px je pt)",
            result.get("path").and_then(Value::as_str).unwrap_or("?"),
            result.get("width").and_then(Value::as_u64).unwrap_or(0),
            result.get("height").and_then(Value::as_u64).unwrap_or(0),
            result.get("px_per_pt").and_then(Value::as_f64).unwrap_or(0.0)
        ),
        "logs" => print_logs(&result),
        "script" => {
            let summary = result.get("summary").and_then(Value::as_str).unwrap_or("");
            println!("{summary}");
            if let Some(h) = result.pointer("/failure/hint").and_then(Value::as_str) {
                println!("  Hinweis: {h}");
            }
            if result.get("ok").and_then(Value::as_bool) == Some(false) {
                return ExitCode::from(1);
            }
        }
        _ => println!("{}", serde_json::to_string_pretty(&result).unwrap_or_default()),
    }
    ExitCode::SUCCESS
}

fn print_logs(result: &Value) {
    for e in result.get("entries").and_then(Value::as_array).into_iter().flatten() {
        println!("{}", log_line(e));
    }
}

/// `#12 error panic: on_click: … · element=… · hint=…`
pub(crate) fn log_line(e: &Value) -> String {
    let get = |k: &str| e.get(k).and_then(Value::as_str).unwrap_or("");
    let mut s = format!(
        "#{} {} {}: {}",
        e.get("seq").and_then(Value::as_u64).unwrap_or(0),
        get("level"),
        get("target"),
        get("msg")
    );
    if let Some(o) = e.as_object() {
        for (k, v) in o {
            if matches!(k.as_str(), "seq" | "ts" | "level" | "target" | "msg") {
                continue;
            }
            match v {
                Value::String(t) => s.push_str(&format!("\n    {k}: {t}")),
                other => s.push_str(&format!("\n    {k}: {other}")),
            }
        }
    }
    s
}

fn follow_logs(client: &mut Client, mut req: Value) -> ExitCode {
    loop {
        let resp = match client.call(req.clone(), Some(Duration::from_secs(30))) {
            Ok(r) => r,
            Err(e) => return usage(e),
        };
        if resp.get("ok").and_then(Value::as_bool) != Some(true) {
            eprintln!("velt devtools: {}", describe_error(&resp));
            return ExitCode::from(1);
        }
        let result = resp.get("result").cloned().unwrap_or(Value::Null);
        print_logs(&result);
        if let Some(o) = req.as_object_mut() {
            o.insert("since".into(), next_since(&result).into());
        }
        let _ = io::stdout().flush();
        std::thread::sleep(Duration::from_millis(400));
    }
}

/// `since` für die nächste Abfrage beim Mitlesen. `since` ist exklusiv (die App liefert Einträge
/// mit `seq > since`), also genau die letzte gesehene Nummer – nicht +1, sonst fehlt jeweils der
/// nächste Eintrag. Hat `limit` gekappt, geht es nach dem letzten gezeigten Eintrag weiter.
pub(crate) fn next_since(result: &Value) -> u64 {
    let last = result.get("last").and_then(Value::as_u64).unwrap_or(0);
    let shown = result
        .get("entries")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|e| e.get("seq").and_then(Value::as_u64))
        .max();
    match shown {
        Some(seq) if seq < last => seq,
        _ => last,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn following_logs_misses_nothing() {
        // Einträge 5 und 6 gezeigt, 6 ist der letzte: weiter ab „nach 6“ – Eintrag 7 kommt als Nächstes.
        let r = json!({"entries": [{"seq": 5}, {"seq": 6}], "last": 6});
        assert_eq!(next_since(&r), 6);
        // Nichts Passendes (Level-Filter), aber neue Nummern: weiter hinter der letzten.
        assert_eq!(next_since(&json!({"entries": [], "last": 9})), 9);
        // `limit` hat gekappt (bis 8 gezeigt, 12 vergeben): ab 8 weiterlesen, nichts überspringen.
        assert_eq!(next_since(&json!({"entries": [{"seq": 7}, {"seq": 8}], "last": 12})), 8);
    }

    fn req(args: &[&str]) -> Result<Value, String> {
        let mut a = Args { rest: args.iter().map(|s| s.to_string()).collect() };
        let cmd = a.rest.remove(0);
        build_request(&cmd, &mut a, false)
    }

    #[test]
    fn targets() {
        assert_eq!(Value::Object(parse_target("#save")), json!({"id": "save"}));
        assert_eq!(Value::Object(parse_target("120, 300")), json!({"x": 120.0, "y": 300.0}));
        assert_eq!(Value::Object(parse_target("node:42")), json!({"node": 42}));
        assert_eq!(Value::Object(parse_target("role:button:OK")), json!({"role": "button", "text": "OK"}));
        assert_eq!(Value::Object(parse_target("Neuer Chat")), json!({"text": "Neuer Chat"}));
        assert_eq!(Value::Object(parse_target("text:#1")), json!({"text": "#1"}));
    }

    #[test]
    fn requests() {
        assert_eq!(req(&["click", "#save", "--double"]).unwrap(), json!({"cmd": "click", "count": 2, "id": "save"}));
        assert_eq!(req(&["wait", "500ms"]).unwrap(), json!({"cmd": "wait", "ms": 500}));
        assert_eq!(req(&["wait", "1.5s"]).unwrap(), json!({"cmd": "wait", "ms": 1500}));
        assert_eq!(
            req(&["wait", "Gespeichert", "--gone"]).unwrap(),
            json!({"cmd": "wait", "gone": true, "text": "Gespeichert"})
        );
        assert_eq!(
            req(&["type", "Ada", "Lovelace", "--into", "#name", "--submit"]).unwrap(),
            json!({"cmd": "type", "target": {"id": "name"}, "submit": true, "text": "Ada Lovelace"})
        );
        assert_eq!(req(&["scroll", "#list", "400"]).unwrap(), json!({"cmd": "scroll", "id": "list", "dy": 400.0}));
        assert_eq!(req(&["resize", "900x600"]).unwrap(), json!({"cmd": "resize", "w": 900.0, "h": 600.0}));
        assert_eq!(
            req(&["drag", "10,10", "#ziel"]).unwrap(),
            json!({"cmd": "drag", "from": {"x": 10.0, "y": 10.0}, "to": {"id": "ziel"}})
        );
        assert!(req(&["click"]).is_err());
        assert!(req(&["drag", "1,2"]).is_err());
        assert!(req(&["frobnicate"]).is_err());
        assert!(req(&["raw", "[1]"]).is_err());
        let shot = req(&["screenshot", "x.png"]).unwrap();
        assert!(Path::new(shot["path"].as_str().unwrap()).is_absolute());
    }

    #[test]
    fn window_lines() {
        let w = json!({"handle": 1, "id": "settings", "title": "Einstellungen", "main": false, "focused": true,
                       "visible": true, "selected": true, "size": [480.0, 360.4]});
        assert_eq!(
            window_line(&w),
            "#1 „Einstellungen“ 480×360 pt · Kennung settings · fokussiert · Ziel ohne --window"
        );
        let main = json!({"handle": 0, "title": "Notizen", "main": true, "visible": false, "size": [960, 640]});
        assert_eq!(window_line(&main), "#0 „Notizen“ 960×640 pt · Hauptfenster · versteckt");
    }

    #[test]
    fn discovery_parsing_and_project_match() {
        let dir = std::env::temp_dir();
        // Als JSON-String kodiert: unter Windows enthält der Pfad Backslashes.
        let exe = serde_json::to_string(&format!("{}/target/debug/demo", dir.display())).unwrap();
        let text = format!(
            r#"{{"v":1,"pid":7,"app":"Demo","exe":{exe},"cwd":"/nirgends","endpoint":"unix:/x.sock","token":"ab","headless":true}}"#
        );
        let info = AppInfo::parse(Path::new("/x/7.json"), &text).unwrap();
        assert_eq!((info.pid, info.app.as_str(), info.headless), (7, "Demo", true));
        assert!(info.belongs_to(&dir));
        assert!(!info.to_json().to_string().contains("\"ab\""), "Token gehört nie in Ausgaben");
        assert!(AppInfo::parse(Path::new("/x/8.json"), r#"{"pid":8}"#).is_none());
    }

    #[test]
    fn errors_read_well() {
        let resp = json!({"ok": false, "error": "kein Element", "code": "not_found", "hint": "tree zeigt alles", "suggestions": ["#save"]});
        let s = describe_error(&resp);
        assert!(s.contains("[not_found]") && s.contains("Hinweis: tree") && s.contains("Vorschläge: #save"), "{s}");
    }
}
