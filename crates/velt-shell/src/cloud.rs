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

/// Hintergrund-Arbeit, die danach die UI weckt – siehe [`crate::spawn_bg`] (dort auch ohne `cloud::`).
pub use crate::spawn_bg;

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

/// Pfad zu den JSON-App-Einstellungen `<Konfigurationsordner>/<app_id>/prefs.json`: macOS
/// `~/Library/Application Support`, Windows `%APPDATA%`, Linux `$XDG_CONFIG_HOME` bzw. `~/.config`
/// (siehe [`velt_core::paths`]). Die App-ID wird zum harmlosen Ordnernamen (keine Pfadtrenner).
pub fn prefs_path(app_id: &str) -> PathBuf {
    velt_core::paths::app_config_dir(app_id)
        .unwrap_or_else(|| PathBuf::from(".").join(velt_core::paths::app_folder_name(app_id)))
        .join("prefs.json")
}

/// Frühere Velt-Versionen legten `prefs.json` auf jedem System unter `$HOME/Library/Application
/// Support/<app_id>` ab. Unter Windows/Linux wird diese Datei noch gelesen, bis neu gespeichert wird.
#[cfg(feature = "cloud")]
fn legacy_prefs_path(app_id: &str) -> Option<PathBuf> {
    if cfg!(target_os = "macos") {
        return None;
    }
    let home = std::env::var_os("HOME").filter(|h| !h.is_empty())?;
    Some(PathBuf::from(home).join("Library").join("Application Support").join(app_id).join("prefs.json"))
}

/// Lädt die gespeicherte `prefs.json`-Map (leere Map falls noch nicht vorhanden).
#[cfg(feature = "cloud")]
pub fn prefs_load(app_id: &str) -> serde_json::Map<String, serde_json::Value> {
    let raw = match fs::read_to_string(prefs_path(app_id)) {
        Ok(raw) => raw,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            match legacy_prefs_path(app_id).and_then(|p| fs::read_to_string(p).ok()) {
                Some(raw) => raw,
                None => return serde_json::Map::new(),
            }
        }
        Err(_) => return serde_json::Map::new(),
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

/// Speichert die `prefs.json`-Map atomar: Temp-Datei im selben Ordner, `sync_all`, dann `rename`
/// (ersetzt auch unter Windows) – ein Absturz hinterlässt nie eine halbe Datei.
#[cfg(feature = "cloud")]
pub fn prefs_save(app_id: &str, map: &serde_json::Map<String, serde_json::Value>) -> Result<(), String> {
    let path = prefs_path(app_id);
    let body = serde_json::to_string_pretty(map).map_err(|e| e.to_string())?;
    velt_core::paths::write_atomic(&path, body.as_bytes()).map_err(|e| format!("{}: {e}", path.display()))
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn prefs_live_in_the_config_folder_of_the_os() {
        let config = velt_core::paths::config_dir().expect("Konfigurationsordner");
        let p = prefs_path("dev.velt.test");
        assert!(p.ends_with("dev.velt.test/prefs.json"), "{p:?}");
        assert_eq!(p.parent().and_then(Path::parent), Some(config.as_path()));
        // Eine App-ID mit Pfadteilen kommt nicht aus dem Ordner heraus.
        let evil = prefs_path("../../etc");
        assert_eq!(evil.parent().and_then(Path::parent), Some(config.as_path()), "{evil:?}");
        if !cfg!(target_os = "macos") {
            assert!(!p.components().any(|c| c.as_os_str() == "Library"), "macOS-Pfad auf {p:?}");
        }
    }
}
