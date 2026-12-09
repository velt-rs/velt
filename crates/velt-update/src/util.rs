//! Kleine Helfer: SHA-256, Zeitstempel, Versionsvergleich, Größenangaben, Info.plist.

use std::cmp::Ordering;
use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use sha2::{Digest, Sha256};

/// SHA-256 als 64 Zeichen Kleinbuchstaben-Hex.
pub fn sha256_hex(data: &[u8]) -> String {
    hex(&Sha256::digest(data))
}

/// SHA-256 und Größe einer Datei (gestreamt, 256 KiB-Blöcke).
pub(crate) fn sha256_file(path: &Path) -> std::io::Result<(String, u64)> {
    let mut f = File::open(path)?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 256 * 1024];
    let mut size = 0u64;
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        size += n as u64;
        h.update(&buf[..n]);
    }
    Ok((hex(&h.finalize()), size))
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push(DIGITS[(b >> 4) as usize] as char);
        s.push(DIGITS[(b & 15) as usize] as char);
    }
    s
}

pub(crate) fn is_sha256_hex(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

pub(crate) fn now_unix() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Unix-Zeit → RFC 3339 in UTC, z. B. `2026-12-08T20:15:00Z`.
pub fn rfc3339(secs: u64) -> String {
    let (days, rem) = (secs / 86_400, secs % 86_400);
    // Tage seit 1970 → Kalenderdatum (Algorithmus von Howard Hinnant).
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60)
}

/// Vergleicht Versionsnummern SemVer-artig: `1.10.0 > 1.9.3`, `1.0.0-beta.2 < 1.0.0`,
/// ein führendes `v` und Build-Metadaten (`+abc`) werden ignoriert.
pub fn compare_versions(a: &str, b: &str) -> Ordering {
    fn split(v: &str) -> (&str, Option<&str>) {
        let v = v.trim().trim_start_matches(['v', 'V']);
        let v = v.split('+').next().unwrap_or(v);
        match v.split_once('-') {
            Some((main, pre)) => (main, Some(pre)),
            None => (v, None),
        }
    }
    fn ident(x: &str, y: &str) -> Ordering {
        match (x.parse::<u64>(), y.parse::<u64>()) {
            (Ok(a), Ok(b)) => a.cmp(&b),
            (Ok(_), Err(_)) => Ordering::Less, // Zahlen vor Text (SemVer)
            (Err(_), Ok(_)) => Ordering::Greater,
            (Err(_), Err(_)) => x.cmp(y),
        }
    }
    let ((am, ap), (bm, bp)) = (split(a), split(b));
    let (ai, bi): (Vec<&str>, Vec<&str>) = (am.split('.').collect(), bm.split('.').collect());
    for i in 0..ai.len().max(bi.len()) {
        let o = ident(ai.get(i).copied().unwrap_or("0"), bi.get(i).copied().unwrap_or("0"));
        if o != Ordering::Equal {
            return o;
        }
    }
    match (ap, bp) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(x), Some(y)) => {
            let (xi, yi): (Vec<&str>, Vec<&str>) = (x.split('.').collect(), y.split('.').collect());
            for i in 0..xi.len().max(yi.len()) {
                let o = match (xi.get(i), yi.get(i)) {
                    (Some(p), Some(q)) => ident(p, q),
                    (Some(_), None) => Ordering::Greater,
                    (None, Some(_)) => Ordering::Less,
                    (None, None) => Ordering::Equal,
                };
                if o != Ordering::Equal {
                    return o;
                }
            }
            Ordering::Equal
        }
    }
}

/// `true`, wenn `candidate` neuer ist als `current`.
pub fn is_newer(candidate: &str, current: &str) -> bool {
    compare_versions(candidate, current) == Ordering::Greater
}

/// Bytes menschenlesbar mit deutschem Komma: `812 B`, `14,2 KB`, `9,8 MB`.
pub fn format_bytes(n: u64) -> String {
    let f = n as f64;
    let s = if n < 1000 {
        return format!("{n} B");
    } else if n < 1_000_000 {
        format!("{:.1} KB", f / 1e3)
    } else if n < 1_000_000_000 {
        format!("{:.1} MB", f / 1e6)
    } else {
        format!("{:.2} GB", f / 1e9)
    };
    s.replace('.', ",")
}

/// Liest einen String-Wert aus einer XML-Info.plist (`<key>K</key><string>V</string>`).
/// Bewusst minimal: Velt schreibt seine Info.plist selbst als XML.
pub fn plist_string(xml: &str, key: &str) -> Option<String> {
    let needle = format!("<key>{key}</key>");
    let at = xml.find(&needle)? + needle.len();
    let rest = xml[at..].trim_start().strip_prefix("<string>")?;
    let end = rest.find("</string>")?;
    Some(xml_unescape(&rest[..end]))
}

fn xml_unescape(s: &str) -> String {
    s.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&amp;", "&")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions() {
        assert!(is_newer("0.1.1", "0.1.0"));
        assert!(is_newer("1.10.0", "1.9.9"));
        assert!(is_newer("v2.0", "1.99.99"));
        assert!(is_newer("1.0.0", "1.0.0-beta.2"));
        assert!(is_newer("1.0.0-beta.10", "1.0.0-beta.2"));
        assert!(is_newer("1.0.0-rc.1", "1.0.0-beta.9"));
        assert!(!is_newer("1.0.0", "1.0.0"));
        assert!(!is_newer("1.0", "1.0.0"));
        assert!(!is_newer("1.0.0+build7", "1.0.0"));
        assert!(!is_newer("0.9.0", "0.10.0"));
    }

    #[test]
    fn time_format() {
        assert_eq!(rfc3339(0), "1970-01-01T00:00:00Z");
        assert_eq!(rfc3339(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(rfc3339(1_796_761_845), "2026-12-08T20:30:45Z");
    }

    #[test]
    fn bytes() {
        assert_eq!(format_bytes(999), "999 B");
        assert_eq!(format_bytes(14_200), "14,2 KB");
        assert_eq!(format_bytes(9_800_000), "9,8 MB");
    }

    #[test]
    fn plist() {
        let xml = "<dict>\n\t<key>CFBundleIdentifier</key>\n\t<string>com.example.a&amp;b</string>\n\
                   <key>CFBundleShortVersionString</key> <string>1.2.3</string></dict>";
        assert_eq!(plist_string(xml, "CFBundleIdentifier").as_deref(), Some("com.example.a&b"));
        assert_eq!(plist_string(xml, "CFBundleShortVersionString").as_deref(), Some("1.2.3"));
        assert_eq!(plist_string(xml, "Fehlt"), None);
    }

    #[test]
    fn sha() {
        assert_eq!(sha256_hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert!(is_sha256_hex(&sha256_hex(b"")));
        assert!(!is_sha256_hex("ABC"));
    }
}
