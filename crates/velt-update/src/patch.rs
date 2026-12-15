//! Binär-Patches im bsdiff-4-Format (qbsdiff, reines Rust, bzip2-komprimiert).

use std::io::{Cursor, Write};

use crate::error::{Error, Result};

/// Patch `old → new` erzeugen.
pub fn diff(old: &[u8], new: &[u8]) -> Result<Vec<u8>> {
    let mut patch = Vec::new();
    qbsdiff::Bsdiff::new(old, new)
        .compare(Cursor::new(&mut patch))
        .map_err(|e| Error::Patch(format!("bsdiff: {e}")))?;
    Ok(patch)
}

/// Schreibt höchstens `limit` Bytes; ein manipulierter Patch kann so nicht mehr ausgeben,
/// als das signierte Manifest erlaubt.
struct LimitedWriter {
    buf: Vec<u8>,
    limit: usize,
}

impl Write for LimitedWriter {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        if self.buf.len().saturating_add(data.len()) > self.limit {
            return Err(std::io::Error::other("patch result exceeds the size limit"));
        }
        self.buf.extend_from_slice(data);
        Ok(data.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Prüft den bsdiff-Kopf selbst, bevor qbsdiff ihn parst (qbsdiff castet negative Größen
/// ungeprüft und kann dann überlaufen/paniken).
fn check_header(patch: &[u8], max_size: u64) -> Result<u64> {
    if patch.len() < 32 || &patch[..8] != b"BSDIFF40" {
        return Err(Error::Patch("not a valid bsdiff-4 patch".into()));
    }
    let int = |at: usize| i64::from_le_bytes(patch[at..at + 8].try_into().unwrap());
    let (csize, dsize, tsize) = (int(8), int(16), int(24));
    if csize < 0 || dsize < 0 || tsize < 0 {
        return Err(Error::Patch("patch header contains negative sizes".into()));
    }
    let (csize, dsize, tsize) = (csize as u64, dsize as u64, tsize as u64);
    if tsize > max_size {
        return Err(Error::Patch(format!("patch would produce {tsize} bytes, expected at most {max_size}")));
    }
    let end = 32u64
        .checked_add(csize)
        .and_then(|v| v.checked_add(dsize))
        .filter(|end| *end <= patch.len() as u64)
        .ok_or_else(|| Error::Patch("patch header does not match file size".into()))?;
    let _ = end;
    Ok(tsize)
}

/// Patch auf `old` anwenden. `max_size` begrenzt das Ergebnis (aus dem signierten Manifest).
pub fn apply(old: &[u8], patch: &[u8], max_size: u64) -> Result<Vec<u8>> {
    let hint = check_header(patch, max_size)?;
    let limit = usize::try_from(max_size).unwrap_or(usize::MAX);
    let cap = usize::try_from(hint).unwrap_or(limit).min(limit);
    // qbsdiff ist Third-Party-Code: selbst bei unerwarteten Panics darf der Updater nicht abstürzen.
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<Vec<u8>> {
        let patcher = qbsdiff::Bspatch::new(patch).map_err(|e| Error::Patch(format!("patch header: {e}")))?;
        if patcher.hint_target_size() != hint {
            return Err(Error::Patch("contradicting target size in patch".into()));
        }
        let mut out = LimitedWriter { buf: Vec::with_capacity(cap), limit };
        patcher.apply(old, &mut out).map_err(|e| Error::Patch(format!("bspatch: {e}")))?;
        if out.buf.len() as u64 != hint {
            return Err(Error::Patch(format!(
                "patch produced {} bytes instead of the announced {hint}",
                out.buf.len()
            )));
        }
        Ok(out.buf)
    }));
    match result {
        Ok(r) => r,
        Err(_) => Err(Error::Patch("corrupt patch (parser panic caught)".into())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_is_small() {
        // „Programm“ mit verschobenem Code: typischer Fall nach einer kleinen Änderung.
        let old: Vec<u8> = (0..200_000u32).map(|i| (i.wrapping_mul(2_654_435_761) >> 13) as u8).collect();
        let mut new = old.clone();
        new.splice(50_000..50_000, b"neuer Code hier".iter().copied());
        new[150_000] ^= 0xff;
        let p = diff(&old, &new).unwrap();
        assert!(p.len() < new.len() / 10, "Patch {} Bytes", p.len());
        assert_eq!(apply(&old, &p, new.len() as u64).unwrap(), new);
        assert!(apply(&old, &p, 10).is_err());
        assert!(apply(&old, b"kein patch", 1 << 20).is_err());
        // manipulierter Kopf mit negativer Länge darf weder überlaufen noch paniken
        let mut bad = p.clone();
        bad[8..16].copy_from_slice(&(-1i64).to_le_bytes());
        assert!(apply(&old, &bad, new.len() as u64).is_err());
        bad[8..16].copy_from_slice(&(i64::MAX).to_le_bytes());
        assert!(apply(&old, &bad, new.len() as u64).is_err());
        // angekündigte Zielgröße über der Bremse
        assert!(apply(&old, &p, (new.len() as u64).saturating_sub(1)).is_err());
    }
}
