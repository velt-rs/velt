//! Uhrzeit ohne `chrono`: [`Time`] (Stunde, Minute) und [`time_picker`] – Feld mit Popover aus
//! Stunden- und Minutenspalte (optional 12-Stunden-Anzeige mit AM/PM).
//! Tastatur im Popover: ↑/↓ ändern die aktive Spalte, ←/→ wechseln sie, Enter/Esc schließen.
//!
//! ```ignore
//! let start = use_state(|| Some(Time::hm(9, 30)));
//! time_picker(start).step(15)
//! ```

use velt_core::{Color, Signal, Spring};

use super::glyphs::{Glyph, glyph};
use super::pickers::field_trigger;
use super::{POP_IN, dismiss_layer, modal_anchored, surface};
use velt_ui::Placement;
use velt_ui::use_state;
use velt_ui::*;
use velt_ui::{Key, KeyEvent};
use velt_ui::{ScrollHandle, use_scroll_handle};
use velt_ui::{Theme, theme};

/// Uhrzeit (Stunde 0–23, Minute 0–59).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Time {
    pub hour: u8,
    pub minute: u8,
}

impl Time {
    /// Gültige Uhrzeit oder `None`.
    pub fn new(hour: u8, minute: u8) -> Option<Time> {
        (hour < 24 && minute < 60).then_some(Time { hour, minute })
    }
    /// Uhrzeit mit Klemmung (25 → 23, 61 → 59).
    pub fn hm(hour: u8, minute: u8) -> Time {
        Time { hour: hour.min(23), minute: minute.min(59) }
    }
    /// Minuten seit Mitternacht.
    pub fn minutes(self) -> u16 {
        self.hour as u16 * 60 + self.minute as u16
    }
    /// Aus Minuten seit Mitternacht (läuft über 24 h hinaus im Kreis).
    pub fn from_minutes(m: i32) -> Time {
        let m = m.rem_euclid(24 * 60);
        Time { hour: (m / 60) as u8, minute: (m % 60) as u8 }
    }
    /// Minuten addieren (im Kreis über Mitternacht).
    pub fn add_minutes(self, m: i32) -> Time {
        Time::from_minutes(self.minutes() as i32 + m)
    }
    /// „14:05“.
    pub fn format_24h(self) -> String {
        format!("{:02}:{:02}", self.hour, self.minute)
    }
    /// „2:05 PM“.
    pub fn format_12h(self) -> String {
        let (h, pm) = to_12h(self.hour);
        format!("{h}:{:02} {}", self.minute, if pm { "PM" } else { "AM" })
    }
    /// „14:05:00“-artig für Formulare: „HH:MM“ (ISO-8601).
    pub fn iso(self) -> String {
        self.format_24h()
    }
    /// „14:05“ oder „9:30“ – parst `H:MM`, `HH:MM`, `HHMM` und `h:mm am/pm`.
    pub fn parse(s: &str) -> Option<Time> {
        let s = s.trim().to_lowercase();
        let (body, pm) = if let Some(b) = s.strip_suffix("pm") {
            (b.trim(), Some(true))
        } else if let Some(b) = s.strip_suffix("am") {
            (b.trim(), Some(false))
        } else {
            (s.as_str(), None)
        };
        let (h, m) = match body.split_once([':', '.']) {
            Some((h, m)) => (h.trim().parse::<u8>().ok()?, m.trim().parse::<u8>().ok()?),
            None if body.len() == 4 => (body[..2].parse().ok()?, body[2..].parse().ok()?),
            None => (body.parse().ok()?, 0),
        };
        let h = match pm {
            Some(pm) if (1..=12).contains(&h) => from_12h(h, pm),
            Some(_) => return None,
            None => h,
        };
        Time::new(h, m)
    }
}

/// 24 h → (1–12, nachmittags?).
pub(crate) fn to_12h(hour: u8) -> (u8, bool) {
    let h = hour % 12;
    (if h == 0 { 12 } else { h }, hour >= 12)
}

/// (1–12, nachmittags?) → 24 h.
pub(crate) fn from_12h(h: u8, pm: bool) -> u8 {
    (h % 12) + if pm { 12 } else { 0 }
}

/// Minutenwerte einer Spalte bei Schrittweite `step`.
pub(crate) fn minute_steps(step: u8) -> Vec<u8> {
    let step = step.clamp(1, 30);
    (0..60).step_by(step as usize).map(|m| m as u8).collect()
}

/// Nächster Wert einer Spalte (im Kreis).
fn cycle(values: &[u8], cur: u8, dir: i32) -> u8 {
    let n = values.len() as i32;
    let i = values.iter().position(|v| *v >= cur).unwrap_or(0) as i32;
    let i = if values.get(i as usize) == Some(&cur) || dir < 0 { i } else { i - 1 };
    values[(i + dir).rem_euclid(n) as usize]
}

const ITEM_H: f32 = 30.0;
const LIST_H: f32 = 216.0;

/// Uhrzeit-Feld mit Popover (Builder, wird per `.child(..)` eingehängt).
pub struct TimePicker {
    value: Signal<Option<Time>>,
    open: Signal<bool>,
    col: Signal<usize>,
    scrolls: [ScrollHandle; 3],
    placeholder: String,
    step: u8,
    hour12: bool,
}

/// Uhrzeit-Feld (shadcn-Stil) mit Stunden-/Minutenspalten im Popover.
#[track_caller]
pub fn time_picker(value: Signal<Option<Time>>) -> TimePicker {
    TimePicker {
        value,
        open: use_state(|| false),
        col: use_state(|| 0usize),
        scrolls: [use_scroll_handle(), use_scroll_handle(), use_scroll_handle()],
        placeholder: crate::tr("kit.pick_time"),
        step: 5,
        hour12: false,
    }
}

impl TimePicker {
    /// Platzhalter ohne Auswahl.
    pub fn placeholder(mut self, p: &str) -> Self {
        self.placeholder = p.to_string();
        self
    }
    /// Schrittweite der Minutenspalte (Standard 5).
    pub fn step(mut self, minutes: u8) -> Self {
        self.step = minutes.clamp(1, 30);
        self
    }
    /// 12-Stunden-Anzeige mit AM/PM-Spalte.
    pub fn hour12(mut self) -> Self {
        self.hour12 = true;
        self
    }
}

impl From<TimePicker> for Element {
    fn from(p: TimePicker) -> Element {
        p.build()
    }
}

/// Spalten aufscrollen, sodass die Auswahl mittig steht.
fn center_lists(scrolls: [ScrollHandle; 3], hour12: bool, step: u8, cur: Time) {
    let hours_idx = if hour12 { (to_12h(cur.hour).0 as usize + 11) % 12 } else { cur.hour as usize };
    let mins = minute_steps(step);
    let min_idx = mins.iter().position(|m| *m >= cur.minute).unwrap_or(0);
    for (h, idx) in [(scrolls[0], hours_idx), (scrolls[1], min_idx)] {
        h.scroll_to((idx as f32 * ITEM_H - (LIST_H - ITEM_H) * 0.5).max(0.0));
    }
}

impl TimePicker {
    fn build(self) -> Element {
        let t = theme();
        let (value, open, col_sig) = (self.value, self.open, self.col);
        let cur = value.get();
        let scrolls = self.scrolls;
        let hour12 = self.hour12;
        let step = self.step;
        let shown = cur.map(|c| if hour12 { c.format_12h() } else { c.format_24h() });
        let trigger = field_trigger(t)
            .w(160.0)
            .name("TimePicker")
            .on_click(move |_| {
                if !open.get() {
                    center_lists(scrolls, hour12, step, value.get().unwrap_or(Time::hm(12, 0)));
                    col_sig.set(0);
                }
                open.toggle();
            })
            .role(Role::ComboBox)
            .aria_label(crate::tr("kit.time"))
            .aria_value(shown.clone().unwrap_or_default())
            .aria_expanded(open.get())
            .child(glyph(Glyph::Clock, 15.0, t.muted_foreground))
            .child(
                text(shown.clone().unwrap_or_else(|| self.placeholder.clone()))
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
        let base = cur.unwrap_or(Time::hm(12, 0));
        let active_col = col_sig.get();
        let hours: Vec<u8> = if hour12 { (1..=12).collect() } else { (0..24).collect() };
        let mins = minute_steps(step);
        let set = move |tm: Time| value.set(Some(tm));

        let (h12, pm) = to_12h(base.hour);
        let hour_sel = if hour12 { h12 } else { base.hour };
        let hour_col = column(&hours, hour_sel, active_col == 0, scrolls[0], t, move |h| {
            let hour = if hour12 { from_12h(h, pm) } else { h };
            set(Time::hm(hour, base.minute));
            col_sig.set(0);
        });
        let min_col = column(&mins, base.minute, active_col == 1, scrolls[1], t, move |m| {
            set(Time::hm(base.hour, m));
            col_sig.set(1);
        });
        let mut cols = row().gap(4.0).child(hour_col).child(div().w(0.5).h(LIST_H).bg(t.border)).child(min_col);
        if hour12 {
            let ampm = col().gap(2.0).p(4.0).children([false, true].into_iter().map(|is_pm| {
                let on = pm == is_pm;
                item_cell(if is_pm { "PM" } else { "AM" }.to_string(), on, active_col == 2 && on, t).on_click(
                    move |_| {
                        set(Time::hm(from_12h(h12, is_pm), base.minute));
                        col_sig.set(2);
                    },
                )
            }));
            cols = cols.child(div().w(0.5).h(LIST_H).bg(t.border)).child(ampm);
        }
        let ncols = if hour12 { 3 } else { 2 };
        let (hours_k, mins_k) = (hours.clone(), mins.clone());
        let panel = surface(t)
            .p(4.0)
            .name("TimePickerPopover")
            .enter(POP_IN)
            .on_key(move |k: &KeyEvent| {
                let c = col_sig.get();
                let base = value.get().unwrap_or(Time::hm(12, 0));
                let dir = match k.key {
                    Key::Up => -1,
                    Key::Down => 1,
                    Key::Left => {
                        col_sig.set((c + ncols - 1) % ncols);
                        return true;
                    }
                    Key::Right | Key::Tab => {
                        col_sig.set((c + 1) % ncols);
                        return true;
                    }
                    Key::Enter | Key::Escape => {
                        if k.key == Key::Enter && value.get().is_none() {
                            value.set(Some(base));
                        }
                        open.set(false);
                        return true;
                    }
                    _ => return false,
                };
                let next = match c {
                    0 if hour12 => {
                        let (h, pm) = to_12h(base.hour);
                        Time::hm(from_12h(cycle(&hours_k, h, dir), pm), base.minute)
                    }
                    0 => Time::hm(cycle(&hours_k, base.hour, dir), base.minute),
                    1 => Time::hm(base.hour, cycle(&mins_k, base.minute, dir)),
                    _ => Time::hm((base.hour + 12) % 24, base.minute),
                };
                value.set(Some(next));
                let (h_idx, m_idx) = (
                    hours_k
                        .iter()
                        .position(|h| *h == if hour12 { to_12h(next.hour).0 } else { next.hour })
                        .unwrap_or(0),
                    mins_k.iter().position(|m| *m == next.minute).unwrap_or(0),
                );
                scrolls[0].reveal(h_idx as f32 * ITEM_H, ITEM_H + 8.0);
                scrolls[1].reveal(m_idx as f32 * ITEM_H, ITEM_H + 8.0);
                true
            })
            .child(cols);
        wrap.child(dismiss_layer(move |_| open.set(false), move |_| open.set(false))).child(modal_anchored(
            Placement::BottomStart,
            6.0,
            panel,
        ))
    }
}

fn item_cell(label: String, on: bool, keyed: bool, t: Theme) -> Element {
    let hover = if on { t.primary } else { t.accent };
    stack()
        .w(52.0)
        .h(ITEM_H - 2.0)
        .center()
        .squircle(t.radius_sm().max(5.0))
        .bg(if on { t.primary } else { Color::TRANSPARENT })
        .color(if on { t.primary_foreground } else { t.popover_foreground })
        .when(keyed, |c| c.ring(2.0, t.ring.fade(0.5)))
        .transition(Spring::SNAPPY)
        .hover(move |v| v.bg(hover))
        .cursor(Cursor::Pointer)
        .no_focus()
        .role(Role::ListItem)
        .aria_selected(on)
        .child(text(label).font_size(13.0).tabular().weight(if on { 600 } else { 400 }))
}

fn column(
    values: &[u8],
    selected: u8,
    active: bool,
    handle: ScrollHandle,
    t: Theme,
    pick: impl Fn(u8) + Clone + 'static,
) -> Element {
    let items = values.iter().map(|&v| {
        let p = pick.clone();
        item_cell(format!("{v:02}"), v == selected, active && v == selected, t).on_click(move |_| p(v)).no_focus()
    });
    scroll().h(LIST_H).w(60.0).scroll_handle(handle).role(Role::List).child(col().gap(2.0).p(4.0).children(items))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn construct_and_wrap() {
        assert_eq!(Time::new(24, 0), None);
        assert_eq!(Time::new(23, 59), Some(Time { hour: 23, minute: 59 }));
        assert_eq!(Time::hm(30, 75), Time::hm(23, 59));
        assert_eq!(Time::hm(23, 50).add_minutes(20), Time::hm(0, 10), "über Mitternacht");
        assert_eq!(Time::hm(0, 10).add_minutes(-20), Time::hm(23, 50));
        assert_eq!(Time::hm(9, 5).format_24h(), "09:05");
    }

    #[test]
    fn twelve_hour_clock() {
        assert_eq!(to_12h(0), (12, false));
        assert_eq!(to_12h(12), (12, true));
        assert_eq!(to_12h(15), (3, true));
        assert_eq!(from_12h(12, false), 0);
        assert_eq!(from_12h(12, true), 12);
        assert_eq!(from_12h(3, true), 15);
        assert_eq!(Time::hm(0, 30).format_12h(), "12:30 AM");
        assert_eq!(Time::hm(13, 5).format_12h(), "1:05 PM");
    }

    #[test]
    fn parsing() {
        assert_eq!(Time::parse("9:30"), Some(Time::hm(9, 30)));
        assert_eq!(Time::parse("14.05"), Some(Time::hm(14, 5)));
        assert_eq!(Time::parse("0745"), Some(Time::hm(7, 45)));
        assert_eq!(Time::parse("2:15 pm"), Some(Time::hm(14, 15)));
        assert_eq!(Time::parse("12 am"), Some(Time::hm(0, 0)));
        assert_eq!(Time::parse("13 pm"), None);
        assert_eq!(Time::parse("25:00"), None);
    }

    #[test]
    fn columns_cycle() {
        let mins = minute_steps(15);
        assert_eq!(mins, vec![0, 15, 30, 45]);
        assert_eq!(cycle(&mins, 45, 1), 0, "Umlauf");
        assert_eq!(cycle(&mins, 0, -1), 45);
        assert_eq!(cycle(&mins, 20, 1), 30, "Zwischenwert springt auf den nächsten Schritt");
        assert_eq!(cycle(&mins, 20, -1), 15);
    }
}
