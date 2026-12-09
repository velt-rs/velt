//! Reaktiver Zustand: `Signal<T>` ist ein winziges `Copy`-Handle (4 Byte).
//!
//! Man kann es überallhin `move`n – in Click-Handler, in View-Closures – ohne `clone()`
//! und ohne `Rc<RefCell<…>>`-Salat. Jede Änderung markiert die UI als „dirty“;
//! die Shell baut dann im nächsten Frame neu (und nur dann – im Leerlauf 0 % CPU).

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::fmt;
use std::marker::PhantomData;
use std::rc::Rc;

type Slot = Rc<RefCell<Box<dyn Any>>>;

thread_local! {
    static SLOTS: RefCell<Vec<Slot>> = const { RefCell::new(Vec::new()) };
    static VERSIONS: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
    static FREE: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
    static DIRTY: Cell<bool> = const { Cell::new(false) };
    static TRACK_STACK: RefCell<Vec<Vec<(u32, u64)>>> = const { RefCell::new(Vec::new()) };
}

/// Startet ein Dependency-Tracking-Fenster für `memo(...)`-Teilbäume.
pub fn begin_track() {
    TRACK_STACK.with(|st| st.borrow_mut().push(Vec::new()));
}

/// Beendet das aktuelle Tracking-Fenster und liefert `(signal_idx, version)`-Paare.
pub fn end_track() -> Vec<(u32, u64)> {
    TRACK_STACK.with(|st| st.borrow_mut().pop().unwrap_or_default())
}

/// Prüft in O(k), ob sich mindestens ein gemessenes Signal seit dem letzten `memo`-Build geändert hat.
pub fn deps_changed(deps: &[(u32, u64)]) -> bool {
    if deps.is_empty() {
        return false;
    }
    VERSIONS.with(|vs| {
        let vs = vs.borrow();
        deps.iter().any(|&(idx, ver)| vs.get(idx as usize).copied() != Some(ver))
    })
}

#[inline]
fn record_read(idx: u32) {
    TRACK_STACK.with(|st| {
        let mut st = st.borrow_mut();
        if st.is_empty() {
            return;
        }
        let ver = VERSIONS.with(|vs| vs.borrow().get(idx as usize).copied().unwrap_or(1));
        for frame in st.iter_mut() {
            if !frame.iter().any(|&(i, _)| i == idx) {
                frame.push((idx, ver));
            }
        }
    });
}

/// Platzhalter in freigegebenen Slots.
struct Freed;

/// Markiert die UI als veraltet → nächster Frame baut den View neu.
#[inline]
pub fn mark_dirty() {
    DIRTY.with(|d| d.set(true));
}

/// Liefert und löscht das Dirty-Flag (von der Shell pro Frame aufgerufen).
#[inline]
pub fn take_dirty() -> bool {
    DIRTY.with(|d| d.replace(false))
}

#[inline]
pub fn is_dirty() -> bool {
    DIRTY.with(|d| d.get())
}

/// Reaktiver Wert. `Copy`, lebt auf dem UI-Thread.
pub struct Signal<T: 'static> {
    idx: u32,
    _marker: PhantomData<*const T>,
}

impl<T: 'static> Clone for Signal<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T: 'static> Copy for Signal<T> {}

impl<T: 'static> fmt::Debug for Signal<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Signal#{}", self.idx)
    }
}

/// Meldung, wenn ein Signal nach `dispose` (oder mit falschem Typ) benutzt wird.
const FREED_MSG: &str = "Signal: falscher Typ oder bereits freigegeben. Hinweis: Signals aus use_state gehören \
                         ihrer Komponente und werden freigegeben, sobald sie nicht mehr gebaut wird – für \
                         langlebigen Zustand Signal::new außerhalb der View-Funktion anlegen";

/// Ruft `f` für jedes lebende Signal mit Index und Wert auf (Devtools-Zustandsabbild, nur UI-Thread).
/// Gerade ausgeliehene Werte werden übersprungen.
#[doc(hidden)]
pub fn debug_each_signal(f: &mut dyn FnMut(u32, &dyn Any)) {
    let slots: Vec<Slot> = SLOTS.with(|s| s.borrow().clone());
    for (i, slot) in slots.iter().enumerate() {
        if let Ok(b) = slot.try_borrow()
            && !b.is::<Freed>()
        {
            f(i as u32, &**b);
        }
    }
}

impl<T: 'static> Signal<T> {
    /// Index im Arena-Speicher (stabil, solange das Signal lebt) – für Devtools.
    #[doc(hidden)]
    pub fn debug_index(&self) -> u32 {
        self.idx
    }
}

impl<T: 'static> Signal<T> {
    pub fn new(value: T) -> Self {
        let boxed: Box<dyn Any> = Box::new(value);
        let reuse = FREE.with(|f| f.borrow_mut().pop());
        let idx = SLOTS.with(|s| {
            let mut s = s.borrow_mut();
            match reuse {
                Some(i) => {
                    s[i as usize] = Rc::new(RefCell::new(boxed));
                    VERSIONS.with(|vs| {
                        let mut vs = vs.borrow_mut();
                        if let Some(v) = vs.get_mut(i as usize) {
                            *v = v.wrapping_add(1).max(1);
                        }
                    });
                    i as usize
                }
                None => {
                    s.push(Rc::new(RefCell::new(boxed)));
                    VERSIONS.with(|vs| vs.borrow_mut().push(1));
                    s.len() - 1
                }
            }
        });
        Signal { idx: idx as u32, _marker: PhantomData }
    }

    /// Gibt den Speicher frei (Komponenten-Zustand, der nicht mehr gebraucht wird).
    /// Danach darf das Signal nicht mehr benutzt werden.
    pub fn dispose(self) {
        SLOTS.with(|s| {
            let mut s = s.borrow_mut();
            if let Some(slot) = s.get_mut(self.idx as usize) {
                *slot = Rc::new(RefCell::new(Box::new(Freed)));
            }
        });
        FREE.with(|f| f.borrow_mut().push(self.idx));
    }

    /// Anzahl belegter Signals (für Inspector/Tests).
    pub fn live_count() -> usize {
        let total = SLOTS.with(|s| s.borrow().len());
        total - FREE.with(|f| f.borrow().len())
    }

    #[inline]
    fn slot(&self) -> Slot {
        SLOTS.with(|s| s.borrow()[self.idx as usize].clone())
    }

    /// Lesen per Referenz (kein Clone nötig) – registriert Lesezugriff bei aktivem `memo(...)`.
    #[inline]
    pub fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R {
        record_read(self.idx);
        let slot = self.slot();
        let Ok(b) = slot.try_borrow() else {
            panic!(
                "Signal#{} wird gerade geändert. Hinweis: innerhalb von signal.update(..) dasselbe Signal nicht \
                 lesen – den neuen Wert über die Closure-Variable nehmen",
                self.idx
            );
        };
        f(b.downcast_ref::<T>().expect(FREED_MSG))
    }

    #[inline]
    pub fn get(&self) -> T
    where
        T: Clone,
    {
        self.with(|v| v.clone())
    }

    #[inline]
    pub fn set(&self, value: T) {
        self.update(|v| *v = value);
    }

    /// Setzt nur, wenn sich der Wert wirklich ändert (spart Rebuilds).
    pub fn set_if_changed(&self, value: T)
    where
        T: PartialEq,
    {
        if self.with(|v| *v != value) {
            self.set(value);
        }
    }

    pub fn update(&self, f: impl FnOnce(&mut T)) {
        let slot = self.slot();
        {
            let Ok(mut b) = slot.try_borrow_mut() else {
                panic!(
                    "Signal#{} wird gerade gelesen oder geändert. Hinweis: innerhalb von signal.with(..)/update(..) \
                     dasselbe Signal nicht erneut setzen – erst den Wert lesen, dann außerhalb der Closure ändern",
                    self.idx
                );
            };
            f(b.downcast_mut::<T>().expect(FREED_MSG));
        }
        VERSIONS.with(|vs| {
            if let Some(v) = vs.borrow_mut().get_mut(self.idx as usize) {
                *v = v.wrapping_add(1);
            }
        });
        mark_dirty();
    }

    /// Liefert einen Event-Handler, der das Signal auf `value` setzt (ohne explizite Closure).
    pub fn set_to<E>(&self, value: T) -> impl Fn(&E) + 'static
    where
        T: Clone,
    {
        let s = *self;
        move |_| s.set(value.clone())
    }

    /// Liefert einen Event-Handler für Mutationen am Signalwert.
    pub fn updater<E>(&self, f: impl Fn(&mut T) + 'static) -> impl Fn(&E) + 'static {
        let s = *self;
        move |_| s.update(&f)
    }
}

impl<T: fmt::Display + 'static> fmt::Display for Signal<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.with(|v| fmt::Display::fmt(v, f))
    }
}

impl Signal<bool> {
    pub fn toggle(&self) {
        self.update(|v| *v = !*v);
    }

    /// Liefert einen Event-Handler, der `bool` umschaltet: `.on_click(open.toggler())`.
    pub fn toggler<E>(&self) -> impl Fn(&E) + 'static {
        let s = *self;
        move |_| s.toggle()
    }
}

macro_rules! impl_int_signal_helpers {
    ($($t:ty),+ $(,)?) => {
        $(
            impl Signal<$t> {
                /// Event-Handler zum Hochzählen (`+1`).
                pub fn inc<E>(&self) -> impl Fn(&E) + 'static {
                    let s = *self;
                    move |_| s.update(|v| *v = v.saturating_add(1))
                }
                /// Event-Handler zum Herunterzählen (`-1`).
                pub fn dec<E>(&self) -> impl Fn(&E) + 'static {
                    let s = *self;
                    move |_| s.update(|v| *v = v.saturating_sub(1))
                }
                /// Event-Handler für bel. Schrittweite.
                pub fn add<E>(&self, delta: $t) -> impl Fn(&E) + 'static {
                    let s = *self;
                    move |_| s.update(|v| *v = v.saturating_add(delta))
                }
            }
        )+
    };
}

impl_int_signal_helpers!(i32, i64, isize, u32, u64, usize);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signal_roundtrip_and_dirty() {
        let s = Signal::new(1);
        let t = s; // Copy
        take_dirty();
        t.update(|v| *v += 41);
        assert!(take_dirty());
        assert_eq!(s.get(), 42);
        let name = Signal::new(String::from("velt"));
        assert_eq!(name.with(|n| n.len()), 4);
    }
}
