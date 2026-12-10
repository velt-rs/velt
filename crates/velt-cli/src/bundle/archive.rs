//! Archive ohne externe Werkzeuge: ZIP (Windows), tar/tar.gz (Linux), ar (`.deb`) und MD5
//! (`md5sums` im `.deb`). Alles im Speicher – App-Programme sind ein paar MB bis wenige 100 MB.
//!
//! Pfade in Einträgen immer mit `/` getrennt und ohne führendes `/`.

use std::io::Write;

use flate2::Compression;
use flate2::GzBuilder;
use flate2::write::DeflateEncoder;

/// Ein Eintrag in einem Archiv.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub path: String,
    /// Unix-Rechte (`0o755`, `0o644`).
    pub mode: u32,
    pub kind: Kind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    Dir,
    File(Vec<u8>),
    Symlink(String),
}

impl Entry {
    pub fn dir(path: impl Into<String>) -> Entry {
        Entry { path: path.into(), mode: 0o755, kind: Kind::Dir }
    }

    pub fn file(path: impl Into<String>, mode: u32, data: Vec<u8>) -> Entry {
        Entry { path: path.into(), mode, kind: Kind::File(data) }
    }

    pub fn symlink(path: impl Into<String>, target: impl Into<String>) -> Entry {
        Entry { path: path.into(), mode: 0o777, kind: Kind::Symlink(target.into()) }
    }

    fn data(&self) -> &[u8] {
        match &self.kind {
            Kind::File(d) => d,
            _ => &[],
        }
    }
}

/// Ergänzt fehlende Elternordner vor ihren Kindern (manche Entpacker setzen sonst falsche Rechte).
pub fn with_parent_dirs(entries: Vec<Entry>) -> Vec<Entry> {
    let mut out: Vec<Entry> = Vec::with_capacity(entries.len() * 2);
    let mut seen = std::collections::HashSet::new();
    for e in entries {
        let parts: Vec<&str> = e.path.split('/').collect();
        for i in 1..parts.len() {
            let dir = parts[..i].join("/");
            if seen.insert(dir.clone()) {
                out.push(Entry::dir(dir));
            }
        }
        if e.kind != Kind::Dir || seen.insert(e.path.clone()) {
            out.push(e);
        }
    }
    out
}

/// Zeitstempel für Archiveinträge: `SOURCE_DATE_EPOCH` (reproduzierbare Builds) oder jetzt.
pub fn mtime() -> u64 {
    std::env::var("SOURCE_DATE_EPOCH").ok().and_then(|s| s.trim().parse().ok()).unwrap_or_else(|| {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
    })
}

// ====================================================================== ZIP

/// MS-DOS-Zeit und -Datum (UTC) – ZIP kennt nichts anderes; vor 1980 geht nicht.
fn dos_datetime(secs: u64) -> (u16, u16) {
    let secs = secs.max(315_532_800); // 1980-01-01
    let stamp = velt_update::rfc3339(secs); // 2026-12-09T10:20:30Z
    let n = |a: usize, b: usize| stamp[a..b].parse::<u16>().unwrap_or(0);
    let (y, mo, d, h, mi, s) = (n(0, 4), n(5, 7), n(8, 10), n(11, 13), n(14, 16), n(17, 19));
    ((h << 11) | (mi << 5) | (s / 2), ((y - 1980) << 9) | (mo << 5) | d)
}

/// ZIP mit Deflate (oder unkomprimiert, wenn das kleiner ist) und UTF-8-Namen. Unix-Rechte
/// stehen in den externen Attributen – Windows ignoriert sie, `unzip` setzt sie.
pub fn zip(entries: &[Entry], mtime: u64) -> Result<Vec<u8>, String> {
    let (time, date) = dos_datetime(mtime);
    let mut out: Vec<u8> = Vec::new();
    let mut central: Vec<u8> = Vec::new();
    for e in entries {
        let name = match e.kind {
            Kind::Dir => format!("{}/", e.path.trim_end_matches('/')),
            Kind::File(_) => e.path.clone(),
            Kind::Symlink(_) => return Err(format!("ZIP: Symlinks werden nicht unterstützt ({})", e.path)),
        };
        let data = e.data();
        let crc = crc32fast::hash(data);
        let deflated = if data.is_empty() { None } else { Some(deflate(data)?) };
        let (method, body): (u16, &[u8]) = match &deflated {
            Some(d) if d.len() < data.len() => (8, d),
            _ => (0, data),
        };
        if data.len() > u32::MAX as usize || out.len() > u32::MAX as usize {
            return Err("ZIP: über 4 GB – nicht unterstützt".into());
        }
        let offset = out.len() as u32;
        let (kind_bits, dos_attr) = if e.kind == Kind::Dir { (0o040000u32, 0x10u32) } else { (0o100000, 0) };
        let external = ((kind_bits | (e.mode & 0o777)) << 16) | dos_attr;

        // Lokaler Kopf
        out.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes()); // benötigte Version 2.0
        out.extend_from_slice(&0x0800u16.to_le_bytes()); // UTF-8-Namen
        out.extend_from_slice(&method.to_le_bytes());
        out.extend_from_slice(&time.to_le_bytes());
        out.extend_from_slice(&date.to_le_bytes());
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&(body.len() as u32).to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&(name.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(body);

        // Zentralverzeichnis
        central.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        central.extend_from_slice(&((3u16 << 8) | 20).to_le_bytes()); // erstellt unter Unix, 2.0
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&0x0800u16.to_le_bytes());
        central.extend_from_slice(&method.to_le_bytes());
        central.extend_from_slice(&time.to_le_bytes());
        central.extend_from_slice(&date.to_le_bytes());
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&(body.len() as u32).to_le_bytes());
        central.extend_from_slice(&(data.len() as u32).to_le_bytes());
        central.extend_from_slice(&(name.len() as u16).to_le_bytes());
        central.extend_from_slice(&[0; 8]); // Extra, Kommentar, Datenträger, interne Attribute
        central.extend_from_slice(&external.to_le_bytes());
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(name.as_bytes());
    }
    let count = u16::try_from(entries.len()).map_err(|_| "ZIP: zu viele Einträge".to_string())?;
    let cd_offset = out.len() as u32;
    out.extend_from_slice(&central);
    out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    out.extend_from_slice(&[0; 4]); // Datenträgernummern
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&(central.len() as u32).to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    Ok(out)
}

fn deflate(data: &[u8]) -> Result<Vec<u8>, String> {
    let mut enc = DeflateEncoder::new(Vec::with_capacity(data.len() / 2), Compression::best());
    enc.write_all(data).map_err(|e| e.to_string())?;
    enc.finish().map_err(|e| e.to_string())
}

// ====================================================================== tar

/// tar im ustar-Format (Besitzer root:root). Lange Pfade werden auf `prefix` + `name` verteilt.
pub fn tar(entries: &[Entry], mtime: u64) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    for e in entries {
        let (path, flag, link) = match &e.kind {
            Kind::Dir => (format!("{}/", e.path.trim_end_matches('/')), b'5', ""),
            Kind::File(_) => (e.path.clone(), b'0', ""),
            Kind::Symlink(t) => (e.path.clone(), b'2', t.as_str()),
        };
        let data = e.data();
        out.extend_from_slice(&tar_header(&path, e.mode, data.len() as u64, mtime, flag, link)?);
        out.extend_from_slice(data);
        let pad = (512 - data.len() % 512) % 512;
        out.extend(std::iter::repeat_n(0u8, pad));
    }
    out.extend(std::iter::repeat_n(0u8, 1024)); // Ende: zwei leere Blöcke
    Ok(out)
}

fn tar_header(path: &str, mode: u32, size: u64, mtime: u64, flag: u8, link: &str) -> Result<[u8; 512], String> {
    let mut h = [0u8; 512];
    let (prefix, name) = split_ustar_path(path)?;
    if link.len() > 100 {
        return Err(format!("tar: Symlink-Ziel zu lang: {link}"));
    }
    let put = |h: &mut [u8; 512], at: usize, bytes: &[u8]| h[at..at + bytes.len()].copy_from_slice(bytes);
    put(&mut h, 0, name.as_bytes());
    put(&mut h, 100, format!("{:07o}\0", mode & 0o7777).as_bytes());
    put(&mut h, 108, b"0000000\0");
    put(&mut h, 116, b"0000000\0");
    put(&mut h, 124, format!("{size:011o}\0").as_bytes());
    put(&mut h, 136, format!("{:011o}\0", mtime.min(0o77_777_777_777)).as_bytes());
    put(&mut h, 148, b"        "); // Prüfsumme: erst Leerzeichen
    h[156] = flag;
    put(&mut h, 157, link.as_bytes());
    put(&mut h, 257, b"ustar\0");
    put(&mut h, 263, b"00");
    put(&mut h, 265, b"root");
    put(&mut h, 297, b"root");
    put(&mut h, 329, b"0000000\0");
    put(&mut h, 337, b"0000000\0");
    put(&mut h, 345, prefix.as_bytes());
    let sum: u32 = h.iter().map(|&b| u32::from(b)).sum();
    put(&mut h, 148, format!("{sum:06o}\0 ").as_bytes());
    Ok(h)
}

/// ustar: Name bis 100 Byte, davor optional ein Präfix bis 155 Byte (an einem `/` getrennt).
fn split_ustar_path(path: &str) -> Result<(&str, &str), String> {
    if path.len() <= 100 {
        return Ok(("", path));
    }
    let body = path.trim_end_matches('/');
    for (i, _) in body.match_indices('/') {
        let (prefix, name) = (&path[..i], &path[i + 1..]);
        if prefix.len() <= 155 && name.len() <= 100 && !name.is_empty() {
            return Ok((prefix, name));
        }
    }
    Err(format!("tar: Pfad zu lang für ustar: {path}"))
}

/// gzip mit fester Zeit im Kopf (reproduzierbar mit `SOURCE_DATE_EPOCH`).
pub fn gzip(data: &[u8], mtime: u64) -> Result<Vec<u8>, String> {
    let mut enc = GzBuilder::new()
        .mtime(u32::try_from(mtime).unwrap_or(0))
        .write(Vec::with_capacity(data.len() / 2), Compression::best());
    enc.write_all(data).map_err(|e| e.to_string())?;
    enc.finish().map_err(|e| e.to_string())
}

pub fn tar_gz(entries: &[Entry], mtime: u64) -> Result<Vec<u8>, String> {
    gzip(&tar(entries, mtime)?, mtime)
}

// ====================================================================== ar (.deb)

/// Gemeinsames ar-Format, wie `dpkg-deb` es schreibt (Namen ohne `/`, Daten auf gerade Länge).
pub fn ar(members: &[(&str, &[u8])], mtime: u64) -> Result<Vec<u8>, String> {
    let mut out = b"!<arch>\n".to_vec();
    for (name, data) in members {
        if name.len() > 16 || name.contains('/') {
            return Err(format!("ar: Name zu lang oder mit /: {name}"));
        }
        let header = format!("{name:<16}{mtime:<12}{:<6}{:<6}{:<8o}{:<10}`\n", 0, 0, 0o100644, data.len());
        debug_assert_eq!(header.len(), 60);
        out.extend_from_slice(header.as_bytes());
        out.extend_from_slice(data);
        if data.len() % 2 == 1 {
            out.push(b'\n');
        }
    }
    Ok(out)
}

// ====================================================================== MD5

/// MD5 (RFC 1321) – nur für die `md5sums` eines `.deb` (dpkg --verify), nicht für Sicherheit.
pub fn md5_hex(data: &[u8]) -> String {
    const S: [u32; 64] = [
        7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 5, 9, 14, 20, 5, 9, 14, 20, 5, 9, 14, 20, 5, 9, 14,
        20, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6,
        10, 15, 21,
    ];
    let k: Vec<u32> = (0..64).map(|i| ((i as f64 + 1.0).sin().abs() * 4_294_967_296.0) as u32).collect();
    let (mut a0, mut b0, mut c0, mut d0) = (0x6745_2301u32, 0xefcd_ab89u32, 0x98ba_dcfeu32, 0x1032_5476u32);
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&((data.len() as u64).wrapping_mul(8)).to_le_bytes());
    for chunk in msg.as_chunks::<64>().0 {
        let m: Vec<u32> =
            chunk.as_chunks::<4>().0.iter().map(|w| u32::from_le_bytes([w[0], w[1], w[2], w[3]])).collect();
        let (mut a, mut b, mut c, mut d) = (a0, b0, c0, d0);
        for i in 0..64 {
            let (f, g) = match i / 16 {
                0 => ((b & c) | (!b & d), i),
                1 => ((d & b) | (!d & c), (5 * i + 1) % 16),
                2 => (b ^ c ^ d, (3 * i + 5) % 16),
                _ => (c ^ (b | !d), (7 * i) % 16),
            };
            let f = f.wrapping_add(a).wrapping_add(k[i]).wrapping_add(m[g]);
            a = d;
            d = c;
            c = b;
            b = b.wrapping_add(f.rotate_left(S[i]));
        }
        a0 = a0.wrapping_add(a);
        b0 = b0.wrapping_add(b);
        c0 = c0.wrapping_add(c);
        d0 = d0.wrapping_add(d);
    }
    [a0, b0, c0, d0].iter().flat_map(|w| w.to_le_bytes()).map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::io::Read;

    #[test]
    fn md5_matches_rfc_1321() {
        assert_eq!(md5_hex(b""), "d41d8cd98f00b204e9800998ecf8427e");
        assert_eq!(md5_hex(b"abc"), "900150983cd24fb0d6963f7d28e17f72");
        assert_eq!(md5_hex(b"message digest"), "f96b697d7cb7938d525a2f31aaf161d0");
        assert_eq!(
            md5_hex(b"12345678901234567890123456789012345678901234567890123456789012345678901234567890"),
            "57edf4a22be3c955ac49da2e2107b67a"
        );
    }

    #[test]
    fn parent_dirs_come_first_and_once() {
        let e = with_parent_dirs(vec![
            Entry::file("a/b/c.txt", 0o644, b"x".to_vec()),
            Entry::file("a/b/d.txt", 0o644, b"y".to_vec()),
            Entry::dir("a"),
        ]);
        let paths: Vec<&str> = e.iter().map(|e| e.path.as_str()).collect();
        assert_eq!(paths, ["a", "a/b", "a/b/c.txt", "a/b/d.txt"]);
    }

    /// Liest ein tar zurück: (Pfad, Typ, Rechte, Inhalt). Prüft dabei jede Kopf-Prüfsumme.
    pub(crate) fn untar(bytes: &[u8]) -> Vec<(String, u8, u32, Vec<u8>)> {
        let mut out = Vec::new();
        let mut at = 0;
        while at + 512 <= bytes.len() && bytes[at..at + 512].iter().any(|&b| b != 0) {
            let h = &bytes[at..at + 512];
            let field = |a: usize, b: usize| {
                String::from_utf8_lossy(&h[a..b]).trim_end_matches(['\0', ' ']).trim_start().to_string()
            };
            let octal = |a: usize, b: usize| u64::from_str_radix(&field(a, b), 8).unwrap();
            let mut copy = h.to_vec();
            copy[148..156].copy_from_slice(b"        ");
            assert_eq!(copy.iter().map(|&b| u64::from(b)).sum::<u64>(), octal(148, 156), "Prüfsumme");
            assert_eq!(&h[257..263], b"ustar\0");
            let prefix = field(345, 500);
            let name = field(0, 100);
            let path = if prefix.is_empty() { name } else { format!("{prefix}/{name}") };
            let size = octal(124, 136) as usize;
            out.push((path, h[156], octal(100, 108) as u32, bytes[at + 512..at + 512 + size].to_vec()));
            at += 512 + size.div_ceil(512) * 512;
        }
        out
    }

    #[test]
    fn tar_roundtrip_with_long_paths_and_links() {
        let long = format!("{}/{}", "d".repeat(120), "f".repeat(60));
        let entries = vec![
            Entry::dir("usr"),
            Entry::file("usr/bin/app", 0o755, vec![7; 1000]),
            Entry::file(long.clone(), 0o644, b"lang".to_vec()),
            Entry::symlink("AppRun", "usr/bin/app"),
        ];
        let bytes = tar(&entries, 1_700_000_000).unwrap();
        assert_eq!(bytes.len() % 512, 0);
        let back = untar(&bytes);
        assert_eq!(back[0].0, "usr/");
        assert_eq!(back[0].1, b'5');
        assert_eq!((back[1].0.as_str(), back[1].2, back[1].3.len()), ("usr/bin/app", 0o755, 1000));
        assert_eq!(back[2].0, long);
        assert_eq!(back[3].1, b'2');
        assert!(tar(&[Entry::file("x".repeat(300), 0o644, vec![])], 0).is_err());
    }

    #[test]
    fn gzip_decodes() {
        let data = b"Velt ".repeat(1000);
        let gz = gzip(&data, 1_700_000_000).unwrap();
        assert_eq!(&gz[..2], &[0x1f, 0x8b]);
        let mut back = Vec::new();
        flate2::read::GzDecoder::new(&gz[..]).read_to_end(&mut back).unwrap();
        assert_eq!(back, data);
    }

    #[test]
    fn ar_layout_like_dpkg() {
        let a = ar(&[("debian-binary", b"2.0\n"), ("control.tar.gz", b"abc")], 1_700_000_000).unwrap();
        assert!(a.starts_with(b"!<arch>\ndebian-binary   1700000000  0     0     100644  4         `\n2.0\n"));
        let second = 8 + 60 + 4;
        assert_eq!(&a[second..second + 16], b"control.tar.gz  ");
        assert_eq!(&a[second + 48..second + 58], b"3         ");
        assert_eq!(a.len(), second + 60 + 4, "ungerade Länge wird mit \\n aufgefüllt");
        assert!(ar(&[("a/b", b"")], 0).is_err());
    }

    /// Liest ein ZIP über das Zentralverzeichnis: (Name, Methode, externe Attribute, Inhalt).
    pub(crate) fn unzip(z: &[u8]) -> Vec<(String, u16, u32, Vec<u8>)> {
        let u16_at = |i: usize| u16::from_le_bytes([z[i], z[i + 1]]);
        let u32_at = |i: usize| u32::from_le_bytes([z[i], z[i + 1], z[i + 2], z[i + 3]]);
        let eocd = z.len() - 22;
        assert_eq!(u32_at(eocd), 0x0605_4b50);
        let count = u16_at(eocd + 10) as usize;
        let mut at = u32_at(eocd + 16) as usize;
        let mut out = Vec::new();
        for _ in 0..count {
            assert_eq!(u32_at(at), 0x0201_4b50);
            let method = u16_at(at + 10);
            let crc = u32_at(at + 16);
            let csize = u32_at(at + 20) as usize;
            let usize_ = u32_at(at + 24) as usize;
            let nlen = u16_at(at + 28) as usize;
            let external = u32_at(at + 38);
            let local = u32_at(at + 42) as usize;
            let name = String::from_utf8(z[at + 46..at + 46 + nlen].to_vec()).unwrap();
            assert_eq!(u32_at(local), 0x0403_4b50);
            let lnlen = u16_at(local + 26) as usize;
            let data_at = local + 30 + lnlen + u16_at(local + 28) as usize;
            let raw = &z[data_at..data_at + csize];
            let data = if method == 8 {
                let mut v = Vec::new();
                flate2::read::DeflateDecoder::new(raw).read_to_end(&mut v).unwrap();
                v
            } else {
                raw.to_vec()
            };
            assert_eq!(data.len(), usize_);
            assert_eq!(crc32fast::hash(&data), crc, "CRC von {name}");
            out.push((name, method, external, data));
            at += 46 + nlen;
        }
        out
    }

    #[test]
    fn zip_roundtrip() {
        let big = b"Velt-App ".repeat(5000);
        let entries = with_parent_dirs(vec![
            Entry::file("Notes/notes.exe", 0o755, big.clone()),
            Entry::file("Notes/LIESMICH.txt", 0o644, "Grüße".as_bytes().to_vec()),
        ]);
        let z = zip(&entries, 1_765_000_000).unwrap();
        let back = unzip(&z);
        assert_eq!(back.len(), 3);
        assert_eq!(back[0].0, "Notes/");
        assert_eq!(back[0].2 & 0x10, 0x10, "Ordner-Attribut");
        assert_eq!((back[1].0.as_str(), back[1].1), ("Notes/notes.exe", 8));
        assert_eq!(back[1].3, big);
        assert_eq!(back[1].2 >> 16, 0o100755);
        assert_eq!(back[2].3, "Grüße".as_bytes());
        assert!(zip(&[Entry::symlink("a", "b")], 0).is_err());
        // DOS-Zeit: 2025-12-06T05:33:20Z
        let (t, d) = dos_datetime(1_764_999_200);
        assert_eq!((d >> 9) + 1980, 2025);
        assert_eq!((d >> 5) & 0xf, 12);
        assert_eq!(t >> 11, 5);
    }
}
