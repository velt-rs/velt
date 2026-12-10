//! Rechte Leiste: Diff (was die Agenten im Arbeitsordner geändert haben) und Terminal.

use std::path::Path;

use velt::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Tab {
    #[default]
    Diff,
    Terminal,
}

/// Zustand der Leiste. `open` schaltet die Kopfzeile von `main.rs` um.
#[derive(Clone, Copy)]
pub struct Panel {
    pub open: Signal<bool>,
    pub tab: Signal<Tab>,
}

impl Panel {
    pub fn new() -> Self {
        Self { open: Signal::new(false), tab: Signal::new(Tab::Diff) }
    }
}

/// Die ganze Leiste (feste Breite, Rand links), für den Arbeitsordner `cwd` des offenen Chats.
pub fn view(p: Panel, cwd: &Path) -> Element {
    let t = theme();
    let _ = p.tab.get();
    col()
        .w(440.0)
        .h_full()
        .bg(t.card)
        .border_l(1.0, t.border)
        .child(text(format!("Diff · Terminal – {}", cwd.display())).font_size(12.5).color(t.muted_foreground).p(16.0))
}
