//! Zustandsabbild für Devtools: benannte Signals (`expose`), `use_state`-Hooks mit Aufrufstelle
//! und übrige lebende Signals – soweit ihr Typ darstellbar ist. Werte, die an ein Passwortfeld
//! gebunden sind oder deren Name nach Geheimnis klingt, werden maskiert.

use std::any::Any;
use std::cell::RefCell;
use std::fmt::Debug;
use std::panic::Location;
use velt_core::{Color, FxHashMap, Point, Rect, Signal, Size};

type Reader = Box<dyn Fn() -> Option<String>>;

struct Exposed {
    name: String,
    signal: u32,
    type_name: &'static str,
    read: Reader,
}

/// (Signal-Index, Typname, Wert) eines Hook-Slots.
pub(crate) type HookInspect = fn(&dyn Any) -> Option<(u32, &'static str, Option<String>)>;

thread_local! {
    static EXPOSED: RefCell<Vec<Exposed>> = const { RefCell::new(Vec::new()) };
    /// Hook-Schlüssel → (Aufrufstelle, Leser). Wird nur beim *Anlegen* eines Hooks befüllt.
    static HOOK_SITES: RefCell<FxHashMap<u64, (&'static Location<'static>, HookInspect)>> =
        RefCell::new(FxHashMap::default());
}

/// Macht ein Signal unter einem Namen in den Devtools sichtbar (`state`-Befehl, MCP `velt_command`).
///
/// ```ignore
/// let count = Signal::new(0);
/// velt::ui::devtools::expose("count", count);
/// ```
/// Kostet nur einen Eintrag in einer kleinen Liste; erneuter Aufruf mit gleichem Namen ersetzt ihn.
pub fn expose<T: Debug + 'static>(name: &str, signal: Signal<T>) {
    let idx = signal.debug_index();
    EXPOSED.with(|e| {
        let mut e = e.borrow_mut();
        if e.iter().any(|x| x.name == name && x.signal == idx) {
            return;
        }
        e.retain(|x| x.name != name);
        // Freigegebene Signals (veraltetes Handle) zeigen nichts statt abzubrechen.
        let read: Reader = Box::new(move || {
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| signal.try_with(|v| format!("{v:?}"))))
                .ok()
                .flatten()
        });
        e.push(Exposed { name: name.to_string(), signal: idx, type_name: std::any::type_name::<T>(), read });
    });
}

/// Von `use_state` beim Anlegen eines Hooks gerufen.
pub(crate) fn note_hook<T: 'static>(key: u64, site: &'static Location<'static>, live: usize) {
    HOOK_SITES.with(|h| {
        let mut h = h.borrow_mut();
        h.insert(key, (site, inspect_hook::<T> as HookInspect));
        // Verwaiste Einträge (Komponente verschwunden) gelegentlich abräumen.
        if h.len() > 2 * live + 64 {
            let live_keys = crate::component::live_hook_keys();
            h.retain(|k, _| live_keys.contains(k));
        }
    });
}

/// Leser für einen `use_state`-Slot vom Typ `Signal<T>`.
pub(crate) fn inspect_hook<T: 'static>(v: &dyn Any) -> Option<(u32, &'static str, Option<String>)> {
    let s = v.downcast_ref::<Signal<T>>()?;
    let value =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| s.try_with(|x| describe_value(x as &dyn Any))))
            .ok()
            .flatten()
            .flatten()
            .map(|(_, v)| v);
    Some((s.debug_index(), std::any::type_name::<T>(), value))
}

/// Klingt der Name nach einem Geheimnis?
pub fn secret_name(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    ["password", "passwort", "secret", "geheim", "token", "api_key", "apikey", "api-key", "credential", "private"]
        .iter()
        .any(|w| n.contains(w))
}

const MASK: &str = "<verborgen>";
const MAX_LEN: usize = 200;

fn clip(s: String) -> String {
    if s.chars().count() > MAX_LEN {
        let mut t: String = s.chars().take(MAX_LEN).collect();
        t.push('…');
        t
    } else {
        s
    }
}

/// Darstellung bekannter Typen ohne `Debug`-Schranke: (Typname, Wert).
pub fn describe_value(v: &dyn Any) -> Option<(&'static str, String)> {
    macro_rules! try_types {
        ($($t:ty),*) => {$(
            if let Some(x) = v.downcast_ref::<$t>() {
                return Some((stringify!($t), clip(format!("{x:?}"))));
            }
        )*};
    }
    try_types!(
        i8,
        i16,
        i32,
        i64,
        i128,
        isize,
        u8,
        u16,
        u32,
        u64,
        u128,
        usize,
        f32,
        f64,
        bool,
        char,
        String,
        &'static str,
        Option<String>,
        Option<&'static str>,
        Option<bool>,
        Option<i32>,
        Option<i64>,
        Option<u32>,
        Option<u64>,
        Option<usize>,
        Option<f32>,
        Option<f64>,
        Vec<String>,
        Vec<&'static str>,
        Vec<bool>,
        Vec<i32>,
        Vec<i64>,
        Vec<u32>,
        Vec<u64>,
        Vec<usize>,
        Vec<f32>,
        Vec<f64>,
        Point,
        Size,
        Rect,
        Color,
        (i32, i32),
        (f32, f32),
        std::collections::HashSet<String>,
        std::collections::BTreeSet<String>
    );
    None
}

/// Benannte Signals (`expose`): `(Name, Signal-Index, Typ, Wert)`; `secure` sagt, welche Signals
/// an Passwortfelder gebunden sind.
pub(crate) fn exposed_snapshot(secure: &dyn Fn(u32) -> bool) -> Vec<(String, u32, &'static str, String)> {
    EXPOSED.with(|e| {
        e.borrow()
            .iter()
            .map(|x| {
                let value = if secure(x.signal) || secret_name(&x.name) {
                    MASK.to_string()
                } else {
                    (x.read)().map(clip).unwrap_or_else(|| "<nicht lesbar – freigegeben?>".into())
                };
                (x.name.clone(), x.signal, x.type_name, value)
            })
            .collect()
    })
}

/// Lebende Hooks mit Aufrufstelle: `(Datei:Zeile:Spalte, Signal-Index, Typ, Wert)`.
pub(crate) fn hooks_snapshot(secure: &dyn Fn(u32) -> bool) -> Vec<(String, u32, &'static str, Option<String>)> {
    let sites: Vec<(u64, &'static Location<'static>, HookInspect)> =
        HOOK_SITES.with(|h| h.borrow().iter().map(|(k, (s, f))| (*k, *s, *f)).collect());
    let mut out = Vec::new();
    crate::component::for_each_hook(&mut |key, value| {
        if let Some((_, site, inspect)) = sites.iter().find(|(k, _, _)| *k == key)
            && let Some((idx, ty, val)) = inspect(value)
        {
            let val = if secure(idx) { Some(MASK.to_string()) } else { val };
            out.push((format!("{}:{}:{}", site.file(), site.line(), site.column()), idx, ty, val));
        }
    });
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn describes_common_types() {
        assert_eq!(describe_value(&42i32), Some(("i32", "42".into())));
        assert_eq!(describe_value(&String::from("hi")), Some(("String", "\"hi\"".into())));
        assert_eq!(describe_value(&vec![1u32, 2]), Some(("Vec<u32>", "[1, 2]".into())));
        struct Opaque;
        assert_eq!(describe_value(&Opaque), None);
        let long = "x".repeat(500);
        assert!(describe_value(&long).unwrap().1.ends_with('…'));
    }

    #[test]
    fn expose_and_mask() {
        let n = Signal::new(3i32);
        let pw = Signal::new(String::from("geheim"));
        let token = Signal::new(String::from("abc"));
        expose("count", n);
        expose("login", pw);
        expose("api_token", token);
        expose("count", n); // doppelt: kein zweiter Eintrag
        let pw_idx = pw.debug_index();
        let snap = exposed_snapshot(&|i| i == pw_idx);
        let get = |name: &str| snap.iter().find(|x| x.0 == name).map(|x| x.3.clone());
        assert_eq!(get("count").as_deref(), Some("3"));
        assert_eq!(get("login").as_deref(), Some(MASK), "an Passwortfeld gebunden");
        assert_eq!(get("api_token").as_deref(), Some(MASK), "Name klingt nach Geheimnis");
        assert_eq!(snap.iter().filter(|x| x.0 == "count").count(), 1);
    }
}
