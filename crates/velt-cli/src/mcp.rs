//! `velt mcp` – MCP-Server über stdio (JSON-RPC 2.0, eine Nachricht je Zeile): KI-Agents bauen,
//! starten, sehen, bedienen und debuggen Velt-Apps damit selbstständig.
//!
//! Spricht beide Protokoll-Generationen („dual-era“):
//! - **älter** (2024-11-05 … 2025-11-25): `initialize`-Handshake, danach `tools/list`, `tools/call`
//! - **neu** (ab 2026-07-28): Version, Client-Fähigkeiten und -Info stehen je Anfrage in `_meta`,
//!   `server/discover` statt Handshake, Ergebnisse tragen `resultType`
//!
//! stdout gehört allein dem Protokoll; eigene Meldungen gehen nach stderr, die Ausgabe gestarteter
//! Apps und von Cargo wird mitgeschrieben (`velt_logs`, `velt_build`).

mod cargo;
mod session;
mod tools;

use std::io::{BufRead, Read, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use serde_json::{Map, Value, json};

/// Neue Generation (Metadaten je Anfrage).
const MODERN: &[&str] = &["2026-07-28"];
/// Ältere Generation mit `initialize` – neueste zuerst.
const LEGACY: &[&str] = &["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

const META_VERSION: &str = "io.modelcontextprotocol/protocolVersion";
const META_CAPS: &str = "io.modelcontextprotocol/clientCapabilities";
const META_SERVER: &str = "io.modelcontextprotocol/serverInfo";
/// Größte eingehende JSON-RPC-Zeile (schützt den Server vor Speicher-DoS).
const MAX_LINE: usize = 4 * 1024 * 1024;

/// JSON-RPC-Fehlercodes.
const PARSE_ERROR: i64 = -32700;
const INVALID_REQUEST: i64 = -32600;
const METHOD_NOT_FOUND: i64 = -32601;
const INVALID_PARAMS: i64 = -32602;
const UNSUPPORTED_VERSION: i64 = -32022;

const INSTRUCTIONS: &str = "Velt builds GPU-rendered desktop apps in Rust. These tools let you build, run, see and \
    drive the app like a user. Typical loop: edit code → velt_build (fix errors) → velt_run → velt_tree (find \
    elements) → velt_click / velt_type / velt_press → velt_wait for the result → velt_screenshot to check visuals → \
    velt_logs for errors. Select elements by test_id (`id`) where possible, otherwise by visible `text`; coordinates are \
    logical points as shown in velt_tree. Actions wait until the UI settled. A panic in an event handler does not \
    crash the app: it is reported with the element path and a hint in the action result and in velt_logs. \
    velt_run_script runs many steps in one call; velt_test runs cargo test. Before guessing a Velt API, search the \
    guide with velt_docs – it returns the matching sections with working code.";

pub(crate) fn print_help() {
    println!(
        r#"velt mcp – MCP-Server (stdio) für KI-Agents: bauen, starten, sehen, klicken, prüfen

AUFRUF:
  velt mcp [--project <ordner>] [--headless]

  --project <ordner>   Projektordner (Vorgabe: aktueller Ordner)
  --headless           Apps immer ohne Fenster starten (Vorgabe: Fenster, wenn ein Bildschirm da ist)

Einbinden, z. B. in .mcp.json des Projekts (legt `velt new` schon an):
  {{ "mcpServers": {{ "velt": {{ "type": "stdio", "command": "velt", "args": ["mcp"] }} }} }}
Claude Code ohne .mcp.json: claude mcp add velt -- velt mcp

Werkzeuge: velt_build, velt_run, velt_stop, velt_screenshot, velt_tree, velt_click, velt_type,
velt_press, velt_scroll, velt_wait, velt_inspect, velt_logs, velt_perf, velt_run_script,
velt_test, velt_new, velt_add, velt_doctor, velt_docs, velt_command.
Läuft schon ein `velt dev`-Fenster des Projekts, dockt der Server daran an. Ohne Binary
(UI-Paket aus `velt new --template plugin`) starten die Werkzeuge examples/demo.rs.
Doku: docs/ai/mcp.md im Velt-Repository."#
    );
}

pub(crate) fn run(args: &[String]) -> ExitCode {
    let mut project = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let mut headless = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--project" => {
                let Some(p) = args.get(i + 1) else {
                    eprintln!("velt mcp: --project braucht einen Ordner");
                    return ExitCode::from(2);
                };
                project = project.join(p);
                i += 2;
            }
            "--headless" => {
                headless = true;
                i += 1;
            }
            other => {
                eprintln!("velt mcp: unbekannte Option '{other}' – Hilfe mit `velt mcp --help`");
                return ExitCode::from(2);
            }
        }
    }
    let project = project.canonicalize().unwrap_or(project);
    let mut server = Server::new(project, headless);
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut input = stdin.lock();
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match (&mut input).take(MAX_LINE as u64 + 1).read_until(b'\n', &mut buf) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        if buf.len() > MAX_LINE {
            let reply =
                error(Value::Null, PARSE_ERROR, &format!("request line too large (max {} MiB)", MAX_LINE >> 20), None)
                    .to_string();
            let mut out = stdout.lock();
            let _ = writeln!(out, "{reply}").and_then(|_| out.flush());
            break;
        }
        let line = String::from_utf8_lossy(&buf);
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(reply) = server.handle_line(line) {
            let mut out = stdout.lock();
            if writeln!(out, "{reply}").and_then(|_| out.flush()).is_err() {
                break;
            }
        }
    }
    server.shutdown();
    ExitCode::SUCCESS
}

pub(crate) struct Server {
    tools: tools::Tools,
}

fn server_info() -> Value {
    json!({"name": "velt", "title": "Velt", "version": env!("CARGO_PKG_VERSION")})
}

fn all_versions() -> Vec<&'static str> {
    MODERN.iter().chain(LEGACY).copied().collect()
}

fn error(id: Value, code: i64, message: &str, data: Option<Value>) -> Value {
    let mut e = json!({"code": code, "message": message});
    if let Some(d) = data {
        e["data"] = d;
    }
    json!({"jsonrpc": "2.0", "id": id, "error": e})
}

impl Server {
    pub fn new(project: PathBuf, headless: bool) -> Server {
        Server { tools: tools::Tools::new(project, headless) }
    }

    pub fn shutdown(&mut self) {
        self.tools.shutdown();
    }

    /// Eine Zeile vom Client → Antwortzeile (`None` bei Benachrichtigungen und Antworten).
    pub fn handle_line(&mut self, line: &str) -> Option<String> {
        let msg: Value = match serde_json::from_str(line) {
            Ok(v) => v,
            Err(e) => return Some(error(Value::Null, PARSE_ERROR, &format!("Parse error: {e}"), None).to_string()),
        };
        match msg {
            // Stapel (nur ältere Revisionen) – trotzdem freundlich beantworten.
            Value::Array(items) => {
                let replies: Vec<Value> = items.into_iter().filter_map(|m| self.handle(m)).collect();
                (!replies.is_empty()).then(|| Value::Array(replies).to_string())
            }
            m => self.handle(m).map(|v| v.to_string()),
        }
    }

    fn handle(&mut self, msg: Value) -> Option<Value> {
        let Value::Object(obj) = msg else {
            return Some(error(Value::Null, INVALID_REQUEST, "Invalid Request: expected a JSON object", None));
        };
        let method = obj.get("method").and_then(Value::as_str)?.to_string();
        // Ohne `id`: Benachrichtigung (initialized, cancelled, …) – keine Antwort.
        let id = obj.get("id").cloned()?;
        let params = obj.get("params").cloned().unwrap_or_else(|| json!({}));
        let meta = params.get("_meta");
        let modern = match meta.and_then(|m| m.get(META_VERSION)) {
            None => false,
            Some(v) => {
                let requested = v.as_str().unwrap_or("");
                if !MODERN.contains(&requested) {
                    let data = json!({"supported": all_versions(), "requested": v});
                    return Some(error(id, UNSUPPORTED_VERSION, "Unsupported protocol version", Some(data)));
                }
                if meta.and_then(|m| m.get(META_CAPS)).is_none() {
                    let msg = format!("Invalid params: _meta is missing {META_CAPS}");
                    return Some(error(id, INVALID_PARAMS, &msg, None));
                }
                true
            }
        };
        let result = match method.as_str() {
            "initialize" => Ok(initialize(&params)),
            "ping" => Ok(json!({})),
            "server/discover" => Ok(json!({
                "supportedVersions": all_versions(),
                "capabilities": {"tools": {}},
                "_meta": {META_SERVER: server_info()},
                "instructions": INSTRUCTIONS,
            })),
            "tools/list" => Ok(json!({"tools": tools::definitions()})),
            "tools/call" => self.call_tool(&params),
            other => Err((METHOD_NOT_FOUND, format!("Method not found: {other}"))),
        };
        Some(match result {
            Ok(mut r) => {
                // Neue Generation: jedes Ergebnis mit `resultType` und Server-Identität in `_meta`.
                if modern || method == "server/discover" {
                    r["resultType"] = json!("complete");
                    if !r.get("_meta").is_some_and(Value::is_object) {
                        r["_meta"] = json!({});
                    }
                    r["_meta"][META_SERVER] = server_info();
                }
                json!({"jsonrpc": "2.0", "id": id, "result": r})
            }
            Err((code, msg)) => error(id, code, &msg, None),
        })
    }

    fn call_tool(&mut self, params: &Value) -> Result<Value, (i64, String)> {
        let name = params
            .get("name")
            .and_then(Value::as_str)
            .ok_or((INVALID_PARAMS, "Invalid params: tools/call needs a tool `name`".to_string()))?;
        let args = match params.get("arguments") {
            None | Some(Value::Null) => Map::new(),
            Some(Value::Object(m)) => m.clone(),
            Some(_) => return Err((INVALID_PARAMS, "Invalid params: `arguments` must be an object".into())),
        };
        let out = self.tools.call(name, &args).ok_or_else(|| (INVALID_PARAMS, format!("Unknown tool: {name}")))?;
        Ok(json!({"content": out.content, "isError": out.is_error}))
    }
}

/// Handshake der älteren Generation: angefragte Version, wenn wir sie können, sonst unsere neueste.
fn initialize(params: &Value) -> Value {
    let requested = params.get("protocolVersion").and_then(Value::as_str).unwrap_or("");
    let version = if LEGACY.contains(&requested) { requested } else { LEGACY[0] };
    json!({
        "protocolVersion": version,
        "capabilities": {"tools": {"listChanged": false}},
        "serverInfo": server_info(),
        "instructions": INSTRUCTIONS,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn server() -> Server {
        Server::new(std::env::temp_dir(), true)
    }

    fn ask(s: &mut Server, v: Value) -> Value {
        serde_json::from_str(&s.handle_line(&v.to_string()).expect("Antwort erwartet")).unwrap()
    }

    #[test]
    fn legacy_handshake_and_listing() {
        let mut s = server();
        let r = ask(
            &mut s,
            json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"t","version":"1"}}}),
        );
        assert_eq!(r["result"]["protocolVersion"], "2025-06-18");
        assert_eq!(r["result"]["serverInfo"]["name"], "velt");
        assert!(r["result"].get("resultType").is_none());
        assert!(s.handle_line(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#).is_none());
        let r = ask(
            &mut s,
            json!({"jsonrpc":"2.0","id":2,"method":"initialize","params":{"protocolVersion":"1999-01-01"}}),
        );
        assert_eq!(r["result"]["protocolVersion"], LEGACY[0]);
        let r = ask(&mut s, json!({"jsonrpc":"2.0","id":"x","method":"tools/list"}));
        assert_eq!(r["id"], "x");
        assert!(r["result"]["tools"].as_array().unwrap().len() >= 18);
        let r = ask(&mut s, json!({"jsonrpc":"2.0","id":3,"method":"ping"}));
        assert_eq!(r["result"], json!({}));
    }

    #[test]
    fn modern_requests_carry_meta() {
        let mut s = server();
        let meta = json!({META_VERSION: "2026-07-28", META_CAPS: {}, "io.modelcontextprotocol/clientInfo": {"name": "t", "version": "1"}});
        let r = ask(&mut s, json!({"jsonrpc":"2.0","id":1,"method":"server/discover","params":{"_meta": meta}}));
        assert_eq!(r["result"]["resultType"], "complete");
        assert!(r["result"]["supportedVersions"].as_array().unwrap().contains(&json!("2026-07-28")));
        assert_eq!(r["result"]["_meta"][META_SERVER]["name"], "velt");
        let r = ask(&mut s, json!({"jsonrpc":"2.0","id":2,"method":"tools/list","params":{"_meta": meta}}));
        assert_eq!(r["result"]["resultType"], "complete");
        let r = ask(
            &mut s,
            json!({"jsonrpc":"2.0","id":3,"method":"tools/list","params":{"_meta":{META_VERSION:"1900-01-01", META_CAPS:{}}}}),
        );
        assert_eq!(r["error"]["code"], UNSUPPORTED_VERSION);
        assert_eq!(r["error"]["data"]["requested"], "1900-01-01");
        let r = ask(
            &mut s,
            json!({"jsonrpc":"2.0","id":4,"method":"tools/list","params":{"_meta":{META_VERSION:"2026-07-28"}}}),
        );
        assert_eq!(r["error"]["code"], INVALID_PARAMS);
    }

    #[test]
    fn errors() {
        let mut s = server();
        let r: Value = serde_json::from_str(&s.handle_line("{kaputt").unwrap()).unwrap();
        assert_eq!(r["error"]["code"], PARSE_ERROR);
        let r = ask(&mut s, json!({"jsonrpc":"2.0","id":1,"method":"resources/list"}));
        assert_eq!(r["error"]["code"], METHOD_NOT_FOUND);
        let r = ask(&mut s, json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"gibt_es_nicht"}}));
        assert_eq!(r["error"]["code"], INVALID_PARAMS);
        let r = ask(
            &mut s,
            json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"velt_type","arguments":{}}}),
        );
        assert_eq!(r["result"]["isError"], true);
        assert!(s.handle_line(r#"{"jsonrpc":"2.0","id":9,"result":{}}"#).is_none(), "Antworten bleiben unbeantwortet");
    }
}
