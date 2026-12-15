//! `use_resource`: Daten im Hintergrund laden, ohne die UI zu blockieren.
//!
//! ```ignore
//! let user = use_resource(user_id, move || load_user(user_id)); // blockierende Closure
//! match user.get() {
//!     ResourceState::Loading(None) => spinner(16.0),
//!     ResourceState::Loading(Some(prev)) | ResourceState::Ready(prev) => text(prev.name),
//!     ResourceState::Error(e) => alert_destructive("Laden fehlgeschlagen", &e),
//! }
//! ```
//!
//! Die Arbeit läuft in einem kleinen Worker-Pool je Ressource (höchstens zwei laufende Aufträge,
//! ein weiterer wartender wird ersetzt; keine Async-Laufzeit nötig). Das Ergebnis kommt über
//! `velt_core::wake` zurück: es weckt den UI-Thread (Fenster und headless) und steht vor dem
//! nächsten Build im Signal der Resource. Neuer Schlüssel oder `refetch()` starten einen neuen
//! Lauf; Ergebnisse überholter Läufe werden verworfen (Generation). Die Arbeit eines überholten
//! Laufs kann mit [`resource_cancelled`] früh aufhören: der gewünschte Lauf steht zusätzlich in
//! einem Atomic, das der Hintergrund-Thread mit seiner eigenen Nummer vergleicht.

use std::cell::{Cell, RefCell};
use std::hash::Hash;
use std::panic::{AssertUnwindSafe, Location};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use velt_core::{Signal, hash_of};

use crate::component::{hook_key, hook_slot};

/// Zustand einer [`Resource`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ResourceState<T, E> {
    /// Ein Lauf ist unterwegs. `Some` = der vorige Wert (neu laden nach Schlüsselwechsel oder
    /// [`Resource::refetch`]), `None` beim ersten Laden.
    Loading(Option<T>),
    /// Der letzte Lauf war erfolgreich.
    Ready(T),
    /// Der letzte Lauf ist fehlgeschlagen ([`Resource::value`] hat noch den letzten guten Wert).
    Error(E),
}

impl<T, E> ResourceState<T, E> {
    /// Läuft gerade ein Lauf?
    pub fn is_loading(&self) -> bool {
        matches!(self, ResourceState::Loading(_))
    }
}

/// Daten, die im Hintergrund geladen werden – das Ergebnis von [`use_resource`]. `Copy` wie ein
/// Signal: in Handler moven (`.on_click(move |_| users.refetch())`).
pub struct Resource<T: 'static, E: 'static> {
    state: Signal<Inner<T, E>>,
}

impl<T: 'static, E: 'static> Clone for Resource<T, E> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T: 'static, E: 'static> Copy for Resource<T, E> {}

struct Inner<T, E> {
    /// Letzter erfolgreich geladener Wert (bleibt beim Neuladen und nach Fehlern stehen).
    value: Option<T>,
    /// Fehler des letzten Laufs (fällt beim nächsten Erfolg weg).
    error: Option<E>,
    /// Gewünschter Lauf: steigt bei Schlüsselwechsel und `refetch`. Nur sein Ergebnis zählt.
    wanted: u64,
    /// Lauf, dessen Ergebnis zuletzt übernommen wurde.
    done: u64,
    /// `wanted` für die Hintergrund-Threads ([`resource_cancelled`]).
    shared: Wanted,
}

/// Der gewünschte Lauf, lesbar aus jedem Thread; [`GONE`], sobald die Komponente verschwunden ist
/// (oder der UI-Thread endet) – dann ist jeder Lauf überholt.
struct Wanted(Arc<AtomicU64>);

/// Kein Lauf ist mehr gewünscht (Läufe zählen ab 1).
const GONE: u64 = 0;

impl Drop for Wanted {
    fn drop(&mut self) {
        self.0.store(GONE, Ordering::Release);
    }
}

impl<T, E> Inner<T, E> {
    /// Nächster Lauf gewünscht (Schlüsselwechsel, `refetch`): der laufende ist ab sofort überholt.
    fn want_next(&mut self) {
        self.wanted += 1;
        self.shared.0.store(self.wanted, Ordering::Release);
    }

    fn view(&self) -> ResourceState<&T, &E> {
        if self.done != self.wanted {
            return ResourceState::Loading(self.value.as_ref());
        }
        match (&self.error, &self.value) {
            (Some(e), _) => ResourceState::Error(e),
            (None, Some(v)) => ResourceState::Ready(v),
            (None, None) => ResourceState::Loading(None),
        }
    }
}

impl<T: 'static, E: 'static> Resource<T, E> {
    /// Zustand per Referenz lesen (ohne Klonen) – wie `Signal::with`.
    #[track_caller]
    pub fn with<R>(&self, f: impl FnOnce(ResourceState<&T, &E>) -> R) -> R {
        self.state.with(|s| f(s.view()))
    }

    /// Zustand als Kopie – wie `Signal::get`.
    #[track_caller]
    pub fn get(&self) -> ResourceState<T, E>
    where
        T: Clone,
        E: Clone,
    {
        self.with(|s| match s {
            ResourceState::Loading(prev) => ResourceState::Loading(prev.cloned()),
            ResourceState::Ready(v) => ResourceState::Ready(v.clone()),
            ResourceState::Error(e) => ResourceState::Error(e.clone()),
        })
    }

    /// Letzter erfolgreich geladener Wert – auch während neu geladen wird und nach einem Fehler.
    #[track_caller]
    pub fn value(&self) -> Option<T>
    where
        T: Clone,
    {
        self.state.with(|s| s.value.clone())
    }

    /// Läuft gerade ein Lauf (erstes Laden oder Neuladen)?
    #[track_caller]
    pub fn is_loading(&self) -> bool {
        self.state.with(|s| s.done != s.wanted)
    }

    /// Neu laden (z. B. ein „Aktualisieren“-Knopf). Der vorige Wert bleibt bis zum Ergebnis
    /// sichtbar ([`ResourceState::Loading`] mit `Some`). Gestartet wird im nächsten Build – mit der
    /// Closure, die `use_resource` dort bekommt; ein noch laufender Lauf ist sofort überholt
    /// ([`resource_cancelled`]). Nach dem Verschwinden der Komponente wirkungslos.
    pub fn refetch(&self) {
        self.state.update(Inner::want_next);
    }
}

/// Hook-Slot: das Signal plus die Buchführung des laufenden Laufs (nicht reaktiv).
struct Hook<T: 'static, E: 'static> {
    state: Signal<Inner<T, E>>,
    run: Rc<Cell<Run>>,
    queue: Arc<Mutex<Queue>>,
}

impl<T: 'static, E: 'static> Clone for Hook<T, E> {
    fn clone(&self) -> Self {
        Hook { state: self.state, run: self.run.clone(), queue: self.queue.clone() }
    }
}

#[derive(Clone, Copy)]
struct Run {
    /// Schlüssel (Hash) des zuletzt gestarteten Laufs.
    key: u64,
    /// Zuletzt gestarteter Lauf; liegt er hinter `wanted`, startet der Build den nächsten.
    started: u64,
}

fn dispose_hook<T: 'static, E: 'static>(v: &dyn std::any::Any) {
    if let Some(h) = v.downcast_ref::<Hook<T, E>>() {
        h.state.dispose();
        let pending = h.queue.lock().unwrap().pending.take();
        drop(pending);
    }
}

/// Ausgang eines Laufs auf dem Hintergrund-Thread: Ergebnis oder Panik-Text.
type Outcome<T, E> = Result<Result<T, E>, String>;

/// Lädt Daten im Hintergrund: `work` ist eine blockierende Closure (HTTP, Datei, Rechnen), die
/// auf einem Worker-Thread läuft (höchstens zwei aktive Läufe je Ressource; schnelle Wechsel
/// ersetzen nur den wartenden Auftrag) – keine Async-Laufzeit nötig. Liefert sofort eine [`Resource`]:
/// erst [`ResourceState::Loading`], dann `Ready` oder `Error`. Kommt das Ergebnis an, wacht die
/// UI auf und baut neu (im Fenster wie headless).
///
/// Ändert sich `key` (Hash), startet ein neuer Lauf; der vorige Wert bleibt bis dahin sichtbar.
/// Ergebnisse überholter Läufe werden verworfen; ein bereits laufender Auftrag läuft weiter, bis
/// `work` endet – lange Arbeit fragt zwischendurch [`resource_cancelled`] und hört früh auf. `work` jedes Builds wird
/// nur genutzt, wenn ein Lauf startet. Identität wie `use_state`: Aufrufstelle + Reihenfolge +
/// `with_key`.
///
/// Async-Bibliotheken: den Future in der Closure blockierend ausführen, z. B.
/// `move || pollster::block_on(client.fetch(id))`, oder die blockierende API der Bibliothek nehmen.
#[track_caller]
pub fn use_resource<K, T, E>(key: K, work: impl FnOnce() -> Result<T, E> + Send + 'static) -> Resource<T, E>
where
    K: Hash,
    T: Send + 'static,
    E: Send + 'static,
{
    let (slot_key, epoch) = hook_key(Location::caller());
    let key = hash_of(&key);
    let (hook, _) = hook_slot(
        slot_key,
        epoch,
        || Hook {
            state: Signal::new(Inner {
                value: None,
                error: None,
                wanted: 1,
                done: 0,
                shared: Wanted(Arc::new(AtomicU64::new(1))),
            }),
            run: Rc::new(Cell::new(Run { key, started: 0 })),
            queue: Arc::default(),
        },
        dispose_hook::<T, E>,
    );
    let mut run = hook.run.get();
    if run.key != key {
        // Neuer Schlüssel → neuer Lauf. (Schreiben im Build: ein Frame baut ein weiteres Mal.)
        run.key = key;
        hook.state.update(Inner::want_next);
    }
    // Gelesen wird auch für ein umgebendes `memo`: `refetch` muss es neu bauen lassen.
    let wanted = hook.state.with(|s| s.wanted);
    if run.started != wanted {
        run.started = wanted;
        let shared = hook.state.with(|s| s.shared.0.clone());
        start(hook.queue, hook.state, Running { wanted: shared, generation: wanted }, work);
    }
    hook.run.set(run);
    Resource { state: hook.state }
}

/// Lauf, den ein Hintergrund-Thread ausführt: seine Nummer und der gewünschte Lauf.
struct Running {
    wanted: Arc<AtomicU64>,
    generation: u64,
}

thread_local! {
    /// Nur während eines Auftrags auf dem jeweiligen Hintergrund-Thread gesetzt.
    static RUNNING: RefCell<Option<Running>> = const { RefCell::new(None) };
}

/// In der Arbeit von [`use_resource`]: Wird ihr Ergebnis noch gebraucht? `true`, sobald der Lauf
/// überholt ist (neuer Schlüssel, [`Resource::refetch`]) oder die Komponente verschwunden ist –
/// sein Ergebnis wird dann ohnehin verworfen. Lange Arbeit fragt zwischendurch und hört früh auf;
/// was sie dann liefert (z. B. einen Fehler), sieht niemand. Kostet einen atomaren Lesezugriff,
/// darf also in engen Schleifen stehen. Gilt auf dem Thread, der `work` ausführt; überall sonst
/// (UI-Thread, eigene Threads) `false`.
pub fn resource_cancelled() -> bool {
    RUNNING
        .try_with(|r| r.borrow().as_ref().is_some_and(|r| r.wanted.load(Ordering::Acquire) != r.generation))
        .unwrap_or(false)
}

type Job = Box<dyn FnOnce() + Send>;

/// Pro Hook dürfen ein langsamer und ein neuerer Lauf parallel arbeiten.
/// Weitere Tastendrücke ersetzen nur den wartenden Auftrag.
#[derive(Default)]
struct Queue {
    active: u8,
    pending: Option<Job>,
}

fn schedule(queue: Arc<Mutex<Queue>>, job: Job) {
    {
        let mut q = queue.lock().unwrap();
        if q.active >= 2 {
            let replaced = q.pending.replace(job);
            drop(q);
            drop(replaced);
            return;
        }
        q.active += 1;
    }
    let worker = queue.clone();
    let spawned = std::thread::Builder::new().name("velt-resource".into()).spawn(move || {
        let mut next = job;
        loop {
            next();
            let mut q = worker.lock().unwrap();
            if let Some(job) = q.pending.take() {
                next = job;
            } else {
                q.active -= 1;
                return;
            }
        }
    });
    if let Err(e) = spawned {
        queue.lock().unwrap().active -= 1;
        crate::report_error(&format!("use_resource: Thread nicht gestartet: {e}"));
    }
}

fn start<T, E>(
    queue: Arc<Mutex<Queue>>,
    state: Signal<Inner<T, E>>,
    run: Running,
    work: impl FnOnce() -> Result<T, E> + Send + 'static,
) where
    T: Send + 'static,
    E: Send + 'static,
{
    let generation = run.generation;
    let ticket = velt_core::wake::deferred(move |outcome: Outcome<T, E>| {
        // Überholt (neuer Schlüssel, refetch) oder Komponente verschwunden: verwerfen. Verglichen
        // wird mit dem gewünschten Lauf, nicht mit dem zuletzt gestarteten: nach `refetch` startet
        // der neue Lauf erst im nächsten Build, das Ergebnis des alten kann vorher ankommen.
        if state.try_with(|s| s.wanted) != Some(generation) {
            return;
        }
        match outcome {
            Ok(Ok(v)) => state.update(|s| {
                s.value = Some(v);
                s.error = None;
                s.done = generation;
            }),
            Ok(Err(e)) => state.update(|s| {
                s.error = Some(e);
                s.done = generation;
            }),
            Err(panic) => crate::report_error(&format!("use_resource: Hintergrund-Arbeit abgestürzt: {panic}")),
        }
    });
    schedule(
        queue,
        Box::new(move || {
            RUNNING.with(|r| r.replace(Some(run)));
            let outcome = std::panic::catch_unwind(AssertUnwindSafe(work)).map_err(|p| {
                p.downcast_ref::<&str>()
                    .map(|s| s.to_string())
                    .or_else(|| p.downcast_ref::<String>().cloned())
                    .unwrap_or_else(|| "unbekannter Fehler".into())
            });
            RUNNING.with(|r| r.take());
            ticket.send(outcome);
        }),
    );
}
