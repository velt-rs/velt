//! Links öffnen: ein Klick auf einen Link in [`markdown`](crate::widgets::markdown) (oder in
//! eigenen Elementen) ruft [`open_link`].
//!
//! Zuerst fragt Velt den Handler der App ([`set_link_handler`]) – er sieht jeden Link und kann
//! z. B. relative Pfade oder `file:`-Links selbst öffnen. Was er nicht nimmt, öffnet das System
//! im Standardprogramm, aber nur `http(s)://` und `mailto:` – nie Pfade oder fremde Schemata
//! aus fremdem Text. Den Weg zum System trägt die Shell ein ([`set_url_opener`]); ohne sie
//! (Tests, headless) öffnet nichts.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Mutex;

type Handler = Rc<dyn Fn(&str) -> bool>;

thread_local! {
    static HANDLER: RefCell<Option<Handler>> = const { RefCell::new(None) };
}

static OPENER: Mutex<Option<fn(&str)>> = Mutex::new(None);

/// Eigener Umgang mit Links (für diesen UI-Thread). `f` bekommt jedes Linkziel, wie es im Text
/// steht; `true` = erledigt, `false` = Standard (Web- und Mail-Links im Browser bzw. Mailprogramm).
pub fn set_link_handler(f: impl Fn(&str) -> bool + 'static) {
    HANDLER.with(|h| *h.borrow_mut() = Some(Rc::new(f)));
}

/// Eigenen Handler wieder entfernen.
pub fn clear_link_handler() {
    HANDLER.with(|h| *h.borrow_mut() = None);
}

/// Für die Shell: so öffnet das System eine URL (Browser, Mailprogramm).
pub fn set_url_opener(f: fn(&str)) {
    *OPENER.lock().unwrap_or_else(|e| e.into_inner()) = Some(f);
}

/// Ein Link, den das System öffnen darf: `http://`, `https://`, `mailto:`.
pub fn is_web_link(url: &str) -> bool {
    let lower = |n: usize| url.get(..n).map(str::to_ascii_lowercase);
    lower(7).as_deref() == Some("http://")
        || lower(8).as_deref() == Some("https://")
        || lower(7).as_deref() == Some("mailto:")
}

/// Link öffnen: erst der Handler der App, sonst Web- und Mail-Links im System.
/// Rückgabe: wurde er geöffnet (bzw. vom Handler übernommen)?
pub fn open_link(url: &str) -> bool {
    let url = url.trim();
    if url.is_empty() {
        return false;
    }
    let handler = HANDLER.with(|h| h.borrow().clone());
    if let Some(h) = handler
        && crate::ui::guard("Link-Handler", || h(url)).unwrap_or(false)
    {
        return true;
    }
    if !is_web_link(url) {
        return false;
    }
    let opener = *OPENER.lock().unwrap_or_else(|e| e.into_inner());
    match opener {
        Some(open) => {
            open(url);
            true
        }
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn web_links_only_reach_the_system() {
        assert!(is_web_link("https://example.com/a?b=c"));
        assert!(is_web_link("HTTP://example.com"));
        assert!(is_web_link("mailto:a@b.de"));
        assert!(!is_web_link("file:///etc/passwd"));
        assert!(!is_web_link("src/main.rs"));
        assert!(!is_web_link("javascript:alert(1)"));
        assert!(!is_web_link("http"));
    }

    #[test]
    fn app_handler_sees_every_link_first() {
        let seen = Rc::new(RefCell::new(Vec::<String>::new()));
        let s = seen.clone();
        set_link_handler(move |u| {
            s.borrow_mut().push(u.to_string());
            u.starts_with("src/")
        });
        assert!(open_link("src/main.rs"), "relativer Pfad: vom Handler übernommen");
        // Kein System-Opener in Tests: Web-Link wird nicht geöffnet, aber dem Handler gezeigt.
        assert!(!open_link(" https://example.com "));
        assert!(!open_link("file:///tmp/x"));
        assert_eq!(*seen.borrow(), ["src/main.rs", "https://example.com", "file:///tmp/x"]);
        clear_link_handler();
    }
}
