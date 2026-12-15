//! Ed25519-Schlüssel: öffentlicher Schlüssel (steckt in der App), geheimer Schlüssel
//! (liegt nur beim Entwickler, signiert `manifest.json`).

use base64::Engine;
use base64::engine::general_purpose::STANDARD as B64;
use ed25519_dalek::{Signature, Signer, VerifyingKey};
use sha2::Digest;

use crate::error::{Error, Result};

/// Öffentlicher Ed25519-Schlüssel (32 Byte). Wird in die App eingebaut – über
/// `Velt.toml` → Info.plist (`VeltUpdatePublicKey`) oder direkt im Code.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct PublicKey(pub [u8; 32]);

impl PublicKey {
    /// Aus Base64 (44 Zeichen, so wie `velt keygen` ihn ausgibt).
    pub fn from_base64(s: &str) -> Result<PublicKey> {
        let bytes =
            B64.decode(s.trim()).map_err(|e| Error::Config(format!("öffentlicher Schlüssel ist kein Base64: {e}")))?;
        let arr: [u8; 32] = bytes
            .try_into()
            .map_err(|_| Error::Config("öffentlicher Schlüssel muss genau 32 Byte lang sein".into()))?;
        VerifyingKey::from_bytes(&arr)
            .map_err(|_| Error::Config("öffentlicher Schlüssel ist kein gültiger Ed25519-Punkt".into()))?;
        Ok(PublicKey(arr))
    }

    pub fn to_base64(&self) -> String {
        B64.encode(self.0)
    }

    /// Öffentlicher Schlüssel im OpenSSH-Format für `allowed_signers` (ohne Kommentar):
    /// `ssh-ed25519 AAAAC3…`.
    pub fn to_openssh(&self) -> String {
        let mut wire = Vec::with_capacity(4 + 11 + 4 + 32);
        wire.extend_from_slice(&(11u32).to_be_bytes());
        wire.extend_from_slice(b"ssh-ed25519");
        wire.extend_from_slice(&32u32.to_be_bytes());
        wire.extend_from_slice(&self.0);
        format!("ssh-ed25519 {}", B64.encode(wire))
    }

    /// Prüft eine Signatur (Inhalt von `manifest.json.sig`: Base64 der 64 Signatur-Bytes)
    /// über die *exakten* Bytes. Strikt: keine formbaren (malleable) Signaturen.
    pub fn verify(&self, data: &[u8], sig_file: &[u8]) -> Result<()> {
        let text = std::str::from_utf8(sig_file).map_err(|_| Error::Signature("Signaturdatei ist kein Text".into()))?;
        let raw = B64.decode(text.trim()).map_err(|_| Error::Signature("Signaturdatei ist kein Base64".into()))?;
        let raw: [u8; 64] = raw.try_into().map_err(|_| Error::Signature("Signatur muss 64 Byte lang sein".into()))?;
        let key = VerifyingKey::from_bytes(&self.0)
            .map_err(|_| Error::Signature("öffentlicher Schlüssel ungültig".into()))?;
        key.verify_strict(data, &Signature::from_bytes(&raw)).map_err(|_| {
            Error::Signature(
                "passt nicht zum öffentlichen Schlüssel der App – Manifest manipuliert oder falsch signiert".into(),
            )
        })
    }
}

impl std::fmt::Debug for PublicKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "PublicKey({})", self.to_base64())
    }
}

/// Geheimer Signierschlüssel. Gehört nie ins Repo und nie in die App.
pub struct SigningKey(ed25519_dalek::SigningKey);

impl SigningKey {
    /// Neuer Zufallsschlüssel aus dem Betriebssystem-Zufall.
    pub fn generate() -> Result<SigningKey> {
        let mut seed = [0u8; 32];
        getrandom::fill(&mut seed).map_err(|e| Error::Config(format!("kein Zufall vom System: {e}")))?;
        Ok(SigningKey::from_seed(seed))
    }

    pub fn from_seed(seed: [u8; 32]) -> SigningKey {
        SigningKey(ed25519_dalek::SigningKey::from_bytes(&seed))
    }

    pub fn public_key(&self) -> PublicKey {
        PublicKey(self.0.verifying_key().to_bytes())
    }

    /// Signatur im Format von `manifest.json.sig` (Base64 + Zeilenumbruch).
    pub fn sign_to_file_contents(&self, data: &[u8]) -> String {
        format!("{}\n", B64.encode(self.0.sign(data).to_bytes()))
    }

    /// OpenSSH-Signatur (`ssh-keygen -Y verify`) im Namespace `namespace` – funktioniert in
    /// `install.sh` mit dem auf macOS/Linux vorhandenen `ssh-keygen`, ohne OpenSSL 3.
    pub fn sign_ssh(&self, data: &[u8], namespace: &str) -> String {
        fn put(buf: &mut Vec<u8>, bytes: &[u8]) {
            buf.extend_from_slice(&(bytes.len() as u32).to_be_bytes());
            buf.extend_from_slice(bytes);
        }
        let pk = self.public_key();
        let mut pub_wire = Vec::with_capacity(51);
        put(&mut pub_wire, b"ssh-ed25519");
        put(&mut pub_wire, &pk.0);
        let digest = sha2::Sha512::digest(data);
        let mut signed = Vec::with_capacity(6 + 64 + namespace.len() + digest.len());
        signed.extend_from_slice(b"SSHSIG");
        put(&mut signed, namespace.as_bytes());
        put(&mut signed, b"");
        put(&mut signed, b"sha512");
        put(&mut signed, &digest);
        let raw_sig = self.0.sign(&signed).to_bytes();
        let mut sig_blob = Vec::with_capacity(4 + 11 + 4 + 64);
        put(&mut sig_blob, b"ssh-ed25519");
        put(&mut sig_blob, &raw_sig);
        let mut file = Vec::with_capacity(6 + 4 + pub_wire.len() + namespace.len() + 128);
        file.extend_from_slice(b"SSHSIG");
        file.extend_from_slice(&1u32.to_be_bytes());
        put(&mut file, &pub_wire);
        put(&mut file, namespace.as_bytes());
        put(&mut file, b"");
        put(&mut file, b"sha512");
        put(&mut file, &sig_blob);
        let encoded = B64.encode(&file);
        let mut out = String::from("-----BEGIN SSH SIGNATURE-----\n");
        for chunk in encoded.as_bytes().chunks(70) {
            out.push_str(std::str::from_utf8(chunk).unwrap_or_default());
            out.push('\n');
        }
        out.push_str("-----END SSH SIGNATURE-----\n");
        out
    }

    /// Geheimer Seed als Base64 (z. B. für eine CI-Variable `VELT_UPDATE_KEY`).
    pub fn to_base64(&self) -> String {
        B64.encode(self.0.to_bytes())
    }

    pub fn from_base64(s: &str) -> Result<SigningKey> {
        let raw = B64.decode(s.trim()).map_err(|_| Error::Config("geheimer Schlüssel ist kein Base64".into()))?;
        let seed: [u8; 32] =
            raw.try_into().map_err(|_| Error::Config("geheimer Schlüssel muss 32 Byte lang sein".into()))?;
        Ok(SigningKey::from_seed(seed))
    }

    /// Inhalt der Schlüsseldatei (`~/.velt/keys/<app-id>.key`): Kommentare + Base64-Seed.
    pub fn to_key_file(&self, app_id: &str) -> String {
        format!(
            "# Velt Update-Signierschlüssel (Ed25519) für {app_id}\n\
             # GEHEIM halten! Wer diese Datei hat, kann Updates für die App ausliefern.\n\
             # Öffentlicher Schlüssel (für Velt.toml): {}\n\
             {}\n",
            self.public_key().to_base64(),
            self.to_base64()
        )
    }

    /// Liest eine Schlüsseldatei (Zeilen mit `#` sind Kommentare).
    pub fn from_key_file(text: &str) -> Result<SigningKey> {
        let line = text
            .lines()
            .map(str::trim)
            .find(|l| !l.is_empty() && !l.starts_with('#'))
            .ok_or_else(|| Error::Config("Schlüsseldatei ist leer".into()))?;
        SigningKey::from_base64(line)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sign_and_verify() {
        let key = SigningKey::generate().unwrap();
        let pk = key.public_key();
        let sig = key.sign_to_file_contents(b"manifest");
        pk.verify(b"manifest", sig.as_bytes()).unwrap();
        assert!(matches!(pk.verify(b"manifesT", sig.as_bytes()), Err(Error::Signature(_))));
        let other = SigningKey::generate().unwrap().public_key();
        assert!(matches!(other.verify(b"manifest", sig.as_bytes()), Err(Error::Signature(_))));
        assert!(matches!(pk.verify(b"manifest", b"kaputt"), Err(Error::Signature(_))));
    }

    #[test]
    fn ssh_signature_has_openssh_format_and_verifies_with_ssh_keygen() {
        let key = SigningKey::from_seed([7u8; 32]);
        let pk = key.public_key();
        let data = b"checksums";
        let sig = key.sign_ssh(data, "velt");
        assert!(sig.starts_with("-----BEGIN SSH SIGNATURE-----\n"));
        assert!(sig.trim_end().ends_with("-----END SSH SIGNATURE-----"));
        let publine = pk.to_openssh();
        assert!(publine.starts_with("ssh-ed25519 AAAA"));
        // Wenn `ssh-keygen` da ist (macOS/Linux), wird die Signatur wirklich geprüft.
        let dir = std::env::temp_dir().join(format!("velt-sshsig-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let allowed = dir.join("allowed_signers");
        let msg = dir.join("msg");
        let sigf = dir.join("msg.sig");
        let _ = std::fs::write(&allowed, format!("velt-release {publine}\n"));
        let _ = std::fs::write(&msg, data);
        let _ = std::fs::write(&sigf, &sig);
        if let Ok(out) = std::process::Command::new("ssh-keygen")
            .args(["-Y", "verify", "-f"])
            .arg(&allowed)
            .args(["-I", "velt-release", "-n", "velt", "-s"])
            .arg(&sigf)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
        {
            use std::io::Write;
            let mut child = out;
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.write_all(data);
            }
            if let Ok(status) = child.wait() {
                assert!(status.success(), "ssh-keygen lehnt die SSHSIG-Signatur ab");
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn roundtrips() {
        let key = SigningKey::generate().unwrap();
        let file = key.to_key_file("com.example.demo");
        let back = SigningKey::from_key_file(&file).unwrap();
        assert_eq!(back.public_key(), key.public_key());
        let pk = PublicKey::from_base64(&key.public_key().to_base64()).unwrap();
        assert_eq!(pk, key.public_key());
        assert!(PublicKey::from_base64("AAAA").is_err());
    }
}
