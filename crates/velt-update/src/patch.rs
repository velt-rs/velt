//! Binär-Patches im bsdiff-4-Format (qbsdiff, reines Rust, bzip2-komprimiert).

use std::io::Cursor;

use crate::error::{Error, Result};

/// Patch `old → new` erzeugen.
pub fn diff(old: &[u8], new: &[u8]) -> Result<Vec<u8>> {
    let mut patch = Vec::new();
    qbsdiff::Bsdiff::new(old, new)
        .compare(Cursor::new(&mut patch))
        .map_err(|e| Error::Patch(format!("bsdiff: {e}")))?;
    Ok(patch)
}

/// Patch auf `old` anwenden. `max_size` begrenzt das Ergebnis (aus dem signierten Manifest).
pub fn apply(old: &[u8], patch: &[u8], max_size: u64) -> Result<Vec<u8>> {
    let patcher = qbsdiff::Bspatch::new(patch).map_err(|e| Error::Patch(format!("Patch-Kopf: {e}")))?;
    let hint = patcher.hint_target_size();
    if hint > max_size {
        return Err(Error::Patch(format!("Patch würde {hint} Bytes erzeugen, erwartet höchstens {max_size}")));
    }
    let mut out = Vec::with_capacity(hint as usize);
    patcher.apply(old, Cursor::new(&mut out)).map_err(|e| Error::Patch(format!("bspatch: {e}")))?;
    Ok(out)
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
    }
}
