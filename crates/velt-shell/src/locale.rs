//! Systemsprache beim Start ermitteln – nativ und ohne Hilfsprozess (Start bleibt schnell).

/// `LC_ALL` → `LC_MESSAGES` → `LANG`, sonst die Sprache aus den Systemeinstellungen
/// (macOS: bevorzugte Sprachen, Windows: Benutzer-Gebietsschema). Rückfall `en`.
pub(crate) fn system_locale() -> String {
    for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(v) = std::env::var(var) {
            let v = v.trim();
            if !v.is_empty() && !matches!(v, "C" | "POSIX" | "C.UTF-8" | "C.utf8") {
                return velt_ui::i18n::normalize_locale(v);
            }
        }
    }
    native().map(|l| velt_ui::i18n::normalize_locale(&l)).unwrap_or_else(|| "en".into())
}

#[cfg(target_os = "macos")]
fn native() -> Option<String> {
    use objc2_foundation::NSLocale;
    // SAFETY: Klassenmethode ohne Vorbedingungen; das NSArray<NSString> gehört uns (Retained),
    // `firstObject` liest nur.
    let first = unsafe { NSLocale::preferredLanguages().firstObject() };
    first.map(|s| s.to_string()).filter(|s| !s.is_empty())
}

#[cfg(windows)]
fn native() -> Option<String> {
    use windows_sys::Win32::Globalization::GetUserDefaultLocaleName;
    let mut buf = [0u16; 85]; // LOCALE_NAME_MAX_LENGTH
    // SAFETY: Puffer und Länge passen zusammen; die API schreibt höchstens `len` Zeichen.
    let n = unsafe { GetUserDefaultLocaleName(buf.as_mut_ptr(), buf.len() as i32) };
    (n > 1).then(|| String::from_utf16_lossy(&buf[..n as usize - 1]))
}

#[cfg(not(any(target_os = "macos", windows)))]
fn native() -> Option<String> {
    None
}
