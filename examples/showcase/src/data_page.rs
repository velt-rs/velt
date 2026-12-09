//! Daten-Seite: `DataTable` mit 100.000 Bestellungen (virtuell, sortierbar, Spalten ziehbar,
//! Mehrfachauswahl, Tastatur), dazu Suche, Status-Filter und Lade-Zustand.
//!
//! Headless: `--page data`, Tastatur per Script (`click-text …`, `key down`).

use velt::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Status {
    Paid,
    Open,
    Shipped,
    Cancelled,
}

impl Status {
    const ALL: [Status; 4] = [Status::Paid, Status::Open, Status::Shipped, Status::Cancelled];

    fn label(self) -> String {
        match self {
            Status::Paid => t!("lists.paid"),
            Status::Open => t!("lists.open"),
            Status::Shipped => t!("lists.shipped"),
            Status::Cancelled => t!("lists.cancelled"),
        }
    }
}

#[derive(Clone)]
pub struct Order {
    pub no: u32,
    pub customer: String,
    pub email: String,
    pub status: Status,
    pub method: &'static str,
    pub cents: i64,
    pub day: Date,
}

const FIRST: [&str; 24] = [
    "Anna", "Ben", "Clara", "David", "Emma", "Felix", "Greta", "Hannes", "Ida", "Jonas", "Klara", "Leon", "Mia",
    "Noah", "Olivia", "Paul", "Rosa", "Simon", "Tara", "Umut", "Vera", "Willi", "Yara", "Zoe",
];
const LAST: [&str; 20] = [
    "Schmidt",
    "Müller",
    "Weber",
    "Fischer",
    "Wagner",
    "Becker",
    "Hoffmann",
    "Koch",
    "Richter",
    "Klein",
    "Wolf",
    "Neumann",
    "Schwarz",
    "Braun",
    "Zimmermann",
    "Krüger",
    "Hartmann",
    "Lange",
    "Werner",
    "Krause",
];
const METHODS: [&str; 5] = ["Visa", "Mastercard", "PayPal", "SEPA", "Klarna"];

/// Deterministische Testdaten (xorshift), damit Screenshots stabil bleiben.
pub fn orders(n: usize) -> Vec<Order> {
    let mut s: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut next = move || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        s
    };
    let start = Date::ymd(2026, 12, 9);
    (0..n)
        .map(|i| {
            let (f, l) = (FIRST[(next() % 24) as usize], LAST[(next() % 20) as usize]);
            let status = match next() % 10 {
                0..=4 => Status::Paid,
                5..=6 => Status::Shipped,
                7..=8 => Status::Open,
                _ => Status::Cancelled,
            };
            Order {
                no: 10_000 + i as u32,
                customer: format!("{f} {l}"),
                email: format!("{}.{}@example.com", f.to_lowercase(), l.to_lowercase().replace('ü', "ue")),
                status,
                method: METHODS[(next() % 5) as usize],
                cents: 990 + (next() % 250_000) as i64,
                day: start.add_days(-((i / 37) as i64) - (next() % 3) as i64),
            }
        })
        .collect()
}

pub fn euro(cents: i64) -> String {
    format!("{} €", format_number(cents as f64 / 100.0, 2))
}

pub fn status_badge(s: Status) -> Element {
    let label = s.label();
    match s {
        Status::Paid => badge_secondary(&label),
        Status::Open => badge_outline(&label),
        Status::Shipped => badge_primary(&label),
        Status::Cancelled => badge_destructive(&label),
    }
}

pub fn order_columns() -> Vec<Column<Order>> {
    let t = theme();
    vec![
        Column::text(&t!("data.order"), |o: &Order| format!("#{}", o.no)).width(96.0).sort_by_key(|o| o.no),
        Column::new(&t!("data.customer"), move |o: &Order| {
            col()
                .gap(1.0)
                .min_w(0.0)
                .child(text(o.customer.clone()).font_size(13.0).medium().truncate())
                .child(text(o.email.clone()).font_size(11.5).color(t.muted_foreground).truncate())
        })
        .width(240.0)
        .grow()
        .sort_by(|a, b| a.customer.cmp(&b.customer))
        .search_text(|o| format!("{} {}", o.customer, o.email)),
        Column::new(&t!("data.status"), |o: &Order| status_badge(o.status))
            .width(120.0)
            .sort_by_key(|o| o.status as u8)
            .search_text(|o| o.status.label()),
        Column::text(&t!("data.method"), |o: &Order| o.method.to_string()).width(120.0),
        Column::text(&t!("data.date"), |o: &Order| o.day.format_short()).width(120.0).sort_by_key(|o| o.day),
        Column::text(&t!("data.amount"), |o: &Order| euro(o.cents)).width(130.0).align_end().sort_by_key(|o| o.cents),
    ]
}

pub fn data_page() -> Element {
    let rows = use_state(|| orders(100_000));
    let query = use_state(String::new);
    let status = use_state(|| 0usize);
    let loading = use_state(|| false);
    let opened = use_state(|| None::<u32>);
    let state = use_table_state();
    let t = theme();

    let filter_labels: Vec<String> =
        std::iter::once(t!("data.all")).chain(Status::ALL.iter().map(|s| s.label())).collect();
    let filter_refs: Vec<&str> = filter_labels.iter().map(String::as_str).collect();
    let only = status.get().checked_sub(1).map(|i| Status::ALL[i]);

    let table = DataTable::new(rows)
        .columns(order_columns())
        .state(state)
        .checkboxes()
        .search(query)
        .filter(move |o: &Order| only.is_none_or(|s| o.status == s))
        .filter_key(only)
        .loading(loading.get())
        .label(&t!("data.orders"))
        .row_height(52.0)
        .on_activate(move |i| opened.set(rows.with(|r| r.get(i).map(|o| o.no))));

    let selected = state.selected_count();
    let sum: i64 = rows.with(|r| state.selected().iter().filter_map(|&i| r.get(i)).map(|o| o.cents).sum());
    let info = if selected == 0 {
        t!("data.hint")
    } else {
        t!("data.selected", n = format_number(selected as f64, 0), sum = euro(sum))
    };

    col()
        .gap(14.0)
        .full()
        .child(
            row()
                .w_full()
                .gap(10.0)
                .items_center()
                .child(col().gap(3.0).grow(1.0).child(title(t!("data.title"))).child(muted(t!("data.desc"))))
                .child(search_input(query, &t!("data.search")).w(240.0))
                .child(segmented(&filter_refs, status))
                .child(
                    row()
                        .gap(8.0)
                        .items_center()
                        .child(switch(loading))
                        .child(text(t!("data.loading")).font_size(13.0)),
                ),
        )
        .child(Element::from(table).grow(1.0))
        .child(
            row()
                .w_full()
                .gap(12.0)
                .items_center()
                .child(text(info).font_size(12.5).color(t.muted_foreground))
                .child(spacer())
                .child_opt(opened.get().map(|no| badge_outline(&t!("data.opened", no = no))))
                .child(button_outline(&t!("data.reset")).on_click(move |_| {
                    state.clear_selection();
                    state.set_sort(None);
                    state.reset_widths();
                    state.scroll().scroll_to_top();
                })),
        )
}
