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
//! Die Arbeit läuft auf einem eigenen Thread (keine Async-Laufzeit nötig). Das Ergebnis kommt über
//! `velt_core::wake` zurück: es weckt den UI-Thread (Fenster und headless) und steht vor dem
//! nächsten Build im Signal der Resource. Neuer Schlüssel oder `refetch()` starten einen neuen
//! Lauf; Ergebnisse überholter Läufe werden verworfen (Generation).

use std::cell::Cell;
use std::hash::Hash;
use std::panic::{AssertUnwindSafe, Location};
use std::rc::Rc;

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
}

impl<T, E> Inner<T, E> {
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
    /// Closure, die `use_resource` dort bekommt. Nach dem Verschwinden der Komponente wirkungslos.
    pub fn refetch(&self) {
        self.state.update(|s| s.wanted += 1);
    }
}

/// Hook-Slot: das Signal plus die Buchführung des laufenden Laufs (nicht reaktiv).
struct Hook<T: 'static, E: 'static> {
    state: Signal<Inner<T, E>>,
    run: Rc<Cell<Run>>,
}

impl<T: 'static, E: 'static> Clone for Hook<T, E> {
    fn clone(&self) -> Self {
        Hook { state: self.state, run: self.run.clone() }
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
    }
}

/// Ausgang eines Laufs auf dem Hintergrund-Thread: Ergebnis oder Panik-Text.
type Outcome<T, E> = Result<Result<T, E>, String>;

/// Lädt Daten im Hintergrund: `work` ist eine blockierende Closure (HTTP, Datei, Rechnen), die
/// auf einem eigenen Thread läuft – keine Async-Laufzeit nötig. Liefert sofort eine [`Resource`]:
/// erst [`ResourceState::Loading`], dann `Ready` oder `Error`. Kommt das Ergebnis an, wacht die
/// UI auf und baut neu (im Fenster wie headless).
///
/// Ändert sich `key` (Hash), startet ein neuer Lauf; der vorige Wert bleibt bis dahin sichtbar.
/// Ergebnisse überholter Läufe werden verworfen – überholte Threads laufen aber zu Ende (für
/// teure Arbeit den Schlüssel entprellen). `work` jedes Builds wird nur genutzt, wenn ein Lauf
/// startet. Identität wie `use_state`: Aufrufstelle + Reihenfolge + `with_key`.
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
            state: Signal::new(Inner { value: None, error: None, wanted: 1, done: 0 }),
            run: Rc::new(Cell::new(Run { key, started: 0 })),
        },
        dispose_hook::<T, E>,
    );
    let mut run = hook.run.get();
    if run.key != key {
        // Neuer Schlüssel → neuer Lauf. (Schreiben im Build: ein Frame baut ein weiteres Mal.)
        run.key = key;
        hook.state.update(|s| s.wanted += 1);
    }
    // Gelesen wird auch für ein umgebendes `memo`: `refetch` muss es neu bauen lassen.
    let wanted = hook.state.with(|s| s.wanted);
    if run.started != wanted {
        run.started = wanted;
        start(hook.state, wanted, work);
    }
    hook.run.set(run);
    Resource { state: hook.state }
}

fn start<T, E>(state: Signal<Inner<T, E>>, generation: u64, work: impl FnOnce() -> Result<T, E> + Send + 'static)
where
    T: Send + 'static,
    E: Send + 'static,
{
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
    let spawned = std::thread::Builder::new().name("velt-resource".into()).spawn(move || {
        let outcome = std::panic::catch_unwind(AssertUnwindSafe(work)).map_err(|p| {
            p.downcast_ref::<&str>()
                .map(|s| s.to_string())
                .or_else(|| p.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "unbekannter Fehler".into())
        });
        ticket.send(outcome);
    });
    if let Err(e) = spawned {
        crate::report_error(&format!("use_resource: Thread nicht gestartet: {e}"));
    }
}
