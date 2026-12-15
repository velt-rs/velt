//! Die Werkzeuge von `velt mcp`: Beschreibungen (lehren das Modell, wie man sie nutzt) und
//! ihre Ausführung über Cargo, den `velt`-Befehl und den Devtools-Endpunkt der App.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;

use serde_json::{Map, Value, json};

use super::cargo;
use super::session::{self, Session};
use crate::devtools_cli::{describe_error, log_line, next_since};

type Args = Map<String, Value>;

/// Ergebnis eines Werkzeugs (`content` + `isError` im MCP-Ergebnis).
pub(crate) struct Output {
    pub content: Vec<Value>,
    pub is_error: bool,
}

impl Output {
    fn text(s: impl Into<String>) -> Output {
        Output { content: vec![json!({"type": "text", "text": s.into()})], is_error: false }
    }

    fn error(s: impl Into<String>) -> Output {
        Output { content: vec![json!({"type": "text", "text": s.into()})], is_error: true }
    }

    fn push_text(&mut self, s: impl Into<String>) {
        self.content.push(json!({"type": "text", "text": s.into()}));
    }

    fn push_image(&mut self, png_base64: &str) {
        self.content.push(json!({"type": "image", "data": png_base64, "mimeType": "image/png"}));
    }
}

// ====================================================================== Beschreibungen

const SELECTOR_HELP: &str = "Select the element by `id` (test_id – most robust), `text` (visible text or accessible \
                             name), `role` (+ optional text), `node` (id from velt_tree) or `x`+`y` (logical points, \
                             as printed by velt_tree).";

fn selector_props() -> Map<String, Value> {
    let v = json!({
        "id": {"type": "string", "description": "test_id of the element (set in code with .test_id(\"save\"))"},
        "text": {"type": "string", "description": "Visible text or accessible name; exact match wins, then case-insensitive, then substring"},
        "role": {"type": "string", "description": "Role filter: button, textbox, checkbox, switch, tab, menuitem, link, … (see velt_tree)"},
        "node": {"type": "integer", "description": "Node id from velt_tree (valid until the UI is rebuilt)"},
        "x": {"type": "number", "description": "X in logical points (pt) – use together with y"},
        "y": {"type": "number", "description": "Y in logical points (pt) – use together with x"},
        "exact": {"type": "boolean", "description": "Only exact text matches"}
    });
    match v {
        Value::Object(m) => m,
        _ => Map::new(),
    }
}

fn schema(props: Value, required: &[&str], with_selector: bool) -> Value {
    let mut p = if with_selector { selector_props() } else { Map::new() };
    if let Value::Object(extra) = props {
        p.extend(extra);
    }
    let mut s = json!({"type": "object", "properties": p, "additionalProperties": false});
    if !required.is_empty() {
        s["required"] = json!(required);
    }
    s
}

/// Was ein Werkzeug außer dem Selektor an die App weiterreicht. Jeder Schlüssel muss im
/// Eingabe-Schema stehen (`additionalProperties: false`) – `forwarded_keys_are_declared` prüft das.
const FORWARD: &[(&str, &[&str])] = &[
    ("velt_screenshot", &["max_height", "pad", "window"]),
    ("velt_tree", &["format", "max_nodes", "window"]),
    ("velt_click", &["button", "count", "settle", "window"]),
    ("velt_type", &["id", "node", "clear", "submit", "settle", "window"]),
    ("velt_press", &["key", "mods", "repeat", "settle", "window"]),
    ("velt_scroll", &["dx", "dy", "settle", "window"]),
    ("velt_wait", &["gone", "timeout_ms", "ms", "frames", "window"]),
    ("velt_logs", &["since", "level", "limit"]),
    ("velt_perf", &["reset", "ms", "window"]),
];

/// Werkzeuge, die mit einem Fenster der App arbeiten (Parameter `window`; geprüft im Test).
#[cfg(test)]
const WINDOWED: &[&str] = &[
    "velt_screenshot",
    "velt_tree",
    "velt_click",
    "velt_type",
    "velt_press",
    "velt_scroll",
    "velt_wait",
    "velt_inspect",
    "velt_perf",
    "velt_run_script",
    "velt_command",
];

fn forwarded(tool: &str) -> &'static [&'static str] {
    FORWARD.iter().find(|(t, _)| *t == tool).map_or(&[], |(_, keys)| keys)
}

fn tool(name: &str, title: &str, description: String, input: Value, read_only: bool) -> Value {
    json!({
        "name": name,
        "title": title,
        "description": description,
        "inputSchema": input,
        "annotations": {
            "title": title,
            "readOnlyHint": read_only,
            "destructiveHint": false,
            "openWorldHint": false
        }
    })
}

/// Alle Werkzeuge mit Beschreibung und Eingabe-Schema (für `tools/list`).
pub(crate) fn definitions() -> Vec<Value> {
    let screenshot_flag = json!({"screenshot": {"type": "boolean", "description": "Also return a screenshot after the action (saves a round trip)"}});
    let project =
        json!({"type": "string", "description": "Project directory (default: the directory velt mcp was started in)"});
    let settle = json!({"type": "boolean", "description": "Wait until animations and scrolling settled before returning (default true)"});
    let window = json!({"type": "string", "description": "Target window if the app has several: \"main\", its Window::id, its title or number (\"#1\"). Default: the focused window. velt_command {\"cmd\": \"info\"} lists the open windows"});
    let action_props = |extra: Value| -> Value {
        let mut m = match screenshot_flag.clone() {
            Value::Object(m) => m,
            _ => Map::new(),
        };
        m.insert("settle".into(), settle.clone());
        m.insert("window".into(), window.clone());
        if let Value::Object(e) = extra {
            m.extend(e);
        }
        Value::Object(m)
    };
    vec![
        tool(
            "velt_build",
            "Build the app",
            "Build the Velt app with cargo and get compiler errors/warnings in a compact form (file:line:col with the \
             code snippet) plus the executable path. Run it after editing Rust code, before velt_run or velt_test. \
             Without `bin` it builds the project's own package (or the whole workspace).\n\
             Examples: {} · {\"bin\": \"showcase\"} · {\"release\": true}"
                .into(),
            schema(
                json!({
                    "bin": {"type": "string", "description": "Binary or package to build"},
                    "release": {"type": "boolean", "description": "Optimized build (only for performance checks)"},
                    "project": project
                }),
                &[],
                false,
            ),
            false,
        ),
        tool(
            "velt_run",
            "Start or attach to the app",
            "Make the app available to the other velt_* tools: attaches to an app of this project that is already \
             running with devtools (e.g. a `velt dev` window), otherwise builds and starts one. Without a display it \
             runs headless (offscreen, identical rendering). Returns the app info and the current UI tree.\n\
             After code changes: `velt dev` windows hot-patch or restart by themselves; an app started here needs \
             {\"restart\": true}. Every other tool auto-starts the app if nothing runs, so velt_run is only needed to \
             choose options.\n\
             Examples: {} · {\"bin\": \"hello\"} · {\"headless\": true, \"size\": \"1280x800\"} · {\"restart\": true} · \
             {\"args\": [\"--page\", \"kit\"]}"
                .into(),
            schema(
                json!({
                    "bin": {"type": "string", "description": "Binary or package to run (needed in workspaces with several apps)"},
                    "headless": {"type": "boolean", "description": "true = offscreen without a window, false = window; default: window if a display is available"},
                    "size": {"type": "string", "description": "Headless window size in pt, e.g. \"1280x800\""},
                    "args": {"type": "array", "items": {"type": "string"}, "description": "Extra command line arguments for the app"},
                    "restart": {"type": "boolean", "description": "Rebuild and restart an app started by velt_run (an attached velt dev window is reloaded instead)"},
                    "release": {"type": "boolean", "description": "Run an optimized build"},
                    "project": project
                }),
                &[],
                false,
            ),
            false,
        ),
        tool(
            "velt_stop",
            "Stop the app",
            "Stop the app started by velt_run. An attached `velt dev` window is only detached (it keeps running) \
             unless quit=true.\nExamples: {} · {\"quit\": true}"
                .into(),
            schema(json!({"quit": {"type": "boolean", "description": "Also quit an attached app"}}), &[], false),
            false,
        ),
        tool(
            "velt_screenshot",
            "Screenshot",
            format!(
                "Screenshot of the running app as an image (PNG, downscaled to max_width, default 1280 px). Click \
                 coordinates are logical points (pt) like in velt_tree, not image pixels: \
                 x_pt = origin_x + x_px / px_per_pt (values in the text part). Optionally crop to one element to see \
                 details – {SELECTOR_HELP}\nExamples: {{}} · {{\"id\": \"settings-dialog\", \"pad\": 16}} · \
                 {{\"max_width\": 800}} · {{\"path\": \"shots/home.png\"}}"
            ),
            schema(
                json!({
                    "max_width": {"type": "integer", "description": "Maximum image width in px (default 1280)"},
                    "max_height": {"type": "integer", "description": "Maximum image height in px"},
                    "pad": {"type": "number", "description": "Margin around a cropped element in pt (default 8)"},
                    "path": {"type": "string", "description": "Also save the PNG here (relative to the project)"},
                    "window": window
                }),
                &[],
                true,
            ),
            true,
        ),
        tool(
            "velt_tree",
            "UI tree",
            "The visible UI as a compact semantic tree: one line per element with role, name, #test_id, value, \
             state flags and bounds in pt (\"@x,y wxh\"). Cheapest way to understand the screen and find selectors \
             – prefer it over screenshots for navigation, use screenshots to judge visuals. While a modal dialog is \
             open only the dialog is listed (nothing else is clickable). Password fields are masked. With several \
             windows every tool works on the focused one (a newly opened window comes to the front) unless \
             `window` names another; action results list the windows when one opened or closed.\n\
             Examples: {} · {\"format\": \"json\"} · {\"max_nodes\": 1000} · {\"window\": \"settings\"}"
                .into(),
            schema(
                json!({
                    "format": {"type": "string", "enum": ["text", "json"], "description": "text (default, compact) or json"},
                    "max_nodes": {"type": "integer", "description": "Limit (default 400)"},
                    "window": window
                }),
                &[],
                false,
            ),
            true,
        ),
        tool(
            "velt_click",
            "Click",
            format!(
                "Click an element and wait until the UI settled (animations, transitions). {SELECTOR_HELP} Fails with \
                 suggestions when nothing matches, and names the covering element when something (toast, overlay) \
                 is on top. Errors raised by the click handler are reported in the result.\n\
                 Examples: {{\"id\": \"save\"}} · {{\"text\": \"New chat\"}} · {{\"role\": \"checkbox\", \"text\": \
                 \"Remember me\"}} · {{\"x\": 120, \"y\": 340, \"button\": \"right\"}} · {{\"text\": \"notes.md\", \
                 \"count\": 2}}"
            ),
            schema(
                action_props(json!({
                    "button": {"type": "string", "enum": ["left", "right", "middle"], "description": "Mouse button (default left)"},
                    "count": {"type": "integer", "minimum": 1, "maximum": 3, "description": "2 = double click"}
                })),
                &[],
                true,
            ),
            false,
        ),
        tool(
            "velt_type",
            "Type text",
            "Type text into a text field: the focused one, or the field given by `id`, `node` or `into` (a selector \
             object; the field is focused first). `clear` replaces the current content, `submit` presses Enter \
             afterwards. Typed text from password fields is never echoed back.\n\
             Examples: {\"text\": \"Ada Lovelace\", \"id\": \"name\"} · {\"text\": \"velt\", \"into\": {\"text\": \
             \"Search\"}, \"submit\": true} · {\"text\": \"42\", \"clear\": true}"
                .into(),
            schema(
                action_props(json!({
                    "text": {"type": "string", "description": "Text to type"},
                    "id": {"type": "string", "description": "test_id of the field"},
                    "node": {"type": "integer", "description": "Node id of the field (velt_tree)"},
                    "into": {"type": "object", "description": "Selector of the field, e.g. {\"text\": \"Email\"} or {\"role\": \"textbox\"}"},
                    "clear": {"type": "boolean", "description": "Select all and replace"},
                    "submit": {"type": "boolean", "description": "Press Enter afterwards"}
                })),
                &["text"],
                false,
            ),
            false,
        ),
        tool(
            "velt_press",
            "Press a key",
            "Press a key or shortcut (goes to the focused element, else to the window). Keys: enter, escape, tab, \
             backspace, delete, up, down, left, right, home, end, pageup, pagedown, space, f1–f12 or one character. \
             Modifiers: shift, ctrl, alt, cmd, primary (= cmd on macOS, ctrl elsewhere – use it for app shortcuts).\n\
             Examples: {\"key\": \"escape\"} · {\"key\": \"primary+s\"} · {\"key\": \"tab\", \"repeat\": 3} · \
             {\"key\": \"z\", \"mods\": \"primary+shift\"}"
                .into(),
            schema(
                action_props(json!({
                    "key": {"type": "string", "description": "Key, optionally with modifiers: \"enter\", \"cmd+k\""},
                    "mods": {"type": "string", "description": "Modifiers joined with +, e.g. \"shift\" or \"primary+shift\""},
                    "repeat": {"type": "integer", "minimum": 1, "maximum": 200}
                })),
                &["key"],
                false,
            ),
            false,
        ),
        tool(
            "velt_scroll",
            "Scroll",
            format!(
                "Scroll over an element or point (positive dy scrolls down), then wait until momentum settled. Use \
                 it to bring elements into view before clicking them – velt_tree only lists what is visible. \
                 {SELECTOR_HELP} Without a selector it scrolls at the window center.\n\
                 Examples: {{\"id\": \"message-list\", \"dy\": 600}} · {{\"x\": 400, \"y\": 300, \"dy\": -200}} · \
                 {{\"text\": \"Gallery\", \"dx\": 300}}"
            ),
            schema(
                action_props(json!({
                    "dy": {"type": "number", "description": "Vertical distance in pt (positive = down)"},
                    "dx": {"type": "number", "description": "Horizontal distance in pt (positive = right)"}
                })),
                &[],
                true,
            ),
            false,
        ),
        tool(
            "velt_wait",
            "Wait",
            format!(
                "Wait until an element appears (or disappears with gone=true), up to timeout_ms (default 5000, max \
                 120000) – or wait a fixed time with ms, or a number of rendered frames with frames. Prefer waiting \
                 for an element over fixed delays. {SELECTOR_HELP}\n\
                 Examples: {{\"text\": \"Saved\"}} · {{\"id\": \"spinner\", \"gone\": true, \"timeout_ms\": 15000}} · \
                 {{\"ms\": 300}} · {{\"frames\": 30}}"
            ),
            schema(
                json!({
                    "gone": {"type": "boolean", "description": "Wait until the element is gone"},
                    "timeout_ms": {"type": "integer", "minimum": 1, "maximum": 120000, "description": "Give up after this many ms (default 5000)"},
                    "ms": {"type": "integer", "minimum": 0, "description": "Just wait this long (takes precedence over frames and a selector)"},
                    "frames": {"type": "integer", "minimum": 0, "description": "Just wait this many frames (takes precedence over a selector)"},
                    "window": window
                }),
                &[],
                true,
            ),
            true,
        ),
        tool(
            "velt_inspect",
            "Inspect an element",
            format!(
                "Details of one element: layout rect, padding/gap/alignment, colors, radius, event handlers, \
                 accessibility role, states (hovered, focused, disabled, …) and its path in the tree. Use it to debug \
                 layout and \"my click does nothing\" (no handler? disabled? covered?). {SELECTOR_HELP}\n\
                 Examples: {{\"id\": \"save\"}} · {{\"text\": \"Settings\", \"role\": \"button\"}}"
            ),
            schema(json!({"window": window}), &[], true),
            true,
        ),
        tool(
            "velt_logs",
            "Logs and errors",
            "The app's log: errors with element path and a fix hint (e.g. a panic inside an on_click handler – the \
             app keeps running and shows a banner), warnings and app messages, plus new stdout/stderr output of an \
             app started by velt_run. Incremental: pass since = `last` from the previous call.\n\
             Examples: {} · {\"level\": \"error\"} · {\"since\": 42}"
                .into(),
            schema(
                json!({
                    "since": {"type": "integer", "description": "Only entries after this sequence number"},
                    "level": {"type": "string", "enum": ["debug", "info", "warn", "error"], "description": "Minimum level"},
                    "limit": {"type": "integer", "description": "Max entries (default 100)"}
                }),
                &[],
                false,
            ),
            true,
        ),
        tool(
            "velt_perf",
            "Performance",
            "Frame timing (CPU ms p50/p95/max), fps, rebuilds vs. relayouts, element and GPU instance counts, plus \
             hints (e.g. \"every frame rebuilds the view\"). To measure an interaction: {\"reset\": true}, act, then \
             call again. Numbers from debug builds are much slower than release (see debug_build).\n\
             Examples: {} · {\"reset\": true} · {\"ms\": 2000}"
                .into(),
            schema(
                json!({
                    "reset": {"type": "boolean", "description": "Reset the counters"},
                    "ms": {"type": "integer", "description": "Sample for this long before answering"},
                    "window": window
                }),
                &[],
                false,
            ),
            true,
        ),
        tool(
            "velt_run_script",
            "Run a UI script",
            "Run several UI steps in one call – fast for flows and regression checks. Steps separated by `;` or \
             newlines: click <x> <y>, click-id, click-text, double-click-*, right-click-*, hover-*, move <x> <y>, \
             focus-id, type <text>, key <key> [mods], scroll <x> <y> <dy>, drag <x1> <y1> <x2> <y2>, wait \
             <frames|300ms|2s>, wait-id, wait-text, wait-gone-id, wait-gone-text (up to 5 s), assert-id, \
             assert-text, resize <w> <h>, theme light|dark|system, locale <tag>, screenshot <file>, window \
             <main|id|title|#n> (following steps go to that window; waits up to 5 s for it to open). Stops at the \
             first failing step and says which.\n\
             mode \"live\" (default) runs in the running app; \"fresh\" starts a clean headless instance (like CI) and \
             returns its final screenshot.\n\
             Examples: {\"script\": \"click-text +1; click-text +1; assert-text 2\"} · {\"script\": \"click-id \
             open-settings; wait-text Settings; key escape; wait-gone-text Settings\", \"mode\": \"fresh\"}"
                .into(),
            schema(
                json!({
                    "script": {"type": "string", "description": "Steps separated by ; or newlines (# starts a comment line)"},
                    "mode": {"type": "string", "enum": ["live", "fresh"], "description": "live (default) or fresh headless instance"},
                    "screenshot": {"type": "boolean", "description": "Return a screenshot at the end (always on in fresh mode)"},
                    "bin": {"type": "string", "description": "fresh mode: binary to run"},
                    "size": {"type": "string", "description": "fresh mode: window size in pt, e.g. \"1280x820\""},
                    "args": {"type": "array", "items": {"type": "string"}, "description": "fresh mode: extra app arguments"},
                    "window": window
                }),
                &["script"],
                false,
            ),
            false,
        ),
        tool(
            "velt_test",
            "Run tests",
            "Run cargo test and get a compact summary: passed/failed/ignored counts, the failing tests with their \
             panic messages, or the compile errors.\nExamples: {} · {\"filter\": \"login\"} · {\"package\": \"my-app\"}"
                .into(),
            schema(
                json!({
                    "package": {"type": "string", "description": "Only this package (-p)"},
                    "filter": {"type": "string", "description": "Only tests whose name contains this"},
                    "release": {"type": "boolean"},
                    "project": project
                }),
                &[],
                false,
            ),
            false,
        ),
        tool(
            "velt_new",
            "New project",
            "Create a new Velt project (runs `velt new`): Cargo.toml, src/main.rs, README, AGENTS.md and CLAUDE.md \
             with the rules for Velt code, .mcp.json, a CI workflow with headless screenshots and a dev container. \
             Templates: minimal, dashboard, ai-chat, plugin (a reusable UI package; its demo is examples/demo.rs). \
             Then build and run it with {\"project\": \"<name>\"}.\n\
             Examples: {\"name\": \"notes\"} · {\"name\": \"crm\", \"template\": \"dashboard\"}"
                .into(),
            schema(
                json!({
                    "name": {"type": "string", "description": "Folder and package name: lowercase, digits, - and _"},
                    "template": {"type": "string", "enum": ["minimal", "dashboard", "ai-chat", "plugin"]},
                    "dir": {"type": "string", "description": "Parent directory (default: project directory)"}
                }),
                &["name"],
                false,
            ),
            false,
        ),
        tool(
            "velt_add",
            "Add packages",
            "Add UI packages to the project (runs `velt add`): ready-made components copied into src/components/ \
             (analytics, kanban, data-table, command-palette, updater-ui, ai-chat, settings-panel, auth-modal, \
             cloud-sync), `kit` (enable the optional component kit) or a Velt plugin `velt-<name>` from crates.io. Own changes to \
             installed files are kept unless force=true.\n\
             Examples: {\"packages\": [\"kit\"]} · {\"packages\": [\"data-table\", \"command-palette\"]}"
                .into(),
            schema(
                json!({
                    "packages": {"type": "array", "items": {"type": "string"}, "description": "Package names (see `velt list`)"},
                    "force": {"type": "boolean", "description": "Overwrite changed files (backups as .bak)"},
                    "project": project
                }),
                &["packages"],
                false,
            ),
            false,
        ),
        tool(
            "velt_doctor",
            "Check the environment",
            "Check toolchain and environment (runs `velt doctor`): Rust version against the minimum, C toolchain and \
             linker, system libraries, GPU or software rendering, git, disk space, PATH. Use it when builds or app \
             startup fail for reasons outside the code.\nExample: {}"
                .into(),
            schema(json!({}), &[], false),
            true,
        ),
        tool(
            "velt_docs",
            "Search the Velt guide",
            "Search the Velt guide (offline, matching this CLI version) before guessing an API: returns the \
             best-matching sections with working code. Velt names are close to shadcn/ui and Tailwind, but not \
             identical. `chapter` returns one whole chapter by number or name (recipes, widgets, layout, testing, \
             troubleshooting, api …); without arguments you get the list of chapters.\n\
             Examples: {\"query\": \"modal form\"} · {\"query\": \"virtual_list\"} · {\"chapter\": \"recipes\"} · {}"
                .into(),
            schema(
                json!({
                    "query": {"type": "string", "description": "Search terms, e.g. \"date picker\" or \"on_submit\""},
                    "chapter": {"type": "string", "description": "Chapter number or name, e.g. \"13\" or \"recipes\" (wins over query)"}
                }),
                &[],
                false,
            ),
            true,
        ),
        tool(
            "velt_command",
            "Other devtools commands",
            "Send any other devtools command to the running app. Commands: hover, focus, double_click, right_click, \
             drag {from, to}, assert {selector, gone}, resize {w, h} (pt), theme {mode: light|dark|system}, locale \
             {locale}, state (signal and hook values – name your own with velt::ui::devtools::expose), reload \
             (re-apply hot-patched values and rebuild the view; changed Rust code needs velt_run {\"restart\": \
             true}), info (app, open windows, version and all commands).\n\
             Examples: {\"cmd\": \"theme\", \"args\": {\"mode\": \"dark\"}} · {\"cmd\": \"hover\", \"args\": {\"id\": \
             \"help\"}} · {\"cmd\": \"drag\", \"args\": {\"from\": {\"id\": \"card-1\"}, \"to\": {\"x\": 600, \"y\": \
             200}}} · {\"cmd\": \"state\"}"
                .into(),
            schema(
                json!({
                    "cmd": {"type": "string", "description": "Command name"},
                    "args": {"type": "object", "description": "Command arguments (selectors are top-level fields like id/text/x/y)"},
                    "screenshot": {"type": "boolean", "description": "Also return a screenshot afterwards"},
                    "window": window
                }),
                &["cmd"],
                false,
            ),
            false,
        ),
    ]
}

// ====================================================================== Ausführung

fn s<'a>(a: &'a Args, k: &str) -> Option<&'a str> {
    a.get(k).and_then(Value::as_str).map(str::trim).filter(|v| !v.is_empty())
}

fn flag(a: &Args, k: &str) -> bool {
    a.get(k).and_then(Value::as_bool).unwrap_or(false)
}

fn uint(a: &Args, k: &str) -> Option<u64> {
    a.get(k).and_then(|v| v.as_u64().or_else(|| v.as_f64().filter(|f| *f >= 0.0).map(|f| f as u64)))
}

const SELECTOR_KEYS: [&str; 7] = ["id", "text", "role", "node", "x", "y", "exact"];

fn selector(a: &Args) -> Map<String, Value> {
    SELECTOR_KEYS.iter().filter_map(|k| a.get(*k).map(|v| (k.to_string(), v.clone()))).collect()
}

fn copy(req: &mut Map<String, Value>, a: &Args, keys: &[&str]) {
    for k in keys {
        if let Some(v) = a.get(*k) {
            req.insert(k.to_string(), v.clone());
        }
    }
}

fn compact(v: &Value) -> String {
    serde_json::to_string(v).unwrap_or_default()
}

pub(crate) struct Tools {
    /// Ursprünglicher Projektordner (kanonisch): Pfadargumente der Werkzeuge dürfen ihn nicht verlassen.
    root: PathBuf,
    project: PathBuf,
    /// `velt mcp --headless`: immer ohne Fenster.
    force_headless: bool,
    session: Option<Session>,
}

impl Tools {
    pub fn new(project: PathBuf, force_headless: bool) -> Tools {
        let root = project.canonicalize().unwrap_or_else(|_| project.clone());
        Tools { root, project, force_headless, session: None }
    }

    /// Beim Beenden des Servers: selbst gestartete Apps schließen.
    pub fn shutdown(&mut self) {
        if let Some(s) = self.session.take() {
            let _ = s.stop(false);
        }
    }

    /// `None` = unbekanntes Werkzeug.
    pub fn call(&mut self, name: &str, a: &Args) -> Option<Output> {
        Some(match name {
            "velt_build" => self.build(a),
            "velt_run" => self.run(a),
            "velt_stop" => self.stop(a),
            "velt_screenshot" => self.screenshot(a),
            "velt_tree" => self.tree(a),
            "velt_click" => {
                let mut req = selector(a);
                copy(&mut req, a, forwarded(name));
                self.act("click", req, a)
            }
            "velt_type" => self.type_text(a),
            "velt_press" => {
                let mut req = Map::new();
                copy(&mut req, a, forwarded(name));
                self.act("press", req, a)
            }
            "velt_scroll" => {
                let mut req = selector(a);
                copy(&mut req, a, forwarded(name));
                self.act("scroll", req, a)
            }
            "velt_wait" => {
                let mut req = selector(a);
                copy(&mut req, a, forwarded(name));
                self.act("wait", req, a)
            }
            "velt_inspect" => self.act("inspect", selector(a), a),
            "velt_perf" => {
                let mut req = Map::new();
                copy(&mut req, a, forwarded(name));
                self.act("perf", req, a)
            }
            "velt_logs" => self.logs(a),
            "velt_run_script" => self.run_script(a),
            "velt_test" => self.test(a),
            "velt_new" => self.new_project(a),
            "velt_add" => self.add(a),
            "velt_doctor" => velt_subcommand(&self.project, &["doctor".to_string()]),
            "velt_docs" => docs(a),
            "velt_command" => self.command(a),
            _ => return None,
        })
    }

    // ------------------------------------------------------------ Projekt & App

    fn switch_project(&mut self, a: &Args) -> Result<(), String> {
        let Some(p) = s(a, "project") else { return Ok(()) };
        let dir = resolve_existing_under(&self.root, &self.project, p).map_err(|e| format!("project '{p}': {e}"))?;
        if !dir.join("Cargo.toml").is_file() {
            return Err(format!("{} has no Cargo.toml", dir.display()));
        }
        if dir != self.project {
            if let Some(sess) = self.session.take() {
                let _ = sess.stop(false);
            }
            self.project = dir;
        }
        Ok(())
    }

    fn default_headless(&self) -> bool {
        self.force_headless || !session::display_available()
    }

    /// Bauen und die ausführbare Datei liefern (Binary bzw. bei UI-Paketen die Demo).
    fn build_exe(&self, bin: Option<&str>, release: bool) -> Result<(String, PathBuf, cargo::Report), String> {
        let target = cargo::pick_binary(&self.project, bin)?;
        let mut args: Vec<String> = vec!["build".into(), "--message-format=json-render-diagnostics".into()];
        args.extend(target.cargo_args());
        if release {
            args.push("--release".into());
        }
        let r = cargo::run(&self.project, &args)?;
        if !r.ok {
            return Err(build_failure(&r));
        }
        let name = target.name;
        let exe = r
            .executables
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, p)| p.clone())
            .ok_or_else(|| format!("build succeeded, but cargo reported no executable for '{name}'"))?;
        Ok((name, exe, r))
    }

    /// Laufende App holen: vorhandene Sitzung, sonst andocken, sonst mit Vorgaben starten.
    fn app(&mut self) -> Result<&mut Session, Output> {
        if let Some(sess) = &mut self.session
            && let Err(e) = sess.check_alive()
        {
            self.session = None;
            return Err(Output::error(format!("{e}\nUse velt_logs for details; any velt_* call starts it again.")));
        }
        if self.session.is_none() {
            match Session::attach(&self.project, None) {
                Ok(Some(sess)) => self.session = Some(sess),
                Ok(None) => {
                    let headless = self.default_headless();
                    let (_, exe, _) = self.build_exe(None, false).map_err(|e| {
                        Output::error(format!("No app running and starting one failed: {e}\nStart it with velt_run."))
                    })?;
                    let sess = Session::start(&self.project, &exe, &[], headless).map_err(Output::error)?;
                    self.session = Some(sess);
                }
                Err(e) => return Err(Output::error(e)),
            }
        }
        self.session.as_mut().ok_or_else(|| Output::error("no app"))
    }

    /// Befehl an die App; `Ok(result)` oder fertige Fehlerausgabe.
    fn send(&mut self, req: Value) -> Result<Value, Output> {
        let sess = self.app()?;
        match sess.call(req, None) {
            Ok(resp) if resp.get("ok").and_then(Value::as_bool) == Some(true) => {
                Ok(resp.get("result").cloned().unwrap_or(Value::Null))
            }
            Ok(resp) => Err(Output::error(describe_error(&resp))),
            Err(e) => {
                self.session = None;
                Err(Output::error(e))
            }
        }
    }

    /// Aktion ausführen, Ergebnis als kompaktes JSON (+ Screenshot auf Wunsch).
    fn act(&mut self, cmd: &str, mut req: Map<String, Value>, a: &Args) -> Output {
        req.insert("cmd".into(), cmd.into());
        if let Some(w) = a.get("window") {
            req.entry("window").or_insert_with(|| w.clone());
        }
        let window = req.get("window").cloned();
        match self.send(Value::Object(req)) {
            Ok(r) => {
                let mut out = Output::text(compact(&r));
                if flag(a, "screenshot") {
                    self.append_screenshot(&mut out, 1280, window);
                }
                out
            }
            Err(o) => o,
        }
    }

    /// Bild anhängen – vom selben Fenster wie die Aktion (ohne `window`: das jetzt fokussierte).
    fn append_screenshot(&mut self, out: &mut Output, max_width: u64, window: Option<Value>) {
        let mut req = json!({"cmd": "screenshot", "max_width": max_width});
        if let Some(w) = window {
            req["window"] = w;
        }
        match self.send(req) {
            Ok(r) => {
                if let Some(b64) = r.get("png_base64").and_then(Value::as_str) {
                    out.push_image(b64);
                    out.push_text(shot_caption(&r));
                }
            }
            Err(e) => out.content.extend(e.content),
        }
    }

    // ------------------------------------------------------------ Werkzeuge

    fn build(&mut self, a: &Args) -> Output {
        if let Err(e) = self.switch_project(a) {
            return Output::error(e);
        }
        let mut args: Vec<String> = vec!["build".into(), "--message-format=json-render-diagnostics".into()];
        match s(a, "bin") {
            Some(b) => match cargo::pick_binary(&self.project, Some(b)) {
                Ok(target) => args.extend(target.cargo_args()),
                Err(e) => return Output::error(e),
            },
            None => match cargo::pick_binary(&self.project, None) {
                // UI-Paket: Bibliothek samt Demo bauen, sonst nur das Paket (alle Binaries).
                Ok(target) if target.example => args.extend(target.cargo_args()),
                Ok(target) => args.extend(["-p".into(), target.package]),
                Err(_) => {}
            },
        }
        if flag(a, "release") {
            args.push("--release".into());
        }
        let r = match cargo::run(&self.project, &args) {
            Ok(r) => r,
            Err(e) => return Output::error(e),
        };
        if !r.ok {
            return Output::error(build_failure(&r));
        }
        let mut text = format!("Build OK in {:.1} s.", r.secs);
        for (name, exe) in &r.executables {
            text.push_str(&format!("\nexecutable {name}: {}", exe.display()));
        }
        let details = cargo::summarize(&r, 0, 10);
        if !details.is_empty() {
            text.push('\n');
            text.push_str(&details);
        }
        if self.session.as_ref().is_some_and(Session::started_by_us) {
            text.push_str(
                "\nThe running app still uses the old build – velt_run {\"restart\": true} picks up the new one.",
            );
        }
        Output::text(text)
    }

    fn run(&mut self, a: &Args) -> Output {
        if let Err(e) = self.switch_project(a) {
            return Output::error(e);
        }
        let want_headless = a.get("headless").and_then(Value::as_bool);
        if flag(a, "restart")
            && let Some(sess) = self.session.take()
        {
            if sess.started_by_us() {
                let _ = sess.stop(false);
            } else {
                // `velt dev`-Fenster: neu aufbauen statt einen zweiten Prozess danebenzustellen.
                self.session = Some(sess);
                let r = self.send(json!({"cmd": "reload"}));
                let tree = self.tree_text();
                return match r {
                    Ok(v) => Output::text(format!("Attached app reloaded: {}\n\n{tree}", compact(&v))),
                    Err(o) => o,
                };
            }
        }
        if let Some(sess) = &mut self.session {
            match sess.check_alive() {
                Ok(()) => {
                    let info = compact(&sess.client.app.to_json());
                    let tree = self.tree_text();
                    return Output::text(format!("Already running: {info}\n\n{tree}"));
                }
                Err(_) => self.session = None,
            }
        }
        // Andocken, wenn der Modus passt (z. B. das `velt dev`-Fenster des Projekts).
        if !flag(a, "restart") && a.get("args").is_none() {
            match Session::attach(&self.project, s(a, "bin")) {
                Ok(Some(sess)) if want_headless.is_none_or(|h| h == sess.client.app.headless) => {
                    let info = compact(&sess.client.app.to_json());
                    self.session = Some(sess);
                    let tree = self.tree_text();
                    return Output::text(format!("Attached to the running app: {info}\n\n{tree}"));
                }
                Ok(_) => {}
                Err(e) => return Output::error(e),
            }
        }
        let headless = want_headless.unwrap_or_else(|| self.default_headless());
        let mut args: Vec<String> = a
            .get("args")
            .and_then(Value::as_array)
            .map(|v| v.iter().filter_map(|x| x.as_str().map(String::from)).collect())
            .unwrap_or_default();
        if let Some(size) = s(a, "size") {
            if !headless {
                return Output::error("size only applies to headless runs (windows keep the size set in code)");
            }
            args.extend(["--size".into(), size.to_string()]);
        }
        let t0 = Instant::now();
        let (bin, exe, report) = match self.build_exe(s(a, "bin"), flag(a, "release")) {
            Ok(x) => x,
            Err(e) => return Output::error(e),
        };
        let sess = match Session::start(&self.project, &exe, &args, headless) {
            Ok(sess) => sess,
            Err(e) => return Output::error(e),
        };
        let info = compact(&sess.client.app.to_json());
        self.session = Some(sess);
        let tree = self.tree_text();
        let warnings = if report.warnings.is_empty() {
            String::new()
        } else {
            format!(" ({} compiler warnings – see velt_build)", report.warnings.len())
        };
        Output::text(format!(
            "Started {bin} {} in {:.1} s{warnings}: {info}\n\n{tree}",
            if headless { "headless" } else { "in a window" },
            t0.elapsed().as_secs_f32()
        ))
    }

    fn tree_text(&mut self) -> String {
        match self.send(json!({"cmd": "tree"})) {
            Ok(r) => r.get("text").and_then(Value::as_str).unwrap_or_default().to_string(),
            Err(o) => {
                o.content.iter().filter_map(|c| c.get("text").and_then(Value::as_str)).collect::<Vec<_>>().join("\n")
            }
        }
    }

    fn stop(&mut self, a: &Args) -> Output {
        match self.session.take() {
            Some(sess) => Output::text(sess.stop(flag(a, "quit"))),
            None => Output::text("no app session"),
        }
    }

    fn screenshot(&mut self, a: &Args) -> Output {
        let mut req = selector(a);
        req.insert("cmd".into(), "screenshot".into());
        req.insert("max_width".into(), uint(a, "max_width").unwrap_or(1280).into());
        copy(&mut req, a, forwarded("velt_screenshot"));
        let r = match self.send(Value::Object(req)) {
            Ok(r) => r,
            Err(o) => return o,
        };
        let Some(b64) = r.get("png_base64").and_then(Value::as_str) else {
            return Output::error("the app returned no image");
        };
        let mut out = Output { content: Vec::new(), is_error: false };
        out.push_image(b64);
        let mut caption = shot_caption(&r);
        if let Some(p) = s(a, "path") {
            let target = resolve_new_under(&self.root, &self.project, p);
            match target.and_then(|path| {
                let bytes = base64_decode(b64).ok_or_else(|| "invalid image data".to_string())?;
                write_new_file(&path, &bytes)?;
                Ok(path)
            }) {
                Ok(path) => caption.push_str(&format!(" · saved to {}", path.display())),
                Err(e) => caption.push_str(&format!(" · saving to '{p}' failed: {e}")),
            }
        }
        out.push_text(caption);
        out
    }

    fn tree(&mut self, a: &Args) -> Output {
        let mut req = Map::new();
        req.insert("cmd".into(), "tree".into());
        copy(&mut req, a, forwarded("velt_tree"));
        match self.send(Value::Object(req)) {
            Ok(r) => match r.get("text").and_then(Value::as_str) {
                Some(t) => Output::text(t),
                None => Output::text(compact(&r)),
            },
            Err(o) => o,
        }
    }

    fn type_text(&mut self, a: &Args) -> Output {
        let Some(text) = a.get("text").and_then(Value::as_str) else {
            return Output::error("`text` is required: {\"text\": \"hello\"}");
        };
        let mut req = Map::new();
        req.insert("text".into(), text.into());
        copy(&mut req, a, forwarded("velt_type"));
        if let Some(into) = a.get("into") {
            req.insert("target".into(), into.clone());
        }
        self.act("type", req, a)
    }

    fn logs(&mut self, a: &Args) -> Output {
        let mut req = Map::new();
        req.insert("cmd".into(), "logs".into());
        copy(&mut req, a, forwarded("velt_logs"));
        let r = match self.send(Value::Object(req)) {
            Ok(r) => r,
            Err(o) => return o,
        };
        let mut text = String::new();
        let entries = r.get("entries").and_then(Value::as_array).cloned().unwrap_or_default();
        for e in &entries {
            text.push_str(&log_line(e));
            text.push('\n');
        }
        if entries.is_empty() {
            text.push_str("(no log entries)\n");
        }
        text.push_str(&format!("last: {}", next_since(&r)));
        if let Some(d) = r.get("dropped").and_then(Value::as_u64).filter(|d| *d > 0) {
            text.push_str(&format!(" (dropped {d} old entries)"));
        }
        if let Some(sess) = &mut self.session
            && sess.started_by_us()
        {
            let (lines, skipped) = sess.new_output(200);
            if !lines.is_empty() {
                text.push_str("\n\nProcess output (new):\n");
                if skipped > 0 {
                    text.push_str(&format!("… {skipped} earlier lines\n"));
                }
                text.push_str(&lines.join("\n"));
            }
        }
        Output::text(text)
    }

    fn command(&mut self, a: &Args) -> Output {
        let Some(cmd) = s(a, "cmd") else {
            return Output::error("`cmd` is required, e.g. {\"cmd\": \"state\"}");
        };
        let mut req = match a.get("args") {
            Some(Value::Object(m)) => m.clone(),
            None | Some(Value::Null) => Map::new(),
            Some(_) => return Output::error("`args` must be an object"),
        };
        if cmd == "quit" {
            return self.stop(&Map::from_iter([("quit".to_string(), Value::Bool(true))]));
        }
        req.remove("token");
        self.act(cmd, req, a)
    }

    fn run_script(&mut self, a: &Args) -> Output {
        let Some(src) = a.get("script").and_then(Value::as_str).filter(|s| !s.trim().is_empty()) else {
            return Output::error("`script` is required, e.g. {\"script\": \"click-id save; wait-text Saved\"}");
        };
        if s(a, "mode") == Some("fresh") {
            return self.script_fresh(a, src);
        }
        let mut req = json!({"cmd": "script", "script": src});
        if let Some(w) = a.get("window") {
            req["window"] = w.clone();
        }
        let r = match self.send(req) {
            Ok(r) => r,
            Err(o) => return o,
        };
        let ok = r.get("ok").and_then(Value::as_bool).unwrap_or(false);
        let mut out = Output::text(compact(&r));
        out.is_error = !ok;
        if flag(a, "screenshot") || !ok {
            self.append_screenshot(&mut out, 1280, a.get("window").cloned());
        }
        out
    }

    fn script_fresh(&mut self, a: &Args, src: &str) -> Output {
        let (_, exe, _) = match self.build_exe(s(a, "bin"), false) {
            Ok(x) => x,
            Err(e) => return Output::error(e),
        };
        let shot_dir = velt_core::devtools::discovery_dir().join("shots");
        if let Err(e) = velt_core::devtools::ensure_private_dir(&shot_dir) {
            return Output::error(format!("temporary screenshot folder {}: {e}", shot_dir.display()));
        }
        let shot = shot_dir.join(format!("velt-mcp-{}-{}.png", std::process::id(), now_ms()));
        let mut args: Vec<String> = a
            .get("args")
            .and_then(Value::as_array)
            .map(|v| v.iter().filter_map(|x| x.as_str().map(String::from)).collect())
            .unwrap_or_default();
        args.extend([
            "--script".into(),
            src.to_string(),
            "--screenshot".into(),
            shot.display().to_string(),
            "--size".into(),
            s(a, "size").unwrap_or("1280x820").to_string(),
            "--scale".into(),
            "1".into(),
        ]);
        let out = Command::new(&exe)
            .args(&args)
            .current_dir(&self.project)
            .env_remove("VELT_HEADLESS")
            .env_remove("VELT_DEVTOOLS")
            .stdin(Stdio::null())
            .output();
        let out = match out {
            Ok(o) => o,
            Err(e) => return Output::error(format!("{}: {e}", exe.display())),
        };
        let stderr = String::from_utf8_lossy(&out.stderr);
        let lines: Vec<&str> =
            stderr.lines().filter(|l| l.starts_with("velt headless") || l.contains("panicked")).collect();
        let mut res = Output::text(if lines.is_empty() { stderr.trim().to_string() } else { lines.join("\n") });
        res.is_error = !out.status.success();
        if let Ok(png) = std::fs::read(&shot) {
            res.push_image(&base64_encode(&png));
            res.push_text("Final screenshot of the fresh headless run (1 px = 1 pt).");
            let _ = std::fs::remove_file(&shot);
        }
        res
    }

    fn test(&mut self, a: &Args) -> Output {
        if let Err(e) = self.switch_project(a) {
            return Output::error(e);
        }
        let mut args: Vec<String> = vec!["test".into(), "--message-format=json-render-diagnostics".into()];
        if let Some(p) = s(a, "package") {
            args.extend(["-p".into(), p.to_string()]);
        }
        if flag(a, "release") {
            args.push("--release".into());
        }
        if let Some(f) = s(a, "filter") {
            args.extend(["--".into(), f.to_string()]);
        }
        let r = match cargo::run(&self.project, &args) {
            Ok(r) => r,
            Err(e) => return Output::error(e),
        };
        if !r.ok {
            return Output::error(format!("Tests did not compile.\n{}", build_failure(&r)));
        }
        let t = cargo::parse_tests(&r.text);
        let mut text = format!("{} passed, {} failed, {} ignored ({:.1} s)", t.passed, t.failed, t.ignored, r.secs);
        if !t.failing.is_empty() {
            text.push_str(&format!("\nFailing: {}", t.failing.join(", ")));
        }
        for d in t.details.iter().take(10) {
            text.push_str("\n\n");
            text.push_str(&cargo::clip(d.trim_end(), 3000));
        }
        if !r.exit_ok && t.failed == 0 {
            // Fehler ohne fehlgeschlagenen Test (z. B. Doc-Test-Build): Rest der Ausgabe zeigen.
            let tail: Vec<&str> =
                r.text.iter().rev().take(40).map(String::as_str).collect::<Vec<_>>().into_iter().rev().collect();
            text.push_str(&format!("\n\ncargo test failed:\n{}", tail.join("\n")));
        }
        let mut out = Output::text(text);
        out.is_error = !r.exit_ok;
        out
    }

    fn new_project(&mut self, a: &Args) -> Output {
        let Some(name) = s(a, "name") else {
            return Output::error("`name` is required, e.g. {\"name\": \"notes\"}");
        };
        let dir = match s(a, "dir") {
            Some(d) => match resolve_new_under(&self.root, &self.project, d) {
                Ok(dir) => dir,
                Err(e) => return Output::error(format!("dir '{d}': {e}")),
            },
            None => self.project.clone(),
        };
        let path = match resolve_new_under(&self.root, &dir, name) {
            Ok(p) => p,
            Err(e) => return Output::error(format!("name '{name}': {e}")),
        };
        let mut args = vec!["new".to_string(), name.to_string()];
        if let Some(t) = s(a, "template") {
            args.extend(["--template".into(), t.to_string()]);
        }
        let mut out = velt_subcommand(&dir, &args);
        if !out.is_error {
            out.push_text(format!(
                "Project directory: {}\nNext: velt_build {{\"project\": \"{}\"}} then velt_run.",
                path.display(),
                path.display()
            ));
        }
        out
    }

    fn add(&mut self, a: &Args) -> Output {
        if let Err(e) = self.switch_project(a) {
            return Output::error(e);
        }
        let packages: Vec<String> = a
            .get("packages")
            .and_then(Value::as_array)
            .map(|v| v.iter().filter_map(|x| x.as_str().map(String::from)).collect())
            .unwrap_or_default();
        if packages.is_empty() {
            return Output::error("`packages` is required, e.g. {\"packages\": [\"kit\"]}");
        }
        if let Some(bad) = packages.iter().find(|p| !valid_package_name(p)) {
            return Output::error(format!(
                "invalid package name '{bad}': use UI package names like \"kit\" or \"command-palette\" (no options or paths)"
            ));
        }
        let mut args = vec!["add".to_string()];
        args.extend(packages);
        if flag(a, "force") {
            args.push("--force".into());
        }
        velt_subcommand(&self.project, &args)
    }
}

/// Nur einfache Paketnamen (keine Optionen, Pfade oder Crate-Syntax) aus MCP akzeptieren.
fn valid_package_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && !name.starts_with('-')
        && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
}

/// Lexikalisch normalisieren (`.` und `..` auflösen, ohne Dateisystemzugriff).
fn lexical_normalize(path: &std::path::Path) -> PathBuf {
    use std::path::Component;
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    out.push("..");
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// Löst einen bestehenden Pfad relativ zu `base` auf und verlangt, dass er (auch nach Symlinks)
/// innerhalb von `root` liegt.
fn resolve_existing_under(root: &Path, base: &Path, raw: &str) -> Result<PathBuf, String> {
    if raw.trim().is_empty() {
        return Err("leerer Pfad".into());
    }
    let joined = if Path::new(raw).is_absolute() { PathBuf::from(raw) } else { base.join(raw) };
    let norm = lexical_normalize(&joined);
    if !norm.starts_with(root) {
        return Err(format!("liegt außerhalb des Projektordners {}", root.display()));
    }
    let canon = norm.canonicalize().map_err(|e| e.to_string())?;
    if !canon.starts_with(root) {
        return Err(format!("liegt außerhalb des Projektordners {}", root.display()));
    }
    Ok(canon)
}

/// Wie [`resolve_existing_under`], aber für noch nicht existierende Ziele: der nächste
/// existierende Vorfahre wird kanonisiert, damit Symlinks nicht aus dem Projekt führen.
fn resolve_new_under(root: &Path, base: &Path, raw: &str) -> Result<PathBuf, String> {
    if raw.trim().is_empty() {
        return Err("leerer Pfad".into());
    }
    let joined = if Path::new(raw).is_absolute() { PathBuf::from(raw) } else { base.join(raw) };
    let norm = lexical_normalize(&joined);
    if !norm.starts_with(root) {
        return Err(format!("liegt außerhalb des Projektordners {}", root.display()));
    }
    let mut existing = norm.clone();
    let mut tail: Vec<std::ffi::OsString> = Vec::new();
    while !existing.exists() {
        let Some(name) = existing.file_name().map(|n| n.to_os_string()) else {
            return Err(format!("ungültiger Pfad '{}'", norm.display()));
        };
        tail.push(name);
        if !existing.pop() {
            return Err(format!("ungültiger Pfad '{}'", norm.display()));
        }
    }
    let mut out = existing.canonicalize().map_err(|e| e.to_string())?;
    if !out.starts_with(root) {
        return Err(format!("liegt außerhalb des Projektordners {}", root.display()));
    }
    for part in tail.iter().rev() {
        out.push(part);
    }
    if !out.starts_with(root) {
        return Err(format!("liegt außerhalb des Projektordners {}", root.display()));
    }
    Ok(out)
}

/// Schreibt eine Datei unterhalb des Projektordners ohne Symlinks zu folgen: existierende
/// Symlinks/Verzeichnisse werden abgelehnt, die Datei entsteht neu als Temp-Datei + Rename.
fn write_new_file(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Ok(meta) = std::fs::symlink_metadata(path)
        && (meta.file_type().is_symlink() || !meta.is_file())
    {
        return Err("Ziel ist ein Symlink oder kein reguläres File".into());
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        let tmp = dir.join(format!(".velt-shot-{}-{:?}.tmp", std::process::id(), std::thread::current().id()));
        let mut opts = std::fs::OpenOptions::new();
        opts.write(true).create_new(true);
        let _ = std::fs::remove_file(&tmp);
        let mut f = opts.open(&tmp).map_err(|e| e.to_string())?;
        use std::io::Write as _;
        f.write_all(bytes).map_err(|e| e.to_string())?;
        drop(f);
        #[cfg(windows)]
        if path.exists() {
            std::fs::remove_file(path).map_err(|e| e.to_string())?;
        }
        std::fs::rename(&tmp, path).map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            e.to_string()
        })
    } else {
        Err("Ziel hat keinen Ordner".into())
    }
}

fn build_failure(r: &cargo::Report) -> String {
    let mut s = format!("Build FAILED ({} errors, {:.1} s).\n", r.errors.len(), r.secs);
    s.push_str(&cargo::summarize(r, 8, 5));
    if r.errors.is_empty() {
        // Kein Compilerfehler: Cargo selbst (Manifest, Abhängigkeiten …) – dessen Meldung zeigen.
        let tail: Vec<&str> =
            r.text.iter().rev().take(30).map(String::as_str).collect::<Vec<_>>().into_iter().rev().collect();
        s.push_str(&tail.join("\n"));
    }
    s
}

fn shot_caption(r: &Value) -> String {
    let w = r.get("width").and_then(Value::as_u64).unwrap_or(0);
    let h = r.get("height").and_then(Value::as_u64).unwrap_or(0);
    let k = r.get("px_per_pt").and_then(Value::as_f64).unwrap_or(1.0);
    let mut s = format!("{w}×{h} px, px_per_pt {k}");
    match r.get("origin").and_then(Value::as_array) {
        Some(o) if o.len() == 2 => {
            let (ox, oy) = (o[0].as_f64().unwrap_or(0.0), o[1].as_f64().unwrap_or(0.0));
            s.push_str(&format!(", origin ({ox}, {oy}) pt – point = origin + pixel / {k}"));
        }
        _ => s.push_str(&format!(" – point = pixel / {k}")),
    }
    s
}

fn now_ms() -> u128 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0)
}

/// `velt_docs`: Kapitel (Vorrang), Suche oder Kapitelliste – dieselbe Suche wie `velt docs`.
fn docs(a: &Args) -> Output {
    use crate::docs::{Via, chapter_text, index_text, search_text};
    if let Some(ch) = s(a, "chapter") {
        return match chapter_text(ch) {
            Some(text) => Output::text(text),
            None => Output::error(format!("No chapter \"{ch}\".\n\n{}", index_text(Via::Mcp))),
        };
    }
    Output::text(match s(a, "query") {
        Some(q) => search_text(q, Via::Mcp),
        None => index_text(Via::Mcp),
    })
}

/// `velt <args>` (dieselbe Binary) im Ordner `dir` ausführen und die Ausgabe zurückgeben.
fn velt_subcommand(dir: &Path, args: &[String]) -> Output {
    let exe = match std::env::current_exe() {
        Ok(e) => e,
        Err(e) => return Output::error(format!("velt binary not found: {e}")),
    };
    let out = Command::new(exe).args(args).current_dir(dir).stdin(Stdio::null()).output();
    match out {
        Ok(o) => {
            let mut text = String::from_utf8_lossy(&o.stdout).trim_end().to_string();
            let err = String::from_utf8_lossy(&o.stderr);
            if !err.trim().is_empty() {
                if !text.is_empty() {
                    text.push('\n');
                }
                text.push_str(err.trim_end());
            }
            let mut res = Output::text(if text.is_empty() { format!("velt {} done", args.join(" ")) } else { text });
            res.is_error = !o.status.success();
            res
        }
        Err(e) => Output::error(format!("velt {}: {e}", args.join(" "))),
    }
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn base64_encode(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(B64[((n >> (18 - 6 * i)) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

fn base64_decode(s: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(s.len() / 4 * 3);
    let mut acc = 0u32;
    let mut bits = 0;
    for c in s.bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' | b'\n' | b'\r' => continue,
            _ => return None,
        };
        acc = (acc << 6) | u32::from(v);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mcp_paths_stay_inside_project_and_packages_are_validated() {
        let root = std::env::temp_dir().join(format!("velt-mcp-root-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("sub")).unwrap();
        let root = root.canonicalize().unwrap();
        assert!(resolve_existing_under(&root, &root, "sub").is_ok());
        assert!(resolve_existing_under(&root, &root, "../").is_err());
        assert!(resolve_existing_under(&root, &root, "/etc").is_err());
        assert!(resolve_new_under(&root, &root, "../../tmp/x.png").is_err());
        assert!(resolve_new_under(&root, &root, "sub/new.png").is_ok());
        assert!(valid_package_name("kit"));
        assert!(valid_package_name("command-palette"));
        assert!(!valid_package_name("--crate"));
        assert!(!valid_package_name("evil/pkg"));
        assert!(!valid_package_name(""));
        // Ein Symlink im Projekt darf nicht nach außen zeigen.
        #[cfg(unix)]
        {
            let outside = std::env::temp_dir().join(format!("velt-mcp-out-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&outside);
            std::fs::create_dir_all(&outside).unwrap();
            let link = root.join("link");
            let _ = std::os::unix::fs::symlink(&outside, &link);
            assert!(resolve_existing_under(&root, &root, "link").is_err());
            assert!(resolve_new_under(&root, &root, "link/file.png").is_err());
            let _ = std::fs::remove_file(&link);
            let _ = std::fs::remove_dir_all(&outside);
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn base64_roundtrip() {
        for data in [&b""[..], b"f", b"fo", b"foo", b"foob", b"fooba", b"foobar", &[0, 255, 128, 7]] {
            let enc = base64_encode(data);
            assert_eq!(base64_decode(&enc).as_deref(), Some(data), "{enc}");
        }
        assert_eq!(base64_encode(b"foobar"), "Zm9vYmFy");
        assert_eq!(base64_encode(b"fo"), "Zm8=");
        assert!(base64_decode("@@").is_none());
    }

    #[test]
    fn every_tool_teaches_with_an_example() {
        let defs = definitions();
        let names: Vec<&str> = defs.iter().filter_map(|d| d["name"].as_str()).collect();
        for want in [
            "velt_build",
            "velt_run",
            "velt_stop",
            "velt_screenshot",
            "velt_tree",
            "velt_click",
            "velt_type",
            "velt_press",
            "velt_scroll",
            "velt_wait",
            "velt_inspect",
            "velt_logs",
            "velt_perf",
            "velt_run_script",
            "velt_test",
            "velt_new",
            "velt_add",
            "velt_doctor",
            "velt_docs",
            "velt_command",
        ] {
            assert!(names.contains(&want), "{want} fehlt");
        }
        for d in &defs {
            let desc = d["description"].as_str().unwrap_or("");
            assert!(desc.contains("Example"), "{}: Beschreibung ohne Beispiel", d["name"]);
            assert_eq!(d["inputSchema"]["type"], "object");
        }
    }

    /// Was ein Werkzeug weiterreicht, muss im Schema stehen – sonst lehnen strenge Clients es ab
    /// (`additionalProperties: false`), z. B. `frames` bei velt_wait.
    #[test]
    fn forwarded_keys_are_declared() {
        let defs = definitions();
        for (name, keys) in FORWARD {
            let def = defs.iter().find(|d| d["name"] == *name).unwrap_or_else(|| panic!("{name} fehlt"));
            assert_eq!(def["inputSchema"]["additionalProperties"], false, "{name}");
            for k in *keys {
                assert!(def["inputSchema"]["properties"].get(*k).is_some(), "{name}: `{k}` fehlt im Schema");
            }
        }
        let wait = defs.iter().find(|d| d["name"] == "velt_wait").unwrap();
        assert!(wait["description"].as_str().unwrap().contains("frames"));
    }

    /// Jedes Werkzeug, das mit der laufenden App spricht, nimmt ein Zielfenster.
    #[test]
    fn windowed_tools_take_a_window() {
        let defs = definitions();
        for name in WINDOWED {
            let def = defs.iter().find(|d| d["name"] == *name).unwrap_or_else(|| panic!("{name} fehlt"));
            assert!(def["inputSchema"]["properties"].get("window").is_some(), "{name}: `window` fehlt im Schema");
        }
        let script = defs.iter().find(|d| d["name"] == "velt_run_script").unwrap();
        assert!(script["description"].as_str().unwrap().contains("window <main|id|title|#n>"));
    }

    #[test]
    fn docs_tool_searches_lists_and_reads_chapters() {
        let text = |o: Output| o.content[0]["text"].as_str().unwrap_or_default().to_string();
        let args = |v: Value| -> Args { serde_json::from_value(v).unwrap() };
        let hit = text(docs(&args(json!({"query": "modal form"}))));
        assert!(hit.contains("velt_docs {\"chapter\"") && hit.contains("```"), "{hit}");
        let list = text(docs(&args(json!({}))));
        assert!(list.contains("recipes") && list.contains("velt_docs {\"query\""), "{list}");
        assert!(text(docs(&args(json!({"chapter": "13"})))).starts_with("# Recipes"));
        let bad = docs(&args(json!({"chapter": "gibt-es-nicht"})));
        assert!(bad.is_error && text(bad).contains("recipes"));
    }

    #[test]
    fn selectors_and_captions() {
        let a: Args = serde_json::from_value(json!({"id": "save", "button": "right", "screenshot": true})).unwrap();
        assert_eq!(Value::Object(selector(&a)), json!({"id": "save"}));
        let cap = shot_caption(&json!({"width": 640, "height": 400, "px_per_pt": 0.5, "origin": [10.0, 20.0]}));
        assert!(cap.contains("origin (10, 20)") && cap.contains("/ 0.5"), "{cap}");
    }
}
