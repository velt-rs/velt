//! Auswahl-Komponenten mit Overlay: durchsuchbare [`combobox`], Monats-[`calendar`]
//! und [`date_picker`] (Kalender im Popover).

use std::rc::Rc;
use velt_core::{Color, Signal, Spring};

use super::date::{Date, month_label, weekday_label};
use super::glyphs::{Glyph, glyph};
use super::{Action, POP_IN, claim_keys, dismiss_layer, focus_ring, ghost_square, modal_anchored, owns_keys, surface};
use velt_ui::Placement;
use velt_ui::widgets::SelectedIndex;
use velt_ui::*;
use velt_ui::{Icon, icon};
use velt_ui::{Key, KeyEvent};
use velt_ui::{Theme, theme};
use velt_ui::{use_id, use_state};

const FIELD_W: f32 = 240.0;

/// Auslöser im Stil eines Outline-Selects (für Combobox & Date-Picker).
pub(crate) fn field_trigger(t: Theme) -> Element {
    let bg = t.surface_control();
    let hover = t.accent;
    let el = row()
        .w(FIELD_W)
        .h(34.0)
        .px(11.0)
        .gap(8.0)
        .items_center()
        .squircle(t.radius_md().max(6.0))
        .bg(bg)
        .hairline(t.input)
        .shadows(t.shadow_2xs())
        .transition(Spring::SNAPPY)
        .hover(move |v| v.bg(hover))
        .cursor(Cursor::Pointer);
    focus_ring(el, t)
}

// ------------------------------------------------------------------ Combobox

/// Filtert und sortiert Optionen nach Treffergüte:
/// Anfang (0) → Wortanfang (1) → enthalten (2) → Buchstabenfolge (3). Groß/klein egal.
pub(crate) fn filter_options(options: &[String], query: &str) -> Vec<usize> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return (0..options.len()).collect();
    }
    let mut scored: Vec<(u8, usize)> = Vec::new();
    for (i, o) in options.iter().enumerate() {
        let l = o.to_lowercase();
        let score = if l.starts_with(&q) {
            0
        } else if l.split(|c: char| !c.is_alphanumeric()).any(|w| w.starts_with(&q)) {
            1
        } else if l.contains(&q) {
            2
        } else if is_subsequence(&q, &l) {
            3
        } else {
            continue;
        };
        scored.push((score, i));
    }
    scored.sort_unstable();
    scored.into_iter().map(|(_, i)| i).collect()
}

fn is_subsequence(needle: &str, hay: &str) -> bool {
    let mut it = hay.chars();
    needle.chars().filter(|c| !c.is_whitespace()).all(|c| it.any(|h| h == c))
}

/// Löscht das letzte Wort (⌥⌫).
pub(crate) fn pop_word(s: &mut String) {
    let trimmed = s.trim_end().len();
    s.truncate(trimmed);
    let cut = s.rfind(char::is_whitespace).map(|i| i + 1).unwrap_or(0);
    s.truncate(cut);
}

/// Durchsuchbares Select (shadcn Combobox): Klick öffnet, Tippen filtert sofort,
/// ↑/↓ wählen, Enter übernimmt, Esc schließt. `selected` wie bei `select`: ein
/// `Signal<Option<usize>>` startet leer (zeigt `placeholder`), erneutes Wählen der aktuellen
/// Option hebt sie auf; ein `Signal<usize>` hat immer eine Option gewählt.
/// `.on_change(|label| ..)` bekommt die Beschriftung der gewählten Option (`""` nach dem Aufheben).
#[track_caller]
pub fn combobox(options: &[&str], selected: impl SelectedIndex, placeholder: &str) -> Element {
    let open = use_state(|| false);
    let query = use_state(String::new);
    let hi = use_state(|| 0usize);
    let t = theme();
    let opts: Rc<Vec<String>> = Rc::new(options.iter().map(|s| (*s).to_string()).collect());
    let cur = selected.index_among(opts.len());
    let label = cur.map(|i| opts[i].clone());
    let trigger = field_trigger(t)
        .name("Combobox")
        .on_click(move |_| {
            query.set(String::new());
            hi.set(cur.unwrap_or(0));
            open.toggle();
        })
        .child(
            text(label.clone().unwrap_or_else(|| placeholder.to_string()))
                .font_size(13.0)
                .truncate()
                .grow(1.0)
                .color(if label.is_some() { t.foreground } else { t.muted_foreground }),
        )
        .child(glyph(Glyph::ChevronsUpDown, 14.0, t.muted_foreground));
    let changed = ChangeSlot::new();
    let wrap = stack().items_start().change_slot(&changed).child(trigger);
    if !open.get() {
        return wrap;
    }

    let q = query.get();
    let matches = Rc::new(filter_options(&opts, &q));
    let hi_i = hi.get().min(matches.len().saturating_sub(1));
    let choose = {
        let opts = opts.clone();
        Rc::new(move |oi: usize| {
            open.set(false);
            let next = if cur == Some(oi) && selected.can_clear() { None } else { Some(oi) };
            if next != selected.selected_index() {
                selected.set_selected_index(next);
                changed.emit(next.and_then(|i| opts.get(i)).map_or("", |s| s.as_str()));
            }
        })
    };

    let caret = div().w(1.5).h(16.0).bg(t.foreground).pulse();
    let search = row()
        .h(40.0)
        .w_full()
        .px(11.0)
        .gap(8.0)
        .items_center()
        .border_b(HAIRLINE, t.border)
        .child(icon(Icon::Search).icon_size(14.0).color(t.muted_foreground))
        .child(
            row()
                .grow(1.0)
                .items_center()
                .child_if(!q.is_empty(), || text(q.clone()).font_size(13.0).nowrap())
                .child(caret)
                .child_if(q.is_empty(), || {
                    text(crate::tr("kit.search")).font_size(13.0).color(t.muted_foreground).nowrap().ml(1.0)
                }),
        );
    let list = if matches.is_empty() {
        row()
            .h(72.0)
            .w_full()
            .center()
            .child(text(crate::tr("kit.no_results")).font_size(13.0).color(t.muted_foreground))
    } else {
        let rows: Vec<Element> = matches
            .iter()
            .enumerate()
            .map(|(k, &oi)| {
                let active = k == hi_i;
                let is_sel = cur == Some(oi);
                let choose = choose.clone();
                row()
                    .h(32.0)
                    .w_full()
                    .px(8.0)
                    .gap(8.0)
                    .items_center()
                    .squircle(t.radius_sm().max(5.0))
                    .bg(if active { t.accent } else { Color::TRANSPARENT })
                    .color(if active { t.accent_foreground } else { t.popover_foreground })
                    .transition(Spring::SNAPPY)
                    .cursor(Cursor::Pointer)
                    .on_hover(move |h| {
                        if h {
                            hi.set_if_changed(k);
                        }
                    })
                    .on_click(move |_| choose(oi))
                    .child(text(opts[oi].clone()).font_size(13.0).truncate().grow(1.0))
                    .child(icon(Icon::Check).icon_size(14.0).icon_stroke(2.1).opacity(if is_sel { 1.0 } else { 0.0 }))
            })
            .collect();
        row().w_full().child(scroll().w_full().max_h(244.0).child(col().w_full().p(4.0).gap(1.0).children(rows)))
    };
    let m = matches.clone();
    let panel = surface(t)
        .p(0.0)
        .w(FIELD_W)
        .clip()
        .name("ComboboxList")
        .enter(POP_IN)
        .on_key(move |k| combobox_key(k, query, hi, open, &m, &*choose))
        .child(search)
        .child(list);
    wrap.child(dismiss_layer(move |_| open.set(false), move |_| open.set(false))).child(modal_anchored(
        Placement::BottomStart,
        6.0,
        panel,
    ))
}

fn combobox_key(
    k: &KeyEvent,
    query: Signal<String>,
    hi: Signal<usize>,
    open: Signal<bool>,
    matches: &[usize],
    choose: &impl Fn(usize),
) -> bool {
    let n = matches.len();
    let m = k.modifiers;
    match &k.key {
        Key::Escape | Key::Tab => open.set(false),
        Key::Down if n > 0 => hi.set((hi.get().min(n - 1) + 1) % n),
        Key::Up if n > 0 => hi.set((hi.get().min(n - 1) + n - 1) % n),
        Key::Home | Key::PageUp => hi.set(0),
        Key::End | Key::PageDown => hi.set(n.saturating_sub(1)),
        Key::Enter => {
            if let Some(&oi) = matches.get(hi.get().min(n.saturating_sub(1))) {
                choose(oi);
            }
        }
        Key::Backspace => {
            query.update(|s| {
                if m.primary() {
                    s.clear();
                } else if m.alt {
                    pop_word(s);
                } else {
                    s.pop();
                }
            });
            hi.set(0);
        }
        Key::Char(c) if m.primary() && c.eq_ignore_ascii_case("v") => {
            if let Some(p) = velt_ui::clipboard::get() {
                query.update(|s| s.push_str(&p.replace(['\n', '\r'], " ")));
                hi.set(0);
            }
        }
        _ => match &k.text {
            Some(tx) if !tx.is_empty() && !m.primary() && !m.ctrl && tx.chars().all(|c| !c.is_control()) => {
                query.update(|s| s.push_str(tx));
                hi.set(0);
            }
            _ => return false,
        },
    }
    true
}

// ------------------------------------------------------------------ Kalender

const CELL: f32 = 32.0;
const CELL_GAP: f32 = 2.0;

/// Kalender-Inhalt (Kopf, Wochentage, 6×7-Raster).
fn calendar_body(
    selected: Signal<Option<Date>>,
    view: Signal<Date>,
    focus: Signal<Option<Date>>,
    owner: u64,
    on_pick: Option<Action>,
) -> Element {
    let t = theme();
    let v = view.get();
    let sel = selected.get();
    let foc = focus.get();
    let today = Date::today();

    let header = row()
        .items_center()
        .justify_between()
        .child(
            ghost_square(28.0, icon(Icon::ChevronLeft).icon_size(15.0), t)
                .tooltip(crate::tr("kit.prev_month"))
                .on_click(move |_| {
                    claim_keys(owner);
                    view.update(|d| *d = d.add_months(-1));
                }),
        )
        .child(text(format!("{} {}", month_label(v.month), v.year)).font_size(13.5).medium().nowrap())
        .child(
            ghost_square(28.0, icon(Icon::ChevronRight).icon_size(15.0), t)
                .tooltip(crate::tr("kit.next_month"))
                .on_click(move |_| {
                    claim_keys(owner);
                    view.update(|d| *d = d.add_months(1));
                }),
        );
    let weekdays = row().gap(CELL_GAP).children((0..7).map(|w| {
        stack().w(CELL).h(24.0).center().child(text(weekday_label(w)).font_size(11.5).color(t.muted_foreground))
    }));
    let grid = Date::month_grid(v.year, v.month);
    let weeks = col().gap(CELL_GAP).children(grid.chunks(7).map(|week| {
        row().gap(CELL_GAP).children(week.iter().map(|&d| {
            let is_sel = sel == Some(d);
            let is_today = d == today;
            let outside = !d.same_month(v);
            let (bg, fg) = if is_sel {
                (t.primary, t.primary_foreground)
            } else if is_today {
                (t.accent, t.accent_foreground)
            } else if outside {
                (Color::TRANSPARENT, t.muted_foreground.fade(0.55))
            } else {
                (Color::TRANSPARENT, t.foreground)
            };
            let hover = if is_sel { t.primary } else { t.accent };
            let pick = on_pick.clone();
            let cell = stack()
                .square(CELL)
                .center()
                .squircle(t.radius_md().max(6.0))
                .bg(bg)
                .color(fg)
                .transition(Spring::SNAPPY)
                .hover(move |vis| vis.bg(hover))
                .active(|vis| vis.scale(0.94))
                .when(foc == Some(d), |c| c.ring(2.0, t.ring.fade(0.55)))
                .on_click(move |_| {
                    claim_keys(owner);
                    selected.set(Some(d));
                    focus.set(None);
                    if !d.same_month(view.get()) {
                        view.set(d.first_of_month());
                    }
                    if let Some(f) = &pick {
                        f();
                    }
                })
                .child(text(d.day.to_string()).font_size(12.5).tabular().weight(if is_sel || is_today {
                    600
                } else {
                    400
                }));
            focus_ring(cell, t)
        }))
    }));
    col().gap(10.0).child(header).child(col().gap(4.0).child(weekdays).child(weeks))
}

/// Pfeiltasten im Kalender: ←/→ Tag, ↑/↓ Woche, Bild↑/↓ Monat, Pos1/Ende Wochenanfang/-ende, Enter wählt.
fn calendar_key(
    k: &KeyEvent,
    selected: Signal<Option<Date>>,
    view: Signal<Date>,
    focus: Signal<Option<Date>>,
    on_pick: &Option<Action>,
) -> bool {
    let base = focus.get().or(selected.get()).unwrap_or_else(Date::today);
    let next = match k.key {
        Key::Left => base.add_days(-1),
        Key::Right => base.add_days(1),
        Key::Up => base.add_days(-7),
        Key::Down => base.add_days(7),
        Key::PageUp => base.add_months(-1),
        Key::PageDown => base.add_months(1),
        Key::Home => base.add_days(-(base.weekday() as i64)),
        Key::End => base.add_days(6 - base.weekday() as i64),
        Key::Enter | Key::Space => {
            selected.set(Some(base));
            focus.set(None);
            if let Some(f) = on_pick {
                f();
            }
            return true;
        }
        _ => return false,
    };
    focus.set(Some(next));
    if !next.same_month(view.get()) {
        view.set(next.first_of_month());
    }
    true
}

/// Monatskalender (shadcn Calendar): Vor/Zurück, Heute hervorgehoben, Auswahl in `selected`.
/// Nach einem Klick hinein steuern auch die Pfeiltasten (←→↑↓, Bild↑/↓, Enter).
#[track_caller]
pub fn calendar(selected: Signal<Option<Date>>) -> Element {
    let owner = use_id();
    let view = use_state(|| selected.get().unwrap_or_else(Date::today).first_of_month());
    let focus = use_state(|| None::<Date>);
    let t = theme();
    col()
        .p(12.0)
        .bg(t.card)
        .color(t.card_foreground)
        .squircle(t.radius_lg())
        .hairline(t.border)
        .shadows(t.shadow_xs())
        .name("Calendar")
        .on_key(move |k| owns_keys(owner) && calendar_key(k, selected, view, focus, &None))
        .child(calendar_body(selected, view, focus, owner, None))
}

/// Datumsfeld mit Kalender-Popover (shadcn Date Picker). Auswahl schließt das Popover.
#[track_caller]
pub fn date_picker(selected: Signal<Option<Date>>, placeholder: &str) -> Element {
    let open = use_state(|| false);
    let view = use_state(|| selected.get().unwrap_or_else(Date::today).first_of_month());
    let focus = use_state(|| None::<Date>);
    let t = theme();
    let cur = selected.get();
    let trigger = field_trigger(t)
        .name("DatePicker")
        .on_click(move |_| {
            if !open.get() {
                view.set(selected.get().unwrap_or_else(Date::today).first_of_month());
                focus.set(None);
            }
            open.toggle();
        })
        .child(glyph(Glyph::Calendar, 15.0, t.muted_foreground))
        .child(
            text(cur.map(Date::format_long).unwrap_or_else(|| placeholder.to_string()))
                .font_size(13.0)
                .truncate()
                .grow(1.0)
                .color(if cur.is_some() { t.foreground } else { t.muted_foreground }),
        );
    let wrap = stack().items_start().child(trigger);
    if !open.get() {
        return wrap;
    }
    let pick: Option<Action> = Some(Rc::new(move || open.set(false)));
    let pick2 = pick.clone();
    let panel = surface(t)
        .p(12.0)
        .name("DatePickerPopover")
        .enter(POP_IN)
        .on_key(move |k| {
            if k.key == Key::Escape {
                open.set(false);
                return true;
            }
            calendar_key(k, selected, view, focus, &pick2)
        })
        .child(calendar_body(selected, view, focus, 0, pick));
    wrap.child(dismiss_layer(move |_| open.set(false), move |_| open.set(false))).child(modal_anchored(
        Placement::BottomStart,
        6.0,
        panel,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn empty_query_keeps_order() {
        let o = opts(&["b", "a", "c"]);
        assert_eq!(filter_options(&o, ""), vec![0, 1, 2]);
        assert_eq!(filter_options(&o, "   "), vec![0, 1, 2]);
    }

    #[test]
    fn ranking_prefix_word_substring_fuzzy() {
        let o = opts(&["Neu-Ulm", "Ulm", "Bad Ulmen", "Kulmbach", "Hamburg", "U-l-m Fuzzy"]);
        let r = filter_options(&o, "ulm");
        assert_eq!(r[0], 1, "Anfang zuerst");
        assert_eq!(&r[1..3], &[0, 2], "dann Wortanfänge");
        assert_eq!(r[3], 3, "dann enthalten");
        assert_eq!(r[4], 5, "zuletzt Buchstabenfolge");
        assert!(!r.contains(&4));
    }

    #[test]
    fn case_insensitive_and_no_results() {
        let o = opts(&["Svelte", "SolidJS"]);
        assert_eq!(filter_options(&o, "SOL"), vec![1]);
        assert!(filter_options(&o, "xyz").is_empty());
    }

    #[test]
    fn word_delete() {
        let mut s = String::from("hallo schöne welt");
        pop_word(&mut s);
        assert_eq!(s, "hallo schöne ");
        pop_word(&mut s);
        assert_eq!(s, "hallo ");
        pop_word(&mut s);
        assert_eq!(s, "");
    }
}
