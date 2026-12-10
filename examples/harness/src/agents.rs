//! Die drei Agenten über ihre Kommandozeilen: Claude Code (`claude`), ChatGPT über Codex (`codex`)
//! und Antigravity (`agy`). Jeder Auftrag startet einen Prozess im Druck-Modus mit JSON-Ausgabe.
//! Ein Hintergrund-Thread liest Zeile für Zeile, übersetzt in [`Event`]s, schickt sie über einen
//! Kanal und weckt die UI (`wake_ui`). Die Sitzungs-ID aus der Ausgabe setzt den Chat beim
//! nächsten Auftrag fort (`--resume`, `exec resume`, `--conversation`).

use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::Sender;
use std::sync::{LazyLock, Mutex, MutexGuard};

use serde_json::Value;
use velt::prelude::{spawn_bg, wake_ui};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Agent {
    #[default]
    Claude,
    ChatGpt,
    Antigravity,
}

impl Agent {
    pub const ALL: [Agent; 3] = [Agent::Claude, Agent::ChatGpt, Agent::Antigravity];

    pub fn name(self) -> &'static str {
        match self {
            Agent::Claude => "Claude",
            Agent::ChatGpt => "ChatGPT",
            Agent::Antigravity => "Antigravity",
        }
    }

    /// Was dahinter läuft (Tooltip, Statuszeile).
    pub fn detail(self) -> &'static str {
        match self {
            Agent::Claude => "Claude Code · claude",
            Agent::ChatGpt => "Codex · codex",
            Agent::Antigravity => "Antigravity · agy",
        }
    }

    pub fn program(self) -> &'static str {
        match self {
            Agent::Claude => "claude",
            Agent::ChatGpt => "codex",
            Agent::Antigravity => "agy",
        }
    }

    /// Liegt das Programm auf diesem Rechner?
    pub fn installed(self) -> bool {
        find_program(self.program()).is_some()
    }
}

/// Was ein laufender Auftrag meldet.
#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    /// Sitzungs-ID zum Fortsetzen des Chats.
    Session(String),
    /// Ein Stück Antworttext (live).
    Delta(String),
    /// Ein ganzer Absatz Antworttext (Codex liefert Nachrichten am Stück).
    Paragraph(String),
    /// Ein Arbeitsschritt (Werkzeug, Befehl, Datei).
    Step(String),
    /// Fertig; `error` = Grund, falls es schiefging oder abgebrochen wurde.
    Done { error: Option<String> },
    /// Neue Modellliste eines Agenten (Chat 0).
    Catalog(Agent, Vec<crate::models::Model>),
    /// Der Agent will etwas tun, wofür er fragen muss – die UI zeigt eine Freigabe-Karte und
    /// antwortet mit [`answer`].
    Ask(Ask),
}

/// Eine Freigabe-Anfrage („Darf ich `cargo test` ausführen?“).
#[derive(Debug, Clone, PartialEq)]
pub struct Ask {
    /// Eindeutig je Auftrag; geht unverändert an [`answer`] zurück.
    pub id: String,
    /// Kurz, z. B. „Befehl ausführen“ oder „Datei bearbeiten“.
    pub title: String,
    /// Was genau: der Befehl, der Dateipfad, ein kurzer Diff-Auszug.
    pub detail: String,
}

/// Antwort auf eine Freigabe-Anfrage eines laufenden Auftrags.
pub fn answer(chat: u64, id: &str, allow: bool) {
    let _ = (chat, id, allow); // TODO: an den Agenten zurückgeben (Protokoll je CLI)
}

#[derive(Debug)]
pub struct Event {
    pub chat: u64,
    pub kind: Kind,
}

/// Ein Auftrag: Agent, Modell und Denktiefe (`None` = sein Standard), Sitzung zum Fortsetzen,
/// Arbeitsordner und Konto.
#[derive(Clone, Debug, Default)]
pub struct Job {
    pub agent: Agent,
    pub chat: u64,
    pub prompt: String,
    pub model: Option<String>,
    /// `low`, `medium`, `high`, `xhigh`, `max` (Codex kennt `minimal` … `xhigh`).
    pub effort: Option<String>,
    pub session: Option<String>,
    pub cwd: PathBuf,
    /// Ordner eines weiteren Kontos (`CLAUDE_CONFIG_DIR`, `CODEX_HOME`, `--gemini-dir`);
    /// `None` = das normale Konto des Rechners.
    pub home: Option<PathBuf>,
}

/// Auftrag im Hintergrund starten. Ergebnisse kommen über `tx`; jede Meldung weckt die UI.
pub fn start(job: Job, tx: Sender<Event>) {
    spawn_bg(move || {
        let chat = job.chat;
        let send = |kind: Kind| {
            let _ = tx.send(Event { chat, kind });
            wake_ui();
        };
        match run(&job, &send) {
            Ok(error) => send(Kind::Done { error }),
            Err(e) => send(Kind::Done { error: Some(e) }),
        }
    });
}

/// Laufenden Auftrag eines Chats abbrechen.
pub fn stop(chat: u64) {
    let child = children().remove(&chat);
    if let Some(mut child) = child {
        stopped().insert(chat);
        let _ = child.kill();
    }
}

static CHILDREN: LazyLock<Mutex<HashMap<u64, Child>>> = LazyLock::new(Default::default);
static STOPPED: LazyLock<Mutex<HashSet<u64>>> = LazyLock::new(Default::default);

fn children() -> MutexGuard<'static, HashMap<u64, Child>> {
    CHILDREN.lock().unwrap_or_else(|e| e.into_inner())
}

fn stopped() -> MutexGuard<'static, HashSet<u64>> {
    STOPPED.lock().unwrap_or_else(|e| e.into_inner())
}

/// Startet den Prozess, liest seine Ausgabe und gibt den Fehlergrund zurück (oder `None`).
fn run(job: &Job, send: &dyn Fn(Kind)) -> Result<Option<String>, String> {
    let (agent, chat) = (job.agent, job.chat);
    let (model, effort, session) = (job.model.as_deref(), job.effort.as_deref(), job.session.as_deref());
    let program = find_program(agent.program()).ok_or_else(|| {
        format!("`{}` nicht gefunden – ist {} installiert und angemeldet?", agent.program(), agent.name())
    })?;
    // Ein Prompt, der mit „-“ beginnt, würde sonst als Option gelesen.
    let prompt = if job.prompt.starts_with('-') { format!(" {}", job.prompt) } else { job.prompt.clone() };

    let mut cmd = Command::new(&program);
    if let Some(home) = &job.home {
        let _ = std::fs::create_dir_all(home);
        match agent {
            Agent::Claude => cmd.env("CLAUDE_CONFIG_DIR", home),
            Agent::ChatGpt => cmd.env("CODEX_HOME", home),
            Agent::Antigravity => cmd.arg("--gemini-dir").arg(home),
        };
    }
    match agent {
        Agent::Claude => {
            cmd.args(["-p", &prompt, "--output-format", "stream-json", "--verbose", "--include-partial-messages"]);
            if let Some(m) = model {
                cmd.args(["--model", m]);
            }
            if let Some(e) = effort {
                cmd.args(["--effort", e]);
            }
            if let Some(id) = session {
                cmd.args(["--resume", id]);
            }
        }
        Agent::ChatGpt => {
            cmd.args(["exec", "--json", "--skip-git-repo-check"]);
            if let Some(m) = model {
                cmd.args(["-m", m]);
            }
            if let Some(e) = effort {
                cmd.args(["-c", &format!("model_reasoning_effort=\"{e}\"")]);
            }
            match session {
                Some(id) => cmd.args(["resume", id, &prompt]),
                None => cmd.arg(&prompt),
            };
        }
        Agent::Antigravity => {
            cmd.args(["-p", &prompt, "--output-format", "stream-json"]);
            if let Some(m) = model {
                cmd.args(["--model", m]);
            }
            if let Some(e) = effort {
                cmd.args(["--effort", e]);
            }
            if let Some(id) = session {
                cmd.args(["--conversation", id]);
            }
        }
    }
    cmd.current_dir(&job.cwd)
        .env("PATH", search_path())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child = cmd.spawn().map_err(|e| format!("{} ließ sich nicht starten: {e}", agent.program()))?;
    let stdout = child.stdout.take().ok_or("keine Ausgabe")?;
    let mut stderr = child.stderr.take().ok_or("keine Fehlerausgabe")?;
    stopped().remove(&chat);
    children().insert(chat, child);

    // stderr parallel leeren, sonst kann ein voller Puffer den Prozess blockieren.
    let err_thread = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = stderr.read_to_string(&mut s);
        s
    });

    let mut st = ParseState::default();
    for line in BufReader::new(stdout).lines() {
        let Ok(line) = line else { break };
        let Ok(v) = serde_json::from_str::<Value>(line.trim()) else { continue };
        for kind in parse(agent, &v, &mut st) {
            send(kind);
        }
    }

    let child = children().remove(&chat);
    let status = child.and_then(|mut c| c.wait().ok());
    let stderr = err_thread.join().unwrap_or_default();
    if stopped().remove(&chat) {
        return Ok(Some("Abgebrochen".into()));
    }
    if st.error.is_some() {
        return Ok(st.error);
    }
    match status {
        Some(s) if !s.success() && !st.finished => Ok(Some(last_lines(&stderr).unwrap_or_else(|| format!("{s}")))),
        _ if !st.has_text && !st.finished => Ok(Some(last_lines(&stderr).unwrap_or_else(|| "Keine Antwort".into()))),
        _ => Ok(None),
    }
}

#[derive(Default)]
struct ParseState {
    has_text: bool,
    /// Nächstes Textstück beginnt einen neuen Absatz (neuer Block bzw. Schritt).
    new_block: bool,
    last_step: Option<i64>,
    seen_steps: HashSet<i64>,
    finished: bool,
    error: Option<String>,
}

impl ParseState {
    fn text(&mut self, t: &str, out: &mut Vec<Kind>) {
        if t.is_empty() {
            return;
        }
        if self.new_block && self.has_text {
            out.push(Kind::Delta("\n\n".into()));
        }
        self.new_block = false;
        self.has_text = true;
        out.push(Kind::Delta(t.to_string()));
    }
}

fn s(v: &Value, key: &str) -> Option<String> {
    v.get(key).and_then(Value::as_str).filter(|x| !x.is_empty()).map(str::to_string)
}

fn parse(agent: Agent, v: &Value, st: &mut ParseState) -> Vec<Kind> {
    let mut out = Vec::new();
    match agent {
        Agent::Claude => parse_claude(v, st, &mut out),
        Agent::ChatGpt => parse_codex(v, st, &mut out),
        Agent::Antigravity => parse_agy(v, st, &mut out),
    }
    out
}

/// `claude -p --output-format stream-json --verbose --include-partial-messages`
fn parse_claude(v: &Value, st: &mut ParseState, out: &mut Vec<Kind>) {
    // Unteragenten (Task) schreiben in denselben Strom – deren Text gehört nicht in die Antwort.
    let sub = v.get("parent_tool_use_id").is_some_and(|p| !p.is_null());
    match v.get("type").and_then(Value::as_str) {
        Some("system") if s(v, "subtype").as_deref() == Some("init") => {
            if let Some(id) = s(v, "session_id") {
                out.push(Kind::Session(id));
            }
        }
        Some("stream_event") if !sub => {
            let ev = &v["event"];
            match ev.get("type").and_then(Value::as_str) {
                Some("content_block_start") => st.new_block = true,
                Some("content_block_delta") if ev["delta"]["type"] == "text_delta" => {
                    st.text(ev["delta"]["text"].as_str().unwrap_or(""), out)
                }
                _ => {}
            }
        }
        Some("assistant") if !sub => {
            for block in v["message"]["content"].as_array().into_iter().flatten() {
                if block["type"] == "tool_use" {
                    out.push(Kind::Step(describe_tool(block["name"].as_str().unwrap_or("Werkzeug"), &block["input"])));
                }
            }
        }
        Some("result") => {
            st.finished = true;
            if let Some(id) = s(v, "session_id") {
                out.push(Kind::Session(id));
            }
            let result = s(v, "result");
            if v["is_error"].as_bool() == Some(true) {
                st.error = Some(result.unwrap_or_else(|| s(v, "subtype").unwrap_or_else(|| "Fehler".into())));
            } else if !st.has_text
                && let Some(r) = result
            {
                st.text(&r, out);
            }
        }
        _ => {}
    }
}

/// `codex exec --json`
fn parse_codex(v: &Value, st: &mut ParseState, out: &mut Vec<Kind>) {
    match v.get("type").and_then(Value::as_str) {
        Some("thread.started") => {
            if let Some(id) = s(v, "thread_id") {
                out.push(Kind::Session(id));
            }
        }
        Some(t @ ("item.started" | "item.completed")) => {
            let item = &v["item"];
            let done = t == "item.completed";
            match item.get("type").and_then(Value::as_str) {
                Some("agent_message") if done => {
                    if let Some(text) = s(item, "text") {
                        st.has_text = true;
                        out.push(Kind::Paragraph(text));
                    }
                }
                Some("command_execution") if !done => {
                    out.push(Kind::Step(format!("Befehl  {}", short(&s(item, "command").unwrap_or_default(), 90))))
                }
                Some("file_change") if done => {
                    let paths: Vec<String> = item["changes"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|c| s(c, "path"))
                        .map(|p| file_name(&p))
                        .collect();
                    out.push(Kind::Step(format!("Bearbeitet  {}", short(&paths.join(", "), 90))));
                }
                Some("mcp_tool_call") if !done => {
                    out.push(Kind::Step(format!("Werkzeug  {}", s(item, "tool").unwrap_or_default())))
                }
                Some("web_search") if !done => {
                    out.push(Kind::Step(format!("Websuche  {}", short(&s(item, "query").unwrap_or_default(), 90))))
                }
                Some("error") => st.error = s(item, "message"),
                _ => {}
            }
        }
        Some("turn.completed") => st.finished = true,
        Some("turn.failed") => {
            st.finished = true;
            st.error = s(&v["error"], "message").or_else(|| Some("Codex meldet einen Fehler".into()));
        }
        Some("error") => st.error = s(v, "message"),
        _ => {}
    }
}

/// `agy -p --output-format stream-json`
fn parse_agy(v: &Value, st: &mut ParseState, out: &mut Vec<Kind>) {
    match v.get("event").and_then(Value::as_str) {
        Some("init") => {
            if let Some(id) = s(v, "conversation_id") {
                out.push(Kind::Session(id));
            }
        }
        Some("step_update") => {
            let su = &v["step_update"];
            let index = su["step_index"].as_i64().unwrap_or(-1);
            let kind = su["step_type"].as_str().unwrap_or("");
            match kind {
                "user_input" => {}
                "agent_response" => {
                    if st.last_step != Some(index) {
                        st.new_block = true;
                        st.last_step = Some(index);
                    }
                    st.text(su["text_delta"].as_str().unwrap_or(""), out);
                }
                other if !other.is_empty() && st.seen_steps.insert(index) => {
                    out.push(Kind::Step(humanize(other)));
                }
                _ => {}
            }
        }
        Some("result") => {
            st.finished = true;
            let r = &v["result"];
            if let Some(id) = s(r, "conversation_id") {
                out.push(Kind::Session(id));
            }
            match r["status"].as_str() {
                Some("SUCCESS") | None => {
                    if !st.has_text
                        && let Some(text) = s(r, "response")
                    {
                        st.text(&text, out);
                    }
                }
                Some(other) => {
                    st.error = s(r, "error").or_else(|| s(r, "message")).or_else(|| Some(format!("Status {other}")))
                }
            }
        }
        Some("error") => st.error = s(v, "message").or_else(|| s(&v["error"], "message")),
        _ => {}
    }
}

/// „Bash  cargo test“, „Read  main.rs“ – Werkzeugname und das Wichtigste aus der Eingabe.
fn describe_tool(name: &str, input: &Value) -> String {
    let arg = ["command", "file_path", "path", "pattern", "url", "query", "description", "prompt"]
        .iter()
        .find_map(|k| s(input, k))
        .map(|a| if a.contains('/') && !a.contains(' ') { file_name(&a) } else { a })
        .unwrap_or_default();
    if arg.is_empty() { name.to_string() } else { format!("{name}  {}", short(&arg, 90)) }
}

fn humanize(step_type: &str) -> String {
    let mut s = step_type.replace('_', " ");
    if let Some(f) = s.get(0..1) {
        s.replace_range(0..1, &f.to_uppercase());
    }
    s
}

fn file_name(p: &str) -> String {
    Path::new(p).file_name().and_then(|n| n.to_str()).unwrap_or(p).to_string()
}

fn short(s: &str, max: usize) -> String {
    let line = s.lines().next().unwrap_or("").trim();
    if line.chars().count() <= max {
        line.to_string()
    } else {
        format!("{} …", line.chars().take(max).collect::<String>())
    }
}

fn last_lines(s: &str) -> Option<String> {
    let lines: Vec<&str> = s.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    if lines.is_empty() {
        return None;
    }
    Some(lines[lines.len().saturating_sub(3)..].join("\n"))
}

/// Aus dem Finder gestartete Apps bekommen nur einen kurzen `PATH`; die CLIs liegen meist in
/// `~/.local/bin` oder Homebrew.
pub(crate) fn search_path() -> String {
    let mut dirs: Vec<PathBuf> =
        std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default();
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    for extra in [
        home.join(".local/bin"),
        home.join(".bun/bin"),
        home.join(".npm-global/bin"),
        home.join(".cargo/bin"),
        PathBuf::from("/opt/homebrew/bin"),
        PathBuf::from("/usr/local/bin"),
        PathBuf::from("/usr/bin"),
        PathBuf::from("/bin"),
    ] {
        if !dirs.contains(&extra) {
            dirs.push(extra);
        }
    }
    std::env::join_paths(dirs).map(|p| p.to_string_lossy().into_owned()).unwrap_or_default()
}

pub(crate) fn find_program(name: &str) -> Option<PathBuf> {
    let exe = if cfg!(windows) { format!("{name}.exe") } else { name.to_string() };
    std::env::split_paths(&search_path()).map(|d| d.join(&exe)).find(|p| p.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_lines(agent: Agent, lines: &[&str]) -> (Vec<Kind>, ParseState) {
        let mut st = ParseState::default();
        let mut out = Vec::new();
        for l in lines {
            out.extend(parse(agent, &serde_json::from_str(l).unwrap(), &mut st));
        }
        (out, st)
    }

    fn text_of(out: &[Kind]) -> String {
        out.iter()
            .filter_map(|k| match k {
                Kind::Delta(t) | Kind::Paragraph(t) => Some(t.as_str()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn claude_streams_text_steps_and_session() {
        let (out, st) = run_lines(
            Agent::Claude,
            &[
                r#"{"type":"system","subtype":"init","session_id":"S1"}"#,
                r#"{"type":"stream_event","event":{"type":"content_block_start","content_block":{"type":"text"}},"parent_tool_use_id":null}"#,
                r#"{"type":"stream_event","event":{"type":"content_block_delta","delta":{"type":"text_delta","text":"Hallo "}},"parent_tool_use_id":null}"#,
                r#"{"type":"stream_event","event":{"type":"content_block_delta","delta":{"type":"text_delta","text":"Velt"}},"parent_tool_use_id":null}"#,
                r#"{"type":"assistant","message":{"content":[{"type":"tool_use","name":"Bash","input":{"command":"cargo test"}}]},"parent_tool_use_id":null}"#,
                r#"{"type":"stream_event","event":{"type":"content_block_delta","delta":{"type":"text_delta","text":"geheim"}},"parent_tool_use_id":"toolu_1"}"#,
                r#"{"type":"stream_event","event":{"type":"content_block_start","content_block":{"type":"text"}},"parent_tool_use_id":null}"#,
                r#"{"type":"stream_event","event":{"type":"content_block_delta","delta":{"type":"text_delta","text":"Fertig"}},"parent_tool_use_id":null}"#,
                r#"{"type":"result","subtype":"success","is_error":false,"result":"Hallo Velt\n\nFertig","session_id":"S1"}"#,
            ],
        );
        assert_eq!(out[0], Kind::Session("S1".into()));
        assert!(out.contains(&Kind::Step("Bash  cargo test".into())));
        assert_eq!(text_of(&out), "Hallo Velt\n\nFertig", "Unteragent bleibt draußen, neuer Block = Absatz");
        assert!(st.finished && st.error.is_none());
    }

    #[test]
    fn claude_error_result_is_reported() {
        let (_, st) = run_lines(
            Agent::Claude,
            &[r#"{"type":"result","subtype":"error_during_execution","is_error":true,"result":"Limit erreicht"}"#],
        );
        assert_eq!(st.error.as_deref(), Some("Limit erreicht"));
    }

    #[test]
    fn codex_messages_commands_and_failure() {
        let (out, st) = run_lines(
            Agent::ChatGpt,
            &[
                r#"{"type":"thread.started","thread_id":"T1"}"#,
                r#"{"type":"turn.started"}"#,
                r#"{"type":"item.started","item":{"id":"i1","type":"command_execution","command":"ls -la"}}"#,
                r#"{"type":"item.completed","item":{"id":"i2","type":"agent_message","text":"Hallo Velt"}}"#,
                r#"{"type":"turn.completed","usage":{}}"#,
            ],
        );
        assert_eq!(out[0], Kind::Session("T1".into()));
        assert_eq!(out[1], Kind::Step("Befehl  ls -la".into()));
        assert_eq!(out[2], Kind::Paragraph("Hallo Velt".into()));
        assert!(st.finished && st.error.is_none());

        let (_, st) = run_lines(Agent::ChatGpt, &[r#"{"type":"turn.failed","error":{"message":"Kein Zugang"}}"#]);
        assert_eq!(st.error.as_deref(), Some("Kein Zugang"));
    }

    #[test]
    fn antigravity_deltas_steps_and_session() {
        let (out, st) = run_lines(
            Agent::Antigravity,
            &[
                r#"{"event":"init","conversation_id":"C1"}"#,
                r#"{"event":"step_update","step_update":{"step_index":0,"state":"DONE","step_type":"user_input"}}"#,
                r#"{"event":"step_update","step_update":{"step_index":1,"state":"ACTIVE","step_type":"agent_response","text_delta":"eins\nzw"}}"#,
                r#"{"event":"step_update","step_update":{"step_index":1,"state":"DONE","step_type":"agent_response","text_delta":"ei\n"}}"#,
                r#"{"event":"step_update","step_update":{"step_index":2,"state":"ACTIVE","step_type":"run_command"}}"#,
                r#"{"event":"step_update","step_update":{"step_index":2,"state":"DONE","step_type":"run_command"}}"#,
                r#"{"event":"step_update","step_update":{"step_index":3,"state":"ACTIVE","step_type":"agent_response","text_delta":"drei"}}"#,
                r#"{"event":"result","result":{"conversation_id":"C1","status":"SUCCESS","response":"egal"}}"#,
            ],
        );
        assert_eq!(out[0], Kind::Session("C1".into()));
        assert_eq!(out.iter().filter(|k| matches!(k, Kind::Step(_))).count(), 1, "ein Schritt je step_index");
        assert!(out.contains(&Kind::Step("Run command".into())));
        assert_eq!(text_of(&out), "eins\nzwei\n\n\ndrei");
        assert!(st.finished && st.error.is_none());
    }

    #[test]
    fn prompt_paths_and_lines_are_shortened() {
        assert_eq!(describe_tool("Read", &serde_json::json!({"file_path": "/a/b/main.rs"})), "Read  main.rs");
        assert_eq!(describe_tool("Bash", &serde_json::json!({"command": "echo a/b c"})), "Bash  echo a/b c");
        assert_eq!(short("eins\nzwei", 10), "eins");
        assert_eq!(last_lines("a\n\nb\nc\nd\n").as_deref(), Some("b\nc\nd"));
    }
}
