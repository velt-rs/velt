//! Fehlertyp des Updaters – jede Variante sagt, *welche* Sicherheitsstufe gegriffen hat.

use std::fmt;
use std::path::Path;

/// Alles, was beim Prüfen, Laden, Installieren oder Zurückrollen schiefgehen kann.
#[derive(Debug)]
pub enum Error {
    /// Dateisystem-Fehler mit Kontext („Bundle lesen: /Applications/Demo.app“).
    Io { context: String, source: std::io::Error },
    /// Netzwerk/Transport (HTTP-Status, Timeout, Datei fehlt bei `file://`).
    Network(String),
    /// Manifest-Signatur fehlt, ist kaputt oder passt nicht zum eingebauten Schlüssel.
    Signature(String),
    /// Manifest ist nicht lesbar, gehört zu einer anderen App oder ist ungültig.
    Manifest(String),
    /// Prüfsumme/Größe einer geladenen oder rekonstruierten Datei stimmt nicht.
    Integrity(String),
    /// bsdiff-Patch ließ sich nicht anwenden.
    Patch(String),
    /// Installation/Rollback (Tausch der Bundles, Schreibrechte, Codesignatur).
    Install(String),
    /// Falsche oder unvollständige Konfiguration (Schlüssel, URL, Bundle-Pfad).
    Config(String),
}

pub type Result<T> = std::result::Result<T, Error>;

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io { context, source } => write!(f, "{context}: {source}"),
            Error::Network(m) => write!(f, "Download fehlgeschlagen: {m}"),
            Error::Signature(m) => write!(f, "Signatur ungültig: {m}"),
            Error::Manifest(m) => write!(f, "Manifest ungültig: {m}"),
            Error::Integrity(m) => write!(f, "Prüfsumme falsch: {m}"),
            Error::Patch(m) => write!(f, "Patch fehlgeschlagen: {m}"),
            Error::Install(m) => write!(f, "Installation fehlgeschlagen: {m}"),
            Error::Config(m) => write!(f, "Konfiguration: {m}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}

/// `io::Result` → `Result` mit lesbarem Kontext.
pub(crate) trait IoContext<T> {
    fn ctx(self, what: &str, path: &Path) -> Result<T>;
}

impl<T> IoContext<T> for std::io::Result<T> {
    fn ctx(self, what: &str, path: &Path) -> Result<T> {
        self.map_err(|source| Error::Io { context: format!("{what}: {}", path.display()), source })
    }
}
