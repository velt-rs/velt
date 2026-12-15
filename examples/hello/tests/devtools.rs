//! Devtools-Endpunkt von außen: `hello` headless mit Devtools starten, Baum lesen, klicken,
//! prüfen, Screenshot holen, beenden. Ohne GPU (z. B. Linux-CI ohne Vulkan) wird übersprungen.

use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use velt::core::devtools as disc;
use velt::ui::devtools::Json;

struct Conn {
    reader: Box<dyn BufRead>,
    writer: Box<dyn Write>,
    token: String,
}

impl Conn {
    fn open(endpoint: &str, token: &str) -> Conn {
        #[cfg(unix)]
        if let Some(path) = endpoint.strip_prefix("unix:") {
            let s = std::os::unix::net::UnixStream::connect(path).expect("Unix-Socket");
            s.set_read_timeout(Some(Duration::from_secs(60))).expect("Timeout");
            let r = s.try_clone().expect("clone");
            return Conn { reader: Box::new(BufReader::new(r)), writer: Box::new(s), token: token.into() };
        }
        let addr = endpoint.strip_prefix("tcp:").expect("Endpunkt unix: oder tcp:");
        let s = std::net::TcpStream::connect(addr).expect("TCP");
        s.set_read_timeout(Some(Duration::from_secs(60))).expect("Timeout");
        let r = s.try_clone().expect("clone");
        Conn { reader: Box::new(BufReader::new(r)), writer: Box::new(s), token: token.into() }
    }

    fn send(&mut self, req: Json) -> Json {
        writeln!(self.writer, "{req}").expect("schreiben");
        self.writer.flush().expect("flush");
        let mut line = String::new();
        self.reader.read_line(&mut line).expect("Antwort");
        Json::parse(line.trim()).unwrap_or_else(|e| panic!("keine JSON-Antwort ({e}): {line}"))
    }

    /// Befehl mit Token; erwartet `ok: true` und liefert `result`.
    fn ok(&mut self, req: Json) -> Json {
        let what = req.to_string();
        let resp = self.send(req.with("token", self.token.as_str()));
        assert_eq!(resp.get("ok").and_then(Json::as_bool), Some(true), "{what} → {resp}");
        resp.get("result").cloned().unwrap_or(Json::Null)
    }
}

fn cmd(name: &str) -> Json {
    Json::obj().with("cmd", name)
}

#[test]
fn tree_click_screenshot_quit() {
    let dir = std::env::temp_dir().join(format!("velt-hello-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    disc::ensure_private_dir(&dir).expect("Verzeichnis");
    let log: PathBuf = dir.join("stderr.log");
    let mut child = Command::new(env!("CARGO_BIN_EXE_hello"))
        .env("VELT_HEADLESS", "1")
        .env("VELT_DEVTOOLS", "1")
        .env("VELT_DEVTOOLS_DIR", &dir)
        .env_remove("VELT_HOT_PATCH")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(std::fs::File::create(&log).expect("Log-Datei"))
        .spawn()
        .expect("hello startet");
    let file = disc::discovery_file(&dir, child.id());

    let t0 = Instant::now();
    let info = loop {
        if let Ok(text) = std::fs::read_to_string(&file) {
            break Json::parse(&text).expect("Entdeckungsdatei ist JSON");
        }
        if let Ok(Some(status)) = child.try_wait() {
            let err = std::fs::read_to_string(&log).unwrap_or_default();
            eprintln!("übersprungen: hello läuft headless nicht ({status}) – vermutlich keine GPU.\n{err}");
            let _ = std::fs::remove_dir_all(&dir);
            return;
        }
        if t0.elapsed() > Duration::from_secs(120) {
            let _ = child.kill();
            panic!("kein Devtools-Endpunkt nach 120 s:\n{}", std::fs::read_to_string(&log).unwrap_or_default());
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    let endpoint = info.get("endpoint").and_then(Json::as_str).expect("endpoint").to_string();
    let token = info.get("token").and_then(Json::as_str).expect("token").to_string();
    assert_eq!(info.get("headless").and_then(Json::as_bool), Some(true));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&file).expect("Datei").permissions().mode() & 0o777;
        assert_eq!(mode, 0o600, "Entdeckungsdatei nur für den Benutzer lesbar");
    }

    let mut c = Conn::open(&endpoint, &token);

    // Ohne Token: abgelehnt; die Verbindung wird danach geschlossen (neue Verbindung mit Token).
    let denied = c.send(cmd("tree"));
    assert_eq!(denied.get("code").and_then(Json::as_str), Some("unauthorized"), "{denied}");
    let mut c = Conn::open(&endpoint, &token);

    let tree = c.ok(cmd("tree"));
    let text = tree.get("text").and_then(Json::as_str).expect("Baum als Text");
    assert!(text.contains("button \"+1\""), "{text}");

    c.ok(cmd("click").with("text", "+1"));
    c.ok(cmd("click").with("text", "+1"));
    let found = c.ok(cmd("assert").with("text", "2").with("exact", true));
    assert_eq!(found.get("found").and_then(|f| f.get("name")).and_then(Json::as_str), Some("2"));

    let missing = c.send(cmd("click").with("text", "Gibt es nicht").with("token", token.as_str()));
    assert_eq!(missing.get("code").and_then(Json::as_str), Some("not_found"), "{missing}");

    let shot = c.ok(cmd("screenshot").with("max_width", 320));
    assert_eq!(shot.get("width").and_then(Json::as_u64), Some(320));
    let png = shot.get("png_base64").and_then(Json::as_str).expect("PNG");
    assert!(png.starts_with("iVBORw0KGgo"), "PNG-Signatur");

    c.ok(cmd("quit"));
    let t0 = Instant::now();
    let status = loop {
        if let Ok(Some(s)) = child.try_wait() {
            break s;
        }
        assert!(t0.elapsed() < Duration::from_secs(20), "App endet nach quit");
        std::thread::sleep(Duration::from_millis(50));
    };
    assert!(status.success(), "{status}");
    assert!(!file.exists(), "Entdeckungsdatei wird beim Beenden entfernt");
    let _ = std::fs::remove_dir_all(&dir);
}
