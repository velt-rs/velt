//! Cloud-, HTTP-, Background-Task- & JSON-Preferences-Helfer für Desktop-Apps und AI-Workflows.
//!
//! Alles blockierende (HTTP GET/POST, JSON-Sync) über `spawn_bg` starten – weckt die UI nach
//! Abschluss automatisch per `wake_ui()`.

#[cfg(feature = "cloud")]
use std::fs;
use std::path::PathBuf;
#[cfg(feature = "cloud")]
use std::sync::OnceLock;
#[cfg(feature = "cloud")]
use std::time::Duration;

#[cfg(feature = "cloud")]
fn agent() -> &'static ureq::Agent {
    static AGENT: OnceLock<ureq::Agent> = OnceLock::new();
    AGENT.get_or_init(|| {
        #[allow(deprecated)]
        let _ = rustls::crypto::CryptoProvider::install_default(rustls::crypto::ring::default_provider());
        let tls_config = ureq::tls::TlsConfig::builder()
            .provider(ureq::tls::TlsProvider::Rustls)
            .root_certs(ureq::tls::RootCerts::PlatformVerifier)
            .build();
        ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(30)))
            .tls_config(tls_config)
            .build()
            .new_agent()
    })
}

/// Führt eine Arbeit im Hintergrund-Thread aus und weckt anschließend das UI-Fenster auf.
pub fn spawn_bg(f: impl FnOnce() + Send + 'static) {
    std::thread::spawn(move || {
        f();
        crate::wake_ui();
    });
}

/// Synchrones HTTP GET (aus `spawn_bg` aufrufen) mit optionalen Headern.
#[cfg(feature = "cloud")]
pub fn http_get(url: &str, headers: &[(&str, &str)]) -> Result<String, String> {
    let mut req = agent().get(url);
    for (k, v) in headers {
        req = req.header(*k, *v);
    }
    let mut resp = req.call().map_err(|e| format!("HTTP GET {url}: {e}"))?;
    resp.body_mut().read_to_string().map_err(|e| format!("HTTP Body lesen: {e}"))
}

/// Synchrones HTTP GET für Binärdaten (Bilder, Dateien) – höchstens 64 MB.
#[cfg(feature = "cloud")]
pub fn http_get_bytes(url: &str, headers: &[(&str, &str)]) -> Result<Vec<u8>, String> {
    let mut req = agent().get(url);
    for (k, v) in headers {
        req = req.header(*k, *v);
    }
    let mut resp = req.call().map_err(|e| format!("HTTP GET {url}: {e}"))?;
    resp.body_mut().with_config().limit(64 << 20).read_to_vec().map_err(|e| format!("HTTP Body lesen: {e}"))
}

/// Bild aus dem Netz (PNG, JPEG, GIF, WebP, SVG): geladen, sobald es sichtbar wird – im
/// Hintergrund, mit Platzhalter und Einblenden, je URL einmal (Cache mit Speicherbudget).
///
/// ```ignore
/// cloud::image_url("https://example.com/avatar.png").size(40.0, 40.0).rounded_full()
/// ```
#[cfg(feature = "cloud")]
pub fn image_url(url: &str) -> velt_ui::Element {
    let u = url.to_owned();
    velt_ui::image_loader(url, move || http_get_bytes(&u, &[]))
}

/// Synchrones HTTP POST JSON (z. B. für OpenAI/Anthropic/Cloudflare Worker APIs).
#[cfg(feature = "cloud")]
pub fn http_post_json(url: &str, json_body: &str, headers: &[(&str, &str)]) -> Result<String, String> {
    let mut req = agent().post(url).header("Content-Type", "application/json");
    for (k, v) in headers {
        req = req.header(*k, *v);
    }
    let mut resp = req.send(json_body).map_err(|e| format!("HTTP POST {url}: {e}"))?;
    resp.body_mut().read_to_string().map_err(|e| format!("HTTP Body lesen: {e}"))
}

/// Pfad zu den JSON-App-Einstellungen (`~/Library/Application Support/<app_id>/prefs.json`).
pub fn prefs_path(app_id: &str) -> PathBuf {
    let base = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Library/Application Support")
        .join(app_id);
    base.join("prefs.json")
}

/// Lädt die gespeicherte `prefs.json`-Map (leere Map falls noch nicht vorhanden).
#[cfg(feature = "cloud")]
pub fn prefs_load(app_id: &str) -> serde_json::Map<String, serde_json::Value> {
    let path = prefs_path(app_id);
    let Ok(raw) = fs::read_to_string(path) else {
        return serde_json::Map::new();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

/// Speichert die `prefs.json`-Map atomar auf Platte.
#[cfg(feature = "cloud")]
pub fn prefs_save(app_id: &str, map: &serde_json::Map<String, serde_json::Value>) -> Result<(), String> {
    let path = prefs_path(app_id);
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let body = serde_json::to_string_pretty(map).map_err(|e| e.to_string())?;
    fs::write(path, body).map_err(|e| e.to_string())
}

/// Liest einen String-Wert aus `prefs.json`.
#[cfg(feature = "cloud")]
pub fn pref_get_str(app_id: &str, key: &str) -> Option<String> {
    prefs_load(app_id).get(key).and_then(|v| v.as_str()).map(|s| s.to_string())
}

/// Setzt einen String-Wert in `prefs.json` und speichert ihn dauerhaft.
#[cfg(feature = "cloud")]
pub fn pref_set_str(app_id: &str, key: &str, val: &str) -> Result<(), String> {
    let mut map = prefs_load(app_id);
    map.insert(key.to_string(), serde_json::Value::String(val.to_string()));
    prefs_save(app_id, &map)
}
