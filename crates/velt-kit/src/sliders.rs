//! Schieberegler mit echtem Wertebereich und Raster: [`slider_with`] (ein Knopf) und
//! [`slider_range`] (zwei Knöpfe für „von … bis“). Jeder Knopf ist per Tab erreichbar;
//! ←/→ (↑/↓) ändern um einen Schritt, ⇧ oder Bild↑/↓ um zehn, Pos1/Ende springen an die Grenzen.
//! Ein Klick auf die Spur holt den nächstgelegenen Knopf.
//!
//! ```ignore
//! let price = use_state(|| (20.0_f32, 80.0_f32));
//! slider_range(price, 0.0, 100.0, 5.0)
//! ```

use velt_core::{Signal, Spring};

use super::{claim_keys, keyboard_focus, owns_keys};
use velt_ui::*;
use velt_ui::{Key, KeyEvent};
use velt_ui::{Theme, theme};
use velt_ui::{use_id, use_state};

/// Knopfgröße (shadcn `size-4`).
const K: f32 = 16.0;

/// Auf das Raster `min + k·step` legen und begrenzen (ohne Rundungsrauschen).
pub(crate) fn snap(v: f32, min: f32, max: f32, step: f32) -> f32 {
    let (lo, hi) = if min <= max { (min, max) } else { (max, min) };
    let v = v.clamp(lo, hi);
    if step <= 0.0 {
        return v;
    }
    let k = ((v - lo) as f64 / step as f64).round();
    let raw = lo as f64 + k * step as f64;
    let d = super::inputs::decimals_for(step as f64) as i32;
    let p = 10f64.powi(d);
    (((raw * p).round() / p) as f32).clamp(lo, hi)
}

/// Anteil 0…1 eines Werts im Bereich.
pub(crate) fn frac(v: f32, min: f32, max: f32) -> f32 {
    if (max - min).abs() < f32::EPSILON { 0.0 } else { ((v - min) / (max - min)).clamp(0.0, 1.0) }
}

/// Welcher Knopf gehört zu einem Klick bei `v`? Bei gleicher Lage entscheidet die Seite.
pub(crate) fn nearest_thumb(lo: f32, hi: f32, v: f32) -> usize {
    if v <= lo {
        0
    } else if v >= hi {
        1
    } else if (v - lo) <= (hi - v) {
        0
    } else {
        1
    }
}

/// Knopf `i` auf `v` setzen – er bleibt auf seiner Seite des anderen Knopfs.
pub(crate) fn move_thumb(range: (f32, f32), i: usize, v: f32) -> (f32, f32) {
    let (lo, hi) = range;
    if i == 0 { (v.min(hi), hi) } else { (lo, v.max(lo)) }
}

/// Neuer Wert nach einer Taste (oder `None`, wenn die Taste nicht dazugehört).
fn key_value(k: &KeyEvent, v: f32, min: f32, max: f32, step: f32) -> Option<f32> {
    let step = if step > 0.0 { step } else { (max - min) / 100.0 };
    let big = step * 10.0;
    let one = if k.modifiers.shift { big } else { step };
    Some(match k.key {
        Key::Left | Key::Down => v - one,
        Key::Right | Key::Up => v + one,
        Key::PageDown => v - big,
        Key::PageUp => v + big,
        Key::Home => min,
        Key::End => max,
        _ => return None,
    })
}

fn fmt(v: f32, step: f32) -> String {
    velt_ui::format_number(v as f64, super::inputs::decimals_for(step as f64))
}

/// Spur (`h-1.5 bg-muted`) mit gefülltem Abschnitt zwischen `a` und `b` (Anteile 0…1).
fn track(a: f32, b: f32, t: Theme) -> Element {
    stack()
        .w_full()
        .h(22.0)
        .items_center()
        .child(row().w_full().px(K * 0.5).child(div().h(6.0).w_full().rounded_full().bg(t.muted)))
        .child(row().w_full().px(K * 0.5).child(div().w_pct(a).h(6.0).animate_layout(Spring::INTERACTIVE)).child(
            div().w_pct((b - a).max(0.0)).h(6.0).rounded_full().bg(t.primary).animate_layout(Spring::INTERACTIVE),
        ))
}

/// Knopf an Position `f` (0…1), per Tab erreichbar, mit eigener Tastatur.
#[allow(clippy::too_many_arguments)]
fn thumb(
    f: f32,
    id: u64,
    label: String,
    v: f32,
    min: f32,
    max: f32,
    step: f32,
    t: Theme,
    adjust: impl Fn(f32) + 'static,
) -> Element {
    let ring = t.ring.fade(0.3);
    let knob = div()
        .size(K, K)
        .rounded_full()
        .bg(t.background)
        .border(1.5, t.primary)
        .shadows(t.shadow_sm())
        .transition(Spring::SNAPPY)
        .hover(move |s| s.ring(4.0, ring))
        .active(|s| s.scale(1.08))
        .animate_layout(Spring::INTERACTIVE)
        .role(Role::Slider)
        .on_adjust(move |n| adjust(n as f32 * if step > 0.0 { step } else { (max - min) / 100.0 }))
        .aria_label(label)
        .aria_range(v, min, max)
        .aria_value(fmt(v, step));
    row()
        .w_full()
        .h(22.0)
        .items_center()
        .pr(K)
        .child(div().w_pct(f).h(1.0).animate_layout(Spring::INTERACTIVE))
        .child(keyboard_focus(knob, id, t))
}

/// Schieberegler von `min` bis `max` im Raster `step` (0 = stufenlos). `.on_change(|v| ..)`
/// bekommt den neuen Wert als Zahl (`"35"`, `"0.5"`).
#[track_caller]
pub fn slider_with(value: Signal<f32>, min: f32, max: f32, step: f32) -> Element {
    let id = use_id();
    let t = theme();
    let v = snap(value.get(), min, max, step);
    let f = frac(v, min, max);
    let changed = ChangeSlot::new();
    let set = move |x: f32, changed: &ChangeSlot| {
        let next = snap(x, min, max, step);
        if value.get() != next {
            value.set(next);
            changed.emit(&next.to_string());
        }
    };
    let (on_drag, on_key) = (changed.clone(), changed.clone());
    stack()
        .w_full()
        .h(22.0)
        .cursor(Cursor::Pointer)
        .name("Slider")
        .change_slot(&changed)
        .on_drag(move |e| {
            if e.phase == DragPhase::Start {
                claim_keys(id);
            }
            let x = (e.local.x - K * 0.5) / (e.rect.w - K).max(1.0);
            set(min + x.clamp(0.0, 1.0) * (max - min), &on_drag);
        })
        .on_key(move |k| {
            if !owns_keys(id) {
                return false;
            }
            match key_value(k, value.get(), min, max, step) {
                Some(x) => {
                    set(x, &on_key);
                    true
                }
                None => false,
            }
        })
        .child(track(0.0, f, t))
        .child(thumb(f, id, crate::tr("kit.value"), v, min, max, step, t, move |delta| {
            set(value.get() + delta, &changed)
        }))
}

/// Bereichs-Schieberegler mit zwei Knöpfen (`value = (von, bis)`, von ≤ bis).
#[track_caller]
pub fn slider_range(value: Signal<(f32, f32)>, min: f32, max: f32, step: f32) -> Element {
    let ids = [use_id(), use_id()];
    // Gezogener Knopf: 0/1, 2 = noch offen (beide Knöpfe liegen übereinander).
    let active = use_state(|| 0usize);
    let t = theme();
    let (a, b) = value.get();
    let lo = snap(a.min(b), min, max, step);
    let hi = snap(a.max(b), min, max, step);
    let (fl, fh) = (frac(lo, min, max), frac(hi, min, max));
    let set = move |i: usize, x: f32| {
        let cur = value.get();
        let cur = (cur.0.min(cur.1), cur.0.max(cur.1));
        let next = move_thumb(cur, i, snap(x, min, max, step));
        if next != value.get() {
            value.set(next);
        }
    };
    let key = move |i: usize, k: &KeyEvent| -> bool {
        if !owns_keys(ids[i]) {
            return false;
        }
        let (lo, hi) = value.get();
        let cur = if i == 0 { lo.min(hi) } else { lo.max(hi) };
        match key_value(k, cur, min, max, step) {
            Some(x) => {
                set(i, x);
                true
            }
            None => false,
        }
    };
    let thumbs = [
        thumb(fl, ids[0], crate::tr("kit.minimum"), lo, min, max, step, t, move |delta| {
            let (a, b) = value.get();
            set(0, a.min(b) + delta);
        }),
        thumb(fh, ids[1], crate::tr("kit.maximum"), hi, min, max, step, t, move |delta| {
            let (a, b) = value.get();
            set(1, a.max(b) + delta);
        }),
    ];
    // Der zuletzt bewegte Knopf liegt oben (bei gleicher Lage bleibt er greifbar).
    let [t0, t1] = thumbs;
    let (first, second) = if active.get() == 0 { (t1, t0) } else { (t0, t1) };
    stack()
        .w_full()
        .h(22.0)
        .cursor(Cursor::Pointer)
        .name("RangeSlider")
        .role(Role::Group)
        .on_drag(move |e| {
            let x = (e.local.x - K * 0.5) / (e.rect.w - K).max(1.0);
            let v = min + x.clamp(0.0, 1.0) * (max - min);
            let (lo, hi) = value.get();
            let (lo, hi) = (lo.min(hi), lo.max(hi));
            if e.phase == DragPhase::Start {
                let i = if (hi - lo).abs() < f32::EPSILON && (v - lo).abs() <= (max - min).abs() * 0.02 {
                    2
                } else {
                    nearest_thumb(lo, hi, v)
                };
                active.set(i);
                if i < 2 {
                    claim_keys(ids[i]);
                    set(i, v);
                }
                return;
            }
            let mut i = active.get();
            if i == 2 {
                // Übereinander: die Zugrichtung entscheidet.
                if e.total.x.abs() < 1.0 {
                    return;
                }
                i = if e.total.x < 0.0 { 0 } else { 1 };
                active.set(i);
                claim_keys(ids[i]);
            }
            set(i, v);
        })
        .on_key(move |k| key(0, k) || key(1, k))
        .child(track(fl, fh, t))
        .child(first)
        .child(second)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapping_follows_the_grid() {
        assert_eq!(snap(13.0, 0.0, 100.0, 5.0), 15.0);
        assert_eq!(snap(12.4, 0.0, 100.0, 5.0), 10.0);
        assert_eq!(snap(-3.0, 0.0, 100.0, 5.0), 0.0, "untere Grenze");
        assert_eq!(snap(1000.0, 0.0, 100.0, 5.0), 100.0, "obere Grenze");
        assert_eq!(snap(0.30000004, 0.0, 1.0, 0.1), 0.3, "ohne Rundungsrauschen");
        assert_eq!(snap(7.3, 0.0, 10.0, 0.0), 7.3, "stufenlos");
        assert_eq!(snap(10.0, 1.0, 21.0, 4.0), 9.0, "Raster beginnt bei min");
    }

    #[test]
    fn fraction_is_clamped() {
        assert_eq!(frac(50.0, 0.0, 200.0), 0.25);
        assert_eq!(frac(-5.0, 0.0, 10.0), 0.0);
        assert_eq!(frac(3.0, 3.0, 3.0), 0.0, "leerer Bereich");
    }

    #[test]
    fn nearest_thumb_and_no_crossing() {
        assert_eq!(nearest_thumb(20.0, 80.0, 10.0), 0);
        assert_eq!(nearest_thumb(20.0, 80.0, 45.0), 0);
        assert_eq!(nearest_thumb(20.0, 80.0, 55.0), 1);
        assert_eq!(nearest_thumb(20.0, 80.0, 99.0), 1);
        assert_eq!(move_thumb((20.0, 80.0), 0, 90.0), (80.0, 80.0), "unterer Knopf stoppt am oberen");
        assert_eq!(move_thumb((20.0, 80.0), 1, 5.0), (20.0, 20.0), "oberer Knopf stoppt am unteren");
        assert_eq!(move_thumb((20.0, 80.0), 1, 60.0), (20.0, 60.0));
    }

    #[test]
    fn keys_step_and_jump() {
        let ev = |key: Key, shift: bool| KeyEvent {
            key,
            text: None,
            modifiers: velt_ui::Modifiers { shift, ..Default::default() },
            repeat: false,
        };
        assert_eq!(key_value(&ev(Key::Right, false), 10.0, 0.0, 100.0, 5.0), Some(15.0));
        assert_eq!(key_value(&ev(Key::Left, true), 60.0, 0.0, 100.0, 5.0), Some(10.0));
        assert_eq!(key_value(&ev(Key::End, false), 10.0, 0.0, 100.0, 5.0), Some(100.0));
        assert_eq!(key_value(&ev(Key::Enter, false), 10.0, 0.0, 100.0, 5.0), None);
    }
}
