//! Windows: Systemeinstellungen, die winit nicht liefert – „Animationen anzeigen“ und die
//! Akzentfarbe. Beides ohne Hilfsprozess, direkt über `windows-sys`.

use velt_core::Color;

/// Die Registry speichert die Akzentfarbe als `0xAABBGGRR` (DWORD). Alpha ist immer 0xFF.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn accent_from_dword(v: u32) -> Color {
    let (r, g, b) = (v & 0xFF, (v >> 8) & 0xFF, (v >> 16) & 0xFF);
    Color::hex(r << 16 | g << 8 | b)
}

/// „Bewegung reduzieren“: Windows nennt es umgekehrt (Einstellungen → Barrierefreiheit →
/// Visuelle Effekte → Animationseffekte). `SPI_GETCLIENTAREAANIMATION` ist 0, wenn sie aus sind.
#[cfg(windows)]
pub(crate) fn reduce_motion() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{SPI_GETCLIENTAREAANIMATION, SystemParametersInfoW};
    let mut on: i32 = 1;
    // SAFETY: `on` ist ein gültiges BOOL (i32) und lebt über den Aufruf; die Aktion schreibt genau eines.
    let ok = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&raw mut on).cast(), 0) };
    ok != 0 && on == 0
}

/// Akzentfarbe des Benutzers (Einstellungen → Personalisierung → Farben). `None`, wenn der
/// Schlüssel fehlt (Standardfarbe, nie angepasst) – dann bleibt Velts eigenes Blau.
#[cfg(windows)]
pub(crate) fn accent() -> Option<Color> {
    use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
    let key: Vec<u16> = "Software\\Microsoft\\Windows\\DWM\0".encode_utf16().collect();
    let name: Vec<u16> = "AccentColor\0".encode_utf16().collect();
    let mut data: u32 = 0;
    let mut size = size_of::<u32>() as u32;
    // SAFETY: beide Namen sind nullterminiertes UTF-16; `data` und `size` passen zu RRF_RT_REG_DWORD.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            (&raw mut data).cast(),
            &mut size,
        )
    };
    (status == 0).then(|| accent_from_dword(data))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn akzent_kommt_als_abgr() {
        // Windows-Blau 0078D4 steht als 0xFFD47800 in der Registry.
        assert_eq!(accent_from_dword(0xFFD4_7800).to_rgba8(), [0x00, 0x78, 0xD4, 0xFF]);
        assert_eq!(accent_from_dword(0xFF00_00FF).to_rgba8(), [0xFF, 0x00, 0x00, 0xFF]);
    }

    #[cfg(windows)]
    #[test]
    fn systemwerte_lassen_sich_lesen() {
        // Auf CI-Runnern und per SSH gibt es keinen Benutzer-Schlüssel oder er ist Standard.
        let reduced = reduce_motion();
        let accent = accent();
        eprintln!("winsys: reduce_motion={reduced} accent={:?}", accent.map(|c| c.to_rgba8()));
        if let Some(c) = accent {
            assert_eq!(c.to_rgba8()[3], 0xFF);
        }
    }
}
