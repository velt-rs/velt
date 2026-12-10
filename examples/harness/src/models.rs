//! Modelllisten der drei Agenten, so wie ihre eigenen Auswahlmenüs sie zeigen. Jeder Agent gibt
//! sie nur über sein eigenes Protokoll heraus:
//!
//! - Claude Code: Steuerbefehl `initialize` im Stream-JSON-Modus → `models`
//! - Codex: `codex app-server`, JSON-RPC `model/list`
//! - Antigravity: `agy acp` (Agent Client Protocol), `session/new` → `configOptions` „model“
//!
//! Die Abfrage dauert ein paar Sekunden; darum liegen die Listen in einem Cache, die App startet
//! sofort damit und fragt höchstens alle zwölf Stunden neu.

use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Sender};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};
use velt::prelude::{spawn_bg, wake_ui};

use crate::agents::{Agent, Event, Kind, find_program, search_path};

#[derive(Clone, Debug, PartialEq)]
pub struct Model {
    /// Was die CLI mit `--model` versteht.
    pub id: String,
    pub name: String,
    pub description: String,
    /// Das Modell, das der Agent ohne Wahl nimmt.
    pub default: bool,
}

/// Eine Liste je Agent, in der Reihenfolge von [`Agent::ALL`].
pub type Catalog = [Vec<Model>; 3];

pub fn slot(a: Agent) -> usize {
    Agent::ALL.iter().position(|x| *x == a).unwrap_or(0)
}

const MAX_AGE: Duration = Duration::from_secs(12 * 3600);

/// Listen aus dem Cache und ob sie noch frisch sind.
pub fn cached() -> (Catalog, bool) {
    let empty: Catalog = Default::default();
    let Some(v) =
        cache_path().and_then(|p| std::fs::read_to_string(p).ok()).and_then(|s| serde_json::from_str::<Value>(&s).ok())
    else {
        return (empty, false);
    };
    let saved = v["saved"].as_u64().unwrap_or(0);
    let fresh = now_secs().saturating_sub(saved) < MAX_AGE.as_secs();
    let catalog: Catalog = Agent::ALL.map(|a| {
        v[key(a)]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|m| {
                Some(Model {
                    id: m["id"].as_str()?.to_string(),
                    name: m["name"].as_str()?.to_string(),
                    description: m["description"].as_str().unwrap_or("").to_string(),
                    default: m["default"].as_bool().unwrap_or(false),
                })
            })
            .collect()
    });
    let complete = catalog.iter().all(|l| !l.is_empty());
    (catalog, fresh && complete)
}

/// Alle drei im Hintergrund neu abfragen. Jede fertige Liste kommt als `Kind::Catalog` (Chat 0);
/// am Ende wird der Cache geschrieben – gescheiterte Abfragen behalten ihren alten Stand.
pub fn refresh(tx: Sender<Event>) {
    spawn_bg(move || {
        let (rtx, rrx) = mpsc::channel();
        for a in Agent::ALL {
            let rtx = rtx.clone();
            std::thread::spawn(move || {
                let _ = rtx.send((a, if a.installed() { fetch(a) } else { Err("nicht installiert".into()) }));
            });
        }
        drop(rtx);
        let (mut catalog, _) = cached();
        for (a, result) in rrx {
            if let Ok(list) = result
                && !list.is_empty()
            {
                catalog[slot(a)] = list.clone();
                let _ = tx.send(Event { chat: 0, kind: Kind::Catalog(a, list) });
                wake_ui();
            }
        }
        save(&catalog);
    });
}

fn fetch(a: Agent) -> Result<Vec<Model>, String> {
    let timeout = Duration::from_secs(25);
    match a {
        Agent::Claude => {
            let v = rpc(
                "claude",
                &["-p", "--input-format", "stream-json", "--output-format", "stream-json", "--verbose"],
                &[json!({"type": "control_request", "request_id": "models", "request": {"subtype": "initialize"}})],
                |v| v["type"] == "control_response",
                timeout,
            )?;
            Ok(claude_models(&v["response"]["response"]["models"]))
        }
        Agent::ChatGpt => {
            let v = rpc(
                "codex",
                &["app-server"],
                &[
                    json!({"id": 1, "method": "initialize", "params": {"clientInfo": {"name": "velt-harness", "title": "Good Harness (Velt)", "version": env!("CARGO_PKG_VERSION")}}}),
                    json!({"method": "initialized"}),
                    json!({"id": 2, "method": "model/list", "params": {}}),
                ],
                |v| v["id"] == 2,
                timeout,
            )?;
            Ok(codex_models(&v["result"]["data"]))
        }
        Agent::Antigravity => {
            let home = std::env::var("HOME").unwrap_or_else(|_| "/".into());
            let v = rpc(
                "agy",
                &["acp"],
                &[
                    json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": 1, "clientCapabilities": {}}}),
                    json!({"jsonrpc": "2.0", "id": 2, "method": "session/new", "params": {"cwd": home, "mcpServers": []}}),
                ],
                |v| v["id"] == 2,
                timeout,
            )?;
            Ok(agy_models(&v["result"]))
        }
    }
}

/// Claude Code nennt jedes Modell, das es ausführen kann; das eigene Menü zeigt die Kurznamen
/// (`opus`, `sonnet` …). „default“ ist nur ein Verweis auf eines davon.
fn claude_models(list: &Value) -> Vec<Model> {
    let list: &[Value] = list.as_array().map(Vec::as_slice).unwrap_or(&[]);
    let default_target = list.iter().find(|m| m["value"] == "default").and_then(|m| m["resolvedModel"].as_str());
    let mut out: Vec<Model> = list
        .iter()
        .filter_map(|m| {
            let id = m["value"].as_str()?;
            if id == "default" || id.starts_with("claude-") {
                return None;
            }
            Some(Model {
                id: id.to_string(),
                name: m["displayName"].as_str().unwrap_or(id).to_string(),
                description: m["description"].as_str().unwrap_or("").to_string(),
                default: default_target.is_some() && m["resolvedModel"].as_str() == default_target,
            })
        })
        .collect();
    one_default(&mut out);
    out
}

/// Codex: was sein Menü zeigt (nicht `hidden`), je Modellreihe nur die neueste Version.
fn codex_models(list: &Value) -> Vec<Model> {
    let all: Vec<Model> = list
        .as_array()
        .into_iter()
        .flatten()
        .filter(|m| m["hidden"] != true)
        .filter_map(|m| {
            let id = m["model"].as_str()?;
            Some(Model {
                id: id.to_string(),
                name: m["displayName"].as_str().unwrap_or(id).to_string(),
                description: m["description"].as_str().unwrap_or("").to_string(),
                default: m["isDefault"] == true,
            })
        })
        .collect();
    let mut out: Vec<Model> = all
        .iter()
        .filter(|m| {
            let (fam, ver) = family_version(&m.name);
            m.default || all.iter().all(|o| family_version(&o.name).0 != fam || family_version(&o.name).1 <= ver)
        })
        .cloned()
        .collect();
    one_default(&mut out);
    out
}

/// Antigravity: die Modellwahl der Sitzung (ohne Denkstufe im Namen).
fn agy_models(result: &Value) -> Vec<Model> {
    let Some(opt) = result["configOptions"].as_array().into_iter().flatten().find(|o| o["id"] == "model") else {
        return Vec::new();
    };
    let current = opt["currentValue"].as_str().unwrap_or("");
    let mut out: Vec<Model> = opt["options"]
        .as_array()
        .into_iter()
        .flatten()
        .take(16)
        .filter_map(|o| {
            let id = o["value"].as_str()?;
            Some(Model {
                id: id.to_string(),
                name: o["name"].as_str().unwrap_or(id).to_string(),
                description: o["description"].as_str().unwrap_or("").to_string(),
                default: id == current,
            })
        })
        .collect();
    one_default(&mut out);
    out
}

/// „GPT-6.2-Sol“ → („gpt sol“, [6, 2]); nur die erste Zahl ist die Version.
fn family_version(name: &str) -> (String, Vec<u32>) {
    let start = name.find(|c: char| c.is_ascii_digit());
    let (family, version) = match start {
        Some(i) => {
            let end = name[i..].find(|c: char| !(c.is_ascii_digit() || c == '.')).map(|e| i + e).unwrap_or(name.len());
            let v = name[i..end].trim_end_matches('.');
            (format!("{} {}", &name[..i], &name[end..]), v.split('.').filter_map(|p| p.parse().ok()).collect())
        }
        None => (name.to_string(), Vec::new()),
    };
    let family = family
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    (family, version)
}

/// Genau ein Standard: der erste markierte, sonst der erste der Liste.
fn one_default(list: &mut [Model]) {
    let first = list.iter().position(|m| m.default).unwrap_or(0);
    for (i, m) in list.iter_mut().enumerate() {
        m.default = i == first;
    }
}

/// Prozess starten, JSON-Zeilen schreiben und lesen, bis `done` passt oder die Zeit um ist.
fn rpc(
    program: &str,
    args: &[&str],
    input: &[Value],
    done: impl Fn(&Value) -> bool,
    timeout: Duration,
) -> Result<Value, String> {
    let path = find_program(program).ok_or_else(|| format!("{program} nicht gefunden"))?;
    let mut child = Command::new(path)
        .args(args)
        .env("PATH", search_path())
        .current_dir(std::env::var("HOME").unwrap_or_else(|_| "/".into()))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    let mut stdin = child.stdin.take().ok_or("kein stdin")?;
    let stdout = child.stdout.take().ok_or("kein stdout")?;
    for v in input {
        writeln!(stdin, "{v}").map_err(|e| e.to_string())?;
    }
    let _ = stdin.flush();
    let (ltx, lrx) = mpsc::channel::<String>();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if ltx.send(line).is_err() {
                break;
            }
        }
    });
    let deadline = Instant::now() + timeout;
    let result = loop {
        match lrx.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
            Ok(line) => {
                if let Ok(v) = serde_json::from_str::<Value>(line.trim())
                    && done(&v)
                {
                    break Ok(v);
                }
            }
            Err(_) => break Err(format!("{program}: keine Antwort")),
        }
    };
    drop(stdin);
    let _ = child.kill();
    let _ = child.wait();
    result
}

fn key(a: Agent) -> &'static str {
    match a {
        Agent::Claude => "claude",
        Agent::ChatGpt => "chatgpt",
        Agent::Antigravity => "antigravity",
    }
}

fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn cache_path() -> Option<PathBuf> {
    let home = PathBuf::from(std::env::var_os("HOME")?);
    let base = if cfg!(target_os = "macos") {
        home.join("Library/Caches")
    } else {
        std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from).unwrap_or_else(|| home.join(".cache"))
    };
    Some(base.join("velt-harness").join("models.json"))
}

fn save(catalog: &Catalog) {
    let Some(path) = cache_path() else { return };
    let mut v = json!({ "saved": now_secs() });
    for a in Agent::ALL {
        v[key(a)] = Value::Array(
            catalog[slot(a)]
                .iter()
                .map(|m| json!({"id": m.id, "name": m.name, "description": m.description, "default": m.default}))
                .collect(),
        );
    }
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let tmp = path.with_extension("json.tmp");
    if std::fs::write(&tmp, v.to_string()).is_ok() {
        let _ = std::fs::rename(tmp, path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn claude_shows_short_names_and_marks_the_default() {
        let list = json!([
            {"value": "default", "resolvedModel": "claude-opus-5-5", "displayName": "Default (recommended)"},
            {"value": "opus", "resolvedModel": "claude-opus-5-5", "displayName": "Opus 5.5", "description": "Komplex"},
            {"value": "sonnet", "resolvedModel": "claude-sonnet-5-5", "displayName": "Sonnet 5.5"},
            {"value": "claude-opus-4-8", "resolvedModel": "claude-opus-4-8", "displayName": "Opus 4.8"}
        ]);
        let m = claude_models(&list);
        assert_eq!(m.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), ["opus", "sonnet"]);
        assert!(m[0].default && !m[1].default);
        assert_eq!(m[0].description, "Komplex");
    }

    #[test]
    fn codex_keeps_the_newest_of_each_line() {
        let list = json!([
            {"model": "gpt-6.2-sol", "displayName": "GPT-6.2-Sol", "isDefault": true},
            {"model": "gpt-6.2-astra", "displayName": "GPT-6.2-Astra"},
            {"model": "gpt-6.1-terra", "displayName": "GPT-6.1 Terra"},
            {"model": "gpt-6.1-sol", "displayName": "GPT-6.1-Sol"},
            {"model": "gpt-6-luna", "displayName": "GPT-6-Luna"},
            {"model": "gpt-5.6-luna", "displayName": "GPT-5.6-Luna"},
            {"model": "secret", "displayName": "Secret", "hidden": true}
        ]);
        let ids: Vec<String> = codex_models(&list).into_iter().map(|m| m.id).collect();
        assert_eq!(ids, ["gpt-6.2-sol", "gpt-6.2-astra", "gpt-6.1-terra", "gpt-6-luna"]);
        assert_eq!(family_version("GPT-6.1 Terra"), ("gpt terra".into(), vec![6, 1]));
    }

    #[test]
    fn antigravity_reads_the_model_option() {
        let result = json!({"configOptions": [
            {"id": "mode", "options": [{"value": "x", "name": "X"}]},
            {"id": "model", "currentValue": "gemini-4-neon", "options": [
                {"value": "gemini-4-neon", "name": "Gemini 4 Neon"},
                {"value": "gemini-4-carbon", "name": "Gemini 4 Carbon"}
            ]}
        ]});
        let m = agy_models(&result);
        assert_eq!(m.len(), 2);
        assert!(m[0].default && m[1].name == "Gemini 4 Carbon");
    }
}
