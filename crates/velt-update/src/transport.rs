//! Laden über `https://`, `http://` und `file://` – gestreamt, mit Größenlimit und Fortschritt.

use std::io::{Read, Write};
use std::path::PathBuf;

use crate::error::{Error, Result};

pub(crate) struct Transport {
    #[cfg(feature = "http")]
    agent: ureq::Agent,
}

impl Transport {
    pub fn new() -> Transport {
        #[cfg(feature = "http")]
        {
            use std::sync::Arc;
            use std::time::Duration;
            use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
            #[allow(deprecated)]
            let tls = TlsConfig::builder()
                .provider(TlsProvider::Rustls)
                // Zertifikate wie das System prüfen (Schlüsselbund, Firmen-Proxys).
                .root_certs(RootCerts::PlatformVerifier)
                .unversioned_rustls_crypto_provider(Arc::new(rustls::crypto::ring::default_provider()))
                .build();
            let agent = ureq::Agent::config_builder()
                .tls_config(tls)
                .user_agent(concat!("velt-update/", env!("CARGO_PKG_VERSION")))
                .timeout_connect(Some(Duration::from_secs(20)))
                .timeout_per_read(Some(Duration::from_secs(60)))
                .build()
                .new_agent();
            Transport { agent }
        }
        #[cfg(not(feature = "http"))]
        Transport {}
    }

    /// Lädt eine (kleine) Ressource komplett in den Speicher.
    pub fn get_bytes(&self, url: &str, limit: u64) -> Result<Vec<u8>> {
        let mut out = Vec::new();
        self.fetch(url, limit, &mut out, &mut |_| {})?;
        Ok(out)
    }

    /// Streamt `url` nach `sink`. Bricht ab, sobald mehr als `limit` Bytes kommen.
    /// `progress` bekommt die Anzahl je gelesenem Block.
    pub fn fetch(&self, url: &str, limit: u64, sink: &mut dyn Write, progress: &mut dyn FnMut(u64)) -> Result<u64> {
        if url.starts_with("file://") {
            let path = file_url_to_path(url)?;
            let mut f = std::fs::File::open(&path).map_err(|e| Error::Network(format!("{}: {e}", path.display())))?;
            return copy_limited(&mut f, sink, limit, url, progress);
        }
        if url.starts_with("https://") || url.starts_with("http://") {
            #[cfg(feature = "http")]
            {
                let mut resp = self.agent.get(url).call().map_err(|e| Error::Network(format!("{url}: {e}")))?;
                let mut reader = resp.body_mut().with_config().limit(limit.saturating_add(1)).reader();
                return copy_limited(&mut reader, sink, limit, url, progress);
            }
            #[cfg(not(feature = "http"))]
            return Err(Error::Config("HTTP ist nicht einkompiliert (Feature `http` von velt-update)".into()));
        }
        Err(Error::Config(format!("URL-Schema nicht unterstützt (https://, http://, file://): {url}")))
    }
}

fn copy_limited(
    r: &mut dyn Read,
    w: &mut dyn Write,
    limit: u64,
    url: &str,
    progress: &mut dyn FnMut(u64),
) -> Result<u64> {
    let mut buf = vec![0u8; 128 * 1024];
    let mut total = 0u64;
    loop {
        let n = match r.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(Error::Network(format!("{url}: {e}"))),
        };
        total += n as u64;
        if total > limit {
            return Err(Error::Integrity(format!("{url}: mehr Daten als angekündigt ({limit} Bytes)")));
        }
        w.write_all(&buf[..n]).map_err(|e| Error::Io { context: "Schreiben".into(), source: e })?;
        progress(n as u64);
    }
    Ok(total)
}

/// Gegenstück zu [`file_url_to_path`] für Tests: `/tmp/x` → `file:///tmp/x`,
/// `C:\Temp\x` → `file:///C:/Temp/x` (ohne Prozent-Kodierung).
#[cfg(test)]
pub(crate) fn path_to_file_url(p: &std::path::Path) -> String {
    let s = p.to_string_lossy().replace('\\', "/");
    if s.starts_with('/') { format!("file://{s}") } else { format!("file:///{s}") }
}

/// `file:///pfad/mit%20leer` → `/pfad/mit leer` (Windows: `file:///C:/x` → `C:/x`)
pub(crate) fn file_url_to_path(url: &str) -> Result<PathBuf> {
    let rest = url.strip_prefix("file://").unwrap_or(url);
    let rest = rest.strip_prefix("localhost").unwrap_or(rest);
    if !rest.starts_with('/') {
        return Err(Error::Config(format!("file-URL braucht einen absoluten Pfad: {url}")));
    }
    // Windows: `/C:/pfad` → `C:/pfad` (Laufwerksbuchstabe nach dem führenden `/`).
    #[cfg(windows)]
    let rest = match rest.as_bytes() {
        [b'/', d, b':', ..] if d.is_ascii_alphabetic() => &rest[1..],
        _ => rest,
    };
    let bytes = rest.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let Ok(v) = u8::from_str_radix(std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("zz"), 16)
        {
            out.push(v);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    bytes_to_path(out, url)
}

#[cfg(unix)]
fn bytes_to_path(bytes: Vec<u8>, _url: &str) -> Result<PathBuf> {
    use std::os::unix::ffi::OsStringExt;
    Ok(PathBuf::from(std::ffi::OsString::from_vec(bytes)))
}

/// Ohne Unix-Bytepfade: der dekodierte Pfad muss UTF-8 sein.
#[cfg(not(unix))]
fn bytes_to_path(bytes: Vec<u8>, url: &str) -> Result<PathBuf> {
    String::from_utf8(bytes)
        .map(PathBuf::from)
        .map_err(|_| Error::Config(format!("file-URL ist nach dem Dekodieren kein UTF-8: {url}")))
}

/// Löst einen Manifest-relativen Pfad auf: `https://x/app/manifest.json` + `files/ab` →
/// `https://x/app/files/ab`. Absolute URLs bleiben, wie sie sind.
pub(crate) fn resolve(manifest_url: &str, rel: &str) -> String {
    if rel.contains("://") {
        return rel.to_string();
    }
    let base = manifest_url.split(['?', '#']).next().unwrap_or(manifest_url);
    match base.rfind('/') {
        Some(i) => format!("{}{}", &base[..=i], rel.trim_start_matches('/')),
        None => rel.to_string(),
    }
}

/// URL der Signatur: `…/manifest.json?x=1` → `…/manifest.json.sig?x=1`.
pub(crate) fn sig_url(manifest_url: &str) -> String {
    match manifest_url.find(['?', '#']) {
        Some(i) => format!("{}.sig{}", &manifest_url[..i], &manifest_url[i..]),
        None => format!("{manifest_url}.sig"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::IoContext;

    #[test]
    fn urls() {
        assert_eq!(resolve("https://x.de/app/manifest.json", "files/ab"), "https://x.de/app/files/ab");
        assert_eq!(resolve("https://x.de/app/manifest.json?t=1", "files/ab"), "https://x.de/app/files/ab");
        assert_eq!(resolve("file:///tmp/u/manifest.json", "patches/p"), "file:///tmp/u/patches/p");
        assert_eq!(resolve("https://x.de/m.json", "https://cdn.de/f"), "https://cdn.de/f");
        assert_eq!(sig_url("https://x.de/manifest.json"), "https://x.de/manifest.json.sig");
        assert_eq!(sig_url("https://x.de/manifest.json?t=1"), "https://x.de/manifest.json.sig?t=1");
        assert_eq!(file_url_to_path("file:///tmp/a%20b/m.json").unwrap(), PathBuf::from("/tmp/a b/m.json"));
        assert_eq!(file_url_to_path("file://localhost/tmp/x").unwrap(), PathBuf::from("/tmp/x"));
        assert!(file_url_to_path("file://relativ").is_err());
    }

    #[test]
    fn limit_is_enforced() {
        let dir = std::env::temp_dir().join(format!("velt-update-transport-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("blob");
        std::fs::write(&f, vec![7u8; 1000]).unwrap();
        let url = path_to_file_url(&f);
        let t = Transport::new();
        assert_eq!(t.get_bytes(&url, 1000).unwrap().len(), 1000);
        assert!(matches!(t.get_bytes(&url, 999), Err(Error::Integrity(_))));
        assert!(matches!(t.get_bytes(&format!("{url}-fehlt"), 10), Err(Error::Network(_))));
        std::fs::remove_dir_all(&dir).ctx("aufräumen", &dir).unwrap();
    }
}
