//! Größenveränderbare Bereiche (shadcn Resizable): zwei oder mehr Panes neben- oder
//! übereinander, getrennt von ziehbaren Griffen. Die Größen stehen als Anteile (Summe 1) in
//! einem Signal, Mindest- und Höchstgrößen in pt; Gruppen lassen sich verschachteln.
//! Tastatur am Griff: ←/→ bzw. ↑/↓ (mit ⇧ in großen Schritten), Pos1/Ende, Enter setzt zurück;
//! Doppelklick stellt ebenfalls die Ausgangsgrößen wieder her.
//!
//! ```ignore
//! let sizes = use_state(|| vec![0.25, 0.75]);
//! resizable_h(sizes, vec![Pane::new(sidebar).min(160.0), Pane::new(editor).min(240.0)]).with_handle()
//! ```

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use velt_core::{Color, Signal, Spring};

use super::glyphs::{Glyph, glyph};
use super::{claim_keys, owns_keys};
use velt_ui::*;
use velt_ui::{Key, KeyEvent};
use velt_ui::{Theme, theme};
use velt_ui::{use_id, use_state};

/// Breite der sichtbaren Trennlinie im Fluss (pt).
const LINE: f32 = 1.0;
/// Halbe Breite der Greiffläche um die Linie (pt).
const GRAB: f32 = 4.0;

/// Ein Bereich einer [`resizable_h`]/[`resizable_v`]-Gruppe (Builder).
pub struct Pane {
    content: Element,
    min: f32,
    max: f32,
}

impl Pane {
    /// Bereich mit Inhalt (füllt die Pane-Fläche, überstehender Inhalt wird abgeschnitten).
    pub fn new(content: impl Into<Element>) -> Self {
        Pane { content: content.into(), min: 48.0, max: f32::INFINITY }
    }
    /// Mindestgröße in pt (Standard 48).
    pub fn min(mut self, pt: f32) -> Self {
        self.min = pt.max(0.0);
        self
    }
    /// Höchstgröße in pt.
    pub fn max(mut self, pt: f32) -> Self {
        self.max = pt.max(self.min);
        self
    }
}

/// Gruppe größenveränderbarer Bereiche (Builder, wird per `.child(..)` eingehängt).
pub struct Resizable {
    vertical: bool,
    sizes: Signal<Vec<f32>>,
    panes: Vec<Pane>,
    grip: bool,
    owner: u64,
    defaults: Signal<Vec<f32>>,
    dragging: Signal<Option<usize>>,
    probe: Rc<Cell<f32>>,
}

/// Bereiche nebeneinander (Griffe senkrecht). `sizes` = Anteile je Pane (Summe 1);
/// falsche Länge oder Summe wird beim ersten Ziehen gleichmäßig bzw. anteilig korrigiert.
#[track_caller]
pub fn resizable_h(sizes: Signal<Vec<f32>>, panes: Vec<Pane>) -> Resizable {
    Resizable::new(false, sizes, panes)
}

/// Bereiche übereinander (Griffe waagerecht).
#[track_caller]
pub fn resizable_v(sizes: Signal<Vec<f32>>, panes: Vec<Pane>) -> Resizable {
    Resizable::new(true, sizes, panes)
}

impl Resizable {
    #[track_caller]
    fn new(vertical: bool, sizes: Signal<Vec<f32>>, panes: Vec<Pane>) -> Self {
        let n = panes.len();
        Resizable {
            vertical,
            sizes,
            owner: use_id(),
            defaults: use_state(|| normalize(&sizes.get(), n)),
            dragging: use_state(|| None),
            probe: use_state(|| Rc::new(Cell::new(0.0f32))).get(),
            panes,
            grip: false,
        }
    }
    /// Sichtbarer Griff (Grip) auf der Trennlinie.
    pub fn with_handle(mut self) -> Self {
        self.grip = true;
        self
    }
}

// ------------------------------------------------------------------ Reine Logik

/// Anteile für `n` Panes: falsche Länge → gleich verteilt, sonst auf Summe 1 skaliert.
pub(crate) fn normalize(sizes: &[f32], n: usize) -> Vec<f32> {
    if n == 0 {
        return Vec::new();
    }
    let sum: f32 = sizes.iter().map(|s| s.max(0.0)).sum();
    if sizes.len() != n || sum <= f32::EPSILON || !sum.is_finite() {
        return vec![1.0 / n as f32; n];
    }
    sizes.iter().map(|s| s.max(0.0) / sum).collect()
}

/// Griff `i` (zwischen Pane `i` und `i + 1`) um `delta` pt verschieben. `total` = verfügbare
/// Länge ohne Trennlinien; Mindest-/Höchstgrößen beider Nachbarn gelten, die anderen bleiben.
pub(crate) fn move_handle(sizes: &[f32], i: usize, delta: f32, total: f32, mins: &[f32], maxs: &[f32]) -> Vec<f32> {
    let mut out = normalize(sizes, mins.len());
    if i + 1 >= out.len() || total <= 0.0 {
        return out;
    }
    let (a, b) = (out[i] * total, out[i + 1] * total);
    let pair = a + b;
    let lo = mins[i].max(pair - maxs[i + 1]);
    let hi = maxs[i].min(pair - mins[i + 1]);
    if lo > hi {
        return out;
    }
    let na = (a + delta).clamp(lo, hi);
    out[i] = na / total;
    out[i + 1] = (pair - na) / total;
    out
}

// ------------------------------------------------------------------ Darstellung

impl From<Resizable> for Element {
    fn from(r: Resizable) -> Element {
        r.build()
    }
}

impl Resizable {
    fn build(mut self) -> Element {
        let t = theme();
        let panes = std::mem::take(&mut self.panes);
        let n = panes.len();
        let fr = normalize(&self.sizes.get(), n);
        let mins: Rc<Vec<f32>> = Rc::new(panes.iter().map(|p| p.min).collect());
        let maxs: Rc<Vec<f32>> = Rc::new(panes.iter().map(|p| p.max).collect());
        let vertical = self.vertical;
        let lines = n.saturating_sub(1) as f32 * LINE;

        let axis = |e: Element| if vertical { e.w_full() } else { e.h_full() };
        let sized = |e: Element, i: usize| {
            let e = axis(e).grow(fr[i].max(0.0001));
            if vertical { e.min_h(mins[i]).max_h(maxs[i]) } else { e.min_w(mins[i]).max_w(maxs[i]) }
        };
        let base = || if vertical { col() } else { row() }.full();

        // Ebene 1: Inhalte und Trennlinien im Fluss.
        let mut content = base().name("Resizable");
        // Ebene 2: gleiche Aufteilung, aber nur Greifflächen (liegen über den Panes).
        let mut grabs = base();
        for (i, pane) in panes.into_iter().enumerate() {
            if i > 0 {
                let line = div().bg(t.border);
                content = content.child(if vertical { line.h(LINE).w_full() } else { line.w(LINE).h_full() });
                let slot = stack().child(self.handle(i - 1, &fr, mins.clone(), maxs.clone(), t));
                grabs = grabs.child(if vertical { slot.h(LINE).w_full() } else { slot.w(LINE).h_full() });
            }
            content = content.child(sized(stack().clip().child(pane.content.full()), i));
            grabs = grabs.child(sized(div(), i));
        }
        let probe = self.probe.clone();
        let probe_el = canvas(move |c| {
            let len = if vertical { c.height() } else { c.width() } - lines;
            if (probe.get() - len).abs() > 0.25 {
                probe.set(len.max(0.0));
            }
        })
        .absolute()
        .inset(0.0)
        .aria_hidden();
        stack().full().child(content).child(grabs).child(probe_el)
    }

    /// Greiffläche für Griff `i` (absolut über der 1-pt-Linie, breiter als sie).
    fn handle(&self, i: usize, fr: &[f32], mins: Rc<Vec<f32>>, maxs: Rc<Vec<f32>>, t: Theme) -> Element {
        let (sizes, defaults, dragging, probe, vertical) =
            (self.sizes, self.defaults, self.dragging, self.probe.clone(), self.vertical);
        let hid = self.owner ^ (0x5157_u64 << 16) ^ i as u64;
        let start = Rc::new(RefCell::new(Vec::<f32>::new()));
        let active = dragging.get() == Some(i);
        let hot = t.ring.fade(0.85);
        let line_col = if active { hot } else { t.border };
        let n = mins.len();
        let pct = (fr[..=i].iter().sum::<f32>() * 100.0).round();

        let (mins_k, maxs_k, probe_k) = (mins.clone(), maxs.clone(), probe.clone());
        let on_key = move |k: &KeyEvent| -> bool {
            if !owns_keys(hid) {
                return false;
            }
            let total = probe_k.get();
            let cur = normalize(&sizes.get(), n);
            let step = if k.modifiers.shift { 0.1 } else { 0.02 } * total.max(1.0);
            let (back, fwd) = if vertical { (Key::Up, Key::Down) } else { (Key::Left, Key::Right) };
            let delta = match k.key {
                ref x if *x == back => -step.max(8.0),
                ref x if *x == fwd => step.max(8.0),
                Key::Home => -f32::INFINITY,
                Key::End => f32::INFINITY,
                Key::Enter => {
                    sizes.set(defaults.get());
                    return true;
                }
                _ => return false,
            };
            let delta = delta.clamp(-1e6, 1e6);
            sizes.set(move_handle(&cur, i, delta, total, &mins_k, &maxs_k));
            true
        };

        let line = div()
            .bg(line_col)
            .transition(Spring::SNAPPY)
            .group_hover(move |v| v.bg(hot))
            .when(vertical, |d| d.h(if active { 2.0 } else { LINE }).w_full())
            .when(!vertical, |d| d.w(if active { 2.0 } else { LINE }).h_full());
        let grip = self.grip.then(|| {
            let g = if vertical { Glyph::GripHorizontal } else { Glyph::GripVertical };
            stack()
                .when(vertical, |s| s.size(16.0, 12.0))
                .when(!vertical, |s| s.size(12.0, 16.0))
                .center()
                .squircle(3.0)
                .bg(t.border)
                .hairline(t.border)
                .child(glyph(g, 10.0, t.muted_foreground))
        });
        let ring = t.ring.fade(0.45);
        let area = stack()
            .absolute()
            .center()
            .group()
            .cursor(if vertical { Cursor::ResizeVertical } else { Cursor::ResizeHorizontal })
            .on_drag(move |e| match e.phase {
                DragPhase::Start => {
                    claim_keys(hid);
                    *start.borrow_mut() = normalize(&sizes.get(), n);
                    dragging.set(Some(i));
                }
                DragPhase::Move => {
                    let d = if vertical { e.total.y } else { e.total.x };
                    sizes.set(move_handle(&start.borrow(), i, d, probe.get(), &mins, &maxs));
                }
                DragPhase::End => dragging.set(None),
            })
            .on_click(move |e| {
                claim_keys(hid);
                if e.click_count >= 2 {
                    sizes.set(defaults.get());
                }
            })
            .on_key(on_key)
            .focusable()
            .focused(move |v| {
                claim_keys(hid);
                v.bg(ring.fade(0.35))
            })
            .role(Role::Splitter)
            .aria_label(crate::tr("kit.resize"))
            .aria_range(pct, 0.0, 100.0)
            .aria_value(format!("{pct:.0} %"))
            .child(line)
            .child_opt(grip);
        let area = if vertical {
            area.left(0.0).right(0.0).top(-GRAB).bottom(-GRAB)
        } else {
            area.top(0.0).bottom(0.0).left(-GRAB).right(-GRAB)
        };
        area.bg(Color::TRANSPARENT)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_fixes_length_and_sum() {
        assert_eq!(normalize(&[], 2), vec![0.5, 0.5]);
        assert_eq!(normalize(&[1.0, 3.0], 2), vec![0.25, 0.75]);
        assert_eq!(normalize(&[0.2, 0.2, 0.6], 2), vec![0.5, 0.5], "falsche Länge → gleich");
        assert_eq!(normalize(&[0.0, 0.0], 2), vec![0.5, 0.5]);
        assert!(normalize(&[], 0).is_empty());
    }

    #[test]
    fn handle_moves_and_respects_limits() {
        let inf = f32::INFINITY;
        let s = [0.5, 0.5];
        // 1000 pt verfügbar, Griff 100 pt nach rechts.
        let r = move_handle(&s, 0, 100.0, 1000.0, &[100.0, 100.0], &[inf, inf]);
        assert!((r[0] - 0.6).abs() < 1e-5 && (r[1] - 0.4).abs() < 1e-5);
        // Mindestgröße rechts (300 pt) hält.
        let r = move_handle(&s, 0, 400.0, 1000.0, &[100.0, 300.0], &[inf, inf]);
        assert!((r[1] - 0.3).abs() < 1e-5);
        // Höchstgröße links (550 pt) hält.
        let r = move_handle(&s, 0, 400.0, 1000.0, &[100.0, 100.0], &[550.0, inf]);
        assert!((r[0] - 0.55).abs() < 1e-5);
        // Drei Panes: nur die Nachbarn des Griffs ändern sich, Summe bleibt 1.
        let r = move_handle(&[0.2, 0.3, 0.5], 1, -100.0, 1000.0, &[0.0; 3], &[inf; 3]);
        assert!((r[0] - 0.2).abs() < 1e-5 && (r[1] - 0.2).abs() < 1e-5 && (r[2] - 0.6).abs() < 1e-5);
        assert!((r.iter().sum::<f32>() - 1.0).abs() < 1e-5);
        // Unmögliche Grenzen → unverändert; Pos1/Ende = ganz an die Grenze.
        assert_eq!(move_handle(&s, 0, 50.0, 100.0, &[80.0, 80.0], &[inf, inf]), vec![0.5, 0.5]);
        let r = move_handle(&s, 0, -1e6, 1000.0, &[120.0, 0.0], &[inf, inf]);
        assert!((r[0] - 0.12).abs() < 1e-5);
    }
}
