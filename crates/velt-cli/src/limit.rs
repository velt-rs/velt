//! Begrenztes Zeilenlesen für Protokoll- und Prozessausgaben (Speicherschutz).

use std::io::{self, BufRead};

/// Liest eine Zeile bis `\n` oder EOF, speichert höchstens `limit` Bytes und verwirft den Rest
/// der Zeile. Rückgabe: `None` bei EOF ohne Daten, sonst `Some(truncated)`.
pub(crate) fn read_line_limited(
    reader: &mut impl BufRead,
    buf: &mut Vec<u8>,
    limit: usize,
) -> io::Result<Option<bool>> {
    buf.clear();
    let mut truncated = false;
    let mut read_any = false;
    loop {
        let available = reader.fill_buf()?;
        if available.is_empty() {
            if !read_any {
                return Ok(None);
            }
            break;
        }
        read_any = true;
        if let Some(pos) = available.iter().position(|&b| b == b'\n') {
            if !truncated {
                let room = limit.saturating_sub(buf.len());
                if pos > room {
                    buf.extend_from_slice(&available[..room]);
                    truncated = true;
                } else {
                    buf.extend_from_slice(&available[..pos]);
                    buf.push(b'\n');
                }
            }
            reader.consume(pos + 1);
            break;
        }
        if !truncated {
            let room = limit.saturating_sub(buf.len());
            if available.len() > room {
                buf.extend_from_slice(&available[..room]);
                truncated = true;
            } else {
                buf.extend_from_slice(available);
            }
        }
        let len = available.len();
        reader.consume(len);
    }
    if truncated {
        buf.extend_from_slice(b" [truncated]\n");
    }
    Ok(Some(truncated))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn reads_lines_and_truncates_without_buffering_the_rest() {
        let mut r = Cursor::new(b"kurz\nlang\nende".to_vec());
        let mut buf = Vec::new();
        assert_eq!(read_line_limited(&mut r, &mut buf, 32).unwrap(), Some(false));
        assert_eq!(buf, b"kurz\n");
        assert_eq!(read_line_limited(&mut r, &mut buf, 2).unwrap(), Some(true));
        assert_eq!(buf, b"la [truncated]\n");
        // Ohne Zeilenende am EOF: letzte Zeile wird geliefert, danach EOF.
        assert_eq!(read_line_limited(&mut r, &mut buf, 32).unwrap(), Some(false));
        assert_eq!(buf, b"ende");
        assert_eq!(read_line_limited(&mut r, &mut buf, 32).unwrap(), None);
        assert!(buf.is_empty());
    }

    #[test]
    fn handles_empty_lines_and_large_limit_boundaries() {
        let mut r = Cursor::new(b"\n\nabcdef\n".to_vec());
        let mut buf = Vec::new();
        assert_eq!(read_line_limited(&mut r, &mut buf, 4).unwrap(), Some(false));
        assert_eq!(buf, b"\n");
        assert_eq!(read_line_limited(&mut r, &mut buf, 4).unwrap(), Some(false));
        assert_eq!(buf, b"\n");
        assert_eq!(read_line_limited(&mut r, &mut buf, 6).unwrap(), Some(false));
        assert_eq!(buf, b"abcdef\n");
        assert_eq!(read_line_limited(&mut r, &mut buf, 0).unwrap(), None);
    }

    #[test]
    fn limit_zero_keeps_only_marker() {
        let mut r = Cursor::new(b"abc\n".to_vec());
        let mut buf = Vec::new();
        assert_eq!(read_line_limited(&mut r, &mut buf, 0).unwrap(), Some(true));
        assert_eq!(buf, b" [truncated]\n");
    }
}
