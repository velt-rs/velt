# Recipes

> Copy-paste solutions for common app features: app shell, modal forms, tables, lists, settings, command palette, toasts, async loading, shortcuts, persistence and more. Every recipe compiles against this version of Velt.

Most recipes are a component function: state comes in as signals (created once in `main()`),
the function returns an `Element`, and you call it from your view. Window-opening programs are
marked `no_run`.

## 1. App shell with a sidebar

```rust
use velt::prelude::*;

#[derive(Clone, Copy, PartialEq)]
enum Section {
    Inbox,
    Projects,
    Settings,
}

fn nav_item(label: &str, ic: Icon, section: Section, current: Signal<Section>) -> Element {
    let t = theme();
    let active = current.get() == section;
    row()
        .h(32.0)
        .px(10.0)
        .gap(8.0)
        .items_center()
        .radius(t.radius_md())
        .bg(if active { t.sidebar_accent } else { Color::TRANSPARENT })
        .color(if active { t.sidebar_accent_foreground } else { t.sidebar_foreground })
        .hover(move |v| v.bg(t.sidebar_accent))
        .on_click(move |_| current.set(section))
        .child(icon(ic).icon_size(15.0))
        .child(text(label).font_size(13.0).medium())
}

fn app_shell(current: Signal<Section>) -> Element {
    let t = theme();
    let sidebar = col()
        .w(220.0)
        .h_full()
        .px(8.0)
        .pb(8.0)
        .gap(2.0)
        .bg(t.sidebar)
        .border_r(1.0, t.sidebar_border)
        .child(titlebar_spacer()) // room for the macOS traffic lights, draggable
        .child(nav_item("Inbox", Icon::Bell, Section::Inbox, current))
        .child(nav_item("Projects", Icon::Layers, Section::Projects, current))
        .child(spacer())
        .child(nav_item("Settings", Icon::Settings, Section::Settings, current));
    let page = match current.get() {
        Section::Inbox => col().gap(4.0).child(title("Inbox")).child(muted("3 unread messages")),
        Section::Projects => col().gap(4.0).child(title("Projects")).child(muted("No projects yet")),
        Section::Settings => col().gap(4.0).child(title("Settings")),
    };
    row()
        .full()
        .child(sidebar)
        .child(col().grow(1.0).h_full().child(titlebar_spacer()).child(scroll().grow(1.0).p(24.0).child(page)))
}

// main(): let section = Signal::new(Section::Inbox);
//         App::new(move |_cx| app_shell(section)).run();
# let _ = app_shell(Signal::new(Section::Inbox));
```

For back/forward history use a `Router` instead of a plain signal
([Routing, forms and i18n](crate::guide::routing_forms_i18n)).

## 2. Modal form with validation

*Uses the optional kit — enable it with `velt add kit`.*

```rust
# velt::__doc_kit! {
use velt::prelude::*;

fn new_project_dialog(open: Signal<bool>, projects: Signal<Vec<String>>) -> Element {
    let name = use_state(String::new);
    let repo = use_state(String::new);
    let form = use_form();
    let name_rules = [Rule::Required, Rule::MinLen(3)];
    let repo_rules = [Rule::Custom(|s| {
        if s.starts_with("https://") { Ok(()) } else { Err("Use an https:// URL.".into()) }
    })];
    let fields = col()
        .gap(12.0)
        .child(form.field("Name", name, "My project", &name_rules))
        .child(form.field("Repository", repo, "https://github.com/…", &repo_rules));
    let create = button_primary("Create").test_id("create-project").on_click(move |_| {
        if form.submit(&[(name, &name_rules[..]), (repo, &repo_rules[..])]) {
            projects.update(|p| p.push(name.get()));
            toast_success(format!("Created {}", name.get()));
            name.set(String::new());
            repo.set(String::new());
            form.reset();
            open.set(false);
        }
    });
    Dialog::new(open)
        .title("New project")
        .description("Give it a name and link a repository.")
        .child(fields)
        .footer(button("Cancel").on_click(move |_| open.set(false)))
        .footer(create)
        .into()
}

let open = Signal::new(false);
let projects = Signal::new(Vec::<String>::new());
let page = col()
    .child(button_primary("New project").on_click(move |_| open.set(true)))
    .child(new_project_dialog(open, projects));
# let _ = page;
# }
```

When the dialog opens, its first text field gets keyboard focus; Tab stays inside, Escape and
a click outside close it. The toast appears on its own.

## 3. Confirm before deleting

*Uses the optional kit — enable it with `velt add kit`.*

One dialog for the whole list; the row only remembers *what* to delete:

```rust
# velt::__doc_kit! {
use velt::prelude::*;

fn file_list(files: Signal<Vec<String>>, confirm_open: Signal<bool>, pending: Signal<Option<String>>) -> Element {
    let rows = files.get().into_iter().map(move |name| {
        let target = name.clone();
        row()
            .key(name.clone())
            .h(36.0)
            .items_center()
            .child(text(name).grow(1.0))
            .child(button_ghost("Delete").on_click(move |_| {
                pending.set(Some(target.clone()));
                confirm_open.set(true);
            }))
    });
    let delete = button_destructive("Delete").on_click(move |_| {
        if let Some(name) = pending.get() {
            files.update(|v| v.retain(|f| *f != name));
            toast(format!("Deleted {name}"));
        }
        confirm_open.set(false);
    });
    let question = format!("\"{}\" will be removed permanently.", pending.get().unwrap_or_default());
    col().children(rows).child(
        Dialog::new(confirm_open)
            .title("Delete file?")
            .description(&question)
            .footer(button("Cancel").on_click(move |_| confirm_open.set(false)))
            .footer(delete),
    )
}

# let _ = file_list(Signal::new(vec!["a.txt".into()]), Signal::new(false), Signal::new(None));
# }
```

## 4. Toast on save (button and ⌘S)

*Uses the optional kit — enable it with `velt add kit`.*

```rust
# velt::__doc_kit! {
use velt::prelude::*;

fn editor(doc: Signal<String>, saved: Signal<String>) -> Element {
    // Copy closure (captures only signals): usable in several handlers.
    let save = move || {
        saved.set(doc.get());
        toast_success("Saved");
    };
    let dirty = doc.get() != saved.get();
    stack()
        .full()
        .on_key(move |k| {
            if k.modifiers.primary() && k.is_char("s") {
                save();
                return true;
            }
            false
        })
        .child(
            col()
                .full()
                .p(16.0)
                .gap(8.0)
                .child(
                    row()
                        .gap(8.0)
                        .items_center()
                        .child(title("Notes"))
                        .child_if(dirty, || badge_secondary("Unsaved"))
                        .child(spacer())
                        .child(button_primary("Save").disabled(!dirty).on_click(move |_| save())),
                )
                .child(textarea(doc, "Write something …").grow(1.0)),
        )
}

# let _ = editor(Signal::new(String::new()), Signal::new(String::new()));
# }
```

For slow saves show progress in the same toast: `let id = toast_loading("Saving …");` and
later `update_toast(id, Toast::success("Saved"))`.

## 5. Dark-mode toggle

```rust
use velt::prelude::*;

let header = row()
    .gap(8.0)
    .items_center()
    .child(title("My app"))
    .child(spacer())
    .child(theme_toggle()) // ready-made light/dark icon button
    .child(theme_switcher()); // System / Light / Dark

// Your own control:
let custom = button_ghost(if is_dark() { "Light mode" } else { "Dark mode" })
    .on_click(|_| set_dark(!is_dark()));

// Colors that depend on the mode: prefer theme tokens; if you must branch, use is_dark().
let accent = if is_dark() { Color::hex(0xa78bfa) } else { Color::hex(0x6d28d9) };
# let _ = (header, custom, accent);
```

`set_dark(..)` and `set_theme_mode(..)` cross-fade the whole UI. To remember the choice
across restarts see recipe 20.

## 6. Settings page

```rust
use velt::prelude::*;

#[derive(Clone, Copy)]
struct Settings {
    notifications: Signal<bool>,
    sounds: Signal<bool>,
    language: Signal<usize>,
    density: Signal<usize>,
    volume: Signal<f32>,
}

fn setting_row(name: &str, description: &str, control: Element) -> Element {
    row()
        .gap(16.0)
        .py(10.0)
        .items_center()
        .child(col().grow(1.0).gap(2.0).child(label(name)).child(muted(description)))
        .child(control)
}

fn settings_page(s: Settings) -> Element {
    let volume = format!("{} %", (s.volume.get() * 100.0).round());
    col()
        .w(600.0)
        .p(24.0)
        .gap(16.0)
        .child(title("Settings"))
        .child(
            card()
                .child(card_header("Notifications", "Choose what you hear about."))
                .child(setting_row("Desktop notifications", "Show a banner for new messages.", switch(s.notifications)))
                .child(separator())
                .child(setting_row("Sounds", "Play a sound for new messages.", switch(s.sounds))),
        )
        .child(
            card()
                .child(card_header("Appearance", "Theme, language and density."))
                .child(setting_row("Theme", "Follow the system or pick one.", theme_switcher()))
                .child(separator())
                .child(setting_row("Language", "Menus and dates.", select(&["English", "Deutsch"], s.language).w(160.0)))
                .child(separator())
                .child(setting_row("Density", "Spacing in lists.", segmented(&["Compact", "Comfortable"], s.density)))
                .child(separator())
                .child(setting_row("Volume", &volume, slider(s.volume).w(160.0))),
        )
}

let s = Settings {
    notifications: Signal::new(true),
    sounds: Signal::new(false),
    language: Signal::new(0),
    density: Signal::new(1),
    volume: Signal::new(0.6),
};
# let _ = settings_page(s);
```

Every control writes its signal. To apply or save a setting when the user changes it, add
`.on_change(|value| ..)` to the control — for the language:
`select(&["English", "Deutsch"], s.language).on_change(|label| set_locale(if label == "Deutsch" { "de" } else { "en" }))`.
Recipe 20 saves the settings across restarts.

## 7. Searchable list with an empty state

*Uses the optional kit — enable it with `velt add kit`.*

```rust
# velt::__doc_kit! {
use velt::prelude::*;

fn fruit_picker(query: Signal<String>) -> Element {
    let all = ["Apple", "Apricot", "Banana", "Blueberry", "Cherry", "Grape", "Mango", "Orange"];
    let q = query.get().to_lowercase();
    let hits: Vec<&str> = all.iter().copied().filter(|f| f.to_lowercase().contains(&q)).collect();
    let t = theme();
    col()
        .w(320.0)
        .gap(8.0)
        .child(search_input(query, "Search fruit …"))
        .child(caption(format!("{} of {}", hits.len(), all.len())))
        .child(scroll().h(240.0).child(col().gap(2.0).children(hits.iter().map(|name| {
            row()
                .key(*name)
                .h(30.0)
                .px(8.0)
                .items_center()
                .radius(t.radius_sm())
                .hover(move |v| v.bg(t.accent))
                .child(text(*name))
        }))))
        .child_if(hits.is_empty(), || empty_state(Icon::Search, "No results", "Try another search term."))
}

# let _ = fruit_picker(Signal::new("an".into()));
# }
```

Filtering in the view is fine for thousands of items. For huge lists combine it with
`virtual_list` (recipe 9).

## 8. Sortable, filterable table

```rust
use velt::prelude::*;

#[derive(Clone)]
struct Invoice {
    id: u32,
    customer: String,
    amount: f64,
    paid: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum SortBy {
    Customer,
    Amount,
}

fn header_cell(name: &str, column: SortBy, sort: Signal<(SortBy, bool)>, width: f32) -> Element {
    let (by, ascending) = sort.get();
    let arrow = match (by == column, ascending) {
        (true, true) => " ↑",
        (true, false) => " ↓",
        _ => "",
    };
    row()
        .w(width)
        .cursor(Cursor::Pointer)
        .on_click(move |_| sort.update(|s| *s = if s.0 == column { (column, !s.1) } else { (column, true) }))
        .child(text(format!("{name}{arrow}")).font_size(12.0).medium().color(theme().muted_foreground))
}

fn invoice_table(invoices: Signal<Vec<Invoice>>, filter: Signal<String>, sort: Signal<(SortBy, bool)>) -> Element {
    let t = theme();
    let q = filter.get().to_lowercase();
    let (by, ascending) = sort.get();
    let mut rows: Vec<Invoice> =
        invoices.with(|v| v.iter().filter(|i| i.customer.to_lowercase().contains(&q)).cloned().collect());
    rows.sort_by(|a, b| {
        let ord = match by {
            SortBy::Customer => a.customer.cmp(&b.customer),
            SortBy::Amount => a.amount.total_cmp(&b.amount),
        };
        if ascending { ord } else { ord.reverse() }
    });
    let header = row()
        .h(36.0)
        .px(12.0)
        .items_center()
        .border_b(1.0, t.border)
        .child(text("#").w(60.0).font_size(12.0).color(t.muted_foreground))
        .child(header_cell("Customer", SortBy::Customer, sort, 220.0))
        .child(header_cell("Amount", SortBy::Amount, sort, 120.0))
        .child(text("Status").font_size(12.0).color(t.muted_foreground));
    let body = rows.into_iter().map(|inv| {
        row()
            .key(inv.id)
            .h(40.0)
            .px(12.0)
            .items_center()
            .border_b(1.0, t.border)
            .hover(move |v| v.bg(t.muted))
            .child(text(inv.id.to_string()).w(60.0).tabular())
            .child(text(inv.customer).w(220.0).truncate())
            .child(text(format!("{} €", format_number(inv.amount, 2))).w(120.0).tabular())
            .child(if inv.paid { badge_secondary("Paid") } else { badge_destructive("Open") })
    });
    col()
        .gap(12.0)
        .child(search_input(filter, "Filter customers …").w(280.0))
        .child(card().p(0.0).gap(0.0).clip().child(header).children(body))
}

let invoices = Signal::new(vec![
    Invoice { id: 1, customer: "Acme".into(), amount: 1200.0, paid: true },
    Invoice { id: 2, customer: "Globex".into(), amount: 310.5, paid: false },
]);
# let _ = invoice_table(invoices, Signal::new(String::new()), Signal::new((SortBy::Customer, true)));
```

`velt add data-table` installs a ready-made table component as editable source.

## 9. Ten thousand rows

```rust
use velt::prelude::*;

fn log_view(lines: Signal<Vec<String>>) -> Element {
    let count = lines.with(|l| l.len());
    virtual_list(count, 24.0, move |i| {
        let line = lines.with(|l| l.get(i).cloned().unwrap_or_default());
        row().h(24.0).px(12.0).items_center().child(text(line).mono().font_size(12.0).truncate())
    })
    .h(400.0)
}

let lines = Signal::new((0..10_000).map(|i| format!("{i:05} GET /api/items 200")).collect::<Vec<_>>());
# let _ = log_view(lines);
```

`virtual_list(count, row_height, build_row)` builds only the visible rows, so a million items
cost the same as twenty. Every row must have exactly `row_height`.

## 10. Async loading with a spinner

```rust,no_run
use std::time::Duration;
use velt::prelude::*;

fn fetch_users() -> Result<Vec<String>, String> {
    std::thread::sleep(Duration::from_millis(800)); // stands in for an HTTP request
    Ok(vec!["Ada".into(), "Grace".into(), "Linus".into()])
}

#[track_caller]
fn user_list() -> Element {
    // Starts loading when the component first appears; the result rebuilds the view.
    let users = use_resource((), fetch_users);
    let content = match users.get() {
        ResourceState::Loading(None) => {
            row().gap(8.0).items_center().child(spinner(16.0)).child(muted("Loading users …"))
        }
        // While reloading, the old list stays visible.
        ResourceState::Loading(Some(list)) | ResourceState::Ready(list) => {
            col().gap(4.0).children(list.into_iter().map(text))
        }
        ResourceState::Error(e) => alert_destructive("Could not load users", &e),
    };
    col()
        .gap(12.0)
        .child(button_primary("Reload").disabled(users.is_loading()).on_click(move |_| users.refetch()))
        .child(content)
}

fn main() {
    App::new(|_cx| col().p(24.0).child(user_list())).run();
}
```

Load on demand instead of on appearance: build the component only after a click
(`.child_if(show.get(), || user_list())`). Results that depend on input take it as the key:
`use_resource(query.clone(), move || search(&query))` reloads when the query changes and drops
answers to outdated queries.

Placeholders instead of a spinner, shaped like the content that comes: `skeleton_text(max_w,
font_size)` for a line of text, `skeleton(w, h)` for a fixed box, `skeleton_base()` for your own
shape (`skeleton_base().square(32.0).rounded_full()` for an avatar). Keep the real layout – same
rows, same heights, same columns – so nothing jumps when the data arrives. Placeholders wait
`SKELETON_DELAY` (150 ms) before they fade in, so fast loads show none, and pulse slowly (2.4 s).
Let the loaded content arrive with `.enter(Enter::RISE).transition(Spring::REVEAL)`.

## 11. Keyboard shortcuts with a help dialog

```rust
use velt::prelude::*;

fn shortcut_row(keys: &str, what: &str) -> Element {
    row().gap(12.0).items_center().child(kbd(keys).w(72.0)).child(text(what))
}

fn counter_with_shortcuts(count: Signal<i32>, help_open: Signal<bool>) -> Element {
    col()
        .full()
        .p(24.0)
        .gap(12.0)
        .on_key(move |k| {
            let step = if k.modifiers.primary() { 10 } else { 1 };
            match k.key {
                Key::Up => count.update(|n| *n += step),
                Key::Down => count.update(|n| *n -= step),
                _ if k.is_char("?") => help_open.toggle(),
                _ => return false, // not ours: let others handle it
            }
            true
        })
        .child(title(format!("Count: {}", count.get())))
        .child(muted("↑ / ↓ to change, ? for help"))
        .child(
            Dialog::new(help_open)
                .title("Keyboard shortcuts")
                .description("Work faster without the mouse.")
                .child(shortcut_row("↑ / ↓", "Change the count by 1"))
                .child(shortcut_row("⌘↑ / ⌘↓", "Change the count by 10"))
                .child(shortcut_row("?", "Show this help")),
        )
}

# let _ = counter_with_shortcuts(Signal::new(0), Signal::new(false));
```

`on_key` handlers are global (no focus needed) and are asked topmost first until one returns
`true`. A focused text field gets keys first, so typing "?" into a field does not open the
help.

## 12. Command palette (⌘K)

*Uses the optional kit — enable it with `velt add kit`.*

```rust
# velt::__doc_kit! {
use velt::prelude::*;

struct PaletteCommand {
    label: &'static str,
    shortcut: &'static str,
    run: fn(),
}

fn command_palette(open: Signal<bool>, query: Signal<String>, commands: &[PaletteCommand]) -> Element {
    if !open.get() {
        return div().hidden(true);
    }
    let t = theme();
    let q = query.get().to_lowercase();
    let matches: Vec<&PaletteCommand> = commands.iter().filter(|c| c.label.to_lowercase().contains(&q)).collect();
    let first = matches.first().map(|c| c.run);
    let close = move || {
        open.set(false);
        query.set(String::new());
    };
    let mut list = col().p(6.0).gap(2.0);
    for cmd in &matches {
        let run = cmd.run;
        let shortcut = (!cmd.shortcut.is_empty()).then_some(cmd.shortcut);
        list = list.child(menu_item(None, cmd.label, shortcut).on_click(move |_| {
            close();
            run();
        }));
    }
    if matches.is_empty() {
        list = list.child(muted("No matching command").p(8.0));
    }
    viewport_portal(
        col()
            .full()
            .pt(120.0)
            .items_center()
            .bg(t.overlay)
            .on_click(move |_| close()) // click on the backdrop
            .on_key(move |k| {
                if k.key == Key::Escape {
                    close();
                    return true;
                }
                false
            })
            .child(
                col()
                    .w(480.0)
                    .bg(t.popover)
                    .color(t.popover_foreground)
                    .squircle(t.radius_xl())
                    .hairline(t.elevated_border())
                    .shadows(t.shadow_2xl())
                    .clip()
                    .opaque() // clicks on the panel do not reach the backdrop
                    .enter(Enter::POP)
                    .child(
                        input(query, "Type a command …").m(8.0).test_id("palette-input").on_submit(move |_| {
                            if let Some(run) = first {
                                close();
                                run();
                            }
                        }),
                    )
                    .child(separator())
                    .child(list),
            ),
    )
}

let open = Signal::new(false);
let query = Signal::new(String::new());
let commands = [
    PaletteCommand { label: "Toggle dark mode", shortcut: "⌘D", run: || set_dark(!is_dark()) },
    PaletteCommand { label: "Show notification", shortcut: "", run: || { toast("Hello!"); } },
];
let root = stack()
    .full()
    .on_key(move |k| {
        if k.modifiers.primary() && k.is_char("k") {
            open.toggle();
            return true;
        }
        false
    })
    .child(text("⌘K opens the palette"))
    .child(command_palette(open, query, &commands));
# let _ = root;
# }
```

`viewport_portal` is modal: the input is focused when the palette opens and Tab stays inside.
Enter runs the first match. `velt add command-palette` installs a styled palette with icons
as editable source.

## 13. Tabs

```rust
use velt::prelude::*;

fn project_tabs(tab: Signal<usize>) -> Element {
    let content = match tab.get() {
        0 => col().gap(8.0).child(subheading("Overview")).child(body("Everything at a glance.")),
        1 => col().gap(8.0).child(subheading("Activity")).child(body("No activity yet.")),
        _ => col().gap(8.0).child(subheading("Settings")).child(muted("Project settings go here.")),
    };
    col()
        .gap(16.0)
        .child(tabs(&["Overview", "Activity", "Settings"], tab))
        .child(content.key(tab.get()).enter(Enter::FADE)) // new key per tab = fade in on switch
}

# let _ = project_tabs(Signal::new(0));
```

Tab content is rebuilt on switch, so `use_state` inside a tab starts fresh each time. Keep
state that must survive in signals outside.

## 14. Master–detail

*Uses the optional kit — enable it with `velt add kit`.*

```rust
# velt::__doc_kit! {
use velt::prelude::*;

#[derive(Clone)]
struct Contact {
    id: u32,
    name: String,
    email: String,
}

fn contacts_view(contacts: Signal<Vec<Contact>>, selected: Signal<Option<u32>>) -> Element {
    let t = theme();
    let items = contacts.get().into_iter().map(|c| {
        let id = c.id;
        let active = selected.get() == Some(id);
        col()
            .key(id)
            .px(10.0)
            .py(8.0)
            .radius(t.radius_md())
            .bg(if active { t.accent } else { Color::TRANSPARENT })
            .hover(move |v| v.bg(t.accent))
            .on_click(move |_| selected.set(Some(id)))
            .child(text(c.name).medium())
            .child(muted(c.email).truncate())
    });
    let current = selected.get().and_then(|id| contacts.with(|v| v.iter().find(|c| c.id == id).cloned()));
    let detail = match current {
        Some(c) => col().p(24.0).gap(8.0).child(title(c.name)).child(muted(c.email)),
        None => col().full().center().child(empty_state(Icon::List, "No contact selected", "Pick someone on the left.")),
    };
    row()
        .full()
        .child(scroll().w(260.0).h_full().p(8.0).border_r(1.0, t.border).child(col().gap(2.0).children(items)))
        .child(col().grow(1.0).h_full().child(detail))
}

let contacts = Signal::new(vec![Contact { id: 1, name: "Ada Lovelace".into(), email: "ada@example.com".into() }]);
# let _ = contacts_view(contacts, Signal::new(Some(1)));
# }
```

A resizable divider instead of the fixed width: `split_h(width_signal, min, max, left, right)`.

## 15. Row actions: "⋯" menu and right-click

*Uses the optional kit — enable it with `velt add kit`.*

```rust
# velt::__doc_kit! {
use velt::prelude::*;

fn file_row(name: String, files: Signal<Vec<String>>) -> Element {
    let entries = |name: &str| {
        let (copy_name, delete_name) = (name.to_string(), name.to_string());
        vec![
            MenuEntry::item("Copy name").icon(Icon::Copy).on_select(move || clipboard::set(&copy_name)),
            MenuEntry::separator(),
            MenuEntry::item("Delete").glyph(Glyph::Trash).destructive().on_select(move || {
                files.update(|v| v.retain(|f| *f != delete_name));
            }),
        ]
    };
    // with_key: the menus' internal state follows the file, not the row position.
    with_key(&name, || {
        context_menu(
            row()
                .h(36.0)
                .px(10.0)
                .items_center()
                .child(text(name.as_str()).grow(1.0))
                .child(dropdown_menu(icon_button_vec(Icon::MoreHorizontal).aria_label("More actions"), entries(&name))),
            entries(&name),
        )
    })
}

let files = Signal::new(vec!["notes.md".to_string(), "todo.txt".to_string()]);
let list = col().children(files.get().into_iter().map(|f| file_row(f, files)));
# let _ = list;
# }
```

Both menus support arrow keys, Enter and Escape and close on a click outside.

## 16. Todo list with per-item state

Signals can live inside your data. Create them when the item is created (in a handler, not in
the view) and free them with `dispose()` when the item is removed:

```rust
use velt::prelude::*;

#[derive(Clone)]
struct Task {
    id: u32,
    title: String,
    done: Signal<bool>,
}

fn todo_list(tasks: Signal<Vec<Task>>, draft: Signal<String>, next_id: Signal<u32>) -> Element {
    let add = move || {
        let title = draft.get().trim().to_string();
        if title.is_empty() {
            return;
        }
        let id = next_id.get();
        next_id.set(id + 1);
        let done = Signal::new(false);
        tasks.update(|v| v.push(Task { id, title, done }));
        draft.set(String::new());
    };
    let clear_done = move |_: &EventCx| {
        let mut removed = Vec::new();
        tasks.update(|v| {
            v.retain(|t| {
                let keep = !t.done.get();
                if !keep {
                    removed.push(t.done);
                }
                keep
            })
        });
        for s in removed {
            s.dispose();
        }
    };
    let open = tasks.with(|v| v.iter().filter(|t| !t.done.get()).count());
    col()
        .w(360.0)
        .gap(8.0)
        .child(
            row()
                .gap(8.0)
                .child(input(draft, "What needs to be done?").grow(1.0).on_submit(move |_| add()))
                .child(button_primary("Add").on_click(move |_| add())),
        )
        .children(tasks.get().into_iter().map(|t| checkbox(t.done, &t.title).key(t.id)))
        .child(row().items_center().child(muted(format!("{open} open"))).child(spacer()).child(button_ghost("Clear done").on_click(clear_done)))
}

# let _ = todo_list(Signal::new(Vec::new()), Signal::new(String::new()), Signal::new(1));
```

## 17. Multi-step wizard

*Uses the optional kit — enable it with `velt add kit`.*

```rust
# velt::__doc_kit! {
use velt::prelude::*;

fn signup_wizard(step: Signal<usize>, name: Signal<String>, plan: Signal<usize>) -> Element {
    let labels = ["Account", "Plan", "Confirm"];
    let plans = ["Free", "Pro", "Team"];
    let content = match step.get() {
        0 => col().gap(8.0).child(field_label("Your name")).child(input(name, "Ada Lovelace")),
        1 => col().gap(8.0).child(field_label("Plan")).child(radio_group(&plans, plan)),
        _ => col()
            .gap(4.0)
            .child(text(format!("Name: {}", name.get())))
            .child(text(format!("Plan: {}", plans[plan.get()]))),
    };
    let last = step.get() == labels.len() - 1;
    let can_continue = step.get() != 0 || !name.get().trim().is_empty();
    card()
        .w(440.0)
        .child(steps(&labels, step.get()))
        .child(content.key(step.get()).enter(Enter::slide(16.0, 0.0)))
        .child(
            card_footer()
                .child(button("Back").disabled(step.get() == 0).on_click(move |_| step.update(|s| *s = s.saturating_sub(1))))
                .child(button_primary(if last { "Finish" } else { "Continue" }).disabled(!can_continue).on_click(
                    move |_| {
                        if last {
                            toast_success("Account created");
                            step.set(0);
                        } else {
                            step.update(|s| *s += 1);
                        }
                    },
                )),
        )
}

# let _ = signup_wizard(Signal::new(0), Signal::new(String::new()), Signal::new(0));
# }
```

## 18. Search as you type (debounced)

Run an expensive search 300 ms after the last keystroke:

```rust
use std::time::Duration;
use velt::prelude::*;

fn search_box(query: Signal<String>, results: Signal<Vec<String>>, generation: Signal<u32>) -> Element {
    let field = input(query, "Search the docs …").on_change(move |text| {
        let ticket = generation.get() + 1;
        generation.set(ticket);
        let q = text.to_string();
        set_timeout(Duration::from_millis(300), move || {
            if generation.get() == ticket {
                // only the newest keystroke wins
                results.set(vec![format!("Result for \"{q}\"")]);
            }
        });
    });
    col().gap(8.0).child(field).children(results.get().into_iter().map(text))
}

# let _ = search_box(Signal::new(String::new()), Signal::new(Vec::new()), Signal::new(0));
```

Timers outlive components. These signals come from `main()` and live forever; if a timer
touches `use_state` signals of a component that may disappear, writes are ignored once it is
gone, and reads need `try_get()` instead of `get()`.

## 19. Copy to clipboard

*Uses the optional kit — enable it with `velt add kit`.*

```rust
# velt::__doc_kit! {
use velt::prelude::*;

fn api_key_field(key: &str) -> Element {
    let value = key.to_string();
    row()
        .gap(8.0)
        .items_center()
        .child(code_inline(key))
        .child(
            icon_button_vec(Icon::Copy).aria_label("Copy API key").tooltip("Copy").on_click(move |_| {
                clipboard::set(&value);
                toast_success("Copied to clipboard");
            }),
        )
}

# let _ = api_key_field("sk-live-1234");
# }
```

## 20. Settings that save

Save a setting in the `.on_change` handler of its control — the moment the user changes it.
The view only reads signals. Passing the `save` function in keeps the page testable: the app
writes the prefs file, the test records the calls.

```rust
# velt::__doc_testing! {
use std::rc::Rc;
use velt::prelude::*;
use velt::testing::TestApp;

#[derive(Clone, Copy)]
struct Settings {
    text_size: Signal<usize>,
    spell_check: Signal<bool>,
}

const SIZES: [&str; 3] = ["Small", "Medium", "Large"];

/// Where a changed setting goes: `(key, value)`.
type Save = Rc<dyn Fn(&str, &str)>;

fn settings_page(s: Settings, save: Save) -> Element {
    let (save_theme, save_size, save_spell) = (save.clone(), save.clone(), save);
    col()
        .p(24.0)
        .gap(12.0)
        .child(theme_switcher().on_change(move |mode| save_theme("theme", mode))) // "system" / "light" / "dark"
        .child(select(&SIZES, s.text_size).w(160.0).on_change(move |size| save_size("text_size", size)))
        .child(
            row()
                .gap(8.0)
                .items_center()
                .child(switch(s.spell_check).test_id("spell-check").on_change(move |on| save_spell("spell_check", on)))
                .child(label("Check spelling")),
        )
}

// The test: nothing is saved at start, every change is saved once.
let s = Settings { text_size: Signal::new(1), spell_check: Signal::new(true) };
let saved = Signal::new(Vec::<String>::new());
let record: Save = Rc::new(move |key: &str, value: &str| saved.update(|l| l.push(format!("{key}={value}"))));
let mut app = TestApp::new(move |_| settings_page(s, record.clone()));
assert!(saved.get().is_empty());
app.click("#spell-check").click("Dark");
assert_eq!(saved.get(), ["spell_check=false", "theme=dark"]);
# }
```

In the app, `save` writes the prefs file (feature `cloud`), and `main()` restores the values
before the window opens:

```rust,no_run
# velt::__doc_cloud! {
# use std::rc::Rc;
use velt::prelude::*;
# #[derive(Clone, Copy)]
# struct Settings { text_size: Signal<usize>, spell_check: Signal<bool> }
# const SIZES: [&str; 3] = ["Small", "Medium", "Large"];
# type Save = Rc<dyn Fn(&str, &str)>;
# fn settings_page(_s: Settings, _save: Save) -> Element { col() }

const APP_ID: &str = "com.example.notes";

match cloud::pref_get_str(APP_ID, "theme").as_deref() {
    Some("light") => set_theme_mode(ThemeMode::Light),
    Some("dark") => set_theme_mode(ThemeMode::Dark),
    _ => {}
}
let pref = |key: &str| cloud::pref_get_str(APP_ID, key);
let s = Settings {
    text_size: Signal::new(pref("text_size").and_then(|v| SIZES.iter().position(|s| *s == v)).unwrap_or(1)),
    spell_check: Signal::new(pref("spell_check").as_deref() != Some("false")),
};
let save: Save = Rc::new(|key: &str, value: &str| {
    if let Err(e) = cloud::pref_set_str(APP_ID, key, value) {
        report_error(&format!("Could not save {key}: {e}"));
    }
});
App::new(move |_cx| settings_page(s, save.clone())).run();
# }
```

Values are stored as JSON in the app's config folder (`cloud::prefs_path(APP_ID)`). Secrets
such as API keys belong in the keychain instead (`velt::secrets`, feature `secrets`). A value
that changes in several places (a menu entry, a shortcut and a settings page) gets one function
that sets the signal and saves; every handler calls it.

## 21. Responsive layout

```rust
use velt::prelude::*;

fn kpi_grid(width: f32) -> Element {
    let columns = if width < 700.0 { 1 } else if width < 1100.0 { 2 } else { 4 };
    let kpis = [("Revenue", "12,480 €"), ("Users", "1,204"), ("Churn", "2.1 %"), ("NPS", "48")];
    grid(columns).gap(16.0).p(24.0).children(kpis.iter().map(|(name, value)| stat_card(name, *value, "", Icon::Zap)))
}

// In the view: App::new(|cx| kpi_grid(cx.viewport().w)).run();
# let _ = kpi_grid(900.0);
```

Resizing the window rebuilds the view, so breakpoints just work.

## 22. Drop files onto the window

```rust,no_run
use std::path::PathBuf;
use velt::prelude::*;

fn main() {
    let files = Signal::new(Vec::<PathBuf>::new());
    App::new(move |_cx| {
        let dropped = os::take_dropped_files(); // files dropped since the last build
        if !dropped.is_empty() {
            files.update(|f| f.extend(dropped));
        }
        let t = theme();
        let hovering = os::hovered_file().is_some();
        col()
            .full()
            .p(24.0)
            .gap(8.0)
            .child(
                col()
                    .h(160.0)
                    .center()
                    .squircle(t.radius_lg())
                    .border(1.5, if hovering { t.primary } else { t.border })
                    .bg(if hovering { t.accent } else { t.card })
                    .child(muted("Drop files here")),
            )
            .children(files.get().into_iter().map(|p| text(p.display().to_string())))
    })
    .run();
}
```

## 23. Custom title bar (macOS)

On macOS the content extends under the transparent title bar. Use `titlebar_spacer()` for an
empty draggable strip, or build your own bar:

```rust
use velt::prelude::*;

fn title_bar(title_text: &str) -> Element {
    let t = theme();
    row()
        .h(40.0)
        .px(12.0)
        .gap(8.0)
        .items_center()
        .border_b(1.0, t.border)
        .drag_window() // drag the window by the bar
        .child(controls_spacer()) // keep the traffic lights free
        .child(text(title_text).font_size(13.0).semibold())
        .child(spacer())
        .child(theme_toggle())
}

# let _ = title_bar("Notes");
```

On Windows and Linux the system draws the title bar, and both spacers have no width or
height there. Headless screenshots use the title bar of the system they run on, so a Linux CI
run shows the Windows/Linux layout.

## 24. Timer and virtual time

A countdown with Start and Stop: `set_interval` returns a `TimerHandle`, Stop cancels it, and
the interval cancels itself at zero. In a `velt::testing` test the clock is virtual, so a minute
of countdown takes no real time.

```rust
# velt::__doc_testing! {
use std::time::Duration;
use velt::prelude::*;
use velt::testing::TestApp;

#[derive(Clone, Copy)]
struct Countdown {
    left: Signal<u32>,
    timer: Signal<Option<TimerHandle>>,
}

impl Countdown {
    fn new(seconds: u32) -> Self {
        Countdown { left: Signal::new(seconds), timer: Signal::new(None) }
    }

    fn start(self) {
        self.stop();
        let tick = set_interval(Duration::from_secs(1), move || {
            self.left.update(|s| *s = s.saturating_sub(1));
            if self.left.get() == 0 {
                self.stop();
            }
        });
        self.timer.set(Some(tick));
    }

    fn stop(self) {
        if let Some(tick) = self.timer.get() {
            tick.cancel();
        }
        self.timer.set(None);
    }
}

fn countdown_view(c: Countdown) -> Element {
    row()
        .gap(8.0)
        .items_center()
        .child(text(format!("{} s", c.left.get())).tabular().test_id("left"))
        .child(button("Start").on_click(move |_| c.start()))
        .child(button("Stop").on_click(move |_| c.stop()))
}

// The test: `wait_ms` moves the virtual clock, timers fire on time.
let c = Countdown::new(20);
let mut app = TestApp::new(move |_| countdown_view(c));
app.click("Start").wait_ms(5_000);
app.assert_text("#left", "15 s");
app.click("Stop").wait_ms(5_000);
app.assert_text("#left", "15 s");
app.click("Start").wait_ms(60_000);
app.assert_text("#left", "0 s");
assert!(c.timer.get().is_none());
# }
```

Your own time logic (a break scheduler, "saved 5 s ago") reads `velt::core::clock::now()`
instead of `Instant::now()`: the real monotonic clock in the app, the virtual one in tests.
