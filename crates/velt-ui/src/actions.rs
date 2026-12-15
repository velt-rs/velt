//! Actions und Keymap: Tastenkürzel werden als benannte Actions gebunden und an das
//! fokussierte Element (bzw. seine Eltern über `key_context`) zugestellt – statt in jedem
//! Widget Tasten mit `on_key` selbst abzufangen.
//!
//! ```ignore
//! use velt::prelude::*;
//!
//! set_keymap(
//!     Keymap::new()
//!         .bind("mod-s", "file.save")
//!         .bind_in("editor", "mod-shift-k", "editor.delete-line"),
//! );
//!
//! col()
//!     .key_context("editor")
//!     .on_action("file.save", |_| save())
//!     .on_action("editor.delete-line", |_| delete_line())
//!     .child(raw_input(text, "Text …"))
//! ```
//!
//! Eine Action läuft vom fokussierten Element nach außen: Das erste Element auf dem Weg, das
//! `on_action` für diese Action trägt, bekommt sie. Ein Kontext (`key_context`) ist nur aktiv,
//! solange das fokussierte Element darin liegt (oder ein Wurzel-Element ihn trägt).

use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

use crate::input::{Key, KeyEvent, KeyScheme};

/// Taste eines [`Chord`] – plattformneutral.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ChordKey {
    Char(char),
    Enter,
    Escape,
    Backspace,
    Delete,
    Tab,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    PageUp,
    PageDown,
    Space,
    F(u8),
    Other,
}

/// Tastenkürzel: eine Taste plus Modifikatoren. `primary` ist ⌘ auf macOS und Strg unter
/// Windows/Linux (`"mod"`/`"primary"`/`"cmdorctrl"` in [`Chord::parse`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Chord {
    pub key: ChordKey,
    pub primary: bool,
    pub cmd: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
}

impl Chord {
    /// Kürzel aus Text wie `"mod-shift-p"`, `"ctrl+k"`, `"escape"`, `"f12"` oder `"shift+tab"`.
    /// `None`, wenn kein gültiger Text ist.
    pub fn parse(s: &str) -> Option<Chord> {
        let s = s.trim();
        if s.is_empty() {
            return None;
        }
        let mut c = Chord { key: ChordKey::Other, primary: false, cmd: false, ctrl: false, alt: false, shift: false };
        let tokens: Vec<&str> = s.split(['+', '-']).filter(|t| !t.is_empty()).collect();
        if tokens.is_empty() {
            return None;
        }
        for (i, tok) in tokens.iter().enumerate() {
            let t = tok.to_ascii_lowercase();
            let is_last = i + 1 == tokens.len();
            match t.as_str() {
                "mod" | "primary" | "cmdorctrl" | "commandorcontrol" => c.primary = true,
                "cmd" | "command" | "super" | "meta" | "win" => c.cmd = true,
                "ctrl" | "control" => c.ctrl = true,
                "alt" | "opt" | "option" => c.alt = true,
                "shift" => c.shift = true,
                _ if is_last => {
                    c.key = parse_key(tok)?;
                }
                _ => return None,
            }
        }
        if c.key == ChordKey::Other {
            return None;
        }
        Some(c)
    }

    /// Passt der Tastendruck (mit exakt diesen Modifikatoren) zu diesem Kürzel?
    pub fn matches(&self, ev: &KeyEvent) -> bool {
        let m = ev.modifiers;
        let scheme = KeyScheme::current();
        let want_cmd = self.cmd || (self.primary && scheme == KeyScheme::Mac);
        let want_ctrl = self.ctrl || (self.primary && scheme == KeyScheme::Pc);
        if m.cmd != want_cmd || m.ctrl != want_ctrl || m.alt != self.alt || m.shift != self.shift {
            return false;
        }
        key_matches(self.key, &ev.key)
    }
}

impl fmt::Display for Chord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut parts: Vec<String> = Vec::new();
        if self.primary {
            parts.push(if KeyScheme::current() == KeyScheme::Mac { "cmd".into() } else { "ctrl".into() });
        }
        if self.cmd {
            parts.push("cmd".into());
        }
        if self.ctrl {
            parts.push("ctrl".into());
        }
        if self.alt {
            parts.push("alt".into());
        }
        if self.shift {
            parts.push("shift".into());
        }
        parts.push(match self.key {
            ChordKey::Char(c) => c.to_string(),
            ChordKey::Enter => "enter".into(),
            ChordKey::Escape => "escape".into(),
            ChordKey::Backspace => "backspace".into(),
            ChordKey::Delete => "delete".into(),
            ChordKey::Tab => "tab".into(),
            ChordKey::Left => "left".into(),
            ChordKey::Right => "right".into(),
            ChordKey::Up => "up".into(),
            ChordKey::Down => "down".into(),
            ChordKey::Home => "home".into(),
            ChordKey::End => "end".into(),
            ChordKey::PageUp => "pageup".into(),
            ChordKey::PageDown => "pagedown".into(),
            ChordKey::Space => "space".into(),
            ChordKey::F(n) => format!("f{n}"),
            ChordKey::Other => "other".into(),
        });
        write!(f, "{}", parts.join("+"))
    }
}

fn parse_key(tok: &str) -> Option<ChordKey> {
    let t = tok.to_ascii_lowercase();
    let k = match t.as_str() {
        "enter" | "return" => ChordKey::Enter,
        "escape" | "esc" => ChordKey::Escape,
        "backspace" => ChordKey::Backspace,
        "delete" | "del" => ChordKey::Delete,
        "tab" => ChordKey::Tab,
        "left" | "arrowleft" => ChordKey::Left,
        "right" | "arrowright" => ChordKey::Right,
        "up" | "arrowup" => ChordKey::Up,
        "down" | "arrowdown" => ChordKey::Down,
        "home" => ChordKey::Home,
        "end" => ChordKey::End,
        "pageup" | "pgup" => ChordKey::PageUp,
        "pagedown" | "pgdn" => ChordKey::PageDown,
        "space" => ChordKey::Space,
        "plus" => ChordKey::Char('+'),
        "minus" => ChordKey::Char('-'),
        _ if t.starts_with('f') && t.len() >= 2 => {
            let n: u8 = t[1..].parse().ok()?;
            if (1..=24).contains(&n) {
                ChordKey::F(n)
            } else {
                return None;
            }
        }
        _ => {
            let mut chars = tok.chars();
            let c = chars.next()?;
            if chars.next().is_some() {
                return None;
            }
            ChordKey::Char(c)
        }
    };
    Some(k)
}

fn key_matches(want: ChordKey, got: &Key) -> bool {
    match (want, got) {
        (ChordKey::Char(a), Key::Char(b)) => {
            let mut chars = b.chars();
            let (Some(c), None) = (chars.next(), chars.next()) else { return false };
            if a.is_ascii_alphabetic() && c.is_ascii_alphabetic() { a.eq_ignore_ascii_case(&c) } else { a == c }
        }
        (ChordKey::Space, Key::Space) => true,
        (ChordKey::Space, Key::Char(b)) if b == " " => true,
        (ChordKey::Enter, Key::Enter) => true,
        (ChordKey::Escape, Key::Escape) => true,
        (ChordKey::Backspace, Key::Backspace) => true,
        (ChordKey::Delete, Key::Delete) => true,
        (ChordKey::Tab, Key::Tab) => true,
        (ChordKey::Left, Key::Left) => true,
        (ChordKey::Right, Key::Right) => true,
        (ChordKey::Up, Key::Up) => true,
        (ChordKey::Down, Key::Down) => true,
        (ChordKey::Home, Key::Home) => true,
        (ChordKey::End, Key::End) => true,
        (ChordKey::PageUp, Key::PageUp) => true,
        (ChordKey::PageDown, Key::PageDown) => true,
        (ChordKey::F(a), Key::F(b)) => a == *b,
        _ => false,
    }
}

/// Eine Bindung: Kürzel → Action-Name, optional nur in einem Kontext.
#[derive(Clone, Debug)]
pub struct KeyBinding {
    pub chord: Chord,
    pub action: Rc<str>,
    /// Nur aktiv, solange dieser `key_context` aktiv ist; `None` gilt überall.
    pub context: Option<Rc<str>>,
}

/// Sammlung von Tastenkürzel-Bindungen (thread-lokal, wie Theme und Sprache).
#[derive(Clone, Debug, Default)]
pub struct Keymap {
    bindings: Vec<KeyBinding>,
}

impl Keymap {
    pub fn new() -> Self {
        Self::default()
    }

    /// Bindung ohne Kontext (überall aktiv).
    pub fn bind(mut self, chord: &str, action: impl Into<String>) -> Self {
        if let Some(c) = Chord::parse(chord) {
            self.bindings.push(KeyBinding { chord: c, action: Rc::from(action.into().as_str()), context: None });
        }
        self
    }

    /// Bindung nur innerhalb eines [`key_context`](crate::Element::key_context).
    pub fn bind_in(mut self, context: &str, chord: &str, action: impl Into<String>) -> Self {
        if let Some(c) = Chord::parse(chord) {
            self.bindings.push(KeyBinding {
                chord: c,
                action: Rc::from(action.into().as_str()),
                context: Some(Rc::from(context)),
            });
        }
        self
    }

    /// Bindung mit fertigem [`KeyBinding`].
    pub fn with_binding(mut self, binding: KeyBinding) -> Self {
        self.bindings.push(binding);
        self
    }

    pub fn bindings(&self) -> &[KeyBinding] {
        &self.bindings
    }
}

thread_local! {
    static KEYMAP: RefCell<Keymap> = RefCell::new(Keymap::default());
}

/// Keymap für diesen Thread setzen (überschreibt die bisherigen Bindungen).
pub fn set_keymap(keymap: Keymap) {
    KEYMAP.with(|k| *k.borrow_mut() = keymap);
    crate::ui::request_frame();
}

/// Aktuelle Keymap (Kopie).
pub fn keymap() -> Keymap {
    KEYMAP.with(|k| k.borrow().clone())
}

/// Alle Bindungen entfernen.
pub fn clear_keymap() {
    KEYMAP.with(|k| k.borrow_mut().bindings.clear());
}

/// Eine globale Bindung ergänzen (ohne Kontext).
pub fn bind_action(chord: &str, action: impl Into<String>) {
    if let Some(c) = Chord::parse(chord) {
        KEYMAP.with(|k| {
            k.borrow_mut().bindings.push(KeyBinding {
                chord: c,
                action: Rc::from(action.into().as_str()),
                context: None,
            });
        });
        crate::ui::request_frame();
    }
}

/// Eine kontextgebundene Bindung ergänzen.
pub fn bind_action_in(context: &str, chord: &str, action: impl Into<String>) {
    if let Some(c) = Chord::parse(chord) {
        KEYMAP.with(|k| {
            k.borrow_mut().bindings.push(KeyBinding {
                chord: c,
                action: Rc::from(action.into().as_str()),
                context: Some(Rc::from(context)),
            });
        });
        crate::ui::request_frame();
    }
}

/// Sucht die letzte passende Bindung für dieses Ereignis in den aktiven Kontexten.
pub(crate) fn resolve(ev: &KeyEvent, contexts: &[Rc<str>]) -> Option<Rc<str>> {
    KEYMAP.with(|k| {
        let k = k.borrow();
        for b in k.bindings.iter().rev() {
            if !b.chord.matches(ev) {
                continue;
            }
            if let Some(ctx) = &b.context
                && !contexts.iter().any(|c| c == ctx)
            {
                continue;
            }
            return Some(b.action.clone());
        }
        None
    })
}

/// Ereignis, das ein `on_action`-Handler bekommt.
#[derive(Clone, Debug)]
pub struct ActionEvent {
    pub action: Rc<str>,
    pub key: KeyEvent,
}

/// Handler-Typ für Actions.
pub type ActionFn = Rc<dyn Fn(&ActionEvent)>;

#[cfg(test)]
mod tests {
    use super::*;

    use crate::input::Modifiers;
    fn ev(key: Key, modifiers: Modifiers) -> KeyEvent {
        KeyEvent { key, text: None, modifiers, repeat: false }
    }

    #[test]
    fn chord_parse_and_match() {
        KeyScheme::set_for_thread(Some(KeyScheme::Mac));
        let c = Chord::parse("mod-shift-p").unwrap();
        assert!(c.matches(&ev(Key::Char("P".into()), Modifiers { cmd: true, shift: true, ..Default::default() })));
        assert!(!c.matches(&ev(Key::Char("p".into()), Modifiers { cmd: true, ..Default::default() })));
        let esc = Chord::parse("escape").unwrap();
        assert!(esc.matches(&ev(Key::Escape, Modifiers::default())));
        let f = Chord::parse("f12").unwrap();
        assert!(f.matches(&ev(Key::F(12), Modifiers::default())));
        assert!(Chord::parse("mod+").is_none());
        assert!(Chord::parse("").is_none());

        KeyScheme::set_for_thread(Some(KeyScheme::Pc));
        assert!(c.matches(&ev(Key::Char("p".into()), Modifiers { ctrl: true, shift: true, ..Default::default() })));
        assert!(!c.matches(&ev(Key::Char("p".into()), Modifiers { cmd: true, shift: true, ..Default::default() })));
        KeyScheme::set_for_thread(None);
    }

    #[test]
    fn resolve_prefers_last_matching_binding_and_context() {
        clear_keymap();
        set_keymap(Keymap::new().bind("mod-k", "global.open").bind_in("editor", "mod-k", "editor.open"));
        let e = ev(Key::Char("k".into()), Modifiers { cmd: true, ..Default::default() });
        KeyScheme::set_for_thread(Some(KeyScheme::Mac));
        assert_eq!(resolve(&e, &[]).as_deref(), Some("global.open"));
        assert_eq!(resolve(&e, &[Rc::from("editor")]).as_deref(), Some("editor.open"));
        clear_keymap();
        KeyScheme::set_for_thread(None);
    }
}
