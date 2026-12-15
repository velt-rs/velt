//! Bild-Cache: dekodierte Bilder mit Speicherbudget (LRU) und Dekodierung im Hintergrund.
//!
//! Ein Bild wird erst dekodiert, wenn es zum ersten Mal gezeichnet wird – also sichtbar ist.
//! Das erledigt ein kleiner Thread-Pool; bis dahin zeigt das Element einen Platzhalter und
//! blendet danach ein. Mit festem Zeitschritt (Tests, Headless-Screenshots) wird synchron
//! dekodiert, damit Ergebnisse reproduzierbar sind.

use std::borrow::Cow;
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};
use velt_core::FxHashMap;

use crate::decode;

/// Vorgabe für das Speicherbudget dekodierter Bilder.
pub const DEFAULT_IMAGE_BUDGET: usize = 256 << 20;

/// Eine Mip-Stufe: RGBA8, nicht vormultipliziert, transparente Ränder ausgeblutet.
pub(crate) struct Level {
    pub w: u32,
    pub h: u32,
    pub px: Arc<[u8]>,
}

pub(crate) struct Frame {
    /// Stufe 0 = volle Auflösung, jede weitere halb so groß.
    pub levels: Vec<Level>,
    pub delay_ms: u32,
}

/// Fertig dekodiertes Bild (Standbild = ein Frame).
pub(crate) struct Decoded {
    pub width: u32,
    pub height: u32,
    pub frames: Vec<Frame>,
    /// Durchläufe einer Animation (`None` = endlos).
    pub loops: Option<u32>,
    pub total_ms: u64,
    pub bytes: usize,
    /// Pixel je pt (siehe `decode::Frames::density`).
    pub density: f32,
}

impl Decoded {
    pub(crate) fn new(f: decode::Frames) -> Self {
        let mut bytes = 0;
        let frames: Vec<Frame> = f
            .frames
            .into_iter()
            .map(|(px, delay_ms)| {
                let levels = decode::mip_chain(f.width, f.height, px)
                    .into_iter()
                    .map(|(w, h, mut px)| {
                        decode::bleed(w, h, &mut px);
                        bytes += px.len();
                        Level { w, h, px: px.into() }
                    })
                    .collect();
                Frame { levels, delay_ms }
            })
            .collect();
        let total_ms = if frames.len() > 1 { frames.iter().map(|f| f.delay_ms as u64).sum() } else { 0 };
        Decoded { width: f.width, height: f.height, frames, loops: f.loops, total_ms, bytes, density: f.density }
    }

    pub(crate) fn animated(&self) -> bool {
        self.frames.len() > 1 && self.total_ms > 0
    }

    /// Frame nach `elapsed_ms` Abspielzeit und ms bis zum nächsten Wechsel (`None` = steht still).
    pub(crate) fn frame_at(&self, elapsed_ms: u64) -> (usize, Option<u64>) {
        if !self.animated() {
            return (0, None);
        }
        if let Some(n) = self.loops
            && elapsed_ms >= self.total_ms * n as u64
        {
            return (self.frames.len() - 1, None);
        }
        let t = elapsed_ms % self.total_ms;
        let mut end = 0;
        for (i, f) in self.frames.iter().enumerate() {
            end += f.delay_ms as u64;
            if t < end {
                return (i, Some(end - t));
            }
        }
        (self.frames.len() - 1, Some(1))
    }

    /// Kleinste Mip-Stufe, die `w × h` Pixel ohne Hochskalieren füllt (sonst Stufe 0).
    pub(crate) fn level_for(&self, w: f32, h: f32) -> usize {
        let levels = &self.frames[0].levels;
        (0..levels.len()).rev().find(|&i| levels[i].w as f32 >= w * 0.98 && levels[i].h as f32 >= h * 0.98).unwrap_or(0)
    }
}

/// Woher die Bytes eines Bildes kommen.
#[derive(Clone)]
pub(crate) enum Input {
    Static(&'static [u8]),
    Shared(Arc<[u8]>),
    File(PathBuf),
    Fetch(Arc<dyn Fn() -> Result<Vec<u8>, String> + Send + Sync>),
    /// Fertige Pixel aus eigener Rechnung (z. B. eine prozedurale Animation) – ohne Dekoder.
    Frames(Arc<dyn Fn() -> Result<decode::Frames, String> + Send + Sync>),
}

impl Input {
    fn load(&self) -> Result<Cow<'_, [u8]>, String> {
        match self {
            Input::Static(b) => Ok(Cow::Borrowed(b)),
            Input::Shared(b) => Ok(Cow::Borrowed(b)),
            Input::File(p) => crate::decode::read_limited(p).map(Cow::Owned),
            Input::Fetch(f) => f().map(Cow::Owned),
            Input::Frames(_) => Err("Frames haben keine Bytes".into()),
        }
    }

    pub(crate) fn decode(&self) -> Result<Decoded, String> {
        if let Input::Frames(make) = self {
            return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| make()))
                .unwrap_or_else(|_| Err("image computation panicked".into()))
                .map(Decoded::new);
        }
        let bytes = self.load()?;
        if bytes.len() as u64 > crate::decode::MAX_ENCODED_BYTES {
            return Err(format!("image too large ({} bytes)", bytes.len()));
        }
        // Defekte Dateien dürfen den Dekoder nicht mitreißen (Panik → Fehlermeldung).
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| decode::decode(&bytes)))
            .unwrap_or_else(|_| Err("decoder crashed (broken file?)".into()))
            .map(Decoded::new)
    }
}

#[derive(Clone)]
pub(crate) enum State {
    Pending,
    /// `ready_at`: Zeitpunkt, zu dem ein im Hintergrund dekodiertes Bild fertig wurde (Einblenden).
    Ready {
        img: Arc<Decoded>,
        ready_at: Option<Instant>,
    },
    /// Fehlgeschlagen; die Meldung steht schon im Fehlerhinweis (`report_error`).
    Failed(#[cfg_attr(not(test), allow(dead_code))] Rc<str>),
}

struct Slot {
    state: State,
    used: Instant,
    /// Abmessungen waren vorher unbekannt → nach dem Dekodieren neu layouten.
    relayout: bool,
}

type Done = (u64, Result<Decoded, String>);

struct Cache {
    slots: FxHashMap<u64, Slot>,
    bytes: usize,
    budget: usize,
    inbox: Arc<Mutex<Vec<Done>>>,
    sync: bool,
}

thread_local! {
    static CACHE: RefCell<Cache> = RefCell::new(Cache {
        slots: FxHashMap::default(),
        bytes: 0,
        budget: DEFAULT_IMAGE_BUDGET,
        inbox: Arc::new(Mutex::new(Vec::new())),
        sync: false,
    });
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Speicherbudget für dekodierte Bilder (Vorgabe 256 MB). Darüber fallen die am längsten
/// nicht gezeichneten Bilder aus dem Cache und werden bei Bedarf neu dekodiert.
pub fn set_image_cache_budget(bytes: usize) {
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        c.budget = bytes;
        c.evict(None, Instant::now());
    });
}

/// Belegung des Bild-Caches: (Bilder, Bytes).
pub fn image_cache_usage() -> (usize, usize) {
    CACHE.with(|c| {
        let c = c.borrow();
        (c.slots.values().filter(|s| matches!(s.state, State::Ready { .. })).count(), c.bytes)
    })
}

/// Synchron dekodieren (fester Zeitschritt: Tests, Headless) – reproduzierbare Ergebnisse.
pub(crate) fn set_sync(on: bool) {
    CACHE.with(|c| c.borrow_mut().sync = on);
}

/// Fertiges Bild, falls schon im Cache (zählt als Benutzung).
pub(crate) fn ready(key: u64) -> Option<Arc<Decoded>> {
    let now = Instant::now();
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        c.poll(now);
        let s = c.slots.get_mut(&key)?;
        match &s.state {
            State::Ready { img, .. } => {
                s.used = now;
                Some(img.clone())
            }
            _ => None,
        }
    })
}

/// Zustand eines Bildes; fehlt es, wird es angefordert (synchron oder im Hintergrund).
pub(crate) fn request(key: u64, input: &Input, relayout: bool, now: Instant) -> State {
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        c.poll(now);
        if let Some(s) = c.slots.get_mut(&key) {
            s.used = now;
            return s.state.clone();
        }
        if c.sync {
            let r = input.decode();
            c.finish(key, r, None, now);
            return c.slots.get(&key).map_or(State::Pending, |s| s.state.clone());
        }
        c.slots.insert(key, Slot { state: State::Pending, used: now, relayout });
        let job = Job { key, input: input.clone(), inbox: c.inbox.clone() };
        let pool = pool();
        lock(&pool.jobs).push(job);
        pool.cv.notify_one();
        State::Pending
    })
}

/// Schon dekodiertes Bild (z. B. aus `image_rgba`) direkt ablegen.
pub(crate) fn insert(key: u64, img: Arc<Decoded>) {
    let now = Instant::now();
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        if let Some(old) = c.slots.remove(&key)
            && let State::Ready { img, .. } = &old.state
        {
            c.bytes -= img.bytes;
        }
        c.bytes += img.bytes;
        c.slots.insert(key, Slot { state: State::Ready { img, ready_at: None }, used: now, relayout: false });
        c.evict(Some(key), now);
    })
}

impl Cache {
    /// Ergebnisse der Hintergrund-Threads übernehmen.
    fn poll(&mut self, now: Instant) {
        let done: Vec<Done> = std::mem::take(&mut *lock(&self.inbox));
        for (key, r) in done {
            let relayout = self.slots.get(&key).is_some_and(|s| s.relayout);
            self.finish(key, r, Some(now), now);
            if relayout {
                velt_core::mark_dirty();
            }
        }
    }

    fn finish(&mut self, key: u64, r: Result<Decoded, String>, ready_at: Option<Instant>, now: Instant) {
        let state = match r {
            Ok(img) => {
                self.bytes += img.bytes;
                State::Ready { img: Arc::new(img), ready_at }
            }
            Err(e) => {
                crate::ui::report_error(&format!("Image: {e}"));
                State::Failed(e.into())
            }
        };
        self.slots.insert(key, Slot { state, used: now, relayout: false });
        self.evict(Some(key), now);
    }

    /// Über dem Budget: am längsten nicht gezeichnete Bilder verwerfen. Was gerade (in den
    /// letzten 250 ms) gezeichnet wurde, bleibt – lieber das Budget überschreiten als flackern.
    fn evict(&mut self, keep: Option<u64>, now: Instant) {
        while self.bytes > self.budget {
            let victim = self
                .slots
                .iter()
                .filter(|(k, s)| {
                    Some(**k) != keep
                        && matches!(s.state, State::Ready { .. })
                        && now.saturating_duration_since(s.used) > Duration::from_millis(250)
                })
                .min_by_key(|(_, s)| s.used)
                .map(|(k, _)| *k);
            let Some(k) = victim else { break };
            if let Some(Slot { state: State::Ready { img, .. }, .. }) = self.slots.remove(&k) {
                self.bytes -= img.bytes;
            }
        }
    }
}

// ------------------------------------------------------------------ Thread-Pool

struct Job {
    key: u64,
    input: Input,
    inbox: Arc<Mutex<Vec<Done>>>,
}

struct Pool {
    jobs: Mutex<Vec<Job>>,
    cv: Condvar,
}

/// Wenige Hintergrund-Threads (Kerne − 1, höchstens 4), erst beim ersten Bild gestartet.
fn pool() -> &'static Arc<Pool> {
    static POOL: OnceLock<Arc<Pool>> = OnceLock::new();
    POOL.get_or_init(|| {
        let pool = Arc::new(Pool { jobs: Mutex::new(Vec::new()), cv: Condvar::new() });
        let n = std::thread::available_parallelism().map_or(2, |n| n.get()).saturating_sub(1).clamp(1, 4);
        for i in 0..n {
            let p = pool.clone();
            let _ = std::thread::Builder::new().name(format!("velt-image-{i}")).spawn(move || worker(&p));
        }
        pool
    })
}

fn worker(pool: &Pool) {
    loop {
        let job = {
            let mut q = lock(&pool.jobs);
            loop {
                // Zuletzt angefordert zuerst: beim Scrollen kommt das gerade Sichtbare dran.
                if let Some(j) = q.pop() {
                    break j;
                }
                q = pool.cv.wait(q).unwrap_or_else(|e| e.into_inner());
            }
        };
        let r = job.input.decode();
        lock(&job.inbox).push((job.key, r));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_input_builds_an_animation_without_decoder() {
        let make = || {
            Ok(decode::Frames {
                width: 2,
                height: 2,
                frames: vec![(vec![255; 16], 40), (vec![0; 16], 40)],
                loops: None,
                density: 2.0,
            })
        };
        let img = Input::Frames(Arc::new(make)).decode().expect("Frames");
        assert!(img.animated());
        assert_eq!((img.width, img.height), (2, 2));
        let broken = Input::Frames(Arc::new(|| Err("kaputt".to_string())));
        assert!(broken.decode().is_err());
    }
    use crate::decode::tests::png_bytes;

    fn frames(delays: &[u32], loops: Option<u32>) -> Decoded {
        Decoded::new(decode::Frames {
            width: 2,
            height: 2,
            frames: delays.iter().map(|&d| (vec![255; 16], d)).collect(),
            loops,
            density: 1.0,
        })
    }

    #[test]
    fn frame_timing_follows_delays_and_loop_count() {
        let a = frames(&[100, 50, 200], None);
        assert!(a.animated());
        assert_eq!(a.total_ms, 350);
        assert_eq!(a.frame_at(0), (0, Some(100)));
        assert_eq!(a.frame_at(99), (0, Some(1)));
        assert_eq!(a.frame_at(100), (1, Some(50)));
        assert_eq!(a.frame_at(160), (2, Some(190)));
        assert_eq!(a.frame_at(350 * 7 + 10), (0, Some(90)), "endlos: wieder von vorn");
        let once = frames(&[100, 100], Some(1));
        assert_eq!(once.frame_at(150), (1, Some(50)));
        assert_eq!(once.frame_at(200), (1, None), "nach dem letzten Durchlauf: letzter Frame, kein Wecken");
        assert_eq!(frames(&[0], None).frame_at(500), (0, None));
    }

    #[test]
    fn picks_smallest_mip_level_that_covers_the_target() {
        let img = Decoded::new(decode::Frames {
            width: 400,
            height: 200,
            frames: vec![(vec![9; 400 * 200 * 4], 0)],
            loops: None,
            density: 1.0,
        });
        let sizes: Vec<_> = img.frames[0].levels.iter().map(|l| (l.w, l.h)).collect();
        assert_eq!(sizes, vec![(400, 200), (200, 100), (100, 50)]);
        assert_eq!(img.level_for(400.0, 200.0), 0);
        assert_eq!(img.level_for(800.0, 400.0), 0, "größer als das Original: Stufe 0");
        assert_eq!(img.level_for(150.0, 75.0), 1);
        assert_eq!(img.level_for(100.0, 50.0), 2);
        assert_eq!(img.level_for(10.0, 5.0), 2);
        assert_eq!(img.bytes, (400 * 200 + 200 * 100 + 100 * 50) * 4);
    }

    #[test]
    fn sync_requests_decode_inline_and_cache_errors() {
        set_sync(true);
        let now = Instant::now();
        let png: Arc<[u8]> = png_bytes(4, 4).into();
        let State::Ready { img, ready_at } = request(1001, &Input::Shared(png), false, now) else { panic!() };
        assert_eq!((img.width, img.height, ready_at), (4, 4, None));
        assert!(ready(1001).is_some());
        let bad = request(1002, &Input::Static(b"kaputt"), false, now);
        assert!(matches!(bad, State::Failed(ref e) if e.contains("unknown")));
        // Ein zweites Mal: aus dem Cache, ohne erneuten Versuch.
        assert!(matches!(request(1002, &Input::Static(b"kaputt"), false, now), State::Failed(_)));
        set_sync(false);
    }

    #[test]
    fn background_requests_arrive_via_poll() {
        let now = Instant::now();
        let png: &'static [u8] = Box::leak(png_bytes(6, 3).into_boxed_slice());
        assert!(matches!(request(2001, &Input::Static(png), false, now), State::Pending));
        let t0 = Instant::now();
        loop {
            if let State::Ready { img, ready_at } = request(2001, &Input::Static(png), false, Instant::now()) {
                assert_eq!((img.width, img.height), (6, 3));
                assert!(ready_at.is_some(), "im Hintergrund fertig geworden → wird eingeblendet");
                break;
            }
            assert!(t0.elapsed() < Duration::from_secs(10), "Hintergrund-Dekodierung hängt");
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    #[test]
    fn evicts_least_recently_used_over_budget() {
        let old = Instant::now() - Duration::from_secs(5);
        let img = |w: u32| {
            let px = vec![255; (w * w * 4) as usize];
            Arc::new(Decoded::new(decode::Frames {
                width: w,
                height: w,
                frames: vec![(px, 0)],
                loops: None,
                density: 1.0,
            }))
        };
        insert(3001, img(64));
        insert(3002, img(64));
        CACHE.with(|c| {
            let mut c = c.borrow_mut();
            c.slots.get_mut(&3001).unwrap().used = old;
            c.slots.get_mut(&3002).unwrap().used = old + Duration::from_secs(1);
        });
        let per = img(64).bytes;
        set_image_cache_budget(per * 2 + per / 2);
        insert(3003, img(64));
        assert!(ready(3001).is_none(), "ältestes Bild fliegt raus");
        assert!(ready(3002).is_some() && ready(3003).is_some());
        set_image_cache_budget(DEFAULT_IMAGE_BUDGET);
    }
}
