//! Toasts im **Sonner-Stil**: globale Warteschlange, gestapelte Karten unten rechts,
//! Feder-Ein- und -Ausblendung, Auto-Ausblenden mit Pause beim Hovern.
//!
//! ```ignore
//! toast("Termin angelegt");
//! toast_success("Gespeichert");
//! Toast::new("Datei gelöscht")
//!     .description("bericht.pdf wurde in den Papierkorb verschoben.")
//!     .action("Rückgängig", || restore())
//!     .show();
//! ```
//!
//! Der Stapel hängt sich beim ersten Toast von selbst über die App
//! ([`velt_ui::add_root_layer`]); einhängen muss man nichts.

use std::cell::Cell;
use std::time::{Duration, Instant};
use velt_core::{Color, Point, Signal, Spring};

use super::glyphs::{Glyph, glyph};
use super::{Action, focus_ring, no_tab, passive_layer};
use velt_ui::set_timeout;
use velt_ui::*;
use velt_ui::{Icon, icon};
use velt_ui::{Theme, theme};

/// Kennung eines Toasts (für [`dismiss_toast`] / [`update_toast`]).
pub type ToastId = u64;

/// Art eines Toasts – bestimmt Symbol und Farbe.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ToastKind {
    #[default]
    Default,
    Success,
    Error,
    Info,
    Warning,
    /// Mit Lade-Symbol; bleibt stehen, bis er per [`update_toast`] ersetzt oder geschlossen wird.
    Loading,
}

/// Inhalt eines Toasts (Builder). Anzeigen mit [`Toast::show`].
#[derive(Clone)]
pub struct Toast {
    kind: ToastKind,
    title: String,
    description: Option<String>,
    action: Option<(String, Action)>,
    /// `None` = bleibt, bis er geschlossen wird.
    duration: Option<Duration>,
}

const DEFAULT_DURATION: Duration = Duration::from_millis(4000);
/// Dauer der Ausblend-Animation, danach wird der Eintrag entfernt.
const EXIT: Duration = Duration::from_millis(340);
/// Mehr gleichzeitige Toasts → die ältesten gehen.
const MAX_TOASTS: usize = 5;
/// Im zusammengeklappten Stapel sichtbare Karten.
const STACKED: usize = 3;
const WIDTH: f32 = 356.0;
const GAP: f32 = 10.0;
/// Wie weit hintere Karten im Stapel herausschauen.
const PEEK: f32 = 13.0;

/// Where the toast stack sits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ToastPlacement {
    /// Sonner: bottom right, the newest in front, older cards peek out above.
    #[default]
    BottomRight,
    /// Desktop-app style (T3 Code, Linear): top right, cards slide in from the right edge,
    /// older ones peek out below.
    TopRight,
}

/// Look of the toast stack, for the whole app – set it once at start with
/// [`set_toaster_style`].
///
/// ```ignore
/// velt::kit::set_toaster_style(ToasterStyle::FLOATING);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ToasterStyle {
    pub placement: ToastPlacement,
    /// Distance from the window edge the stack hangs from (bottom or top) and from the right.
    pub inset: Point,
    /// Frosted glass (the popover color at 84 % over a blur) instead of the solid surface.
    pub glass: bool,
}

impl ToasterStyle {
    /// The default: Sonner's solid stack at the bottom right.
    pub const SONNER: ToasterStyle =
        ToasterStyle { placement: ToastPlacement::BottomRight, inset: Point::new(20.0, 20.0), glass: false };
    /// Glass cards at the top right, clear of a title bar (T3 Code: 84 pt down, 32 pt in).
    pub const FLOATING: ToasterStyle =
        ToasterStyle { placement: ToastPlacement::TopRight, inset: Point::new(32.0, 84.0), glass: true };
}

impl Default for ToasterStyle {
    fn default() -> Self {
        Self::SONNER
    }
}

thread_local! {
    static STYLE: Cell<ToasterStyle> = const { Cell::new(ToasterStyle::SONNER) };
}

/// Sets the look of every toast from now on (placement, inset, glass).
pub fn set_toaster_style(style: ToasterStyle) {
    STYLE.with(|s| s.set(style));
}

/// The current toast look.
pub fn toaster_style() -> ToasterStyle {
    STYLE.with(|s| s.get())
}

impl Toast {
    pub fn new(title: impl Into<String>) -> Self {
        Toast {
            kind: ToastKind::Default,
            title: title.into(),
            description: None,
            action: None,
            duration: Some(DEFAULT_DURATION),
        }
    }
    pub fn success(title: impl Into<String>) -> Self {
        Self::new(title).kind(ToastKind::Success)
    }
    pub fn error(title: impl Into<String>) -> Self {
        Self::new(title).kind(ToastKind::Error)
    }
    pub fn info(title: impl Into<String>) -> Self {
        Self::new(title).kind(ToastKind::Info)
    }
    pub fn warning(title: impl Into<String>) -> Self {
        Self::new(title).kind(ToastKind::Warning)
    }
    /// Lade-Toast (bleibt stehen, bis er ersetzt oder geschlossen wird).
    pub fn loading(title: impl Into<String>) -> Self {
        Self::new(title).kind(ToastKind::Loading).persistent()
    }
    pub fn kind(mut self, k: ToastKind) -> Self {
        self.kind = k;
        self
    }
    /// Zweite, gedämpfte Zeile.
    pub fn description(mut self, d: impl Into<String>) -> Self {
        self.description = Some(d.into());
        self
    }
    /// Aktions-Button rechts (z. B. „Rückgängig“); schließt den Toast nach dem Klick.
    #[track_caller]
    pub fn action<R>(mut self, label: impl Into<String>, f: impl Fn() -> R + 'static) -> Self {
        velt_ui::check_handler_return::<R>();
        self.action = Some((
            label.into(),
            std::rc::Rc::new(move || {
                f();
            }),
        ));
        self
    }
    /// Anzeigedauer (Standard: 4 s).
    pub fn duration(mut self, d: Duration) -> Self {
        self.duration = Some(d);
        self
    }
    /// Bleibt stehen, bis er geschlossen wird.
    pub fn persistent(mut self) -> Self {
        self.duration = None;
        self
    }
    /// In die globale Warteschlange stellen. Der Stapel erscheint von selbst über der App.
    pub fn show(self) -> ToastId {
        velt_ui::add_root_layer("velt-kit/toaster", || Some(toast_stack()));
        let now = velt_core::clock::now();
        let mut out = (0, None, Vec::new());
        queue().update(|q| out = q.push(self, now));
        let (id, timer, evicted) = out;
        if let Some(tm) = timer {
            schedule(tm);
        }
        for e in evicted {
            schedule_removal(e);
        }
        id
    }
}

/// Einfacher Toast.
pub fn toast(title: impl Into<String>) -> ToastId {
    Toast::new(title).show()
}

/// Erfolgs-Toast (grünes Häkchen).
pub fn toast_success(title: impl Into<String>) -> ToastId {
    Toast::success(title).show()
}

/// Fehler-Toast (rotes Symbol).
pub fn toast_error(title: impl Into<String>) -> ToastId {
    Toast::error(title).show()
}

/// Info-Toast.
pub fn toast_info(title: impl Into<String>) -> ToastId {
    Toast::info(title).show()
}

/// Warn-Toast.
pub fn toast_warning(title: impl Into<String>) -> ToastId {
    Toast::warning(title).show()
}

/// Lade-Toast; später mit [`update_toast`] in Erfolg/Fehler verwandeln.
pub fn toast_loading(title: impl Into<String>) -> ToastId {
    Toast::loading(title).show()
}

/// Inhalt eines sichtbaren Toasts ersetzen (Timer startet neu), z. B. Laden → Erfolg.
pub fn update_toast(id: ToastId, toast: Toast) {
    let mut timer = None;
    queue().update(|q| timer = q.replace(id, toast, velt_core::clock::now()));
    if let Some(tm) = timer {
        schedule(tm);
    }
}

/// Toast schließen (mit Ausblend-Animation).
pub fn dismiss_toast(id: ToastId) {
    let q = queue();
    if q.with(|q| q.is_active(id)) {
        q.update(|q| {
            q.dismiss(id);
        });
        schedule_removal(id);
    }
}

/// Alle Toasts schließen.
pub fn dismiss_all_toasts() {
    let ids: Vec<ToastId> = queue().with(|q| q.active().map(|e| e.id).collect());
    for id in ids {
        dismiss_toast(id);
    }
}

// ------------------------------------------------------------------ Warteschlange (reine Logik)

struct Entry {
    id: ToastId,
    toast: Toast,
    leaving: bool,
    /// Restlaufzeit (`None` = dauerhaft).
    remaining: Option<Duration>,
    /// Seit wann der Timer läuft (`None` = pausiert).
    started: Option<Instant>,
    /// Erhöht sich bei Pause/Ersetzen → alte Timer verfallen.
    epoch: u64,
}

/// Geplanter Timer: (Toast, Wartezeit, Epoche).
type Timer = (ToastId, Duration, u64);

#[derive(Default)]
pub(crate) struct ToastQueue {
    items: Vec<Entry>,
    next_id: ToastId,
    /// Maus über dem Stapel: Timer angehalten, Stapel aufgeklappt.
    paused: bool,
}

impl ToastQueue {
    fn push(&mut self, toast: Toast, now: Instant) -> (ToastId, Option<Timer>, Vec<ToastId>) {
        self.next_id += 1;
        let id = self.next_id;
        let remaining = toast.duration;
        let started = (!self.paused).then_some(now);
        self.items.push(Entry { id, toast, leaving: false, remaining, started, epoch: 0 });
        let timer = match (self.paused, remaining) {
            (false, Some(d)) => Some((id, d, 0)),
            _ => None,
        };
        let mut evicted = Vec::new();
        while self.active().count() > MAX_TOASTS {
            let Some(old) = self.active().next().map(|e| e.id) else { break };
            self.dismiss(old);
            evicted.push(old);
        }
        (id, timer, evicted)
    }

    fn replace(&mut self, id: ToastId, toast: Toast, now: Instant) -> Option<Timer> {
        let paused = self.paused;
        let e = self.items.iter_mut().find(|e| e.id == id && !e.leaving)?;
        e.remaining = toast.duration;
        e.toast = toast;
        e.epoch += 1;
        e.started = (!paused).then_some(now);
        match (paused, e.remaining) {
            (false, Some(d)) => Some((id, d, e.epoch)),
            _ => None,
        }
    }

    fn active(&self) -> impl Iterator<Item = &Entry> {
        self.items.iter().filter(|e| !e.leaving)
    }

    fn is_active(&self, id: ToastId) -> bool {
        self.active().any(|e| e.id == id)
    }

    /// Als „geht“ markieren. `true`, wenn sich etwas geändert hat.
    fn dismiss(&mut self, id: ToastId) -> bool {
        match self.items.iter_mut().find(|e| e.id == id && !e.leaving) {
            Some(e) => {
                e.leaving = true;
                true
            }
            None => false,
        }
    }

    fn remove(&mut self, id: ToastId) {
        self.items.retain(|e| e.id != id);
        if self.items.is_empty() {
            self.paused = false;
        }
    }

    /// Timer feuert: nur gültig, wenn Epoche passt und nicht pausiert.
    fn can_expire(&self, id: ToastId, epoch: u64) -> bool {
        self.active().any(|e| e.id == id && e.epoch == epoch && e.started.is_some())
    }

    fn pause(&mut self, now: Instant) {
        if self.paused {
            return;
        }
        self.paused = true;
        for e in self.items.iter_mut().filter(|e| !e.leaving) {
            if let (Some(rem), Some(st)) = (e.remaining, e.started) {
                e.remaining = Some(rem.saturating_sub(now.duration_since(st)).max(Duration::from_millis(600)));
            }
            e.started = None;
            e.epoch += 1;
        }
    }

    fn resume(&mut self, now: Instant) -> Vec<Timer> {
        if !self.paused {
            return Vec::new();
        }
        self.paused = false;
        let mut timers = Vec::new();
        for e in self.items.iter_mut().filter(|e| !e.leaving) {
            e.started = Some(now);
            e.epoch += 1;
            if let Some(rem) = e.remaining {
                timers.push((e.id, rem, e.epoch));
            }
        }
        timers
    }
}

thread_local! {
    static QUEUE: Cell<Option<Signal<ToastQueue>>> = const { Cell::new(None) };
}

/// Globale Warteschlange (lebt so lange wie der UI-Thread – Timer greifen nie ins Leere).
fn queue() -> Signal<ToastQueue> {
    QUEUE.with(|q| match q.get() {
        Some(s) => s,
        None => {
            let s = Signal::new(ToastQueue::default());
            q.set(Some(s));
            s
        }
    })
}

fn schedule((id, after, epoch): Timer) {
    set_timeout(after, move || {
        let q = queue();
        if q.with(|q| q.can_expire(id, epoch)) {
            q.update(|q| {
                q.dismiss(id);
            });
            schedule_removal(id);
        }
    });
}

fn schedule_removal(id: ToastId) {
    set_timeout(EXIT, move || queue().update(|q| q.remove(id)));
}

fn set_hover(h: bool) {
    let q = queue();
    if q.with(|q| q.paused == h || q.items.is_empty()) {
        return;
    }
    let now = velt_core::clock::now();
    let mut timers = Vec::new();
    q.update(|q| {
        if h {
            q.pause(now);
        } else {
            timers = q.resume(now);
        }
    });
    for tm in timers {
        schedule(tm);
    }
}

// ------------------------------------------------------------------ Darstellung

/// Geschätzte Zeilenzahl eines Textes bei `width` pt Breite (für feste Kartenhöhen im Stapel).
fn est_lines(s: &str, width: f32, char_w: f32) -> usize {
    let per_line = (width / char_w).floor().max(8.0) as usize;
    let mut lines = 0usize;
    for para in s.split('\n') {
        let mut cur = 0usize;
        let mut n = 1usize;
        for word in para.split_whitespace() {
            let w = word.chars().count();
            if cur > 0 && cur + 1 + w > per_line {
                n += 1;
                cur = w;
            } else {
                cur += if cur > 0 { w + 1 } else { w };
            }
        }
        lines += n;
    }
    lines.clamp(1, 3)
}

/// Feste Kartenhöhe (Sonner-artig: alle Karten im Stapel bekommen die Höhe der vordersten).
fn toast_height(t: &Toast) -> f32 {
    let Some(d) = &t.description else { return 52.0 };
    let mut text_w = WIDTH - 28.0 - 31.0;
    if t.kind != ToastKind::Default {
        text_w -= 27.0;
    }
    if let Some((lbl, _)) = &t.action {
        text_w -= lbl.chars().count() as f32 * 6.8 + 20.0 + 10.0;
    }
    let lines = est_lines(d, text_w.max(120.0), 6.35) as f32;
    (28.0 + 18.0 + 2.0 + lines * 17.5).ceil()
}

fn kind_icon(kind: ToastKind, t: Theme) -> Option<Element> {
    Some(match kind {
        ToastKind::Default => return None,
        ToastKind::Success => icon(Icon::CheckCircle).icon_size(16.0).color(t.success),
        ToastKind::Error => glyph(Glyph::CircleX, 16.0, t.destructive),
        ToastKind::Info => icon(Icon::Info).icon_size(16.0).color(t.info),
        ToastKind::Warning => icon(Icon::AlertTriangle).icon_size(16.0).color(t.warning),
        ToastKind::Loading => velt_ui::widgets::spinner(16.0),
    })
}

fn toast_card(id: ToastId, toast: &Toast, t: Theme, content: bool) -> Element {
    let close = {
        let (hover, fg) = (t.accent, t.accent_foreground);
        let b = stack()
            .square(22.0)
            .center()
            .squircle(t.radius_sm().max(5.0))
            .color(t.muted_foreground)
            .bg(Color::TRANSPARENT)
            .transition(Spring::SNAPPY)
            .hover(move |v| v.bg(hover).color(fg))
            .active(|v| v.scale(0.92))
            .on_click(move |_| dismiss_toast(id))
            .tooltip(crate::tr("kit.close"))
            .child(icon(Icon::X).icon_size(13.0));
        focus_ring(b, t)
    };
    let action = toast.action.clone().map(|(lbl, f)| {
        let hover = t.primary.fade(0.88);
        let b = row()
            .h(26.0)
            .px(10.0)
            .center()
            .squircle(t.radius_sm().max(5.0))
            .bg(t.primary)
            .color(t.primary_foreground)
            .transition(Spring::SNAPPY)
            .hover(move |v| v.bg(hover))
            .active(|v| v.scale(0.96))
            .on_click(move |_| {
                f();
                dismiss_toast(id);
            })
            .child(text(lbl).font_size(12.0).medium().nowrap());
        focus_ring(b, t)
    });
    let body = col()
        .grow(1.0)
        .gap(2.0)
        .child(text(toast.title.clone()).font_size(13.0).semibold().line_height(1.35).truncate())
        .child_opt(
            toast.description.clone().map(|d| text(d).font_size(12.5).line_height(1.4).color(t.muted_foreground)),
        );
    row()
        .w_full()
        .h_full()
        .px(14.0)
        .gap(11.0)
        .items_center()
        .opacity(if content { 1.0 } else { 0.0 })
        .transition(Spring::SNAPPY)
        .child_opt(kind_icon(toast.kind, t))
        .child(body)
        .child_opt(action)
        .child(close)
}

/// Früher der Stapel aller Toasts zum Einhängen an der Wurzel. Toasts erscheinen jetzt von
/// selbst; `toaster()` liefert nur noch ein leeres, verstecktes Element.
#[deprecated(since = "0.2.0", note = "toasts now appear on their own; remove `.child(toaster())`")]
pub fn toaster() -> Element {
    div().hidden(true)
}

/// Stapel aller Toasts (hängt als Ebene über der App, siehe [`Toast::show`]).
/// Zusammengeklappt wie Sonner; beim Hovern fächert der Stapel auf und alle Timer pausieren.
fn toast_stack() -> Element {
    let q = queue();
    let t = theme();
    let style = toaster_style();
    let top = style.placement == ToastPlacement::TopRight;
    // Away from the edge the stack hangs from: up for the bottom stack, down for the top one.
    let away = if top { 1.0 } else { -1.0 };
    let (entries, expanded): (Vec<(ToastId, Toast, bool)>, bool) =
        q.with(|q| (q.items.iter().map(|e| (e.id, e.toast.clone(), e.leaving)).collect(), q.paused));
    if entries.is_empty() {
        return div().hidden(true);
    }
    let heights: Vec<f32> = entries.iter().map(|(_, toast, _)| toast_height(toast)).collect();
    let n = entries.len();
    // Position von vorne (0 = neueste): aktive zählen untereinander, gehende behalten ihren Platz.
    let mut front_idx = vec![0usize; n];
    let mut k_active = 0usize;
    for i in (0..n).rev() {
        if entries[i].2 {
            front_idx[i] = k_active;
        } else {
            front_idx[i] = k_active;
            k_active += 1;
        }
    }
    let active_count = k_active;
    let front = (0..n).rev().find(|&i| !entries[i].2).unwrap_or(n - 1);
    let front_h = heights[front];
    // Aufgeklappt: kumulierte Versätze der aktiven Karten von unten.
    let mut exp_off = vec![0.0f32; n];
    let mut acc = 0.0f32;
    for i in (0..n).rev() {
        exp_off[i] = acc;
        if !entries[i].2 {
            acc += heights[i] + GAP;
        }
    }
    let stack_h =
        if expanded { (acc - GAP).max(front_h) } else { front_h + PEEK * (active_count.clamp(1, STACKED) - 1) as f32 };

    // The top stack glides in without overshoot (T3: 500 ms, cubic-bezier(.22, 1, .36, 1)).
    let spring = if top { Spring::new(0.42, 1.0) } else { Spring::new(0.34, 0.86) };
    let cards = entries.iter().enumerate().map(|(i, (id, toast, leaving))| {
        let idx = front_idx[i];
        let (oy, sc, h, content, op) = if expanded {
            (away * exp_off[i], 1.0, heights[i], true, 1.0)
        } else {
            let k = idx.min(STACKED) as f32;
            let visible = idx < STACKED;
            (
                away * PEEK * k,
                1.0 - 0.05 * k,
                if idx == 0 { heights[i] } else { front_h },
                idx == 0,
                if visible { 1.0 } else { 0.0 },
            )
        };
        // Leaving: the bottom stack sinks, the top one slides back out to the right.
        let (ox, oy, op, sc) = match (*leaving, top) {
            (true, false) => (0.0, oy + 10.0, 0.0, sc * 0.96),
            (true, true) => (24.0, oy, 0.0, sc),
            (false, _) => (0.0, oy, op, sc),
        };
        let card = stack().key(*id).name("Toast").w(WIDTH).h(h).color(t.popover_foreground).squircle(t.radius_lg());
        let card = if style.glass {
            let shade = Color::BLACK.fade(if t.dark_t > 0.5 { 0.45 } else { 0.25 });
            card.glass(t.popover.fade(0.84))
                .hairline(t.foreground.fade(0.1))
                .shadows([Shadow::new(shade, 0.0, 20.0, 25.0, -5.0), Shadow::new(shade, 0.0, 8.0, 10.0, -6.0)])
        } else {
            card.bg(t.popover).hairline(t.elevated_border()).shadows(t.shadow_lg())
        };
        card.clip()
            .opaque()
            .offset(ox, oy)
            .scale(sc)
            .opacity(op)
            .animate_layout(spring)
            .enter(if top {
                Enter { opacity: 0.0, scale: 1.0, offset: Point::new(WIDTH * 0.25, 0.0) }
            } else {
                Enter { opacity: 0.0, scale: 1.0, offset: Point::new(0.0, 26.0) }
            })
            .child(toast_card(*id, toast, t, content))
    });
    let pile = stack()
        .name("Toaster")
        .w(WIDTH)
        .h(stack_h)
        .when(top, |p| p.items_start())
        .when(!top, |p| p.items_end())
        .on_hover(set_hover)
        .children(cards);
    let layer = col().full().pr(style.inset.x).items_end();
    let layer = if top { layer.pt(style.inset.y) } else { layer.pb(style.inset.y).justify_end() };
    passive_layer(no_tab(layer.child(pile)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t0() -> Instant {
        Instant::now()
    }

    #[test]
    fn toaster_style_defaults_to_sonner_and_can_float() {
        assert_eq!(toaster_style(), ToasterStyle::SONNER);
        assert_eq!(ToasterStyle::default().placement, ToastPlacement::BottomRight);
        set_toaster_style(ToasterStyle::FLOATING);
        let s = toaster_style();
        assert_eq!(s.placement, ToastPlacement::TopRight);
        assert!(s.glass);
        assert_eq!((s.inset.x, s.inset.y), (32.0, 84.0));
        set_toaster_style(ToasterStyle::SONNER);
    }

    #[test]
    fn push_dismiss_remove() {
        let mut q = ToastQueue::default();
        let now = t0();
        let (a, ta, _) = q.push(Toast::new("A"), now);
        let (b, _, _) = q.push(Toast::success("B").description("x"), now);
        assert_eq!((a, b), (1, 2));
        assert_eq!(ta, Some((1, DEFAULT_DURATION, 0)));
        assert!(q.dismiss(a));
        assert!(!q.dismiss(a), "zweimal schließen ändert nichts");
        assert_eq!(q.active().count(), 1);
        q.remove(a);
        assert_eq!(q.items.len(), 1);
        assert!(q.is_active(b));
    }

    #[test]
    fn persistent_and_loading_have_no_timer() {
        let mut q = ToastQueue::default();
        let (_, t1, _) = q.push(Toast::loading("…"), t0());
        let (_, t2, _) = q.push(Toast::new("x").persistent(), t0());
        assert!(t1.is_none() && t2.is_none());
    }

    #[test]
    fn oldest_are_evicted_beyond_max() {
        let mut q = ToastQueue::default();
        let mut evicted = Vec::new();
        for i in 0..(MAX_TOASTS + 2) {
            let (_, _, ev) = q.push(Toast::new(format!("{i}")), t0());
            evicted.extend(ev);
        }
        assert_eq!(evicted, vec![1, 2]);
        assert_eq!(q.active().count(), MAX_TOASTS);
    }

    #[test]
    fn pause_invalidates_timers_and_resume_reschedules() {
        let mut q = ToastQueue::default();
        let now = t0();
        let (id, timer, _) = q.push(Toast::new("A").duration(Duration::from_secs(4)), now);
        let (_, _, epoch) = timer.unwrap();
        assert!(q.can_expire(id, epoch));
        q.pause(now + Duration::from_secs(1));
        assert!(!q.can_expire(id, epoch), "pausiert → alter Timer verfällt");
        let timers = q.resume(now + Duration::from_secs(5));
        assert_eq!(timers.len(), 1);
        let (tid, rem, ep2) = timers[0];
        assert_eq!(tid, id);
        assert_eq!(rem, Duration::from_secs(3), "Restzeit bleibt beim Pausieren erhalten");
        assert!(q.can_expire(id, ep2));
    }

    #[test]
    fn push_while_paused_waits_for_resume() {
        let mut q = ToastQueue::default();
        q.push(Toast::new("A"), t0());
        q.pause(t0());
        let (_, timer, _) = q.push(Toast::new("B"), t0());
        assert!(timer.is_none());
        assert_eq!(q.resume(t0()).len(), 2);
    }

    #[test]
    fn replace_restarts_timer() {
        let mut q = ToastQueue::default();
        let (id, _, _) = q.push(Toast::loading("Lädt"), t0());
        let tm = q.replace(id, Toast::success("Fertig"), t0()).unwrap();
        assert_eq!(tm.0, id);
        assert_eq!(tm.2, 1);
        assert!(q.can_expire(id, 1));
        assert!(!q.can_expire(id, 0));
    }

    #[test]
    fn queue_empty_resets_pause() {
        let mut q = ToastQueue::default();
        let (id, _, _) = q.push(Toast::new("A"), t0());
        q.pause(t0());
        q.dismiss(id);
        q.remove(id);
        assert!(!q.paused);
    }

    #[test]
    fn line_estimate_and_heights() {
        assert_eq!(est_lines("kurz", 260.0, 6.35), 1);
        let long = "Das ist eine deutlich längere Beschreibung, die über mehrere Zeilen umbrechen muss.";
        assert!(est_lines(long, 200.0, 6.35) >= 2);
        assert_eq!(toast_height(&Toast::new("A")), 52.0);
        assert!(toast_height(&Toast::new("A").description("B")) > 52.0);
    }
}
