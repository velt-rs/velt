//! `velt mcp` von außen: initialize → tools/list → tools/call velt_tree – gegen eine nachgebaute
//! App (Devtools-Endpunkt mit Entdeckungsdatei), damit der Test ohne GPU und ohne Cargo-Build läuft.

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use serde_json::{Value, json};

const TOKEN: &str = "0123456789abcdef0123456789abcdef";
const TREE: &str = "window \"Testapp\" 800x600 @2x\n  button \"Speichern\" #save @10,10 80x30\n";

/// Beantwortet Devtools-Zeilen wie eine echte App (nur ping und tree).
fn answer(line: &str) -> String {
    let req: Value = serde_json::from_str(line).unwrap_or(Value::Null);
    let rid = req.get("req").cloned().unwrap_or(Value::Null);
    if req.get("token").and_then(Value::as_str) != Some(TOKEN) {
        return json!({"req": rid, "ok": false, "error": "Token falsch", "code": "unauthorized"}).to_string();
    }
    match req.get("cmd").and_then(Value::as_str) {
        Some("ping") => json!({"req": rid, "ok": true, "cmd": "ping", "result": {"pong": true}}),
        Some("tree") => json!({"req": rid, "ok": true, "cmd": "tree", "result": {"text": TREE, "count": 2}}),
        other => json!({"req": rid, "ok": false, "error": format!("{other:?} unbekannt"), "code": "bad_request"}),
    }
    .to_string()
}

fn serve<S: std::io::Read + Write>(stream: S, read: impl std::io::Read) {
    let mut w = stream;
    for line in BufReader::new(read).lines().map_while(Result::ok) {
        if writeln!(w, "{}", answer(&line)).is_err() {
            return;
        }
    }
}

/// Startet den Endpunkt und liefert den Endpunkt-Text für die Entdeckungsdatei.
fn fake_app(dir: &Path) -> String {
    #[cfg(unix)]
    {
        let path = dir.join(format!("{}.sock", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let listener = std::os::unix::net::UnixListener::bind(&path).expect("Socket");
        std::thread::spawn(move || {
            for s in listener.incoming().map_while(Result::ok) {
                std::thread::spawn(move || {
                    if let Ok(r) = s.try_clone() {
                        serve(s, r)
                    }
                });
            }
        });
        format!("unix:{}", path.display())
    }
    #[cfg(not(unix))]
    {
        let _ = dir;
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("TCP");
        let port = listener.local_addr().expect("Port").port();
        std::thread::spawn(move || {
            for s in listener.incoming().map_while(Result::ok) {
                std::thread::spawn(move || {
                    if let Ok(r) = s.try_clone() {
                        serve(s, r)
                    }
                });
            }
        });
        format!("tcp:127.0.0.1:{port}")
    }
}

struct Mcp {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    next: u64,
}

impl Mcp {
    fn start(project: &Path, devtools_dir: &Path) -> Mcp {
        let mut child = Command::new(env!("CARGO_BIN_EXE_velt"))
            .args(["mcp", "--project"])
            .arg(project)
            .env("VELT_DEVTOOLS_DIR", devtools_dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .expect("velt mcp startet");
        let stdin = child.stdin.take().expect("stdin");
        let stdout = BufReader::new(child.stdout.take().expect("stdout"));
        Mcp { child, stdin, stdout, next: 0 }
    }

    fn send(&mut self, msg: &Value) {
        writeln!(self.stdin, "{msg}").expect("schreiben");
        self.stdin.flush().expect("flush");
    }

    fn request(&mut self, method: &str, params: Value) -> Value {
        self.next += 1;
        let id = self.next;
        self.send(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}));
        let mut line = String::new();
        self.stdout.read_line(&mut line).expect("Antwort");
        let v: Value = serde_json::from_str(&line).unwrap_or_else(|e| panic!("kein JSON ({e}): {line}"));
        assert_eq!(v["jsonrpc"], "2.0");
        assert_eq!(v["id"], id, "{v}");
        v
    }
}

fn temp_dir(name: &str) -> PathBuf {
    // Kurz halten: Unix-Socket-Pfade dürfen nur ~100 Zeichen lang sein.
    let d = std::env::temp_dir().join(format!("velt-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    velt_core::devtools::ensure_private_dir(&d).expect("Verzeichnis");
    d
}

#[test]
fn initialize_list_and_call_velt_tree() {
    let devtools = temp_dir("mcpt");
    let project = temp_dir("mcpp");
    let endpoint = fake_app(&devtools);
    let info = json!({
        "v": 1, "pid": std::process::id(), "app": "Testapp", "exe": "", "cwd": project.display().to_string(),
        "endpoint": endpoint, "token": TOKEN, "dev": true, "headless": true, "started": 1
    });
    velt_core::devtools::write_private_file(
        &velt_core::devtools::discovery_file(&devtools, std::process::id()),
        &info.to_string(),
    )
    .expect("Entdeckungsdatei");

    let mut mcp = Mcp::start(&project, &devtools);

    // Ältere Generation: Handshake.
    let init = mcp.request(
        "initialize",
        json!({"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "test", "version": "1"}}),
    );
    assert_eq!(init["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(init["result"]["serverInfo"]["name"], "velt");
    assert!(init["result"]["capabilities"]["tools"].is_object());
    mcp.send(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));

    let list = mcp.request("tools/list", json!({}));
    let tools = list["result"]["tools"].as_array().expect("tools");
    let names: Vec<&str> = tools.iter().filter_map(|t| t["name"].as_str()).collect();
    for want in ["velt_build", "velt_run", "velt_tree", "velt_screenshot", "velt_click", "velt_run_script", "velt_docs"]
    {
        assert!(names.contains(&want), "{want} fehlt in {names:?}");
    }
    assert!(tools.iter().all(|t| t["inputSchema"]["type"] == "object"));

    // velt_docs braucht keine App: die Guide-Suche der CLI, offline.
    let docs = mcp.request("tools/call", json!({"name": "velt_docs", "arguments": {"query": "modal form"}}));
    assert_eq!(docs["result"]["isError"], false, "{docs}");
    let text = docs["result"]["content"][0]["text"].as_str().expect("Text");
    assert!(text.contains("velt_docs {\"chapter\"") && text.contains("dialog"), "{text}");

    // velt_tree dockt an die laufende App des Projekts an und liefert ihren Baum.
    let call = mcp.request("tools/call", json!({"name": "velt_tree", "arguments": {}}));
    assert_eq!(call["result"]["isError"], false, "{call}");
    let text = call["result"]["content"][0]["text"].as_str().expect("Text");
    assert!(text.contains("button \"Speichern\" #save"), "{text}");

    // Neue Generation: Metadaten je Anfrage, resultType in jedem Ergebnis.
    let meta = json!({
        "io.modelcontextprotocol/protocolVersion": "2026-07-28",
        "io.modelcontextprotocol/clientCapabilities": {},
        "io.modelcontextprotocol/clientInfo": {"name": "test", "version": "1"}
    });
    let disc = mcp.request("server/discover", json!({"_meta": meta}));
    assert_eq!(disc["result"]["resultType"], "complete");
    assert!(disc["result"]["supportedVersions"].as_array().is_some_and(|v| v.contains(&json!("2026-07-28"))));
    let call = mcp.request("tools/call", json!({"_meta": meta, "name": "velt_tree", "arguments": {}}));
    assert_eq!(call["result"]["resultType"], "complete");
    assert!(call["result"]["content"][0]["text"].as_str().is_some_and(|t| t.contains("Speichern")));

    // Unbekanntes Werkzeug = Protokollfehler, fehlende Argumente = Werkzeugfehler.
    let bad = mcp.request("tools/call", json!({"name": "velt_nope", "arguments": {}}));
    assert_eq!(bad["error"]["code"], -32602);
    let bad = mcp.request("tools/call", json!({"name": "velt_type", "arguments": {}}));
    assert_eq!(bad["result"]["isError"], true);

    drop(mcp.stdin);
    let status = mcp.child.wait().expect("Ende");
    assert!(status.success(), "velt mcp endet sauber, wenn stdin schließt");
    let _ = std::fs::remove_dir_all(&devtools);
    let _ = std::fs::remove_dir_all(&project);
}
