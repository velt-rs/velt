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

fn menus(state: TableState, inspector: Signal<bool>, loading: Signal<bool>) -> Vec<(String, Vec<MenuEntry>)> {
    vec![
        (
            t!("data.menu_file"),
            vec![
                MenuEntry::item(t!("data.new_order")).shortcut("⌘N").on_select(|| {
                    toast(t!("data.new_order"));
                }),
                MenuEntry::item(t!("data.export")).glyph(Glyph::Download).shortcut("⌘E").on_select(|| {
                    toast_success(t!("data.exported"));
                }),
                MenuEntry::separator(),
                MenuEntry::item(t!("data.print")).shortcut("⌘P").disabled(true),
            ],
        ),
        (
            t!("data.menu_edit"),
            vec![
                MenuEntry::item(t!("data.select_none")).shortcut("Esc").on_select(move || state.clear_selection()),
                MenuEntry::item(t!("data.reset_columns")).on_select(move || state.reset_widths()),
                MenuEntry::item(t!("data.clear_sort")).on_select(move || state.set_sort(None)),
            ],
        ),
        (
            t!("data.menu_view"),
            vec![
                MenuEntry::item(t!("data.show_inspector"))
                    .checked(inspector.get())
                    .shortcut("⌘I")
                    .on_select(move || inspector.toggle()),
                MenuEntry::item(t!("data.simulate_loading")).checked(loading.get()).on_select(move || loading.toggle()),
                MenuEntry::separator(),
                MenuEntry::item(t!("data.scroll_top")).on_select(move || state.scroll().scroll_to_top()),
                MenuEntry::item(t!("data.scroll_bottom")).on_select(move || state.scroll().scroll_to_bottom()),
            ],
        ),
    ]
}

fn inspector_pane(order: Option<Order>) -> Element {
    let priority = use_state(|| 1usize);
    let discount = use_state(|| 5.0f64);
    let gift = use_state(|| false);
    let label = use_state(|| Color::oklch(0.65, 0.19, 259.0));
    let note = use_state(|| String::from("Leave at the door"));
    let t = theme();
    let mut grid = PropertyGrid::new().section(&t!("data.order"));
    grid = match &order {
        Some(o) => grid
            .text(&t!("data.order"), format!("#{}", o.no))
            .text(&t!("data.customer"), o.customer.clone())
            .text(&t!("data.status"), o.status.label())
            .text(&t!("data.date"), o.day.format_long())
            .text(&t!("data.amount"), euro(o.cents)),
        None => grid.text(&t!("data.order"), "–"),
    };
    let grid = grid
        .section(&t!("data.fulfilment"))
        .choice(&t!("data.priority"), &[&t!("data.low"), &t!("data.normal"), &t!("data.high")], priority)
        .number(&t!("data.discount"), discount, 0.0, 50.0, 0.5)
        .toggle(&t!("data.wrap"), gift)
        .color(&t!("data.label_color"), label)
        .string(&t!("data.note"), note);
    col()
        .full()
        .bg(t.sidebar)
        .child(
            row()
                .h(40.0)
                .px(12.0)
                .items_center()
                .border_b(HAIRLINE, t.border)
                .child(text(t!("data.inspector")).font_size(13.0).semibold()),
        )
        .child(scroll().grow(1.0).w_full().child(Element::from(grid)))
}

pub fn data_page() -> Element {
    let rows = use_state(|| orders(100_000));
    let query = use_state(String::new);
    let status = use_state(|| 0usize);
    let loading = use_state(|| false);
    let inspector = use_state(|| true);
    let sizes = use_state(|| vec![0.7, 0.3]);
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
        .borderless()
        .on_activate(move |i| {
            if let Some(o) = rows.with(|r| r.get(i).cloned()) {
                toast(t!("data.opened", no = o.no));
            }
        });

    let selected = state.selected_count();
    let sum: i64 = rows.with(|r| state.selected().iter().filter_map(|&i| r.get(i)).map(|o| o.cents).sum());
    let focus = state.active().or_else(|| state.selected().first().copied());
    let order = focus.and_then(|i| rows.with(|r| r.get(i).cloned()));
    let sort_info = state.sort().map(|(c, d)| {
        let name = order_columns().get(c).map(|c| c.title().to_string()).unwrap_or_default();
        format!("{name} {}", if d == SortDir::Asc { "↑" } else { "↓" })
    });

    let menu_list = menus(state, inspector, loading);
    let menu_refs: Vec<(&str, Vec<MenuEntry>)> = menu_list.iter().map(|(n, e)| (n.as_str(), e.clone())).collect();

    let tools = toolbar(vec![
        search_input(query, &t!("data.search")).w(230.0),
        toolbar_separator(),
        segmented(&filter_refs, status),
        spacer(),
        toolbar_toggle(loading, Icon::Loader, &t!("data.simulate_loading")),
        toolbar_button(Glyph::Columns, &t!("data.reset_columns")).on_click(move |_| state.reset_widths()),
        toolbar_button(Glyph::Download, &t!("data.export")).on_click(|_| {
            toast_success(t!("data.exported"));
        }),
        toolbar_separator(),
        toolbar_toggle(inspector, Glyph::PanelLeft, &t!("data.show_inspector")),
    ])
    .w_full()
    .h(48.0)
    .px(10.0)
    .border_b(HAIRLINE, t.border);

    let body: Element = if inspector.get() {
        resizable_h(sizes, vec![Pane::new(table).min(420.0), Pane::new(inspector_pane(order)).min(240.0).max(460.0)])
            .with_handle()
            .into()
    } else {
        table.into()
    };

    let left = vec![
        status_item(Some(Glyph::File.into()), t!("data.count", n = format_number(rows.with(Vec::len) as f64, 0))),
        status_item(
            None,
            if selected == 0 {
                t!("data.hint")
            } else {
                t!("data.selected", n = format_number(selected as f64, 0), sum = euro(sum))
            },
        ),
    ];
    let mut right = vec![];
    if let Some(si) = sort_info {
        right.push(status_item(Some(Glyph::ArrowUpDown.into()), si));
    }
    right.push(status_indicator(t.success, t!("data.synced")));
    right.push(status_item(None, "UTF-8"));

    col()
        .gap(14.0)
        .full()
        .child(
            row()
                .w_full()
                .gap(16.0)
                .items_end()
                .child(col().gap(3.0).grow(1.0).child(title(t!("data.title"))).child(muted(t!("data.desc")))),
        )
        .child(
            col()
                .grow(1.0)
                .w_full()
                .bg(t.background)
                .squircle(t.radius_xl())
                .hairline(t.border)
                .shadows(t.shadow_sm())
                .clip()
                .child(
                    row()
                        .w_full()
                        .h(48.0)
                        .px(10.0)
                        .gap(10.0)
                        .items_center()
                        .border_b(HAIRLINE, t.border)
                        .child(menubar(menu_refs))
                        .child(spacer())
                        .child(badge_outline(&t!("data.rows_badge"))),
                )
                .child(tools)
                .child(stack().grow(1.0).w_full().child(body))
                .child(status_bar(left, right)),
        )
}
