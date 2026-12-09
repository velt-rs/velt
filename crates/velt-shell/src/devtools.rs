//! Live-Devtools-Endpunkt: eine laufende App (Fenster oder headless) nimmt über einen lokalen
//! Socket JSON-Zeilen an – `velt devtools` und `velt mcp` sehen und steuern sie darüber.
//!
//! An mit `VELT_DEVTOOLS=1`, automatisch unter `velt dev` (Debug-Build) und im Headless-Server
//! (`VELT_HEADLESS=1`). Sonst läuft nichts davon: kein Thread, kein Socket, keine Datei.
//!
//! Protokoll: je Zeile eine Anfrage `{"cmd":"click","id":"save","token":"…","req":1}`, je Zeile eine
//! Antwort `{"req":1,"ok":true,"cmd":"click","result":{…}}` bzw.
//! `{"req":1,"ok":false,"cmd":"click","error":"…","code":"not_found","hint":"…"}`.
//!
//! Sicherheit: nur lokal – Unix-Socket im privaten Verzeichnis (`0700`, Socket `0600`), unter
//! Windows `127.0.0.1` mit zufälligem Port. Jede Anfrage braucht das 128-Bit-Token aus der
//! Entdeckungsdatei (`0600`). Passwortfelder bleiben überall maskiert, getippter Text wird nie
//! zurückgemeldet. Befehle laufen auf dem UI-Thread (Kanal + Wecken der Event-Loop).

use std::cell::RefCell;
use std::collections::VecDeque;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use velt_core::devtools as disc;
use velt_ui::Ui;
use velt_ui::devtools::{self, Json, Level};
use winit::event_loop::ActiveEventLoop;

use crate::devtools_exec::{CmdError, Command, Exec, Host, Poll, logs_json};

/// Größte Anfragezeile (Scripts können lang sein).
const MAX_LINE: usize = 4 * 1024 * 1024;
/// Gleichzeitige Verbindungen.
const MAX_CONNECTIONS: usize = 16;
/// So lange wartet eine Verbindung höchstens auf den UI-Thread.
const REPLY_TIMEOUT: Duration = Duration::from_secs(15 * 60);

pub(crate) type Wake = Arc<dyn Fn() + Send + Sync>;

struct Job {
    cmd: Command,
    settle: bool,
    reply: Sender<Reply>,
}

struct Reply {
    result: Result<Json, CmdError>,
    /// Bei `quit`: Bestätigung, dass die Antwort geschrieben ist (erst dann endet der Prozess).
    ack: Option<Sender<()>>,
}

/// Der laufende Endpunkt (lebt auf dem UI-Thread).
pub(crate) struct Live {
    jobs: Receiver<Job>,
    queue: VecDeque<(Job, Option<Exec>)>,
    files: Vec<PathBuf>,
    pub endpoint: String,
}

impl Live {
    /// Startet Socket, Annahme-Thread und Entdeckungsdatei. `wake` weckt den UI-Thread nach
    /// jeder Anfrage (Fenster: Event-Loop-Proxy; headless wartet `wait` selbst auf den Kanal).
    pub fn start(title: &str, headless: bool, wake: Wake) -> Result<Live, String> {
        let dir = disc::discovery_dir();
        disc::ensure_private_dir(&dir).map_err(|e| format!("Verzeichnis {}: {e}", dir.display()))?;
        let pid = std::process::id();
        let token: Arc<str> = disc::new_token().into();
        let (tx, rx) = mpsc::channel::<Job>();
        let mut files = Vec::new();
        let endpoint = listen(&dir, pid, token.clone(), tx, wake, &mut files)?;
        let started = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0);
        let info = Json::obj()
            .with("v", disc::PROTOCOL)
            .with("pid", pid)
            .with("app", title)
            .with("exe", std::env::current_exe().map(|p| p.display().to_string()).unwrap_or_default())
            .with("cwd", std::env::current_dir().map(|p| p.display().to_string()).unwrap_or_default())
            .with("endpoint", endpoint.as_str())
            .with("token", &*token)
            .with("dev", std::env::var_os("VELT_HOT_PATCH").is_some())
            .with("headless", headless)
            .with("started", started)
            .with("velt", env!("CARGO_PKG_VERSION"));
        let file = disc::discovery_file(&dir, pid);
        if let Err(e) = disc::write_private_file(&file, &info.to_string()) {
            remove_files(&files);
            return Err(format!("Entdeckungsdatei {}: {e}", file.display()));
        }
        files.push(file);
        devtools::set_enabled(true);
        devtools::set_capture(true);
        Ok(Live { jobs: rx, queue: VecDeque::new(), files, endpoint })
    }

    /// Neue Aufträge annehmen und den vordersten weiterführen (UI-Thread). Liefert, wann
    /// spätestens wieder abgefragt werden muss (`None` = nichts offen).
    pub fn pump(&mut self, host: &mut dyn Host) -> Option<Instant> {
        while let Ok(job) = self.jobs.try_recv() {
            self.queue.push_back((job, None));
        }
        if self.queue.is_empty() {
            return None;
        }
        // Rechtecke aller Elemente mitschreiben (Grundlage für tree/click) – ein Screenreader-Wechsel
        // setzt das nicht zurück, `set_a11y_active` verodert es mit den Devtools.
        let ui = host.ui();
        let a = ui.a11y_active();
        ui.set_a11y_active(a);
        loop {
            let (job, exec) = self.queue.front_mut()?;
            let exec = exec.get_or_insert_with(|| {
                let e = Exec::new(job.cmd.clone(), true);
                if job.settle { e } else { e.without_settle() }
            });
            match exec.poll(host) {
                Poll::Pending(t) => return Some(t),
                Poll::Ready(result) => {
                    let (job, _) = self.queue.pop_front()?;
                    if matches!(job.cmd, Command::Quit) {
                        let (atx, arx) = mpsc::channel();
                        if job.reply.send(Reply { result, ack: Some(atx) }).is_ok() {
                            let _ = arx.recv_timeout(Duration::from_millis(500));
                        }
                    } else {
                        let _ = job.reply.send(Reply { result, ack: None });
                    }
                }
            }
        }
    }

    /// Headless: warten bis `until` – oder bis ein Auftrag kommt (der Annahme-Thread weckt den
    /// UI-Thread) bzw. `wake_ui()`/ein Hintergrund-Ergebnis neu bauen lässt. `pump` holt die Aufträge.
    pub fn wait(&mut self, until: Instant) {
        velt_core::wake::park_until(until);
    }
}

impl Drop for Live {
    fn drop(&mut self) {
        devtools::set_enabled(false);
        remove_files(&self.files);
    }
}

fn remove_files(files: &[PathBuf]) {
    for f in files {
        let _ = std::fs::remove_file(f);
    }
}

// ====================================================================== Verbindungen

/// Ein Strom, der sich in Lese- und Schreibhälfte teilen lässt.
trait Conn: Read + Write + Send + 'static {
    fn split(&self) -> io::Result<Self>
    where
        Self: Sized;
}

impl Conn for std::net::TcpStream {
    fn split(&self) -> io::Result<Self> {
        self.try_clone()
    }
}

#[cfg(unix)]
impl Conn for std::os::unix::net::UnixStream {
    fn split(&self) -> io::Result<Self> {
        self.try_clone()
    }
}

fn listen(
    dir: &Path,
    pid: u32,
    token: Arc<str>,
    tx: Sender<Job>,
    wake: Wake,
    files: &mut Vec<PathBuf>,
) -> Result<String, String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let path = disc::socket_path(dir, pid);
        let _ = std::fs::remove_file(&path);
        match std::os::unix::net::UnixListener::bind(&path) {
            Ok(listener) => {
                let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
                files.push(path.clone());
                spawn_accept(move || listener.accept().map(|(s, _)| s), token, tx, wake)?;
                return Ok(format!("unix:{}", path.display()));
            }
            // Zu langer Pfad o. Ä. → lokales TCP mit Token.
            Err(e) => devtools::log::log(
                Level::Warn,
                "devtools",
                &format!("Unix-Socket {} geht nicht ({e}) – lausche auf 127.0.0.1", path.display()),
            ),
        };
    }
    #[cfg(not(unix))]
    let _ = (dir, pid, &files);
    let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).map_err(|e| format!("127.0.0.1: {e}"))?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    spawn_accept(move || listener.accept().map(|(s, _)| s), token, tx, wake)?;
    Ok(format!("tcp:127.0.0.1:{port}"))
}

fn spawn_accept<S: Conn>(
    mut accept: impl FnMut() -> io::Result<S> + Send + 'static,
    token: Arc<str>,
    tx: Sender<Job>,
    wake: Wake,
) -> Result<(), String> {
    let active = Arc::new(AtomicUsize::new(0));
    std::thread::Builder::new()
        .name("velt-devtools".into())
        .spawn(move || {
            let mut failures = 0u32;
            loop {
                let mut stream = match accept() {
                    Ok(s) => {
                        failures = 0;
                        s
                    }
                    Err(_) => {
                        failures += 1;
                        if failures > 100 {
                            return;
                        }
                        std::thread::sleep(Duration::from_millis(50));
                        continue;
                    }
                };
                if active.load(Ordering::Relaxed) >= MAX_CONNECTIONS {
                    let e = CmdError::new("failed", "zu viele Verbindungen")
                        .hint("Verbindungen offen halten und wiederverwenden");
                    let _ = writeln!(stream, "{}", error_line(None, None, &e));
                    continue;
                }
                active.fetch_add(1, Ordering::Relaxed);
                let (token, tx, wake, done) = (token.clone(), tx.clone(), wake.clone(), active.clone());
                let spawned = std::thread::Builder::new().name("velt-devtools-conn".into()).spawn(move || {
                    serve_conn(stream, &token, &tx, &wake);
                    done.fetch_sub(1, Ordering::Relaxed);
                });
                if spawned.is_err() {
                    // Thread nicht startbar: die Verbindung ist mit dem Closure geschlossen.
                    active.fetch_sub(1, Ordering::Relaxed);
                }
            }
        })
        .map(|_| ())
        .map_err(|e| format!("Thread: {e}"))
}

fn serve_conn<S: Conn>(stream: S, token: &str, tx: &Sender<Job>, wake: &Wake) {
    let Ok(read_half) = stream.split() else { return };
    let mut reader = BufReader::new(read_half);
    let mut writer = stream;
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match (&mut reader).take(MAX_LINE as u64 + 1).read_until(b'\n', &mut buf) {
            Ok(0) | Err(_) => return,
            Ok(_) => {}
        }
        if buf.len() > MAX_LINE {
            let e = CmdError::new("bad_request", format!("Anfrage größer als {} MiB", MAX_LINE >> 20));
            let _ = writeln!(writer, "{}", error_line(None, None, &e));
            return;
        }
        let text = String::from_utf8_lossy(&buf);
        let line = text.trim();
        if line.is_empty() {
            continue;
        }
        let (resp, ack) = handle(line, token, tx, wake);
        let sent = writer.write_all(resp.as_bytes()).and_then(|_| writer.write_all(b"\n")).and_then(|_| writer.flush());
        if let Some(ack) = ack {
            let _ = ack.send(());
        }
        if sent.is_err() {
            return;
        }
    }
}

/// Eine Anfragezeile beantworten (Verbindungs-Thread).
fn handle(line: &str, token: &str, tx: &Sender<Job>, wake: &Wake) -> (String, Option<Sender<()>>) {
    let req = match Json::parse(line) {
        Ok(v) => v,
        Err(e) => {
            let e = CmdError::new("bad_request", format!("kein gültiges JSON: {e}"))
                .hint("Eine JSON-Zeile je Anfrage, z. B. {\"cmd\":\"tree\",\"token\":\"…\"}");
            return (error_line(None, None, &e), None);
        }
    };
    // Anfrage-Nummer: `req`, oder eine Zahl in `id` (JSON-RPC-Gewohnheit).
    let rid = req.get("req").cloned().or_else(|| req.get("id").filter(|v| matches!(v, Json::Num(_))).cloned());
    let name = req.get("cmd").and_then(Json::as_str).map(str::to_string);
    let authorized = req.get("token").and_then(Json::as_str).is_some_and(|t| disc::tokens_equal(t, token));
    if !authorized {
        let e = CmdError::new("unauthorized", "Token fehlt oder ist falsch")
            .hint("Das Token steht in der Entdeckungsdatei (nur für diesen Benutzer lesbar); `velt devtools` und `velt mcp` senden es mit.");
        return (error_line(rid, name.as_deref(), &e), None);
    }
    let cmd = match Command::from_json(&req) {
        Ok(c) => c,
        Err(e) => return (error_line(rid, name.as_deref(), &e), None),
    };
    let cmd_name = cmd.name();
    match cmd {
        // Ohne UI-Thread: funktioniert auch, wenn die App gerade hängt.
        Command::Logs { since, limit, level } => return (ok_line(rid, cmd_name, logs_json(since, limit, level)), None),
        Command::Ping => return (ok_line(rid, cmd_name, Json::obj().with("pong", true)), None),
        _ => {}
    }
    let settle = req.get("settle").and_then(Json::as_bool).unwrap_or(true);
    let (rtx, rrx) = mpsc::channel();
    if tx.send(Job { cmd, settle, reply: rtx }).is_err() {
        let e = CmdError::new("failed", "Die App beendet sich gerade");
        return (error_line(rid, Some(cmd_name), &e), None);
    }
    wake();
    match rrx.recv_timeout(REPLY_TIMEOUT) {
        Ok(Reply { result: Ok(v), ack }) => (ok_line(rid, cmd_name, v), ack),
        Ok(Reply { result: Err(e), ack }) => (error_line(rid, Some(cmd_name), &e), ack),
        Err(_) => {
            let e = CmdError::new("timeout", "Die App hat nicht geantwortet")
                .hint("UI-Thread blockiert (Endlosschleife, Deadlock)? `logs` antwortet trotzdem.");
            (error_line(rid, Some(cmd_name), &e), None)
        }
    }
}

fn ok_line(rid: Option<Json>, cmd: &str, result: Json) -> String {
    let mut o = Json::obj();
    if let Some(r) = rid {
        o.set("req", r);
    }
    o.set("ok", true);
    o.set("cmd", cmd);
    o.set("result", result);
    o.to_string()
}

fn error_line(rid: Option<Json>, cmd: Option<&str>, e: &CmdError) -> String {
    let mut o = Json::obj();
    if let Some(r) = rid {
        o.set("req", r);
    }
    o.set("ok", false);
    if let Some(c) = cmd {
        o.set("cmd", c);
    }
    for (k, v) in e.fields() {
        o.set(&k, v);
    }
    o.to_string()
}

// ====================================================================== Fenster-Modus

thread_local! {
    static LIVE: RefCell<Option<Live>> = const { RefCell::new(None) };
}

fn announce(live: &Live, headless: bool) {
    let mode = if headless { "headless" } else { "Fenster" };
    devtools::log::log_with(
        Level::Info,
        "devtools",
        &format!("bereit ({mode}, {}) – `velt devtools tree` oder `velt mcp`", live.endpoint),
        vec![("endpoint".into(), Json::from(live.endpoint.as_str())), ("pid".into(), Json::from(std::process::id()))],
    );
}

/// App-Start im Fenster: Endpunkt starten, wenn per Umgebung gewünscht (`VELT_DEVTOOLS=1`,
/// Debug-Build unter `velt dev`). Muss nach dem Anlegen des Event-Loop-Proxys laufen.
pub(crate) fn start_windowed(title: &str) {
    if !disc::wanted_by_env(cfg!(debug_assertions)) {
        return;
    }
    let wake: Wake = Arc::new(|| {
        if let Some(m) = crate::PROXY.get()
            && let Ok(g) = m.lock()
            && let Some(p) = g.as_ref()
        {
            let _ = p.send_event(crate::UserEvent::Devtools);
        }
    });
    match Live::start(title, false, wake) {
        Ok(live) => {
            announce(&live, false);
            LIVE.with(|l| *l.borrow_mut() = Some(live));
        }
        Err(e) => {
            devtools::log::log(Level::Warn, "devtools", &format!("Endpunkt nicht gestartet: {e}"));
        }
    }
}

/// Headless-Server: Endpunkt ohne Fenster (die Schleife in `headless.rs` wartet in [`Live::wait`];
/// ein neuer Auftrag weckt sie über den Waker des UI-Threads).
pub(crate) fn start_headless(title: &str) -> Result<Live, String> {
    let waker = velt_core::wake::current();
    let live = Live::start(title, true, Arc::new(move || waker.notify()))?;
    announce(&live, true);
    Ok(live)
}

/// Aus `about_to_wait`: offene Aufträge ausführen. Liefert den nächsten Weckzeitpunkt.
pub(crate) fn pump_windowed(runner: &mut crate::Runner, el: &ActiveEventLoop) -> Option<Instant> {
    LIVE.with(|l| {
        let mut l = l.borrow_mut();
        let live = l.as_mut()?;
        runner.ui.as_ref()?;
        let mut host = WindowHost { r: runner, quit: false };
        let next = live.pump(&mut host);
        if host.quit {
            el.exit();
        }
        next
    })
}

/// Nach dem Ende der Event-Loop: Socket und Entdeckungsdatei entfernen.
pub(crate) fn shutdown() {
    let live = LIVE.with(|l| l.borrow_mut().take());
    drop(live);
}

struct WindowHost<'a> {
    r: &'a mut crate::Runner,
    quit: bool,
}

impl Host for WindowHost<'_> {
    fn ui(&mut self) -> &mut Ui {
        self.r.ui.as_mut().expect("UI existiert (pump_windowed prüft das)")
    }

    fn frame(&mut self) {
        self.r.render();
    }

    fn tick(&mut self) {}

    fn capture(&mut self) -> Result<(u32, u32, Vec<u8>), String> {
        let r = &mut *self.r;
        let gpu = r.gpu.as_mut().ok_or("keine GPU-Oberfläche")?;
        let (w, h) = (gpu.config.width, gpu.config.height);
        Ok((w, h, gpu.renderer.capture(&r.scene, w, h)))
    }

    fn resize(&mut self, w: f32, h: f32) {
        if let Some(win) = &self.r.window {
            let _ = win.request_inner_size(winit::dpi::LogicalSize::new(w, h));
        }
    }

    fn title(&self) -> String {
        self.r.title.clone()
    }

    fn quit(&mut self) {
        self.quit = true;
    }

    fn headless(&self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_bad_json_and_missing_token() {
        let (tx, _rx) = mpsc::channel();
        let wake: Wake = Arc::new(|| {});
        let (r, _) = handle("{nope", "t0k", &tx, &wake);
        let v = Json::parse(&r).unwrap();
        assert_eq!(v.get("code").and_then(Json::as_str), Some("bad_request"));
        let (r, _) = handle(r#"{"cmd":"tree","req":4}"#, "t0k", &tx, &wake);
        let v = Json::parse(&r).unwrap();
        assert_eq!(v.get("code").and_then(Json::as_str), Some("unauthorized"));
        assert_eq!(v.get("req").and_then(Json::as_u64), Some(4));
        let (r, _) = handle(r#"{"cmd":"tre","token":"t0k"}"#, "t0k", &tx, &wake);
        let v = Json::parse(&r).unwrap();
        assert!(v.get("hint").and_then(Json::as_str).unwrap_or("").contains("`tree`"), "{r}");
        // `logs` und `ping` beantwortet der Verbindungs-Thread selbst.
        let (r, _) = handle(r#"{"cmd":"ping","token":"t0k","id":9}"#, "t0k", &tx, &wake);
        let v = Json::parse(&r).unwrap();
        assert_eq!(v.get("ok"), Some(&Json::Bool(true)));
        assert_eq!(v.get("req").and_then(Json::as_u64), Some(9));
        let (r, _) = handle(r#"{"cmd":"logs","token":"t0k","limit":3}"#, "t0k", &tx, &wake);
        assert!(Json::parse(&r).unwrap().get("result").and_then(|x| x.get("entries")).is_some());
    }
}
