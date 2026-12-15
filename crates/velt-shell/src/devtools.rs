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
//! Mehrere Fenster: `"window":"settings"` (Kennung, Nummer, Titel oder `main`) richtet eine
//! Anfrage an ein bestimmtes Fenster; ohne gilt sie dem zuletzt nach vorn gekommenen (fokussiert,
//! neu geöffnet oder mit `WindowHandle::focus` geholt). `info` listet alle.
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

use crate::devtools_exec::{CmdError, Command, Exec, Host, Poll, WindowInfo, logs_json, select};

/// Größte Anfragezeile (Scripts können lang sein).
const MAX_LINE: usize = 4 * 1024 * 1024;
/// Gleichzeitige Verbindungen.
const MAX_CONNECTIONS: usize = 16;
/// So lange wartet eine Verbindung höchstens auf den UI-Thread.
const REPLY_TIMEOUT: Duration = Duration::from_secs(15 * 60);
/// Höchstens so lange darf die erste (unauthentifizierte) Zeile einer Verbindung brauchen.
#[cfg(not(test))]
const AUTH_TIMEOUT: Duration = Duration::from_secs(5);
#[cfg(test)]
const AUTH_TIMEOUT: Duration = Duration::from_millis(120);

pub(crate) type Wake = Arc<dyn Fn() + Send + Sync>;

struct Job {
    cmd: Command,
    settle: bool,
    /// Zielfenster (`"window"` der Anfrage); `None` = zuletzt fokussiertes.
    window: Option<String>,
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
        disc::ensure_private_dir(&dir).map_err(|e| format!("directory {}: {e}", dir.display()))?;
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
            return Err(format!("discovery file {}: {e}", file.display()));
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
        loop {
            let (job, exec) = self.queue.front_mut()?;
            // Neuer Auftrag: sein Fenster wählen (und dessen Rechtecke mitschreiben lassen).
            if exec.is_none()
                && let Err(e) = select(host, job.window.as_deref())
            {
                let (job, _) = self.queue.pop_front()?;
                let _ = job.reply.send(Reply { result: Err(e), ack: None });
                continue;
            }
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
    fn set_read_timeout(&self, d: Option<Duration>) -> io::Result<()>;
}

impl Conn for std::net::TcpStream {
    fn split(&self) -> io::Result<Self> {
        self.try_clone()
    }
    fn set_read_timeout(&self, d: Option<Duration>) -> io::Result<()> {
        std::net::TcpStream::set_read_timeout(self, d)
    }
}

#[cfg(unix)]
impl Conn for std::os::unix::net::UnixStream {
    fn split(&self) -> io::Result<Self> {
        self.try_clone()
    }
    fn set_read_timeout(&self, d: Option<Duration>) -> io::Result<()> {
        std::os::unix::net::UnixStream::set_read_timeout(self, d)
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
                &format!("Unix socket {} unavailable ({e}) – listening on 127.0.0.1", path.display()),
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
                    let e =
                        CmdError::new("failed", "too many connections").hint("Keep connections open and reuse them");
                    let _ = writeln!(stream, "{}", error_line(None, None, &e));
                    continue;
                }
                active.fetch_add(1, Ordering::Relaxed);
                let (token, tx, wake, done) = (token.clone(), tx.clone(), wake.clone(), active.clone());
                let spawned = std::thread::Builder::new().name("velt-devtools-conn".into()).spawn(move || {
                    // Auch bei einer Panik im Verbindungs-Thread muss der Platz frei werden.
                    struct Guard(Arc<AtomicUsize>);
                    impl Drop for Guard {
                        fn drop(&mut self) {
                            self.0.fetch_sub(1, Ordering::Relaxed);
                        }
                    }
                    let _guard = Guard(done);
                    serve_conn(stream, &token, &tx, &wake);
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
    let mut first = true;
    // Unauthentifizierte Verbindungen dürfen den Platz nicht unbegrenzt blockieren:
    // absolute Frist für die erste Zeile (auch bei langsamem Trickle).
    let auth_deadline = Instant::now() + AUTH_TIMEOUT;
    loop {
        buf.clear();
        if first {
            if read_line_until(&mut reader, &mut buf, MAX_LINE, Some(auth_deadline)).is_err() {
                return;
            }
        } else {
            let _ = reader.get_ref().set_read_timeout(None);
            match (&mut reader).take(MAX_LINE as u64 + 1).read_until(b'\n', &mut buf) {
                Ok(0) | Err(_) => return,
                Ok(_) => {}
            }
        }
        if buf.is_empty() {
            return;
        }
        if buf.len() > MAX_LINE {
            let e = CmdError::new("bad_request", format!("request larger than {} MiB", MAX_LINE >> 20));
            let _ = writeln!(writer, "{}", error_line(None, None, &e));
            return;
        }
        let text = String::from_utf8_lossy(&buf);
        let line = text.trim();
        if line.is_empty() {
            continue;
        }
        let (resp, ack, authorized) = handle(line, token, tx, wake);
        let sent = writer.write_all(resp.as_bytes()).and_then(|_| writer.write_all(b"\n")).and_then(|_| writer.flush());
        if let Some(ack) = ack {
            let _ = ack.send(());
        }
        if sent.is_err() {
            return;
        }
        if !authorized && first {
            // Falsches/fehlendes Token oder kaputtes JSON: Verbindung schließen statt offen halten.
            return;
        }
        if first {
            first = false;
            let _ = reader.get_ref().set_read_timeout(None);
        }
    }
}

/// Liest eine Zeile bis `\n` oder `limit+1` Bytes; mit `deadline` höchstens bis dahin.
fn read_line_until<S: Conn>(
    reader: &mut BufReader<S>,
    buf: &mut Vec<u8>,
    limit: usize,
    deadline: Option<Instant>,
) -> io::Result<()> {
    loop {
        let now = Instant::now();
        if let Some(d) = deadline {
            if now >= d {
                return Err(io::Error::new(io::ErrorKind::TimedOut, "Authentifizierungsfrist abgelaufen"));
            }
            reader.get_ref().set_read_timeout(Some(d.saturating_duration_since(now)))?;
        }
        let available = reader.fill_buf()?;
        if available.is_empty() {
            return Ok(());
        }
        let newline = available.iter().position(|&b| b == b'\n').map(|i| i + 1);
        let room = limit.saturating_add(1).saturating_sub(buf.len());
        let take = newline.unwrap_or(available.len()).min(room);
        buf.extend_from_slice(&available[..take]);
        let done = newline.is_some_and(|n| take == n) || buf.len() > limit || take == 0;
        reader.consume(take);
        if done {
            return Ok(());
        }
        if buf.len() >= limit.saturating_add(1) {
            return Ok(());
        }
    }
}

/// Eine Anfragezeile beantworten (Verbindungs-Thread). Liefert Antwort, optional Bestätigung
/// für `quit` und ob das Token gültig war.
fn handle(line: &str, token: &str, tx: &Sender<Job>, wake: &Wake) -> (String, Option<Sender<()>>, bool) {
    let req = match Json::parse(line) {
        Ok(v) => v,
        Err(e) => {
            let e = CmdError::new("bad_request", format!("invalid JSON: {e}"))
                .hint("One JSON line per request, e.g. {\"cmd\":\"tree\",\"token\":\"…\"}");
            return (error_line(None, None, &e), None, false);
        }
    };
    // Anfrage-Nummer: `req`, oder eine Zahl in `id` (JSON-RPC-Gewohnheit).
    let rid = req.get("req").cloned().or_else(|| req.get("id").filter(|v| matches!(v, Json::Num(_))).cloned());
    let name = req.get("cmd").and_then(Json::as_str).map(str::to_string);
    let authorized = req.get("token").and_then(Json::as_str).is_some_and(|t| disc::tokens_equal(t, token));
    if !authorized {
        let e = CmdError::new("unauthorized", "token missing or wrong")
            .hint("The token is in the discovery file (readable only by this user); `velt devtools` and `velt mcp` send it along.");
        return (error_line(rid, name.as_deref(), &e), None, false);
    }
    let cmd = match Command::from_json(&req) {
        Ok(c) => c,
        Err(e) => return (error_line(rid, name.as_deref(), &e), None, true),
    };
    let cmd_name = cmd.name();
    match cmd {
        // Ohne UI-Thread: funktioniert auch, wenn die App gerade hängt.
        Command::Logs { since, limit, level } => {
            return (ok_line(rid, cmd_name, logs_json(since, limit, level)), None, true);
        }
        Command::Ping => return (ok_line(rid, cmd_name, Json::obj().with("pong", true)), None, true),
        _ => {}
    }
    let settle = req.get("settle").and_then(Json::as_bool).unwrap_or(true);
    let window = match req.get("window") {
        Some(Json::Str(w)) if !w.trim().is_empty() => Some(w.trim().to_string()),
        Some(Json::Num(n)) if *n >= 0.0 && n.fract() == 0.0 => Some(format!("{n}")),
        _ => None,
    };
    let (rtx, rrx) = mpsc::channel();
    if tx.send(Job { cmd, settle, window, reply: rtx }).is_err() {
        let e = CmdError::new("failed", "The app is shutting down");
        return (error_line(rid, Some(cmd_name), &e), None, true);
    }
    wake();
    match rrx.recv_timeout(REPLY_TIMEOUT) {
        Ok(Reply { result: Ok(v), ack }) => (ok_line(rid, cmd_name, v), ack, true),
        Ok(Reply { result: Err(e), ack }) => (error_line(rid, Some(cmd_name), &e), ack, true),
        Err(_) => {
            let e = CmdError::new("timeout", "The app did not respond")
                .hint("UI thread blocked (endless loop, deadlock)? `logs` still answers.");
            (error_line(rid, Some(cmd_name), &e), None, true)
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
    let mode = if headless { "headless" } else { "window" };
    devtools::log::log_with(
        Level::Info,
        "devtools",
        &format!("ready ({mode}, {}) – `velt devtools tree` or `velt mcp`", live.endpoint),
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
            devtools::log::log(Level::Warn, "devtools", &format!("endpoint not started: {e}"));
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
        if runner.windows.is_empty() {
            return None;
        }
        let mut host = WindowHost { r: runner, el, quit: false };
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

/// Die Fenster der App als Ausführungsort; Befehle gelten dem gewählten Fenster.
struct WindowHost<'a> {
    r: &'a mut crate::Runner,
    el: &'a ActiveEventLoop,
    quit: bool,
}

impl WindowHost<'_> {
    fn slot(&mut self) -> &mut crate::windows::Slot {
        let i = self.r.devtools_index();
        &mut self.r.windows[i]
    }
}

impl Host for WindowHost<'_> {
    fn ui(&mut self) -> &mut Ui {
        &mut self.slot().ui
    }

    fn frame(&mut self) {
        // Ein gerade per Klick geöffnetes Fenster gleich anlegen – nicht erst im nächsten Durchlauf.
        self.r.handle_window_requests(self.el);
        let i = self.r.devtools_index();
        self.r.render(i);
    }

    fn tick(&mut self) {}

    fn capture(&mut self) -> Result<(u32, u32, Vec<u8>), String> {
        let i = self.r.devtools_index();
        let r = &mut *self.r;
        let woke = r.wake_gpu();
        let gpu = r.gpu.as_mut().ok_or("no GPU surface")?;
        let s = &mut r.windows[i];
        // Nach dem GPU-Schlaf ist der Glyphen-Atlas neu: erst neu zeichnen.
        if woke {
            crate::windows::paint_frame(&mut s.ui, &mut s.view, &mut s.scene, &mut gpu.renderer.atlas);
        }
        let (w, h) = (s.surface.config.width, s.surface.config.height);
        let px = match &mut s.target {
            Some(t) => gpu.renderer.capture_to(t, &s.scene, w, h),
            None => gpu.renderer.capture(&s.scene, w, h),
        };
        Ok((w, h, px))
    }

    fn resize(&mut self, w: f32, h: f32) {
        let _ = self.slot().window.request_inner_size(winit::dpi::LogicalSize::new(w, h));
    }

    fn title(&self) -> String {
        self.r.windows[self.r.devtools_index()].title.clone()
    }

    fn quit(&mut self) {
        self.quit = true;
    }

    fn headless(&self) -> bool {
        false
    }

    fn busy(&mut self) -> bool {
        // Versteckt oder minimiert (auch: gerade geschlossen und auf ein verstecktes
        // zurückgefallen): es zeichnet nicht, also wartet auch nichts.
        let s = self.slot();
        s.window.is_visible() != Some(false) && s.window.is_minimized() != Some(true) && s.ui.needs_frame()
    }

    fn windows(&mut self) -> Vec<WindowInfo> {
        self.r.window_infos()
    }

    fn select_window(&mut self, sel: Option<&str>) -> Result<(), CmdError> {
        self.r.select_devtools_window(sel)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_bad_json_and_missing_token() {
        let (tx, _rx) = mpsc::channel();
        let wake: Wake = Arc::new(|| {});
        let (r, _, _) = handle("{nope", "t0k", &tx, &wake);
        let v = Json::parse(&r).unwrap();
        assert_eq!(v.get("code").and_then(Json::as_str), Some("bad_request"));
        let (r, _, _) = handle(r#"{"cmd":"tree","req":4}"#, "t0k", &tx, &wake);
        let v = Json::parse(&r).unwrap();
        assert_eq!(v.get("code").and_then(Json::as_str), Some("unauthorized"));
        assert_eq!(v.get("req").and_then(Json::as_u64), Some(4));
        let (r, _, _) = handle(r#"{"cmd":"tre","token":"t0k"}"#, "t0k", &tx, &wake);
        let v = Json::parse(&r).unwrap();
        assert!(v.get("hint").and_then(Json::as_str).unwrap_or("").contains("`tree`"), "{r}");
        // `logs` und `ping` beantwortet der Verbindungs-Thread selbst.
        let (r, _, _) = handle(r#"{"cmd":"ping","token":"t0k","id":9}"#, "t0k", &tx, &wake);
        let v = Json::parse(&r).unwrap();
        assert_eq!(v.get("ok"), Some(&Json::Bool(true)));
        assert_eq!(v.get("req").and_then(Json::as_u64), Some(9));
        let (r, _, _) = handle(r#"{"cmd":"logs","token":"t0k","limit":3}"#, "t0k", &tx, &wake);
        assert!(Json::parse(&r).unwrap().get("result").and_then(|x| x.get("entries")).is_some());
    }

    #[cfg(unix)]
    #[test]
    fn unauthenticated_connections_time_out_or_close() {
        use std::os::unix::net::{UnixListener, UnixStream};
        let dir = std::env::temp_dir().join(format!("velt-devtools-auth-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("auth.sock");
        let listener = UnixListener::bind(&path).unwrap();
        let (tx, _rx) = mpsc::channel();
        let wake: Wake = Arc::new(|| {});
        let server = std::thread::spawn(move || {
            for _ in 0..2 {
                let (s, _) = listener.accept().unwrap();
                let (tx, wake) = (tx.clone(), wake.clone());
                std::thread::spawn(move || serve_conn(s, "t0k", &tx, &wake));
            }
        });
        // 1) Verbindung ohne Daten wird nach der Auth-Frist geschlossen.
        let mut silent = UnixStream::connect(&path).unwrap();
        silent.set_read_timeout(Some(Duration::from_millis(50))).unwrap();
        let start = Instant::now();
        let mut byte = [0u8; 1];
        loop {
            match silent.read(&mut byte) {
                Ok(0) => break,
                Ok(_) => {}
                Err(e) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) => {
                    assert!(Instant::now() - start < Duration::from_secs(2), "Verbindung blieb offen");
                }
                Err(e) => panic!("Lesefehler: {e}"),
            }
        }
        assert!(start.elapsed() >= AUTH_TIMEOUT / 2, "zu früh geschlossen: {:?}", start.elapsed());
        // 2) Falsches Token: Antwort kommt, danach schließt der Server die Verbindung.
        let mut bad = UnixStream::connect(&path).unwrap();
        bad.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        bad.write_all(b"{\"cmd\":\"ping\"}\n").unwrap();
        let mut all = Vec::new();
        bad.read_to_end(&mut all).unwrap();
        assert!(String::from_utf8_lossy(&all).contains("unauthorized"));
        assert!(all.ends_with(b"\n"), "Antwortzeile vollständig");
        server.join().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }
}
