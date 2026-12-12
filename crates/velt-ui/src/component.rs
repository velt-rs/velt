//! Komponenten mit eigenem Zustand – wie React-Hooks, aber als `Copy`-Signal.
//!
//! ```ignore
//! /// Eine wiederverwendbare Komponente ist einfach eine Funktion.
//! fn counter(label: &str) -> Element {
//!     let n = use_state(|| 0);                // überlebt Rebuilds
//!     button(&format!("{label}: {}", n.get())).on_click(move |_| n.update(|v| *v += 1))
//! }
//! ```
//!
//! Identität eines Zustands = Aufrufstelle im Quelltext + Reihenfolge der Aufrufe +
//! umgebende Schlüssel (`with_key`). Wie bei React gilt: Hooks nicht in wechselnden
//! Bedingungen aufrufen; in Schleifen über veränderliche Listen `with_key(id, || …)`
//! benutzen. Zustand, den ein gelungener Build (samt Layout seiner virtuellen Listen) nicht mehr
//! abfragt, wird gleich danach freigegeben. Ein abgebrochener Build räumt seine neuen Slots auf
//! und lässt die Slots des weiter sichtbaren Baums stehen.
//!
//! Hooks: `use_state` (Signal), `use_memo` (abgeleiteter Wert), `use_resource` (Laden im
//! Hintergrund, `resource.rs`), `use_timer`, `use_id`, `use_spring` (federnder Wert im Build);
//! dazu `memo` für ganze Teilbäume.

use std::any::Any;
use std::cell::RefCell;
use std::hash::Hash;
use std::marker::PhantomData;
use std::panic::Location;
use std::rc::Rc;
use std::time::{Duration, Instant};
use velt_core::{Animated, FxHashMap, Rect, Signal, Size, Spring, combine, hash_of};

use crate::element::{Element, Kind};
use crate::style::TextProps;
use crate::theme::{Theme, theme};

struct Slot {
    value: Box<dyn Any>,
    dispose: fn(&dyn Any),
    epoch: u64,
}

#[derive(Default)]
struct Hooks {
    slots: FxHashMap<u64, Slot>,
    /// Während der View: neue bzw. ersetzte Slots, mit ihrer vorherigen Belegung zum Zurückrollen.
    changes: Option<Vec<(u64, Option<Slot>)>>,
    /// Pro Schlüssel-Ebene: (Ebene, Zähler je Aufrufstelle).
    scopes: Vec<(u64, FxHashMap<u64, u32>)>,
    /// Offene `memo(...)`-Aufnahmen zum Bewahren innerer `use_state`-Slots beim Cache-Hit.
    touch_stack: Vec<Vec<u64>>,
    epoch: u64,
    /// Runde des letzten gelungenen Builds: was seitdem nicht mehr abgefragt wurde, räumt [`sweep`].
    committed: u64,
    /// Wurzel aller Schlüssel: 0 im Hauptfenster, je weiterem Fenster eine eigene – gleiche
    /// Komponenten in zwei Fenstern teilen sich so weder Zustand noch `use_id`.
    seed: u64,
}

thread_local! {
    static HOOKS: RefCell<Hooks> = RefCell::new(Hooks::default());
}

/// Hook-Zustand eines weiteren Fensters, solange es nicht baut. Das Hauptfenster benutzt den
/// Zustand des Threads direkt; ein weiteres Fenster tauscht seinen für die Dauer seines Builds
/// hinein ([`Parked::enter`]). Wird das Fenster geschlossen, gibt `Drop` alle Signals frei.
pub(crate) struct Parked(RefCell<Hooks>);

impl Parked {
    pub(crate) fn new(seed: u64) -> Parked {
        Parked(RefCell::new(Hooks { seed, ..Hooks::default() }))
    }

    /// Für die Dauer des zurückgegebenen Wächters gilt dieser Zustand (Build, Devtools).
    pub(crate) fn enter(&self) -> ParkedScope<'_> {
        swap_with(&mut self.0.borrow_mut());
        ParkedScope(self)
    }
}

/// Tauscht den Zustand beim Verlassen zurück.
pub(crate) struct ParkedScope<'a>(&'a Parked);

impl Drop for ParkedScope<'_> {
    fn drop(&mut self) {
        swap_with(&mut self.0.0.borrow_mut());
    }
}

fn swap_with(other: &mut Hooks) {
    HOOKS.with(|h| std::mem::swap(&mut *h.borrow_mut(), other));
}

impl Drop for Parked {
    fn drop(&mut self) {
        // Beim Abbau des Threads gibt es die Signal-Arena evtl. schon nicht mehr.
        if !velt_core::signal::arena_alive() {
            return;
        }
        let slots = std::mem::take(&mut self.0.get_mut().slots);
        for (_, s) in slots {
            (s.dispose)(s.value.as_ref());
        }
    }
}

fn dispose_signal<T: 'static>(v: &dyn Any) {
    if let Some(s) = v.downcast_ref::<Signal<T>>() {
        s.dispose();
    }
}

#[inline]
fn site_hash(loc: &Location<'static>) -> u64 {
    combine(combine(loc.file().as_ptr() as u64 ^ loc.file().len() as u64, loc.line() as u64), loc.column() as u64)
}

/// Schlüssel für den nächsten Hook an dieser Aufrufstelle.
fn next_key(site: u64) -> (u64, u64) {
    HOOKS.with(|h| {
        let mut h = h.borrow_mut();
        if h.scopes.is_empty() {
            let seed = h.seed;
            h.scopes.push((seed, FxHashMap::default()));
        }
        let epoch = h.epoch;
        let (scope, counters) = h.scopes.last_mut().expect("Scope");
        let base = combine(*scope, site);
        let n = counters.entry(base).or_insert(0);
        let key = combine(base, *n as u64);
        *n += 1;
        (key, epoch)
    })
}

/// Gemeinsamer Unterbau der Hooks: den Slot unter `key` holen oder mit `init` anlegen (`init`
/// läuft im Hook-Bereich: `Signal::new` darin ist richtig). `V` ist billig klonbar (Signal, Rc).
/// Liefert den Wert und ob er gerade angelegt wurde.
pub(crate) fn hook_slot<V: Clone + 'static>(
    key: u64,
    epoch: u64,
    init: impl FnOnce() -> V,
    dispose: fn(&dyn Any),
) -> (V, bool) {
    let existing = HOOKS.with(|h| {
        let mut h = h.borrow_mut();
        h.slots.get_mut(&key).and_then(|slot| {
            slot.epoch = epoch;
            slot.value.downcast_ref::<V>().cloned()
        })
    });
    if let Some(v) = existing {
        return (v, false);
    }
    let v = velt_core::signal::hook_scope(init);
    insert_slot(key, Slot { value: Box::new(v.clone()), dispose, epoch });
    (v, true)
}

fn dispose_slot(slot: Slot) {
    (slot.dispose)(slot.value.as_ref());
}

fn insert_slot(key: u64, slot: Slot) {
    let replaced = HOOKS.with(|h| {
        let mut h = h.borrow_mut();
        let replaced = h.slots.insert(key, slot);
        if let Some(changes) = &mut h.changes {
            changes.push((key, replaced));
            None
        } else {
            replaced
        }
    });
    if let Some(slot) = replaced {
        dispose_slot(slot);
    }
}

/// Schlüssel für einen Hook an der Aufrufstelle `loc` (inkl. `memo`-Buchführung).
pub(crate) fn hook_key(loc: &'static Location<'static>) -> (u64, u64) {
    let (key, epoch) = next_key(site_hash(loc));
    record_hook_key(key);
    (key, epoch)
}

fn record_hook_key(key: u64) {
    HOOKS.with(|h| {
        let mut h = h.borrow_mut();
        for frame in &mut h.touch_stack {
            if !frame.contains(&key) {
                frame.push(key);
            }
        }
    });
}

fn touch_keys(keys: &[u64]) {
    if keys.is_empty() {
        return;
    }
    HOOKS.with(|h| {
        let mut h = h.borrow_mut();
        let epoch = h.epoch;
        for &k in keys {
            if let Some(slot) = h.slots.get_mut(&k) {
                slot.epoch = epoch;
            }
            for frame in &mut h.touch_stack {
                if !frame.contains(&k) {
                    frame.push(k);
                }
            }
        }
    });
}

/// Zustand einer Komponente. Liefert bei jedem Rebuild dasselbe Signal.
#[track_caller]
pub fn use_state<T: 'static>(init: impl FnOnce() -> T) -> Signal<T> {
    let (key, epoch) = hook_key(Location::caller());
    let (s, created) = hook_slot(key, epoch, || Signal::new(init()), dispose_signal::<T>);
    if created && crate::devtools::enabled() {
        crate::devtools::state::note_hook::<T>(key, Location::caller(), state_count());
    }
    s
}

/// Gemerkter abgeleiteter Wert (wie `memo`, aber für Werte statt Teilbäume).
struct Derived<T> {
    deps: u64,
    reads: Vec<(u32, u64)>,
    value: T,
}

fn drop_slot(_: &dyn Any) {}

/// Abgeleiteter Wert, der nur neu berechnet wird, wenn sich `deps` (Hash) oder ein in `compute`
/// gelesenes Signal ändert – sonst kommt der gemerkte Wert (geklont) zurück. Für teure Ableitungen
/// im View (filtern, sortieren, aggregieren); bei großen Werten `Rc<…>` zurückgeben.
///
/// Wie bei `memo` gilt: Werte von außerhalb, die kein Signal sind, gehören in `deps`; in
/// `compute` keine Hooks aufrufen. Identität wie `use_state` (Aufrufstelle + Reihenfolge + `with_key`).
#[track_caller]
pub fn use_memo<D: Hash, T: Clone + 'static>(deps: D, compute: impl FnOnce() -> T) -> T {
    let (key, epoch) = hook_key(Location::caller());
    let deps = hash_of(&deps);
    let (cell, _) = hook_slot(key, epoch, || Rc::new(RefCell::new(None::<Derived<T>>)), drop_slot);
    if let Some(d) = cell.borrow().as_ref()
        && d.deps == deps
        && !velt_core::deps_changed(&d.reads)
    {
        // Umgebende `memo`s hängen an denselben Signals wie dieser Wert.
        velt_core::record_deps(&d.reads);
        return d.value.clone();
    }
    velt_core::begin_track();
    let value = velt_core::signal::hook_scope(compute);
    let reads = velt_core::end_track();
    *cell.borrow_mut() = Some(Derived { deps, reads, value: value.clone() });
    value
}

/// Zustand von [`use_spring`]: die Feder und der Zeitpunkt ihres letzten Schritts (nur in
/// Bewegung), dazu ein Signal, das jeder Schritt weiterzählt – so baut auch ein umgebendes
/// `memo` im nächsten Frame neu.
#[derive(Clone)]
struct SpringHook {
    anim: Rc<RefCell<(Animated<f32>, Option<Instant>)>>,
    tick: Signal<u32>,
}

fn dispose_spring(v: &dyn Any) {
    if let Some(h) = v.downcast_ref::<SpringHook>() {
        h.tick.dispose();
    }
}

/// Federnder Wert im Build: liefert den aktuellen Stand einer Feder, die `target` folgt. Solange
/// sie läuft, baut die View (bzw. das umgebende `memo`) jeden Frame neu – für Werte, die das
/// Layout ändern (Höhe beim Aufklappen, siehe [`crate::widgets::collapse`]) oder als Text
/// erscheinen (Zähler). Reine Zeichen-Animationen (Farbe, Deckkraft, Versatz) gehen billiger mit
/// `.transition(..)`. Beim ersten Aufruf steht die Feder schon am Ziel; bei `reduce_motion` springt
/// sie. Identität wie `use_state` (Aufrufstelle + Reihenfolge + `with_key`).
///
/// ```ignore
/// // Zähler, der zum neuen Wert hochläuft:
/// let shown = use_spring(added as f32, Spring::new(0.5, 1.0));
/// text(format!("+{}", shown.round() as i64)).tabular()
/// ```
#[track_caller]
pub fn use_spring(target: f32, spring: Spring) -> f32 {
    let (key, epoch) = hook_key(Location::caller());
    let init =
        || SpringHook { anim: Rc::new(RefCell::new((Animated::new(target, spring), None))), tick: Signal::new(0) };
    let (h, _) = hook_slot(key, epoch, init, dispose_spring);
    // Lesen: ein umgebendes `memo` hängt damit an jedem Schritt der Feder.
    h.tick.with(|_| ());
    let mut st = h.anim.borrow_mut();
    let (anim, last) = &mut *st;
    anim.spring = spring;
    if crate::ui::window_metrics().reduce_motion {
        anim.snap_to(target);
        *last = None;
        return target;
    }
    anim.set_target(target);
    let now = velt_core::clock::now();
    // Erster Schritt nach dem Anstoß: Zeit 0 (der Frame zeigt noch den alten Wert).
    let dt = last.map_or(0.0, |t| now.saturating_duration_since(t).as_secs_f32().min(1.0 / 24.0));
    let moving = anim.step(dt) || (dt == 0.0 && anim.is_animating());
    let value = anim.value();
    *last = moving.then_some(now);
    drop(st);
    if moving {
        // Nächsten Frame neu bauen (der Wert ist dann einen Schritt weiter).
        h.tick.update(|n| *n = n.wrapping_add(1));
    }
    value
}

/// Gecachter Teilbaum innerhalb eines `memo(...)`-Blocks.
pub(crate) struct MemoCell {
    pub child: Element,
    pub deps: Vec<(u32, u64)>,
    pub hook_keys: Vec<u64>,
    pub theme: Theme,
    pub hot_gen: u64,
    pub resolved: bool,
    pub last_inherit: TextProps,
    pub last_avail: Option<Size>,
    pub last_measured: Size,
    pub last_rect: Option<Rect>,
    pub last_count: usize,
    pub has_portal: bool,
    pub has_virtual: bool,
    #[allow(dead_code)]
    pub builds: u64,
}

fn scan_subtree_flags(el: &Element) -> (bool, bool) {
    let mut portal = el.is_portal();
    let mut virt = matches!(el.kind, Kind::VirtualList { .. });
    if let Kind::Memo(cell) = &el.kind {
        let c = cell.borrow();
        portal |= c.has_portal;
        virt |= c.has_virtual;
    }
    for c in &el.children {
        let (p, v) = scan_subtree_flags(c);
        portal |= p;
        virt |= v;
    }
    (portal, virt)
}

fn dispose_memo(v: &dyn Any) {
    let _ = v.downcast_ref::<Rc<RefCell<MemoCell>>>();
}

/// Speichert einen UI-Teilbaum und baut + layoutet ihn nur neu, wenn sich mindestens ein
/// darin gelesenes `Signal<T>`, das Theme oder ein Live-Hot-Patch geändert hat.
///
/// Ideal für schwere Listen, Grids oder Sidebars neben einem Suchfeld / Live-Ticker.
#[track_caller]
pub fn memo<K: Hash>(key: K, build: impl FnOnce() -> Element) -> Element {
    let site = site_hash(Location::caller());
    // Schlüssel = umgebender `with_key`-Bereich + Aufrufstelle + eigener Schlüssel + laufende Nummer:
    // gleiche `memo("body", …)` in verschiedenen Listeneinträgen teilen sich nie einen Cache.
    let (mem_key, _) = next_key(combine(site, hash_of(&key) ^ 0x4D45_4D4F));
    record_hook_key(mem_key);
    let cur_theme = theme();
    let cur_hot = velt_core::hot::generation();

    let cached: Option<Rc<RefCell<MemoCell>>> = HOOKS.with(|h| {
        let mut h = h.borrow_mut();
        let epoch = h.epoch;
        h.slots.get_mut(&mem_key).and_then(|slot| {
            slot.epoch = epoch;
            slot.value.downcast_ref::<Rc<RefCell<MemoCell>>>().cloned()
        })
    });

    let builds = if let Some(rc) = cached {
        let (hit, builds) = {
            let c = rc.borrow();
            (c.theme == cur_theme && c.hot_gen == cur_hot && !velt_core::deps_changed(&c.deps), c.builds)
        };
        if hit {
            let hook_keys = rc.borrow().hook_keys.clone();
            touch_keys(&hook_keys);
            // Ein umgebendes `memo` muss neu bauen, sobald dieses es müsste.
            velt_core::record_deps(&rc.borrow().deps);
            return Element::new(Kind::Memo(rc));
        }

        builds + 1
    } else {
        1
    };

    // Bei einem neuen Teilbaum bleibt die alte Zelle unverändert. Sonst würde ein späterer
    // Panic in derselben View den noch sichtbaren Baum über die geteilte Zelle verändern.
    HOOKS.with(|h| h.borrow_mut().touch_stack.push(Vec::new()));
    velt_core::begin_track();
    let child = with_key(&key, build);
    let deps = velt_core::end_track();
    let hook_keys = HOOKS.with(|h| h.borrow_mut().touch_stack.pop().unwrap_or_default());
    let (has_portal, has_virtual) = scan_subtree_flags(&child);

    let rc = Rc::new(RefCell::new(MemoCell {
        child,
        deps,
        hook_keys,
        theme: cur_theme,
        hot_gen: cur_hot,
        resolved: false,
        last_inherit: TextProps::default(),
        last_avail: None,
        last_measured: Size::ZERO,
        last_rect: None,
        last_count: 0,
        has_portal,
        has_virtual,
        builds,
    }));
    let epoch = HOOKS.with(|h| h.borrow().epoch);
    insert_slot(mem_key, Slot { value: Box::new(rc.clone()), dispose: dispose_memo, epoch });
    Element::new(Kind::Memo(rc))
}

/// Stabile ID dieser Aufrufstelle (z. B. um Label und Eingabefeld zu verknüpfen).
#[track_caller]
pub fn use_id() -> u64 {
    next_key(site_hash(Location::caller())).0
}

/// Wie [`use_id`] für eine mitgebrachte Aufrufstelle – für Builder, die erst beim Umwandeln in
/// ein `Element` bauen (`Sheet::new` merkt sich die Stelle, `From<Sheet>` fragt hier).
#[doc(hidden)]
pub fn use_id_at(at: &'static Location<'static>) -> u64 {
    next_key(site_hash(at)).0
}

/// Baut `f` in einem eigenen Schlüssel-Bereich: Zustand darin hängt am Schlüssel,
/// nicht an der Position (für Listen, die sich umsortieren).
pub fn with_key<K: Hash, R>(key: K, f: impl FnOnce() -> R) -> R {
    let k = hash_of(&key);
    HOOKS.with(|h| {
        let mut h = h.borrow_mut();
        let parent = h.scopes.last().map_or(h.seed, |s| s.0);
        h.scopes.push((combine(parent, k), FxHashMap::default()));
    });
    let r = f();
    HOOKS.with(|h| {
        h.borrow_mut().scopes.pop();
    });
    r
}

/// Vor jedem Build: Zähler zurücksetzen, neue Runde beginnen. Freigegeben wird hier nichts – erst
/// [`sweep`], wenn der Build gelungen ist.
pub(crate) fn begin_build() {
    velt_core::signal::clear_tracking();
    HOOKS.with(|h| {
        let mut h = h.borrow_mut();
        h.epoch += 1;
        debug_assert!(h.changes.is_none());
        h.changes = Some(Vec::new());
        h.scopes.clear();
        h.touch_stack.clear();
        let seed = h.seed;
        h.scopes.push((seed, FxHashMap::default()));
    });
}

/// Die View fertigstellen. Bei einem Abbruch die vorherigen Slots wieder einsetzen und neue
/// freigeben. Änderungen an den Werten bereits existierender Signals bleiben bestehen.
pub(crate) fn finish_view(committed: bool) {
    let changes = HOOKS.with(|h| {
        let mut h = h.borrow_mut();
        let mut changes = h.changes.take().unwrap_or_default();
        if committed {
            h.committed = h.epoch;
        } else {
            h.scopes.truncate(1);
            h.touch_stack.clear();
            for (key, previous) in changes.iter_mut().rev() {
                *previous =
                    if let Some(slot) = previous.take() { h.slots.insert(*key, slot) } else { h.slots.remove(key) };
            }
        }
        changes
    });
    if !committed {
        velt_core::signal::clear_tracking();
    }
    for (_, slot) in changes {
        if let Some(slot) = slot {
            dispose_slot(slot);
        }
    }
}

/// Nach einem gelungenen Build samt Layout und Portalen den Zustand räumen, den er nicht mehr
/// abgefragt hat (Zeilen einer `virtual_list` holen ihre Hooks erst im Layout, auch in
/// Portal-Inhalten). Gemessen wird am letzten gelungenen Build: Was ein späterer, abgebrochener
/// Build nicht mehr erreicht hat, gehört noch zum stehenden Baum und bleibt.
pub(crate) fn sweep() {
    let dead: Vec<Slot> = HOOKS.with(|h| {
        let mut h = h.borrow_mut();
        let committed = h.committed;
        h.slots.extract_if(|_, slot| slot.epoch < committed).map(|(_, slot)| slot).collect()
    });
    // Erst nach dem Ausleihen freigeben: ein `Drop` darf selbst Hooks oder Signals anfassen.
    for s in dead {
        dispose_slot(s);
    }
}

/// Timer, der einer Komponente gehört ([`use_timer`]). Höchstens ein Lauf ist gestellt: ein neues
/// [`Timer::start`] ersetzt den laufenden (Entprellen), [`Timer::cancel`] nimmt ihn zurück.
/// Verschwindet die Komponente, verfällt er – anders als bei [`crate::set_timeout`] läuft dann
/// nichts mehr, was ihren schon freigegebenen Zustand anfassen will. `Copy` und an den UI-Thread
/// gebunden, wie ein Signal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Timer {
    owner: u64,
    _ui_thread: PhantomData<Rc<()>>,
}

impl Timer {
    /// `f` nach `after` auf dem UI-Thread ausführen (im Kontext des aktuellen Fensters, wie
    /// [`crate::set_timeout`]). Ein noch nicht gelaufener Lauf dieses Timers verfällt dabei. Nach
    /// dem Verschwinden der Komponente wirkungslos.
    pub fn start(&self, after: Duration, f: impl FnOnce() + 'static) {
        crate::ui::start_owned_timer(self.owner, after, Box::new(f));
    }

    /// Gestellten Lauf zurücknehmen (ohne Lauf: nichts).
    pub fn cancel(&self) {
        crate::ui::cancel_owned_timer(self.owner);
    }

    /// Ist ein Lauf gestellt, der noch nicht gelaufen ist?
    pub fn is_pending(&self) -> bool {
        crate::ui::owned_timer_pending(self.owner)
    }
}

fn dispose_timer(v: &dyn Any) {
    if let Some(t) = v.downcast_ref::<Timer>() {
        crate::ui::retire_timer_owner(t.owner);
    }
}

/// Timer dieser Komponente: verfällt mit ihr, lässt sich abbrechen und neu stellen.
///
/// ```ignore
/// let saved = use_state(|| false);
/// let hide = use_timer();
/// button("Speichern").on_click(move |_| {
///     saved.set(true);
///     hide.start(Duration::from_secs(2), move || saved.set(false));
/// })
/// ```
#[track_caller]
pub fn use_timer() -> Timer {
    let (key, epoch) = hook_key(Location::caller());
    let new = || Timer { owner: crate::ui::new_timer_owner(), _ui_thread: PhantomData };
    hook_slot(key, epoch, new, dispose_timer).0
}

/// Anzahl gehaltener Komponenten-Zustände (Inspector).
pub fn state_count() -> usize {
    HOOKS.with(|h| h.borrow().slots.len())
}

/// Devtools: alle gehaltenen Hook-Werte (Schlüssel, Wert) – nur lesen.
pub(crate) fn for_each_hook(f: &mut dyn FnMut(u64, &dyn Any)) {
    HOOKS.with(|h| {
        for (k, slot) in &h.borrow().slots {
            f(*k, slot.value.as_ref());
        }
    });
}

/// Devtools: Schlüssel aller lebenden Hooks.
pub(crate) fn live_hook_keys() -> std::collections::HashSet<u64> {
    HOOKS.with(|h| h.borrow().slots.keys().copied().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nächster Build; ein noch offener vorheriger gilt als gelungen.
    fn begin_build() {
        if HOOKS.with(|h| h.borrow().changes.is_some()) {
            finish_view(true);
        }
        super::begin_build();
    }

    fn widget() -> Signal<i32> {
        use_state(|| 7)
    }

    #[test]
    fn state_survives_rebuilds_and_is_collected() {
        begin_build();
        let a = widget();
        let b = widget();
        a.set(1);
        b.set(2);
        begin_build();
        let a2 = widget();
        let b2 = widget();
        assert_eq!((a2.get(), b2.get()), (1, 2));
        // Abgebrochene Builds geben nichts frei – auch mehrere nicht, auch kein `sweep` danach:
        // Der stehende Baum ist der vom letzten gelungenen Build.
        begin_build();
        finish_view(false);
        begin_build();
        finish_view(false);
        sweep();
        assert_eq!(a.try_get(), Some(1));
        // Ein gelungener Build ohne die Komponenten → gleich danach eingesammelt.
        begin_build();
        finish_view(true);
        sweep();
        assert_eq!(a.try_get(), None);
        begin_build();
        let fresh = widget();
        assert_eq!(fresh.get(), 7);
        // Schlüssel trennen Zustand unabhängig von der Reihenfolge.
        begin_build();
        let x = with_key("x", widget);
        x.set(42);
        begin_build();
        let _y = with_key("y", widget);
        let x2 = with_key("x", widget);
        assert_eq!(x2.get(), 42);
    }

    fn label_of(el: &Element) -> String {
        match &el.kind {
            Kind::Memo(cell) => label_of(&cell.borrow().child),
            Kind::Text(t) => t.text.clone(),
            _ => el.children.first().map(label_of).unwrap_or_default(),
        }
    }

    fn detail(n: usize) -> Element {
        memo("body", move || crate::element::text(format!("Karte {n}")))
    }

    #[test]
    fn windows_keep_separate_hook_state() {
        begin_build();
        let main = widget();
        main.set(1);
        let other = Parked::new(99);
        let in_other = {
            let _scope = other.enter();
            begin_build();
            let s = widget();
            assert_eq!(s.get(), 7, "gleiche Aufrufstelle, anderes Fenster: eigener Zustand");
            s.set(2);
            assert_ne!(use_id(), 0);
            s
        };
        // Das Hauptfenster sieht seinen Zustand unverändert …
        begin_build();
        assert_eq!(widget().get(), 1);
        // … das andere Fenster seinen eigenen, auch nach weiteren Builds des Hauptfensters.
        begin_build();
        {
            let _scope = other.enter();
            begin_build();
            assert_eq!(widget().get(), 2);
        }
        // Fenster zu: seine Signals werden freigegeben.
        drop(other);
        assert!(in_other.try_get().is_none());
    }

    #[test]
    fn memo_with_same_name_is_scoped_by_with_key() {
        begin_build();
        let cards: Vec<Element> = (1..=3).map(|n| with_key(n, || detail(n))).collect();
        let labels: Vec<String> = cards.iter().map(label_of).collect();
        assert_eq!(labels, ["Karte 1", "Karte 2", "Karte 3"]);
        // Auch ohne `with_key` (gleiche Aufrufstelle, gleiche Schlüssel) keine Kollision.
        begin_build();
        let plain: Vec<String> = (1..=3).map(|n| label_of(&detail(n))).collect();
        assert_eq!(plain, ["Karte 1", "Karte 2", "Karte 3"]);
        // Zweiter Build: Cache-Treffer liefern weiterhin den jeweils eigenen Inhalt.
        begin_build();
        let again: Vec<String> = (1..=3).map(|n| with_key(n, || label_of(&detail(n)))).collect();
        assert_eq!(again, ["Karte 1", "Karte 2", "Karte 3"]);
    }
}
