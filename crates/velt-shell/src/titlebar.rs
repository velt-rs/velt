//! Eigene Titelleiste (`Window::custom_titlebar`) unter Windows.
//!
//! winit nimmt dem Fenster Systemleiste und Rahmen (`with_decorations(false)`); Schatten und runde
//! Ecken bleiben (`window_options::attributes`). Ohne Rahmen gibt es aber auch keine Kanten zum
//! Ziehen mehr – [`install`] meldet deshalb die äußeren Pixel des Inhalts als Rand
//! (`WM_NCHITTEST`). Windows übernimmt dann alles wie bei einem normalen Fenster: Mauszeiger,
//! Ziehen, Einrasten am Bildschirmrand, Doppelklick auf Ober- oder Unterkante.

/// Breite des Streifens zum Ziehen an den Kanten, in pt. Er liegt innerhalb des Fensters – außen
/// hat ein Fenster ohne Systemrahmen keinen.
#[cfg_attr(not(windows), allow(dead_code))]
const EDGE: f64 = 6.0;
/// So weit entlang einer Kante zählt ein Griff als Ecke (diagonal), in pt.
#[cfg_attr(not(windows), allow(dead_code))]
const CORNER: f64 = 16.0;

/// Kante oder Ecke zum Ziehen.
#[cfg_attr(not(windows), allow(dead_code))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Edge {
    Left,
    Right,
    Top,
    Bottom,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

/// Rand an der Stelle `(x, y)` eines `w`×`h` großen Inhalts (alles in Pixeln): `edge` breite
/// Streifen an den Kanten, auf den ersten `corner` Pixeln einer Kante deren Ecke.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn edge_at(x: i32, y: i32, w: i32, h: i32, edge: i32, corner: i32) -> Option<Edge> {
    if x < 0 || y < 0 || x >= w || y >= h {
        return None;
    }
    let (left, right, top, bottom) = (x < edge, x >= w - edge, y < edge, y >= h - edge);
    if !(left || right || top || bottom) {
        return None;
    }
    let (near_left, near_right) = (x < corner, x >= w - corner);
    let (near_top, near_bottom) = (y < corner, y >= h - corner);
    Some(if (top && near_left) || (left && near_top) {
        Edge::TopLeft
    } else if (top && near_right) || (right && near_top) {
        Edge::TopRight
    } else if (bottom && near_left) || (left && near_bottom) {
        Edge::BottomLeft
    } else if (bottom && near_right) || (right && near_bottom) {
        Edge::BottomRight
    } else if left {
        Edge::Left
    } else if right {
        Edge::Right
    } else if top {
        Edge::Top
    } else {
        Edge::Bottom
    })
}

#[cfg(windows)]
pub(crate) use win::install;

#[cfg(windows)]
mod win {
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
    use windows_sys::Win32::Graphics::Gdi::ScreenToClient;
    use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
    use windows_sys::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GWL_STYLE, GetClientRect, GetWindowLongW, HTBOTTOM, HTBOTTOMLEFT, HTBOTTOMRIGHT, HTCLIENT, HTLEFT, HTRIGHT,
        HTTOP, HTTOPLEFT, HTTOPRIGHT, IsZoomed, WM_NCDESTROY, WM_NCHITTEST, WS_THICKFRAME,
    };

    use super::{CORNER, EDGE, Edge, edge_at};

    /// Kennung unserer Unterklasse am Fenster („velt“).
    const SUBCLASS: usize = 0x7665_6c74;

    /// Kanten zum Ziehen an `window` anbringen (einmal, gleich nach dem Anlegen).
    pub(crate) fn install(window: &winit::window::Window) {
        use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
        let Ok(handle) = window.window_handle() else { return };
        let RawWindowHandle::Win32(h) = handle.as_raw() else { return };
        // SAFETY: `hwnd` gehört zu einem lebenden Fenster dieses Threads; die Unterklasse
        // entfernt sich bei `WM_NCDESTROY` selbst.
        unsafe { SetWindowSubclass(h.hwnd.get() as HWND, Some(proc_), SUBCLASS, 0) };
    }

    unsafe extern "system" fn proc_(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM, _id: usize, _data: usize) -> LRESULT {
        match msg {
            WM_NCHITTEST => {
                // SAFETY: Weitergabe an die nächste Fensterprozedur (winit) mit ihren Argumenten.
                let hit = unsafe { DefSubclassProc(hwnd, msg, wp, lp) };
                if hit == HTCLIENT as LRESULT
                    && let Some(edge) = unsafe { edge_of(hwnd, lp) }
                {
                    return code(edge) as LRESULT;
                }
                hit
            }
            WM_NCDESTROY => unsafe {
                RemoveWindowSubclass(hwnd, Some(proc_), SUBCLASS);
                DefSubclassProc(hwnd, msg, wp, lp)
            },
            _ => unsafe { DefSubclassProc(hwnd, msg, wp, lp) },
        }
    }

    /// Kante unter dem Zeiger (`lp`: Bildschirmkoordinaten aus `WM_NCHITTEST`). Maximiert, im
    /// Vollbild und bei fester Größe (dann fehlt `WS_THICKFRAME`) gibt es nichts zu ziehen.
    unsafe fn edge_of(hwnd: HWND, lp: LPARAM) -> Option<Edge> {
        let style = unsafe { GetWindowLongW(hwnd, GWL_STYLE) } as u32;
        if style & WS_THICKFRAME == 0 || unsafe { IsZoomed(hwnd) } != 0 {
            return None;
        }
        let mut p = POINT { x: (lp & 0xffff) as i16 as i32, y: ((lp >> 16) & 0xffff) as i16 as i32 };
        let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        if unsafe { ScreenToClient(hwnd, &mut p) } == 0 || unsafe { GetClientRect(hwnd, &mut r) } == 0 {
            return None;
        }
        let scale = f64::from(unsafe { GetDpiForWindow(hwnd) }.max(96)) / 96.0;
        let px = |pt: f64| (pt * scale).round() as i32;
        edge_at(p.x, p.y, r.right - r.left, r.bottom - r.top, px(EDGE), px(CORNER))
    }

    fn code(edge: Edge) -> u32 {
        match edge {
            Edge::Left => HTLEFT,
            Edge::Right => HTRIGHT,
            Edge::Top => HTTOP,
            Edge::Bottom => HTBOTTOM,
            Edge::TopLeft => HTTOPLEFT,
            Edge::TopRight => HTTOPRIGHT,
            Edge::BottomLeft => HTBOTTOMLEFT,
            Edge::BottomRight => HTBOTTOMRIGHT,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edges_and_corners_are_found_inside_the_window() {
        let at = |x, y| edge_at(x, y, 800, 600, 6, 16);
        // Mitte und knapp innerhalb der Streifen: nichts.
        assert_eq!(at(400, 300), None);
        assert_eq!(at(6, 300), None);
        assert_eq!(at(793, 300), None);
        // Kanten.
        assert_eq!(at(0, 300), Some(Edge::Left));
        assert_eq!(at(5, 300), Some(Edge::Left));
        assert_eq!(at(799, 300), Some(Edge::Right));
        assert_eq!(at(400, 0), Some(Edge::Top));
        assert_eq!(at(400, 599), Some(Edge::Bottom));
        // Ecken: auf der Kante nahe der Ecke, auch ein Stück entlang der anderen Kante.
        assert_eq!(at(0, 0), Some(Edge::TopLeft));
        assert_eq!(at(15, 2), Some(Edge::TopLeft));
        assert_eq!(at(2, 15), Some(Edge::TopLeft));
        assert_eq!(at(16, 2), Some(Edge::Top));
        assert_eq!(at(790, 3), Some(Edge::TopRight));
        assert_eq!(at(3, 590), Some(Edge::BottomLeft));
        assert_eq!(at(799, 599), Some(Edge::BottomRight));
        // Außerhalb: nichts.
        assert_eq!(at(-1, 300), None);
        assert_eq!(at(400, 600), None);
    }
}
