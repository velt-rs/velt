//! Zeitraum: [`DateRange`], [`calendar_range`] (zwei Monate nebeneinander, Band zwischen Start
//! und Ende, Vorschau beim Überfahren) und [`date_range_picker`] (Feld mit Popover und Vorgaben
//! wie „Letzte 7 Tage“). Tastatur nach Klick: ←→↑↓ Tag/Woche, Bild↑/↓ Monat, Enter wählt.
//!
//! ```ignore
//! let range = use_state(|| None::<DateRange>);
//! date_range_picker(range, "Zeitraum wählen")
//! ```

use velt_core::{Color, Corners, Signal, Spring};

use super::date::{Date, month_label, weekday_label};
use super::glyphs::{Glyph, glyph};
use super::pickers::field_trigger;
use super::{
    Action, POP_IN, claim_keys, dismiss_layer, ghost_square, keyboard_focus, modal_anchored, owns_keys, surface,
};
use velt_ui::Placement;
use velt_ui::*;
use velt_ui::{Icon, icon};
use velt_ui::{Key, KeyEvent};
use velt_ui::{Theme, theme};
use velt_ui::{use_id, use_state};

/// Geschlossener Zeitraum `start ..= end` (`start <= end`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DateRange {
    pub start: Date,
    pub end: Date,
}

impl DateRange {
    /// Zeitraum aus zwei Daten in beliebiger Reihenfolge.
    pub fn new(a: Date, b: Date) -> Self {
        if a <= b { DateRange { start: a, end: b } } else { DateRange { start: b, end: a } }
    }
    /// Anzahl Tage inklusive beider Enden.
    pub fn days(self) -> i64 {
        self.end.to_days() - self.start.to_days() + 1
    }
    pub fn contains(self, d: Date) -> bool {
        self.start <= d && d <= self.end
    }
    /// „1. – 14. Dezember 2026“-artig: Kurzform beider Enden.
    pub fn format_short(self) -> String {
        if self.start == self.end {
            self.start.format_short()
        } else {
            format!("{} – {}", self.start.format_short(), self.end.format_short())
        }
    }
    /// Langform beider Enden.
    pub fn format_long(self) -> String {
        if self.start == self.end {
            self.start.format_long()
        } else {
            format!("{} – {}", self.start.format_long(), self.end.format_long())
        }
    }
}

/// Klick auf `d`: erster Klick setzt den Anker (Ein-Tages-Zeitraum), zweiter schließt den Zeitraum.
/// Rückgabe: (neuer Zeitraum, neuer Anker, fertig?).
pub(crate) fn range_click(anchor: Option<Date>, d: Date) -> (Option<DateRange>, Option<Date>, bool) {
    match anchor {
        None => (Some(DateRange::new(d, d)), Some(d), false),
        Some(a) => (Some(DateRange::new(a, d)), None, true),
    }
}

/// Angezeigter Zeitraum: während der Auswahl die Vorschau vom Anker bis zum Zeiger.
pub(crate) fn shown_range(sel: Option<DateRange>, anchor: Option<Date>, hover: Option<Date>) -> Option<DateRange> {
    match (anchor, hover) {
        (Some(a), Some(h)) => Some(DateRange::new(a, h)),
        _ => sel,
    }
}

const CELL: f32 = 34.0;

#[derive(Clone, Copy)]
struct RangeState {
    range: Signal<Option<DateRange>>,
    view: Signal<Date>,
    anchor: Signal<Option<Date>>,
    hover: Signal<Option<Date>>,
    focus: Signal<Option<Date>>,
    owner: u64,
}

impl RangeState {
    #[track_caller]
    fn new(range: Signal<Option<DateRange>>) -> Self {
        RangeState {
            range,
            view: use_state(|| range.get().map(|r| r.start).unwrap_or_else(Date::today).first_of_month()),
            anchor: use_state(|| None),
            hover: use_state(|| None),
            focus: use_state(|| None),
            owner: use_id(),
        }
    }

    /// Klick/Enter auf einen Tag. `true` = Zeitraum fertig.
    fn pick(self, d: Date) -> bool {
        let (r, a, done) = range_click(self.anchor.get(), d);
        self.range.set(r);
        self.anchor.set(a);
        self.hover.set(None);
        done
    }
}

fn month_view(
    st: RangeState,
    month: Date,
    nav_prev: bool,
    nav_next: bool,
    on_done: Option<Action>,
    t: Theme,
) -> Element {
    let shown = shown_range(st.range.get(), st.anchor.get(), st.hover.get());
    let foc = st.focus.get();
    let today = Date::today();
    let owner = st.owner;
    let view = st.view;
    let nav = |show: bool, prev: bool| -> Element {
        if !show {
            return div().square(28.0);
        }
        ghost_square(28.0, icon(if prev { Icon::ChevronLeft } else { Icon::ChevronRight }).icon_size(15.0), t)
            .tooltip(crate::tr(if prev { "kit.prev_month" } else { "kit.next_month" }))
            .on_click(move |_| {
                claim_keys(owner);
                view.update(|d| *d = d.add_months(if prev { -1 } else { 1 }));
            })
    };
    let header = row()
        .w(CELL * 7.0)
        .items_center()
        .justify_between()
        .child(nav(nav_prev, true))
        .child(text(format!("{} {}", month_label(month.month), month.year)).font_size(13.5).medium().nowrap())
        .child(nav(nav_next, false));
    let weekdays = row().children((0..7).map(|w| {
        stack().w(CELL).h(24.0).center().child(text(weekday_label(w)).font_size(11.5).color(t.muted_foreground))
    }));
    let grid = Date::month_grid(month.year, month.month);
    let r = t.radius_md().max(6.0);
    let weeks = col().gap(2.0).children(grid.chunks(7).map(|week| {
        row().children(week.iter().map(|&d| {
            let inside = d.same_month(month);
            if !inside {
                return stack().square(CELL);
            }
            let in_range = shown.is_some_and(|s| s.contains(d));
            let is_start = shown.is_some_and(|s| s.start == d);
            let is_end = shown.is_some_and(|s| s.end == d);
            let edge = is_start || is_end;
            // Band: an Zeitraum- und Wochen-/Monatsgrenzen gerundet.
            let last_day = d.day == Date::days_in_month(d.year, d.month);
            let round_l = is_start || d.weekday() == 0 || d.day == 1;
            let round_r = is_end || d.weekday() == 6 || last_day;
            let band = div().full().bg(if in_range { t.accent } else { Color::TRANSPARENT }).radii(Corners::new(
                if round_l { r } else { 0.0 },
                if round_r { r } else { 0.0 },
                if round_r { r } else { 0.0 },
                if round_l { r } else { 0.0 },
            ));
            let (bg, fg) = if edge {
                (t.primary, t.primary_foreground)
            } else if in_range {
                (Color::TRANSPARENT, t.accent_foreground)
            } else if d == today {
                (t.muted, t.foreground)
            } else {
                (Color::TRANSPARENT, t.foreground)
            };
            let hover_bg = if edge { t.primary } else { t.accent };
            let done = on_done.clone();
            let day = stack()
                .square(CELL)
                .center()
                .squircle(r)
                .bg(bg)
                .color(fg)
                .transition(Spring::SNAPPY)
                .hover(move |v| v.bg(hover_bg))
                .active(|v| v.scale(0.94))
                .when(foc == Some(d), |c| c.ring(2.0, t.ring.fade(0.55)))
                .cursor(Cursor::Pointer)
                .on_hover(move |h| {
                    if h && st.anchor.get().is_some() {
                        st.hover.set_if_changed(Some(d));
                    }
                })
                .on_click(move |_| {
                    claim_keys(owner);
                    st.focus.set(None);
                    if st.pick(d)
                        && let Some(f) = &done
                    {
                        f();
                    }
                })
                .no_focus()
                .role(Role::Button)
                .aria_label(d.format_long())
                .aria_selected(in_range)
                .child(text(d.day.to_string()).font_size(12.5).tabular().weight(if edge { 600 } else { 400 }));
            stack().square(CELL).child(band).child(day)
        }))
    }));
    col().gap(10.0).child(header).child(col().gap(4.0).child(weekdays).child(weeks))
}

fn range_key(k: &KeyEvent, st: RangeState, on_done: &Option<Action>) -> bool {
    let base = st.focus.get().or(st.anchor.get()).or(st.range.get().map(|r| r.end)).unwrap_or_else(Date::today);
    let next = match k.key {
        Key::Left => base.add_days(-1),
        Key::Right => base.add_days(1),
        Key::Up => base.add_days(-7),
        Key::Down => base.add_days(7),
        Key::PageUp => base.add_months(-1),
        Key::PageDown => base.add_months(1),
        Key::Enter | Key::Space => {
            if st.pick(base)
                && let Some(f) = on_done
            {
                f();
            }
            return true;
        }
        Key::Escape if st.anchor.get().is_some() => {
            st.anchor.set(None);
            st.hover.set(None);
            return true;
        }
        _ => return false,
    };
    st.focus.set(Some(next));
    if st.anchor.get().is_some() {
        st.hover.set(Some(next));
    }
    let v = st.view.get();
    // Zwei Monate sichtbar: nur blättern, wenn der Fokus beide verlässt.
    if next < v {
        st.view.set(next.first_of_month());
    } else if next > v.add_months(1).add_months(1).add_days(-1) {
        st.view.set(next.first_of_month().add_months(-1));
    }
    true
}

fn two_months(st: RangeState, on_done: Option<Action>, t: Theme) -> Element {
    let v = st.view.get();
    row().gap(20.0).items_start().child(month_view(st, v, true, false, on_done.clone(), t)).child(month_view(
        st,
        v.add_months(1),
        false,
        true,
        on_done,
        t,
    ))
}

/// Kalender für Zeiträume: zwei Monate, erster Klick Start, zweiter Ende (mit Vorschau).
#[track_caller]
pub fn calendar_range(range: Signal<Option<DateRange>>) -> Element {
    let st = RangeState::new(range);
    let t = theme();
    let owner = st.owner;
    let el = col()
        .p(12.0)
        .bg(t.card)
        .color(t.card_foreground)
        .squircle(t.radius_lg())
        .hairline(t.border)
        .shadows(t.shadow_xs())
        .name("CalendarRange")
        .role(Role::Group)
        .aria_label(crate::tr("kit.date_range"))
        .on_key(move |k| owns_keys(owner) && range_key(k, st, &None))
        .child(two_months(st, None, t));
    keyboard_focus(el, owner, t)
}

/// Vorgaben im Popover: (i18n-Schlüssel, Zeitraum relativ zu heute).
fn presets(today: Date) -> Vec<(String, DateRange)> {
    vec![
        (crate::tr("kit.range_today"), DateRange::new(today, today)),
        (crate::tr("kit.range_7"), DateRange::new(today.add_days(-6), today)),
        (crate::tr("kit.range_30"), DateRange::new(today.add_days(-29), today)),
        (crate::tr("kit.range_month"), DateRange::new(today.first_of_month(), today)),
        (
            crate::tr("kit.range_last_month"),
            DateRange::new(today.first_of_month().add_months(-1), today.first_of_month().add_days(-1)),
        ),
    ]
}

/// Zeitraum-Feld mit Popover (shadcn Date Range Picker) samt Vorgaben.
#[track_caller]
pub fn date_range_picker(range: Signal<Option<DateRange>>, placeholder: &str) -> Element {
    let open = use_state(|| false);
    let st = RangeState::new(range);
    let t = theme();
    let cur = range.get();
    let trigger = field_trigger(t)
        .w(280.0)
        .name("DateRangePicker")
        .on_click(move |_| {
            if !open.get() {
                st.view.set(st.range.get().map(|r| r.start).unwrap_or_else(Date::today).first_of_month());
                st.anchor.set(None);
                st.hover.set(None);
                st.focus.set(None);
            }
            open.toggle();
        })
        .role(Role::ComboBox)
        .aria_label(crate::tr("kit.date_range"))
        .aria_value(cur.map(DateRange::format_long).unwrap_or_default())
        .aria_expanded(open.get())
        .child(glyph(Glyph::Calendar, 15.0, t.muted_foreground))
        .child(
            text(cur.map(DateRange::format_short).unwrap_or_else(|| placeholder.to_string()))
                .font_size(13.0)
                .tabular()
                .truncate()
                .grow(1.0)
                .color(if cur.is_some() { t.foreground } else { t.muted_foreground }),
        );
    let wrap = stack().items_start().child(trigger);
    if !open.get() {
        return wrap;
    }
    let done: Option<Action> = Some(std::rc::Rc::new(move || open.set(false)));
    let done_k = done.clone();
    let today = Date::today();
    let side = col().w(148.0).gap(2.0).pr(12.0).border_r(HAIRLINE, t.border).children(presets(today).into_iter().map(
        |(label, r)| {
            let on = cur == Some(r);
            let hover = t.accent;
            row()
                .h(30.0)
                .w_full()
                .px(8.0)
                .items_center()
                .squircle(t.radius_sm().max(5.0))
                .bg(if on { t.accent } else { Color::TRANSPARENT })
                .transition(Spring::SNAPPY)
                .hover(move |v| v.bg(hover))
                .cursor(Cursor::Pointer)
                .on_click(move |_| {
                    range.set(Some(r));
                    st.view.set(r.start.first_of_month());
                    st.anchor.set(None);
                    open.set(false);
                })
                .role(Role::Button)
                .child(text(label).font_size(13.0).nowrap())
        },
    ));
    let footer = row().w(CELL * 14.0 + 20.0).pt(10.0).border_t(HAIRLINE, t.border).items_center().child(
        text(match shown_range(cur, st.anchor.get(), st.hover.get()) {
            Some(r) => crate::tr_n("kit.days", r.days()),
            None => crate::tr("kit.pick_range"),
        })
        .font_size(12.5)
        .color(t.muted_foreground),
    );
    let panel = surface(t)
        .p(12.0)
        .name("DateRangePopover")
        .enter(POP_IN)
        .on_key(move |k| {
            if k.key == Key::Escape && st.anchor.get().is_none() {
                open.set(false);
                return true;
            }
            range_key(k, st, &done_k)
        })
        .child(
            row()
                .gap(12.0)
                .items_start()
                .child(side)
                .child(col().gap(10.0).child(two_months(st, done, t)).child(footer)),
        );
    wrap.child(dismiss_layer(move |_| open.set(false), move |_| open.set(false))).child(modal_anchored(
        Placement::BottomStart,
        6.0,
        panel,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn range_orders_and_counts() {
        let a = Date::ymd(2026, 12, 9);
        let b = Date::ymd(2026, 12, 1);
        let r = DateRange::new(a, b);
        assert_eq!((r.start, r.end), (b, a));
        assert_eq!(r.days(), 9);
        assert!(r.contains(Date::ymd(2026, 12, 5)) && !r.contains(Date::ymd(2026, 12, 10)));
        assert_eq!(DateRange::new(a, a).days(), 1);
    }

    #[test]
    fn two_clicks_make_a_range() {
        let (d1, d2) = (Date::ymd(2026, 3, 10), Date::ymd(2026, 3, 4));
        let (r, a, done) = range_click(None, d1);
        assert_eq!((r, a, done), (Some(DateRange::new(d1, d1)), Some(d1), false));
        let (r, a, done) = range_click(a, d2);
        assert_eq!((r, a, done), (Some(DateRange { start: d2, end: d1 }), None, true), "rückwärts geht auch");
    }

    #[test]
    fn hover_previews_only_while_selecting() {
        let sel = Some(DateRange::new(Date::ymd(2026, 1, 1), Date::ymd(2026, 1, 3)));
        let h = Some(Date::ymd(2026, 1, 20));
        assert_eq!(shown_range(sel, None, h), sel);
        let a = Some(Date::ymd(2026, 1, 10));
        assert_eq!(shown_range(sel, a, h), Some(DateRange::new(Date::ymd(2026, 1, 10), Date::ymd(2026, 1, 20))));
    }

    #[test]
    fn presets_end_today() {
        let today = Date::ymd(2026, 3, 15);
        let p = presets(today);
        assert_eq!(p[1].1.days(), 7);
        assert_eq!(p[2].1.days(), 30);
        assert_eq!(p[3].1.start, Date::ymd(2026, 3, 1));
        assert_eq!(p[4].1, DateRange::new(Date::ymd(2026, 2, 1), Date::ymd(2026, 2, 28)));
    }
}
