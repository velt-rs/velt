//! Reaktiver Zustand: `Signal<T>` ist ein winziges `Copy`-Handle (8 Byte: Platz + Generation).
//!
//! Man kann es überallhin `move`n – in Click-Handler, in View-Closures – ohne `clone()`
//! und ohne `Rc<RefCell<…>>`-Salat. Jede Änderung markiert die UI als „dirty“;
//! die Shell baut dann im nächsten Frame neu (und nur dann – im Leerlauf 0 % CPU).
//!
//! Nach `dispose` wird der Platz wiederverwendet. Die Generation im Handle verhindert, dass ein
//! altes Handle (etwa in einem Timer) das neue Signal auf demselben Platz trifft: Schreiben ist
//! dann wirkungslos, Lesen bricht mit einer klaren Meldung ab, `try_get`/`try_with` liefern `None`.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::fmt;
use std::marker::PhantomData;
use std::num::NonZeroU32;
use std::panic::Location;
use std::rc::Rc;

/// Ein Wert in der Arena – eine Allokation je Signal.
type Slot = Rc<RefCell<dyn Any>>;

struct Entry {
    /// Der Wert; `None` = freigegeben.
    value: Option<Slot>,
    /// Änderungszähler für die Abhängigkeiten von `memo`/`use_memo` (steigt auch bei `dispose`).
    version: u64,
    /// Steigt bei jedem `dispose`: Handles einer früheren Generation passen nicht mehr.
    generation: NonZeroU32,
}

struct Arena {
    entries: Vec<Entry>,
    free: Vec<u32>,
    live: usize,
}

impl Arena {
    /// Lebender Eintrag zu einem Handle (gleiche Generation, nicht freigegeben).
    #[inline]
    fn live(&self, idx: u32, generation: NonZeroU32) -> Option<(&Slot, u64)> {
        let e = self.entries.get(idx as usize)?;
        if e.generation != generation {
            return None;
        }
        Some((e.value.as_ref()?, e.version))
    }
}

// Kurze Listen brauchen nur den Vektor. Bei großen Ansichten verhindert der
// zusätzliche Index quadratische Arbeit beim Sammeln der Signalzugriffe.
#[derive(Default)]
struct Reads {
    deps: Vec<(u32, u64)>,
    index: crate::FxHashMap<u32, ()>,
}

impl Reads {
    fn record(&mut self, idx: u32, ver: u64) {
        if self.deps.len() < 32 {
            if self.deps.iter().any(|&(i, _)| i == idx) {
                return;
            }
        } else {
            if self.index.is_empty() {
                self.index.extend(self.deps.iter().map(|&(i, _)| (i, ())));
            }
            if self.index.insert(idx, ()).is_some() {
                return;
            }
        }
        self.deps.push((idx, ver));
    }
}

thread_local! {
    static ARENA: RefCell<Arena> = const { RefCell::new(Arena { entries: Vec::new(), free: Vec::new(), live: 0 }) };
    static DIRTY: Cell<bool> = const { Cell::new(false) };
    /// Zählt jedes `mark_dirty` – mehrere Fenster vergleichen je ihren zuletzt gebauten Stand.
    static DIRTY_EPOCH: Cell<u64> = const { Cell::new(0) };
    static BROADCAST: Cell<u64> = const { Cell::new(0) };
    static TRACK_STACK: RefCell<Vec<Reads>> = const { RefCell::new(Vec::new()) };
    /// Anzahl offener Tracking-Fenster: der Normalfall (keins) prüft nur dieses Cell, ohne
    /// TLS-RefCell-Borrow und Iterator bei jedem Signal-Lesezugriff.
    static TRACK_DEPTH: Cell<u32> = const { Cell::new(0) };
}

/// Startet ein Dependency-Tracking-Fenster für `memo(...)`-Teilbäume.
pub fn begin_track() {
    TRACK_STACK.with(|st| st.borrow_mut().push(Reads::default()));
    TRACK_DEPTH.with(|d| d.set(d.get().saturating_add(1)));
}

/// Beendet das aktuelle Tracking-Fenster und liefert `(signal_idx, version)`-Paare.
pub fn end_track() -> Vec<(u32, u64)> {
    TRACK_DEPTH.with(|d| d.set(d.get().saturating_sub(1)));
    TRACK_STACK.try_with(|st| st.borrow_mut().pop().unwrap_or_default().deps).unwrap_or_default()
}

/// Verwirft offene Tracking-Fenster (vor jedem Build: eine Panik mitten in einem `memo` darf
/// kein Fenster offen lassen, das danach jeden Lesezugriff mitschreibt).
#[doc(hidden)]
pub fn clear_tracking() {
    TRACK_DEPTH.with(|d| d.set(0));
    TRACK_STACK.with(|st| st.borrow_mut().clear());
}

/// Prüft in O(k), ob sich mindestens ein gemessenes Signal seit dem letzten `memo`-Build geändert hat.
pub fn deps_changed(deps: &[(u32, u64)]) -> bool {
    if deps.is_empty() {
        return false;
    }
    ARENA.with(|a| {
        let a = a.borrow();
        deps.iter().any(|&(idx, ver)| a.entries.get(idx as usize).map(|e| e.version) != Some(ver))
    })
}

/// Cache-Treffer eines `memo`/`use_memo`: dessen Abhängigkeiten an umgebende Aufnahmen
/// weitergeben – sonst merkt ein äußeres `memo` nicht, wenn sich ein inneres ändern müsste.
pub fn record_deps(deps: &[(u32, u64)]) {
    if deps.is_empty() || TRACK_DEPTH.try_with(|d| d.get() == 0).unwrap_or(true) {
        return;
    }
    TRACK_STACK.with(|st| {
        for frame in st.borrow_mut().iter_mut() {
            for &(idx, ver) in deps {
                frame.record(idx, ver);
            }
        }
    });
}

#[inline]
fn record_read(idx: u32, ver: u64) {
    // Häufigster Fall: kein offenes Tracking-Fenster (weder `memo` noch Multifenster-Build).
    if TRACK_DEPTH.try_with(|d| d.get() == 0).unwrap_or(true) {
        return;
    }
    // `try_with`: Lesen beim Thread-Ende (ein `Drop` in der Arena) findet keinen Stapel mehr vor.
    let _ = TRACK_STACK.try_with(|st| {
        for frame in st.borrow_mut().iter_mut() {
            frame.record(idx, ver);
        }
    });
}

/// Markiert die UI als veraltet → nächster Frame baut den View neu (in jedem offenen Fenster).
#[inline]
pub fn mark_dirty() {
    signal_dirty();
    BROADCAST.with(|e| e.set(dirty_epoch()));
}

/// Letzte ausdrücklich für alle Fenster angeforderte Aktualisierung.
#[doc(hidden)]
pub fn broadcast_epoch() -> u64 {
    BROADCAST.with(Cell::get)
}

#[inline]
fn signal_dirty() {
    DIRTY.with(|d| d.set(true));
    DIRTY_EPOCH.with(|e| e.set(e.get().wrapping_add(1)));
}

/// Stand der Änderungen: steigt mit jedem [`mark_dirty`]. Jedes Fenster merkt sich den Stand, mit
/// dem es zuletzt gebaut hat – anders als [`take_dirty`] verbraucht das Lesen nichts, mehrere
/// Fenster sehen also dieselbe Änderung.
#[inline]
pub fn dirty_epoch() -> u64 {
    DIRTY_EPOCH.with(|e| e.get())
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

/// Gibt es die Signal-Arena dieses Threads noch? (Beim Abbau des Threads nicht mehr – wer dann
/// Signals freigeben will, lässt es.)
#[doc(hidden)]
pub fn arena_alive() -> bool {
    !thread_ending()
}

/// Anzahl lebender Signals (Inspector, Tests, Suche nach Lecks). Beim Thread-Ende 0.
pub fn signal_count() -> usize {
    ARENA.try_with(|a| a.borrow().live).unwrap_or(0)
}

/// Endet der Thread gerade (Thread-Locals abgebaut)? Dann gibt die Arena ihre Werte frei, und ein
/// `Drop` darin darf Signals nur noch ins Leere lesen, schreiben und freigeben – nicht abbrechen:
/// eine Panik beim Abbau der Thread-Locals beendet den ganzen Prozess.
#[cold]
fn thread_ending() -> bool {
    ARENA.try_with(|_| ()).is_err()
}

// ------------------------------------------------------------------ Diagnosen

/// Gewicht einer Diagnose aus dem Signal-Kern.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Diag {
    /// Normal, aber gut zu wissen (z. B. Timer setzt ein freigegebenes Signal).
    Debug,
    /// Wahrscheinlich ein Fehler im App-Code (z. B. `Signal::new` im View).
    Warn,
}

type DiagHook = fn(Diag, &str);

thread_local! {
    static DIAG_HOOK: Cell<Option<DiagHook>> = const { Cell::new(None) };
}

/// Wohin Diagnosen dieses Threads gehen (velt-ui leitet sie in sein Log). Ohne Ziel landen
/// Warnungen auf stderr, Debug-Meldungen nirgends.
#[doc(hidden)]
pub fn set_diagnostics(hook: Option<DiagHook>) {
    DIAG_HOOK.with(|h| h.set(hook));
}

fn diag(level: Diag, msg: &str) {
    match DIAG_HOOK.with(Cell::get) {
        Some(hook) => hook(level, msg),
        None if level == Diag::Warn => eprintln!("velt: {msg}"),
        None => {}
    }
}

/// Schreiben auf ein freigegebenes Signal: wirkungslos. Einmal je Thread (nur Debug-Build) ein
/// Hinweis – Timer und Hintergrund-Ergebnisse, die nach ihrer Komponente ankommen, sind normal.
#[cold]
#[track_caller]
fn stale_write(idx: u32) {
    if !cfg!(debug_assertions) || thread_ending() {
        return;
    }
    thread_local! {
        static NOTED: Cell<bool> = const { Cell::new(false) };
    }
    if NOTED.with(|n| n.replace(true)) {
        return;
    }
    diag(
        Diag::Debug,
        &format!(
            "Signal#{idx} wurde nach `dispose` geändert ({}) – ignoriert. Normal für Timer und \
             Hintergrund-Ergebnisse, die erst nach ihrer Komponente ankommen; dieser Hinweis erscheint nur einmal",
            Location::caller()
        ),
    );
}

#[cold]
#[track_caller]
fn stale_read(idx: u32) -> ! {
    if thread_ending() {
        panic!(
            "Signal#{idx} wurde beim Ende seines Threads gelesen – die Signals sind schon freigegeben. \
             Hinweis: in `Drop` `try_get()`/`try_with(..)` nehmen (liefern dann `None`)"
        )
    }
    panic!(
        "Signal#{idx} wurde nach `dispose` gelesen – das Handle ist veraltet (z. B. in einem Timer oder einer \
         Closure einer Komponente, die nicht mehr gebaut wird; ihr use_state-Zustand wird mit ihr freigegeben). \
         Hinweis: `try_get()`/`try_with(..)` nehmen (liefern dann `None`) oder den Zustand länger leben lassen \
         (Signal::new in main() statt use_state)"
    )
}

#[cold]
#[track_caller]
fn busy_read(idx: u32) -> ! {
    panic!(
        "Signal#{idx} wird gerade geändert. Hinweis: innerhalb von signal.update(..) dasselbe Signal nicht \
         lesen – den neuen Wert über die Closure-Variable nehmen"
    )
}

#[cold]
#[track_caller]
fn busy_write(idx: u32) -> ! {
    panic!(
        "Signal#{idx} wird gerade gelesen oder geändert. Hinweis: innerhalb von signal.with(..)/update(..) \
         dasselbe Signal nicht erneut setzen – erst den Wert lesen, dann außerhalb der Closure ändern"
    )
}

/// Ein Handle passt nur zu Werten seines Typs (Generation + Platz) – alles andere ist ein Fehler in Velt.
const TYPE_MSG: &str = "Signal: Wert hat nicht den Typ des Handles (Fehler in Velt)";

// ------------------------------------------------------------------ Lecksuche (nur Debug-Build)

/// `Signal::new` im View-Build legt bei jedem Neuaufbau ein neues Signal an – der Wert beginnt von
/// vorn, der alte Platz bleibt belegt. Gewarnt wird einmal je Aufrufstelle, sobald dieselbe Stelle
/// in einem *zweiten* Build ein Signal anlegt: Ein einmal (faul) angelegter globaler Zustand – die
/// Toast-Warteschlange, ein `thread_local!` – ist kein Leck.
#[cfg(debug_assertions)]
mod leak {
    use super::{Cell, Diag, Location, RefCell};
    use crate::hash::FxHashMap;

    type Site = (&'static str, u32, u32);

    thread_local! {
        /// Verschachtelungstiefe laufender Builds (0 = außerhalb).
        static DEPTH: Cell<u32> = const { Cell::new(0) };
        /// Laufende Nummer des aktuellen Builds.
        static PASS: Cell<u64> = const { Cell::new(0) };
        /// Laufende Hook-Initialisierungen (`use_state(|| …)`, `use_memo`): dort ist `Signal::new` richtig.
        static HOOKS: Cell<u32> = const { Cell::new(0) };
        /// Aufrufstelle → (Build, in dem sie zuerst ein Signal anlegte; schon gewarnt?).
        static SITES: RefCell<FxHashMap<Site, (u64, bool)>> = RefCell::new(FxHashMap::default());
    }

    pub(super) struct BuildGuard;

    impl BuildGuard {
        pub fn enter() -> BuildGuard {
            if DEPTH.with(|d| d.replace(d.get() + 1)) == 0 {
                PASS.with(|p| p.set(p.get() + 1));
            }
            BuildGuard
        }
    }

    impl Drop for BuildGuard {
        fn drop(&mut self) {
            DEPTH.with(|d| d.set(d.get().saturating_sub(1)));
        }
    }

    pub(super) struct HookGuard;

    impl HookGuard {
        pub fn enter() -> HookGuard {
            HOOKS.with(|h| h.set(h.get() + 1));
            HookGuard
        }
    }

    impl Drop for HookGuard {
        fn drop(&mut self) {
            HOOKS.with(|h| h.set(h.get().saturating_sub(1)));
        }
    }

    pub(super) fn note_new(at: &'static Location<'static>) {
        if DEPTH.with(Cell::get) == 0 || HOOKS.with(Cell::get) > 0 {
            return;
        }
        let pass = PASS.with(Cell::get);
        let warn = SITES.with(|s| {
            let mut s = s.borrow_mut();
            let e = s.entry((at.file(), at.line(), at.column())).or_insert((pass, false));
            let warn = e.0 != pass && !e.1;
            e.1 |= warn;
            warn
        });
        if warn {
            super::diag(
                Diag::Warn,
                &format!(
                    "Signal::new im View ({at}) legt bei jedem Neuaufbau ein neues Signal an – der Wert beginnt \
                     von vorn, der alte Platz bleibt belegt. In Komponenten use_state(|| …) nehmen, App-Zustand \
                     einmal in main() anlegen"
                ),
            );
        }
    }
}

/// velt-ui: Ein View-Build (bzw. die Zeilen einer virtuellen Liste) läuft. Im Debug-Build wird darin
/// `Signal::new` auf Lecks geprüft; im Release-Build ruft das nur `f` auf.
#[doc(hidden)]
#[inline]
pub fn build_scope<R>(f: impl FnOnce() -> R) -> R {
    #[cfg(debug_assertions)]
    let _guard = leak::BuildGuard::enter();
    f()
}

/// velt-ui: Hook-Initialisierung (`use_state(|| …)`, `use_memo`, `use_resource`) – `Signal::new`
/// ist darin richtig und wird nicht gemeldet. Im Release-Build ruft das nur `f` auf.
#[doc(hidden)]
#[inline]
pub fn hook_scope<R>(f: impl FnOnce() -> R) -> R {
    #[cfg(debug_assertions)]
    let _guard = leak::HookGuard::enter();
    f()
}

// ------------------------------------------------------------------ Signal

/// Reaktiver Wert. `Copy`, lebt auf dem UI-Thread.
pub struct Signal<T: 'static> {
    idx: u32,
    generation: NonZeroU32,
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

/// Meldet eine Änderung, sobald `update` den Wert ausgeliehen hat: neue Version für die memos, UI
/// veraltet. Läuft im `Drop` – also auch, wenn die Änderung mit einer Panik endet.
struct Changed {
    idx: u32,
    generation: NonZeroU32,
}

impl Drop for Changed {
    fn drop(&mut self) {
        // Kann beim Abwickeln einer Panik laufen: hier darf nichts mehr abbrechen.
        let _ = ARENA.try_with(|a| {
            if let Ok(mut a) = a.try_borrow_mut()
                && let Some(e) = a.entries.get_mut(self.idx as usize)
                && e.generation == self.generation
            {
                e.version = e.version.wrapping_add(1);
            }
        });
        signal_dirty();
    }
}

/// Ruft `f` für jedes lebende Signal mit Index und Wert auf (Devtools-Zustandsabbild, nur UI-Thread).
/// Gerade ausgeliehene Werte werden übersprungen.
#[doc(hidden)]
pub fn debug_each_signal(f: &mut dyn FnMut(u32, &dyn Any)) {
    let slots: Vec<(u32, Slot)> = ARENA.with(|a| {
        let a = a.borrow();
        a.entries.iter().enumerate().filter_map(|(i, e)| Some((i as u32, e.value.clone()?))).collect()
    });
    for (i, slot) in &slots {
        if let Ok(b) = slot.try_borrow() {
            f(*i, &*b);
        }
    }
}

impl<T: 'static> Signal<T> {
    /// Index im Arena-Speicher (stabil, solange das Signal lebt) – für Devtools.
    #[doc(hidden)]
    pub fn debug_index(&self) -> u32 {
        self.idx
    }

    /// Neues Signal. Im View oder in einer Komponente stattdessen `use_state(|| …)` nehmen –
    /// sonst entsteht bei jedem Neuaufbau ein neues (Debug-Builds warnen einmal je Aufrufstelle).
    #[cfg_attr(debug_assertions, track_caller)]
    pub fn new(value: T) -> Self {
        #[cfg(debug_assertions)]
        leak::note_new(Location::caller());
        let slot: Slot = Rc::new(RefCell::new(value));
        ARENA.with(|a| {
            let mut a = a.borrow_mut();
            a.live += 1;
            if let Some(idx) = a.free.pop() {
                let e = &mut a.entries[idx as usize];
                e.value = Some(slot);
                e.version = e.version.wrapping_add(1).max(1);
                Signal { idx, generation: e.generation, _marker: PhantomData }
            } else {
                let idx = u32::try_from(a.entries.len()).expect("mehr als 4 Milliarden Signals");
                a.entries.push(Entry { value: Some(slot), version: 1, generation: NonZeroU32::MIN });
                Signal { idx, generation: NonZeroU32::MIN, _marker: PhantomData }
            }
        })
    }

    /// Gibt den Speicher frei (Komponenten-Zustand, der nicht mehr gebraucht wird). Danach ist das
    /// Handle veraltet: Setzen wird ignoriert, Lesen bricht ab (`try_get` liefert `None`).
    /// Zweimal freigeben schadet nicht.
    pub fn dispose(self) {
        // `try_with`: beim Thread-Ende gibt die Arena ohnehin alles frei.
        let old = ARENA.try_with(|a| {
            let mut a = a.borrow_mut();
            let Arena { entries, free, live } = &mut *a;
            let e = entries.get_mut(self.idx as usize)?;
            if e.generation != self.generation {
                return None;
            }
            let old = e.value.take()?;
            e.version = e.version.wrapping_add(1).max(1);
            *live -= 1;
            // Generation erschöpft (4 Milliarden Wiederverwendungen): der Platz wird nie wieder vergeben.
            if let Some(next) = e.generation.checked_add(1) {
                e.generation = next;
                free.push(self.idx);
            }
            Some(old)
        });
        // Erst nach dem Ausleihen freigeben: ein `Drop` des Werts darf selbst Signals anfassen.
        drop(old.ok().flatten());
    }

    /// Anzahl belegter Signals (für Inspector/Tests).
    #[deprecated(since = "0.2.0", note = "`velt_core::signal_count()` nehmen – ohne Typparameter")]
    pub fn live_count() -> usize {
        signal_count()
    }

    /// Lebt das Signal noch (nicht freigegeben)? Beim Thread-Ende nie.
    #[inline]
    fn slot(&self) -> Option<(Slot, u64)> {
        ARENA.try_with(|a| a.borrow().live(self.idx, self.generation).map(|(s, v)| (s.clone(), v))).ok().flatten()
    }

    /// Lesen per Referenz, `None` nach `dispose` – für Timer, Hintergrund-Ergebnisse und alles,
    /// was seine Komponente überleben kann. Registriert den Lesezugriff bei aktivem `memo(...)`.
    #[inline]
    #[track_caller]
    pub fn try_with<R>(&self, f: impl FnOnce(&T) -> R) -> Option<R> {
        let (slot, ver) = self.slot()?;
        record_read(self.idx, ver);
        let Ok(b) = slot.try_borrow() else { busy_read(self.idx) };
        Some(f(b.downcast_ref::<T>().expect(TYPE_MSG)))
    }

    /// Wert klonen, `None` nach `dispose`.
    #[inline]
    #[track_caller]
    pub fn try_get(&self) -> Option<T>
    where
        T: Clone,
    {
        self.try_with(T::clone)
    }

    /// Lesen per Referenz (kein Clone nötig) – registriert Lesezugriff bei aktivem `memo(...)`.
    /// Bricht nach `dispose` mit einer Erklärung ab; wer das erwarten muss, nimmt [`Self::try_with`].
    #[inline]
    #[track_caller]
    pub fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R {
        match self.try_with(f) {
            Some(r) => r,
            None => stale_read(self.idx),
        }
    }

    /// Wert klonen. Bricht nach `dispose` ab – siehe [`Self::try_get`].
    #[inline]
    #[track_caller]
    pub fn get(&self) -> T
    where
        T: Clone,
    {
        self.with(T::clone)
    }

    /// Ersetzt den Wert. Nach `dispose` wirkungslos.
    #[inline]
    #[track_caller]
    pub fn set(&self, value: T) {
        let mut old = None;
        self.update(|v| old = Some(std::mem::replace(v, value)));
        // Erst nach dem Ausleihen freigeben: ein `Drop` des alten Werts darf das Signal lesen.
        drop(old);
    }

    /// Setzt nur, wenn sich der Wert wirklich ändert (spart Rebuilds). Nach `dispose` wirkungslos.
    #[track_caller]
    pub fn set_if_changed(&self, value: T)
    where
        T: PartialEq,
    {
        match self.try_with(|v| *v != value) {
            Some(true) => self.set(value),
            Some(false) => {}
            None => stale_write(self.idx),
        }
    }

    /// Ändert den Wert an Ort und Stelle und markiert die UI als veraltet. Nach `dispose` wirkungslos.
    #[track_caller]
    pub fn update(&self, f: impl FnOnce(&mut T)) {
        let Some((slot, _)) = self.slot() else {
            stale_write(self.idx);
            return;
        };
        let Ok(mut b) = slot.try_borrow_mut() else { busy_write(self.idx) };
        let value = b.downcast_mut::<T>().expect(TYPE_MSG);
        // Ab hier zählt der Wert als geändert – auch wenn `f` mittendrin abbricht (velt-ui fängt
        // Panics in Handlern ab und macht weiter): memos und UI müssen den Stand danach sehen.
        let _changed = Changed { idx: self.idx, generation: self.generation };
        f(value);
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
    #[track_caller]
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

    /// Das Handle bleibt klein (wird in jede Closure kopiert) – und `Option<Signal>` kostet nichts extra.
    #[test]
    fn handle_stays_small() {
        assert_eq!(std::mem::size_of::<Signal<u32>>(), 8);
        assert!(std::mem::size_of::<Signal<String>>() <= 16);
        assert_eq!(std::mem::size_of::<Option<Signal<u32>>>(), std::mem::size_of::<Signal<u32>>());
    }

    #[test]
    fn stale_set_is_a_no_op_and_try_get_is_none() {
        let s = Signal::new(5_i32);
        s.dispose();
        take_dirty();
        s.set(6);
        s.update(|v| *v += 1);
        s.set_if_changed(9);
        (s.set_to::<()>(3))(&());
        (s.inc::<()>())(&());
        assert!(!take_dirty(), "Schreiben auf ein freigegebenes Signal darf nichts neu bauen");
        assert_eq!(s.try_get(), None);
        assert_eq!(s.try_with(|v| *v), None);
        // Zweimal freigeben schadet nicht (sonst bekämen zwei neue Signals denselben Platz).
        s.dispose();
        let a = Signal::new(1);
        let b = Signal::new(2);
        assert_ne!(a.debug_index(), b.debug_index());
        assert_eq!((a.get(), b.get()), (1, 2));
    }

    #[test]
    #[should_panic(expected = "nach `dispose` gelesen")]
    fn stale_get_panics_with_explanation() {
        let s = Signal::new(String::from("weg"));
        s.dispose();
        let _ = s.get();
    }

    #[test]
    fn stale_read_message_names_the_fix() {
        let s = Signal::new(1u8);
        s.dispose();
        let err = std::panic::catch_unwind(|| s.with(|v| *v)).expect_err("Lesen muss abbrechen");
        let msg = err.downcast_ref::<String>().cloned().unwrap_or_default();
        assert!(msg.contains("try_get()") && msg.contains("use_state"), "{msg}");
    }

    #[test]
    fn tracks_more_than_32_dependencies_and_ignores_duplicates() {
        let signals: Vec<Signal<u32>> = (0..96).map(Signal::new).collect();
        assert!(!deps_changed(&[]));
        // Außerhalb eines Tracking-Fensters wird nichts gesammelt.
        let _ = signals[0].get();
        begin_track();
        for s in &signals {
            let _ = s.get();
        }
        for s in &signals {
            let _ = s.get(); // Duplikate über und unter der Index-Grenze
        }
        let deps = end_track();
        assert_eq!(deps.len(), signals.len(), "jedes Signal genau einmal");
        signals[80].set(1234);
        assert!(deps_changed(&deps));
        // Auch geschachtelte Fenster und clear_tracking halten den Tiefenzähler konsistent.
        begin_track();
        begin_track();
        let _ = signals[1].get();
        clear_tracking();
        let _ = signals[2].get();
        begin_track();
        let _ = signals[3].get();
        let deps = end_track();
        assert_eq!(deps.len(), 1, "nach clear_tracking beginnt ein frisches Fenster");
        let _ = signals[4].get();
        begin_track();
        let _ = signals[5].get();
        assert_eq!(end_track().len(), 1);
        // Nach dem letzten end_track ist der Tiefenzähler wieder 0: kein Mitschnitt mehr.
        let _ = signals[6].get();
        begin_track();
        let _ = signals[7].get();
        let deps = end_track();
        assert_eq!(deps.len(), 1);
        assert!(!deps_changed(&deps));
        signals[7].set(42);
        assert!(deps_changed(&deps));
    }

    #[test]
    fn reused_slot_is_not_reachable_through_an_old_handle() {
        let old = Signal::new(10_i32);
        old.dispose();
        let new = Signal::new(20_i32);
        assert_eq!(old.debug_index(), new.debug_index(), "Platz wird wiederverwendet");
        old.set(99);
        old.update(|v| *v = -1);
        assert_eq!(new.get(), 20, "altes Handle darf das neue Signal nicht ändern");
        assert_eq!(old.try_get(), None);
        // Auch über mehrere Runden hinweg (Generationen zählen weiter).
        new.dispose();
        let newer = Signal::new(30_i32);
        assert_eq!(new.debug_index(), newer.debug_index());
        assert_eq!((old.try_get(), new.try_get(), newer.get()), (None, None, 30));
    }

    #[test]
    fn memo_dependencies_see_dispose_and_reuse() {
        let s = Signal::new(1);
        begin_track();
        let _ = s.get();
        let deps = end_track();
        assert!(!deps_changed(&deps));
        s.dispose();
        assert!(deps_changed(&deps), "freigegebenes Signal: abhängige memos bauen neu");
        let reused = Signal::new(1);
        assert_eq!(reused.debug_index(), s.debug_index());
        assert!(deps_changed(&deps), "neues Signal auf demselben Platz ist eine andere Abhängigkeit");
    }

    /// velt-ui fängt Panics in Handlern ab und macht weiter: Was `update` schon geändert hatte,
    /// muss trotzdem als Änderung zählen – sonst zeigen `memo`s und die UI den alten Stand.
    #[test]
    fn update_that_panics_midway_still_counts_as_a_change() {
        let s = Signal::new(1);
        begin_track();
        let _ = s.get();
        let deps = end_track();
        take_dirty();
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            s.update(|v| {
                *v = 2;
                panic!("Abbruch mitten im Ändern");
            })
        }));
        assert!(r.is_err());
        assert_eq!(s.get(), 2, "die Änderung vor dem Abbruch ist geschehen");
        assert!(deps_changed(&deps), "abhängige memos müssen neu rechnen");
        assert!(take_dirty(), "die UI muss neu bauen");
    }

    /// Ein Wert, dessen `Drop` das eigene Signal liest (z. B. um sich abzumelden).
    struct ReadsOwnSignal {
        id: u32,
        own: Rc<Cell<Option<Signal<ReadsOwnSignal>>>>,
        seen: Rc<Cell<Option<u32>>>,
    }

    impl Drop for ReadsOwnSignal {
        fn drop(&mut self) {
            if let Some(s) = self.own.get() {
                self.seen.set(s.try_with(|v| v.id));
            }
        }
    }

    #[test]
    fn set_drops_the_old_value_after_releasing_the_signal() {
        let own = Rc::new(Cell::new(None));
        let seen = Rc::new(Cell::new(None));
        let s = Signal::new(ReadsOwnSignal { id: 1, own: own.clone(), seen: seen.clone() });
        own.set(Some(s));
        let set = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            s.set(ReadsOwnSignal { id: 2, own: own.clone(), seen: seen.clone() })
        }));
        let seen_on_set = seen.take();
        // Aufräumen auch im Fehlerfall: kein Wert bleibt bis zum Thread-Ende in der Arena.
        s.dispose();
        assert!(set.is_ok(), "`Drop` des alten Werts darf das Signal lesen");
        assert_eq!(seen_on_set, Some(2), "der alte Wert sieht beim Freigeben schon den neuen");
        assert_eq!(seen.get(), None, "nach dispose liest `try_with` nichts mehr");
    }

    /// Besitzt ein anderes Signal und räumt es im `Drop` ab.
    struct OwnsSignal(Signal<String>);

    impl Drop for OwnsSignal {
        fn drop(&mut self) {
            let _ = self.0.try_get();
            self.0.set(String::from("weg"));
            self.0.dispose();
            let _ = signal_count();
        }
    }

    /// Endet ein Thread, gibt die Arena beim Abbau der Thread-Locals alle Werte frei. Greift ein
    /// `Drop` dabei auf Signals zu, darf das nicht abbrechen (eine Panik dort beendet den Prozess).
    #[test]
    fn thread_end_with_signals_touched_in_drop() {
        crate::run_isolated("signal::tests::thread_end_with_signals_touched_in_drop", || {
            std::thread::spawn(|| {
                let other = Signal::new(String::from("x"));
                let _owner = Signal::new(OwnsSignal(other));
                // Kein dispose: aufgeräumt wird beim Thread-Ende.
            })
            .join()
            .expect("Thread");
        });
    }

    #[test]
    fn signal_count_is_a_free_function() {
        let before = signal_count();
        let a = Signal::new(());
        let b = Signal::new("x");
        assert_eq!(signal_count(), before + 2);
        a.dispose();
        a.dispose();
        assert_eq!(signal_count(), before + 1);
        b.dispose();
        assert_eq!(signal_count(), before);
        #[allow(deprecated)]
        let old_api = Signal::<u8>::live_count();
        assert_eq!(old_api, before);
    }

    thread_local! {
        static SEEN: RefCell<Vec<(Diag, String)>> = const { RefCell::new(Vec::new()) };
    }

    fn capture(level: Diag, msg: &str) {
        SEEN.with(|s| s.borrow_mut().push((level, msg.to_string())));
    }

    fn take_seen() -> Vec<(Diag, String)> {
        SEEN.with(|s| std::mem::take(&mut *s.borrow_mut()))
    }

    #[test]
    fn stale_write_notes_once_in_debug_builds() {
        set_diagnostics(Some(capture));
        let s = Signal::new(0);
        s.dispose();
        s.set(1);
        s.set(2);
        let seen = take_seen();
        set_diagnostics(None);
        if cfg!(debug_assertions) {
            assert_eq!(seen.len(), 1, "{seen:?}");
            assert_eq!(seen[0].0, Diag::Debug);
            assert!(seen[0].1.contains("nach `dispose` geändert") && seen[0].1.contains("signal.rs"), "{seen:?}");
        } else {
            assert!(seen.is_empty());
        }
    }

    #[cfg(debug_assertions)]
    fn view_with_leak() -> Signal<i32> {
        Signal::new(0)
    }

    #[cfg(debug_assertions)]
    #[test]
    fn signal_new_in_builds_warns_once_per_call_site() {
        set_diagnostics(Some(capture));
        // Außerhalb eines Builds: normal (main(), Handler, Timer).
        let _app = Signal::new(1);
        // Hook-Initialisierung im Build: richtig, keine Warnung – auch über viele Builds.
        for _ in 0..3 {
            build_scope(|| hook_scope(|| Signal::new(2)));
        }
        // Einmal faul angelegter Zustand im ersten Build (thread_local, Toast-Warteschlange): kein Leck.
        thread_local! {
            static LAZY: Signal<u8> = Signal::new(7);
        }
        for _ in 0..3 {
            build_scope(|| LAZY.with(|s| s.get()));
        }
        assert!(take_seen().is_empty(), "keine Warnung außerhalb von Builds, in Hooks oder für einmal Angelegtes");
        // Dieselbe Stelle in zwei Builds: genau eine Warnung, auch nach vielen weiteren Builds.
        for _ in 0..5 {
            build_scope(|| {
                view_with_leak();
                view_with_leak();
            });
        }
        let seen = take_seen();
        set_diagnostics(None);
        assert_eq!(seen.len(), 1, "{seen:?}");
        assert_eq!(seen[0].0, Diag::Warn);
        assert!(seen[0].1.contains("signal.rs") && seen[0].1.contains("use_state"), "{seen:?}");
    }
}
