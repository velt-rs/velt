//! Den UI-Thread aus anderen Threads wecken – und Ergebnisse dorthin zustellen.
//!
//! Signals sind thread-lokal; ein Hintergrund-Thread darf sie nicht anfassen. Stattdessen:
//!
//! - [`UiWaker::wake`] (in der App: `wake_ui()`) meldet „neu bauen“ und weckt den UI-Thread –
//!   im Fenster über den Event-Loop-Proxy der Shell ([`set_notify`]), headless über
//!   [`park_until`], in Tests holt der nächste Frame den Wunsch ab ([`take_rebuild`]).
//! - [`deferred`] legt auf dem UI-Thread eine Fortsetzung an; ein anderer Thread stellt ihr mit
//!   [`Deliver::send`] einen Wert zu. Die UI führt sie vor dem nächsten Build aus
//!   ([`deliver_pending`]) – das Ergebnis ist also schon im ersten neuen Build sichtbar. Verfällt
//!   das Ticket ungenutzt, wird der UI-Thread nur geweckt (kein Neuaufbau) und verwirft die
//!   Fortsetzung samt allem, was sie festhält: im Fenster über [`deliver_pending`], headless und in
//!   Tests schon beim Aufwachen in [`park_until`].
//!
//! Jeder UI-Thread hat seinen eigenen Waker. Hintergrundarbeit kann ihn mitnehmen; `wake_ui()`
//! ohne Kontext trifft den Thread, den die Shell mit [`set_main_thread`] angemeldet hat.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::marker::PhantomData;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use crate::hash::FxHashMap;

type Payload = Box<dyn Any + Send>;
type Notify = Arc<dyn Fn() + Send + Sync>;
type Then = Box<dyn FnOnce(Payload)>;

struct Shared {
    /// „Neu bauen“ wurde gewünscht (`wake_ui`, ein Ergebnis kam an).
    rebuild: AtomicBool,
    /// Zugestellte Werte: (Ticket, Wert – `None` = Ticket verfällt ungenutzt).
    mail: Mutex<Vec<(u64, Option<Payload>)>>,
    has_mail: AtomicBool,
    /// Weck-Marke für [`park_until`].
    token: Mutex<bool>,
    cv: Condvar,
    /// Zusätzlicher Weckweg (Fenster: Event-Loop-Proxy).
    notify: Mutex<Option<Notify>>,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Weckt einen UI-Thread. Klonbar und aus jedem Thread nutzbar.
#[derive(Clone)]
pub struct UiWaker(Arc<Shared>);

impl UiWaker {
    fn new() -> UiWaker {
        UiWaker(Arc::new(Shared {
            rebuild: AtomicBool::new(false),
            mail: Mutex::new(Vec::new()),
            has_mail: AtomicBool::new(false),
            token: Mutex::new(false),
            cv: Condvar::new(),
            notify: Mutex::new(None),
        }))
    }

    /// Neu bauen lassen und den UI-Thread wecken.
    pub fn wake(&self) {
        self.0.rebuild.store(true, Ordering::Release);
        self.notify();
    }

    /// Nur wecken, ohne Neuaufbau (z. B. weil ein Devtools-Auftrag wartet).
    pub fn notify(&self) {
        *lock(&self.0.token) = true;
        self.0.cv.notify_all();
        let hook = lock(&self.0.notify).clone();
        if let Some(hook) = hook {
            hook();
        }
    }

    fn post(&self, ticket: u64, value: Option<Payload>) {
        let rebuild = value.is_some();
        lock(&self.0.mail).push((ticket, value));
        self.0.has_mail.store(true, Ordering::Release);
        if rebuild {
            self.wake();
        } else {
            // Verfallenes Ticket: nichts neu zu bauen, aber die Fortsetzung hält evtl. viel fest –
            // wecken, damit der UI-Thread sie gleich verwirft (nicht erst bei der nächsten Post).
            self.notify();
        }
    }
}

struct Local {
    waker: UiWaker,
    pending: RefCell<FxHashMap<u64, Then>>,
    next: Cell<u64>,
}

// Beim Thread-Ende werden die angelegten Fortsetzungen mit den Thread-Locals verworfen; ein `Drop`
// darin kann wieder hierher greifen. Deshalb nehmen alle Wege, die dabei laufen können, `try_with`
// (eine Panik beim Abbau der Thread-Locals beendet den ganzen Prozess).
thread_local! {
    static LOCAL: Local = Local {
        waker: UiWaker::new(),
        pending: RefCell::new(FxHashMap::default()),
        next: Cell::new(0),
    };
    /// Wen `wake_ui()` auf diesem Thread weckt, wenn nicht die angemeldete App ([`MAIN`]).
    static ROUTE: RefCell<Option<UiWaker>> = const { RefCell::new(None) };
}

static MAIN: Mutex<Option<UiWaker>> = Mutex::new(None);

/// Waker des aktuellen Threads – auf dem UI-Thread holen, in andere Threads mitnehmen.
pub fn current() -> UiWaker {
    LOCAL.with(|l| l.waker.clone())
}

/// Shell: Der aktuelle Thread ist der UI-Thread der App – Ziel von [`wake_main`] (`wake_ui()`).
pub fn set_main_thread() {
    *lock(&MAIN) = Some(current());
}

/// Solange er lebt, weckt `wake_ui()` auf diesem Thread den mitgebrachten UI-Thread ([`bind`]).
#[doc(hidden)]
pub struct WakeRoute(Option<UiWaker>, PhantomData<Rc<()>>);

impl Drop for WakeRoute {
    fn drop(&mut self) {
        let _ = ROUTE.try_with(|r| r.replace(self.0.take()));
    }
}

/// Die Arbeit dieses Threads gehört dem UI-Thread von `waker` (`spawn_bg` nimmt ihn mit):
/// `wake_ui()` weckt ihn statt der angemeldeten App.
#[doc(hidden)]
pub fn bind(waker: UiWaker) -> WakeRoute {
    WakeRoute(ROUTE.with(|r| r.replace(Some(waker))), PhantomData)
}

/// Tests (`velt::testing`): Dieser Thread ist selbst ein UI-Thread. `wake_ui()` auf ihm und in
/// Arbeit, die er mit `spawn_bg` startet, weckt ihn – nicht die bei der Shell angemeldete App
/// (parallele Tests wecken sich so nicht gegenseitig). Gilt bis zum Ende des Threads.
#[doc(hidden)]
pub fn route_to_this_thread() {
    let _ = ROUTE.try_with(|r| *r.borrow_mut() = Some(current()));
}

/// Wen `wake_ui()` auf diesem Thread weckt: den UI-Thread, dem die Arbeit gehört ([`bind`],
/// [`route_to_this_thread`]), sonst die angemeldete App ([`set_main_thread`]).
#[doc(hidden)]
pub fn target() -> Option<UiWaker> {
    ROUTE.try_with(|r| r.borrow().clone()).ok().flatten().or_else(|| lock(&MAIN).clone())
}

/// Aus jedem Thread: den UI-Thread neu bauen lassen, dem die Arbeit gehört ([`target`]) – ohne
/// angemeldete App und ohne Zuordnung: nichts.
pub fn wake_main() {
    if let Some(w) = target() {
        w.wake();
    }
}

/// Shell: zusätzlicher Weckweg für den UI-Thread dieses Threads (Fenster: Event-Loop-Proxy).
pub fn set_notify(hook: Option<Notify>) {
    let _ = LOCAL.try_with(|l| *lock(&l.waker.0.notify) = hook);
}

/// UI-Thread: Wunsch „neu bauen“ abholen (und zurücksetzen).
pub fn take_rebuild() -> bool {
    LOCAL.try_with(|l| l.waker.0.rebuild.swap(false, Ordering::AcqRel)).unwrap_or(false)
}

/// UI-Thread: Liegt ein Wunsch „neu bauen“ vor? (Ohne ihn abzuholen.)
pub fn rebuild_pending() -> bool {
    LOCAL.try_with(|l| l.waker.0.rebuild.load(Ordering::Acquire)).unwrap_or(false)
}

/// UI-Thread: schlafen bis `until` – oder bis jemand diesen Thread weckt ([`UiWaker::wake`],
/// [`UiWaker::notify`], ein verfallenes Ticket). Ein Weckruf, der vor dem Aufruf kam, geht nicht
/// verloren. Fortsetzungen verfallener Tickets sind bei der Rückkehr verworfen – auch dort, wo
/// danach kein Frame kommt (headless ohne Arbeit).
pub fn park_until(until: Instant) {
    let shared = LOCAL.with(|l| l.waker.0.clone());
    {
        let mut token = lock(&shared.token);
        while !*token {
            let now = Instant::now();
            if now >= until {
                break;
            }
            token = shared.cv.wait_timeout(token, until - now).unwrap_or_else(PoisonError::into_inner).0;
        }
        *token = false;
    }
    drop_expired();
}

/// UI-Thread: Fortsetzungen verfallener Tickets verwerfen. Zugestellte Werte bleiben für
/// [`deliver_pending`] liegen (die UI führt sie vor dem nächsten Build aus).
fn drop_expired() {
    let expired = LOCAL
        .try_with(|l| {
            let mut gone = Vec::new();
            if l.waker.0.has_mail.load(Ordering::Acquire) {
                lock(&l.waker.0.mail).retain(|(ticket, value)| {
                    if value.is_none() {
                        gone.push(*ticket);
                    }
                    value.is_some()
                });
            }
            gone
        })
        .unwrap_or_default();
    for ticket in expired {
        // Erst nach dem Ausleihen verwerfen: ein `Drop` darin darf wieder Fortsetzungen anlegen.
        let then = LOCAL.try_with(|l| l.pending.borrow_mut().remove(&ticket)).ok().flatten();
        drop(then);
    }
}

/// Ticket für einen Wert, den ein anderer Thread dem UI-Thread zustellt ([`deferred`]).
/// Verfällt es ungenutzt (Thread endet ohne `send`), weckt es den UI-Thread ohne Neuaufbau, und
/// der verwirft die Fortsetzung.
pub struct Deliver<T> {
    ticket: u64,
    waker: UiWaker,
    sent: bool,
    _value: PhantomData<fn(T)>,
}

impl<T: Send + 'static> Deliver<T> {
    /// Wert zustellen (aus jedem Thread) und den UI-Thread neu bauen lassen.
    pub fn send(mut self, value: T) {
        self.sent = true;
        self.waker.post(self.ticket, Some(Box::new(value)));
    }
}

impl<T> Drop for Deliver<T> {
    fn drop(&mut self) {
        if !self.sent {
            self.waker.post(self.ticket, None);
        }
    }
}

/// UI-Thread: Fortsetzung `then` anlegen. Ein anderer Thread stellt ihr mit [`Deliver::send`] den
/// Wert zu; `then` läuft danach auf diesem Thread, vor dem nächsten Build. Beim Thread-Ende läuft
/// keine Fortsetzung mehr: `then` wird gleich verworfen, das Ticket geht ins Leere.
pub fn deferred<T: Send + 'static>(then: impl FnOnce(T) + 'static) -> Deliver<T> {
    LOCAL
        .try_with(|l| {
            let ticket = l.next.get() + 1;
            l.next.set(ticket);
            let then: Then = Box::new(move |value: Payload| {
                if let Ok(v) = value.downcast::<T>() {
                    then(*v);
                }
            });
            l.pending.borrow_mut().insert(ticket, then);
            Deliver { ticket, waker: l.waker.clone(), sent: false, _value: PhantomData }
        })
        .unwrap_or_else(|_| Deliver { ticket: 0, waker: UiWaker::new(), sent: false, _value: PhantomData })
}

/// UI-Thread: angekommene Werte an ihre Fortsetzungen geben. `run` führt jede aus (velt-ui fängt
/// darin Panics ab). Liefert, wie viele ausgeführt wurden. Ohne Post: keine Allokation.
pub fn deliver_pending(mut run: impl FnMut(Box<dyn FnOnce()>)) -> usize {
    let mail = LOCAL
        .try_with(|l| {
            if l.waker.0.has_mail.swap(false, Ordering::AcqRel) {
                std::mem::take(&mut *lock(&l.waker.0.mail))
            } else {
                Vec::new()
            }
        })
        .unwrap_or_default();
    let mut done = 0;
    for (ticket, value) in mail {
        let then = LOCAL.try_with(|l| l.pending.borrow_mut().remove(&ticket)).ok().flatten();
        if let (Some(then), Some(value)) = (then, value) {
            run(Box::new(move || then(value)));
            done += 1;
        }
    }
    done
}

/// UI-Thread: Anzahl angelegter, noch nicht zugestellter Fortsetzungen (Tests, Inspector).
pub fn pending_count() -> usize {
    LOCAL.try_with(|l| l.pending.borrow().len()).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn run_all() -> usize {
        deliver_pending(|f| f())
    }

    #[test]
    fn value_from_another_thread_reaches_the_ui_thread() {
        let got = std::rc::Rc::new(Cell::new(0));
        let g = got.clone();
        let ticket = deferred(move |v: u32| g.set(v));
        assert!(!rebuild_pending());
        std::thread::spawn(move || ticket.send(42)).join().expect("Thread");
        assert!(rebuild_pending(), "Zustellen weckt den UI-Thread");
        assert!(take_rebuild());
        assert!(!take_rebuild(), "Wunsch wird einmal abgeholt");
        assert_eq!(run_all(), 1);
        assert_eq!(got.get(), 42);
        assert_eq!(run_all(), 0);
        assert_eq!(pending_count(), 0);
    }

    /// `wake_ui()` aus fremder Arbeit trifft den UI-Thread, dem sie gehört (`spawn_bg` bindet
    /// ihn), nicht die angemeldete App – parallele Tests wecken sich so nicht gegenseitig.
    #[test]
    fn wake_main_follows_the_thread_the_work_belongs_to() {
        let other = std::thread::spawn(|| {
            set_main_thread();
            current()
        })
        .join()
        .expect("Thread");
        route_to_this_thread();
        let owner = target().expect("Weckziel");
        std::thread::spawn(move || {
            let _route = bind(owner);
            wake_main();
        })
        .join()
        .expect("Thread");
        assert!(take_rebuild(), "der besitzende Thread wurde geweckt");
        assert!(!other.0.rebuild.load(Ordering::Acquire), "die angemeldete App nicht");
        *lock(&MAIN) = None;
    }

    #[test]
    fn dropped_ticket_discards_the_continuation() {
        let ticket = deferred(|_: String| panic!("darf nie laufen"));
        assert_eq!(pending_count(), 1);
        std::thread::spawn(move || drop(ticket)).join().expect("Thread");
        assert!(!rebuild_pending(), "verfallenes Ticket baut nichts neu");
        assert_eq!(run_all(), 0);
        assert_eq!(pending_count(), 0);
    }

    /// Verfällt ein Ticket, während der UI-Thread schläft, weckt das ihn – ohne Neuaufbau –, und
    /// die Fortsetzung samt allem, was sie festhält, ist beim Aufwachen schon verworfen. Sonst
    /// lebte sie bis zur nächsten Zustellung, die in einer ruhenden App nie kommt.
    #[test]
    fn dropped_ticket_wakes_the_sleeping_ui_thread_and_frees_the_continuation() {
        let held = std::rc::Rc::new(());
        let h = held.clone();
        let ticket = deferred(move |_: u8| drop(h));
        let hits = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let counted = hits.clone();
        set_notify(Some(Arc::new(move || {
            counted.fetch_add(1, Ordering::SeqCst);
        })));
        let t0 = Instant::now();
        let th = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(20));
            drop(ticket);
        });
        park_until(t0 + Duration::from_secs(10));
        th.join().expect("Thread");
        set_notify(None);
        assert!(t0.elapsed() < Duration::from_secs(5), "das verfallene Ticket weckt den UI-Thread");
        assert_eq!(hits.load(Ordering::SeqCst), 1, "auch über den Weckweg des Fensters (Event-Loop)");
        assert_eq!(std::rc::Rc::strong_count(&held), 1, "die Fortsetzung ist beim Aufwachen verworfen");
        assert_eq!(pending_count(), 0);
        assert!(!take_rebuild(), "verfallenes Ticket baut nichts neu");
    }

    #[test]
    fn park_returns_early_on_wake_and_keeps_early_wakes() {
        let waker = current();
        let t0 = Instant::now();
        let w = waker.clone();
        let th = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(20));
            w.wake();
        });
        park_until(t0 + Duration::from_secs(30));
        assert!(t0.elapsed() < Duration::from_secs(20), "Weckruf beendet das Warten");
        th.join().expect("Thread");
        assert!(take_rebuild());
        // Ein Weckruf vor dem Warten geht nicht verloren.
        waker.notify();
        let t1 = Instant::now();
        park_until(t1 + Duration::from_secs(30));
        assert!(t1.elapsed() < Duration::from_secs(20));
        assert!(!take_rebuild(), "notify allein baut nicht neu");
        // Ohne Weckruf: höchstens bis zur Frist.
        let t2 = Instant::now();
        park_until(t2 + Duration::from_millis(15));
        assert!(t2.elapsed() >= Duration::from_millis(15));
    }

    /// Fasst im `Drop` die Zustellung dieses Threads an.
    struct TouchesWake;

    impl Drop for TouchesWake {
        fn drop(&mut self) {
            let _ = pending_count();
            let _ = rebuild_pending();
            let _ = take_rebuild();
            set_notify(None);
            drop(deferred(|_: u8| {}));
        }
    }

    /// Endet der UI-Thread mit noch angelegten Fortsetzungen, werden sie beim Abbau der
    /// Thread-Locals verworfen. Ein `Drop` darin darf nicht abbrechen (sonst endet der Prozess).
    #[test]
    fn thread_end_with_pending_continuations() {
        crate::run_isolated("wake::tests::thread_end_with_pending_continuations", || {
            std::thread::spawn(|| {
                let held = TouchesWake;
                let ticket = deferred(move |_: u8| drop(held));
                // Verfällt, die Post wird nie abgeholt: die Fortsetzung lebt bis zum Thread-Ende.
                drop(ticket);
            })
            .join()
            .expect("Thread");
        });
    }

    #[test]
    fn notify_hook_runs_on_wake() {
        let hits = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let h = hits.clone();
        set_notify(Some(Arc::new(move || {
            h.fetch_add(1, Ordering::SeqCst);
        })));
        let w = current();
        std::thread::spawn(move || w.wake()).join().expect("Thread");
        set_notify(None);
        assert_eq!(hits.load(Ordering::SeqCst), 1);
        assert!(take_rebuild());
    }
}
