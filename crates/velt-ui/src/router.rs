//! Seiten-Navigation mit Verlauf: typsicher über ein eigenes Enum, zurück/vor wie im Browser.
//!
//! ```ignore
//! #[derive(Clone, PartialEq)]
//! enum Seite { Start, Projekt(u32), Einstellungen }
//!
//! let router = Router::new(Seite::Start);           // einmal, z. B. in main()
//! App::new(move |_cx| {
//!     col()
//!         .on_key(move |k| router.handle_key(k))        // ⌘[ / ⌘] / ⌥← / ⌥→
//!         .child(button_ghost("Zurück").disabled(!router.can_back()).on_click(move |_| { router.back(); }))
//!         .child(match router.current() {
//!             Seite::Start => start(router),
//!             Seite::Projekt(id) => projekt(id),
//!             Seite::Einstellungen => einstellungen(),
//!         })
//! })
//! ```
//!
//! Der Router ist ein `Copy`-Handle auf ein Signal: Wechsel bauen die View neu, ohne dass
//! Seiten voneinander wissen müssen.

use velt_core::Signal;

use crate::input::{Key, KeyEvent};

/// Mehr Einträge hält der Verlauf nicht (älteste fallen heraus).
pub const MAX_HISTORY: usize = 100;

struct History<R> {
    stack: Vec<R>,
    index: usize,
}

/// Router-Handle (`Copy`). Erzeugen mit [`Router::new`] – einmal pro App, nicht in der View.
pub struct Router<R: 'static> {
    state: Signal<History<R>>,
}

impl<R: 'static> Clone for Router<R> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<R: 'static> Copy for Router<R> {}

impl<R: Clone + PartialEq + 'static> Router<R> {
    /// Einmal pro App anlegen (in `main()`), nicht in der View – Debug-Builds warnen sonst mit
    /// dieser Aufrufstelle.
    #[cfg_attr(debug_assertions, track_caller)]
    pub fn new(start: R) -> Self {
        Router { state: Signal::new(History { stack: vec![start], index: 0 }) }
    }

    /// Aktuelle Seite (die View hängt davon ab und wird bei Wechseln neu gebaut).
    pub fn current(&self) -> R {
        self.state.with(|h| h.stack[h.index].clone())
    }

    pub fn is(&self, route: &R) -> bool {
        self.state.with(|h| h.stack[h.index] == *route)
    }

    /// Zu einer Seite wechseln; der Vorwärts-Verlauf verfällt. Gleiche Seite = nichts passiert.
    pub fn push(&self, route: R) {
        if self.is(&route) {
            return;
        }
        self.state.update(|h| {
            h.stack.truncate(h.index + 1);
            h.stack.push(route);
            if h.stack.len() > MAX_HISTORY {
                let drop = h.stack.len() - MAX_HISTORY;
                h.stack.drain(..drop);
            }
            h.index = h.stack.len() - 1;
        });
    }

    /// Aktuelle Seite ersetzen, ohne einen Verlaufseintrag anzulegen (z. B. nach Login).
    pub fn replace(&self, route: R) {
        if self.is(&route) {
            return;
        }
        self.state.update(|h| {
            let i = h.index;
            h.stack[i] = route;
        });
    }

    pub fn can_back(&self) -> bool {
        self.state.with(|h| h.index > 0)
    }

    pub fn can_forward(&self) -> bool {
        self.state.with(|h| h.index + 1 < h.stack.len())
    }

    /// Eine Seite zurück; `false`, wenn es nichts zurück gibt.
    pub fn back(&self) -> bool {
        if !self.can_back() {
            return false;
        }
        self.state.update(|h| h.index -= 1);
        true
    }

    /// Eine Seite vor; `false`, wenn es nichts vor gibt.
    pub fn forward(&self) -> bool {
        if !self.can_forward() {
            return false;
        }
        self.state.update(|h| h.index += 1);
        true
    }

    /// Verlauf von alt nach neu (für Breadcrumbs) und Position der aktuellen Seite darin.
    pub fn history(&self) -> (Vec<R>, usize) {
        self.state.with(|h| (h.stack.clone(), h.index))
    }

    /// Klick-Handler „gehe zu …“: `.on_click(router.go(Seite::Einstellungen))`.
    pub fn go<E>(&self, route: R) -> impl Fn(&E) + 'static {
        let r = *self;
        move |_| r.push(route.clone())
    }

    /// Übliche Tastenkürzel: ⌘[ / ⌘] (macOS), Alt+← / Alt+→ (Windows/Linux), Maus-Zurück fehlt noch.
    /// Für `.on_key(move |k| router.handle_key(k))`.
    pub fn handle_key(&self, k: &KeyEvent) -> bool {
        let m = k.modifiers;
        let back = (m.primary() && k.is_char("[")) || (m.alt && !m.primary() && k.key == Key::Left);
        let fwd = (m.primary() && k.is_char("]")) || (m.alt && !m.primary() && k.key == Key::Right);
        if back {
            self.back()
        } else if fwd {
            self.forward()
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::Modifiers;

    #[derive(Clone, Debug, PartialEq)]
    enum Page {
        Home,
        Project(u32),
        Settings,
    }

    #[test]
    fn push_back_forward_and_truncation() {
        let r = Router::new(Page::Home);
        assert!(!r.can_back());
        r.push(Page::Project(7));
        r.push(Page::Project(7)); // doppelt = kein neuer Eintrag
        r.push(Page::Settings);
        assert_eq!(r.history().0.len(), 3);
        assert!(r.back());
        assert_eq!(r.current(), Page::Project(7));
        assert!(r.can_forward());
        // Neue Seite mitten im Verlauf verwirft den Vorwärts-Teil.
        r.push(Page::Home);
        assert!(!r.can_forward());
        assert_eq!(r.history(), (vec![Page::Home, Page::Project(7), Page::Home], 2));
        r.replace(Page::Settings);
        assert_eq!(r.history().0.len(), 3);
        assert!(r.is(&Page::Settings));
        assert!(r.back() && r.back());
        assert!(!r.back(), "am Anfang geht es nicht weiter zurück");
        assert!(r.forward());
    }

    #[test]
    fn history_is_capped() {
        let r = Router::new(0u32);
        for i in 1..=(MAX_HISTORY as u32 + 20) {
            r.push(i);
        }
        let (stack, idx) = r.history();
        assert_eq!(stack.len(), MAX_HISTORY);
        assert_eq!(idx, MAX_HISTORY - 1);
        assert_eq!(r.current(), MAX_HISTORY as u32 + 20);
    }

    #[test]
    fn keyboard_shortcuts() {
        let r = Router::new(Page::Home);
        r.push(Page::Settings);
        let cmd = Modifiers { cmd: cfg!(target_os = "macos"), ctrl: !cfg!(target_os = "macos"), ..Default::default() };
        let ev = |key: Key, modifiers: Modifiers| KeyEvent { text: None, key, modifiers, repeat: false };
        assert!(r.handle_key(&ev(Key::Char("[".into()), cmd)));
        assert_eq!(r.current(), Page::Home);
        assert!(r.handle_key(&ev(Key::Right, Modifiers { alt: true, ..Default::default() })));
        assert_eq!(r.current(), Page::Settings);
        assert!(!r.handle_key(&ev(Key::Char("x".into()), cmd)));
    }
}
