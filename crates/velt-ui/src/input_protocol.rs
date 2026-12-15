//! Offenes Eingabe-Protokoll: eigene Editoren und Eingabe-Widgets bekommen Tastatur und IME
//! über [`InputHandler`] – ohne sich auf `raw_input`/`TextInput` festlegen zu lassen.
//!
//! Ein Handler lebt über Rebuilds hinweg, wenn die App ihn in einem Signal oder Hook hält:
//!
//! ```ignore
//! use std::cell::RefCell;
//! use std::rc::Rc;
//! use velt::prelude::*;
//!
//! struct Editor { text: Signal<String> }
//! impl InputHandler for Editor {
//!     fn key(&mut self, ev: &KeyEvent) -> bool {
//!         match &ev.key {
//!             Key::Char(c) if !ev.modifiers.primary() => { self.text.update(|t| t.push_str(c)); true }
//!             Key::Backspace => { self.text.update(|t| { t.pop(); }); true }
//!             _ => false,
//!         }
//!     }
//!     fn ime_commit(&mut self, s: &str) { self.text.update(|t| t.push_str(s)); }
//! }
//!
//! let editor = use_state(|| shared_input(Editor { text: Signal::new(String::new()) }));
//! col()
//!     .on_input(editor.get())
//!     .child(text(editor.get().borrow().text.get()))
//! ```
//!
//! Für die Ansicht reicht ein beliebiges Element (z. B. `canvas`); `.focus(variant)` zeigt den
//! Fokus an, `.key_context("editor")` schaltet Keymap-Bindungen frei.

use std::cell::RefCell;
use std::rc::Rc;

use velt_core::Rect;

use crate::input::KeyEvent;

/// Offenes Eingabe-Protokoll für eigene fokussierbare Elemente (Editoren, Eingabemasken, …).
///
/// Textfelder (`input`, `raw_input`) benutzen intern dasselbe Routing; eigene Widgets
/// registrieren ihren Handler mit [`Element::on_input`](crate::Element::on_input).
pub trait InputHandler {
    /// Tastendruck. `true` = verbraucht (stoppt Keymap und weitere Handler).
    fn key(&mut self, ev: &KeyEvent) -> bool;
    /// IME-Vorschau (noch nicht bestätigt), z. B. beim Schreiben von Japanisch/Chinesisch.
    fn ime_preedit(&mut self, _text: &str) {}
    /// Bestätigter IME-Text.
    fn ime_commit(&mut self, _text: &str) {}
    /// Bildschirmposition des IME-Kandidatenfensters; Standard: das Element-Rechteck.
    fn ime_cursor_area(&self, rect: Rect) -> Option<Rect> {
        Some(rect)
    }
}

/// Gemeinsam gehaltener Eingabe-Handler (`Rc<RefCell<…>>`).
pub type InputHandlerRef = Rc<RefCell<dyn InputHandler>>;

/// Einen [`InputHandler`] in eine geteilte Referenz packen.
pub fn shared_input(handler: impl InputHandler + 'static) -> InputHandlerRef {
    Rc::new(RefCell::new(handler))
}
