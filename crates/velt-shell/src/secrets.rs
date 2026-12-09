//! Geheimnisse (API-Keys, Tokens, Passwörter) im Schlüsselbund des Betriebssystems ablegen –
//! nie in Klartext-Dateien.
//!
//! | System  | Speicher                                   |
//! |---------|--------------------------------------------|
//! | macOS   | Schlüsselbund (Keychain, „Anmeldung“)      |
//! | Windows | Anmeldeinformationsverwaltung (Credential Manager) |
//! | Linux   | Secret Service (GNOME Keyring / KWallet)   |
//!
//! ```ignore
//! use velt::secrets;
//! secrets::set("dev.acme.app", "openai", &key)?;
//! let key = secrets::get("dev.acme.app", "openai")?; // Option<String>
//! secrets::delete("dev.acme.app", "openai")?;
//! ```
//!
//! Die Aufrufe sprechen mit einem Systemdienst und können (selten) kurz blockieren oder beim
//! ersten Zugriff eine Systemabfrage zeigen – bei Bedarf über `cloud::spawn_bg` auslagern.

use keyring::{Entry, Error};

fn entry(app_id: &str, key: &str) -> Result<Entry, String> {
    if app_id.trim().is_empty() || key.trim().is_empty() {
        return Err("Schlüsselbund: App-ID und Schlüsselname dürfen nicht leer sein".into());
    }
    Entry::new(app_id, key).map_err(|e| format!("Schlüsselbund: {e}"))
}

/// Speichert (oder ersetzt) ein Geheimnis. Leerer Wert = löschen.
pub fn set(app_id: &str, key: &str, value: &str) -> Result<(), String> {
    if value.is_empty() {
        return delete(app_id, key);
    }
    entry(app_id, key)?
        .set_password(value)
        .map_err(|e| format!("Schlüsselbund: Speichern fehlgeschlagen ({e})"))
}

/// Liest ein Geheimnis; `Ok(None)`, wenn es keines gibt.
pub fn get(app_id: &str, key: &str) -> Result<Option<String>, String> {
    match entry(app_id, key)?.get_password() {
        Ok(v) => Ok(Some(v)),
        Err(Error::NoEntry) => Ok(None),
        Err(e) => Err(format!("Schlüsselbund: Lesen fehlgeschlagen ({e})")),
    }
}

/// Entfernt ein Geheimnis; kein Fehler, wenn es schon weg ist.
pub fn delete(app_id: &str, key: &str) -> Result<(), String> {
    match entry(app_id, key)?.delete_credential() {
        Ok(()) | Err(Error::NoEntry) => Ok(()),
        Err(e) => Err(format!("Schlüsselbund: Löschen fehlgeschlagen ({e})")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_names() {
        assert!(set("", "k", "v").is_err());
        assert!(get("app", " ").is_err());
    }

    /// Echter Schlüsselbund – läuft nur von Hand: `cargo test -p velt-shell --features secrets -- --ignored`.
    #[test]
    #[ignore]
    fn roundtrip_in_real_keychain() {
        let app = "dev.velt.selftest";
        let key = format!("probe-{}", std::process::id());
        assert_eq!(get(app, &key).unwrap(), None);
        set(app, &key, "geheim-ä€").unwrap();
        assert_eq!(get(app, &key).unwrap().as_deref(), Some("geheim-ä€"));
        set(app, &key, "").unwrap();
        assert_eq!(get(app, &key).unwrap(), None);
        delete(app, &key).unwrap();
    }
}
