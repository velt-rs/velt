# Widgets catalog

> Every built-in widget and every kit component with a short example: text styles, buttons, inputs, selection controls, feedback, cards, overlays, menus, navigation, dates, charts, images and canvas.

All widgets are functions in `velt::prelude` that return an `Element`, so you can keep styling
them (`.w_full()`, `.tw("…")`, `.test_id("…")`, `.tooltip("…")`). Stateful widgets take a
`Signal` that holds their value — create it once in `main()` or with `use_state` in a
component. Kit components (marked *kit*) need the default `kit` feature.

## Text

| Function | Style |
|---|---|
| `display(s)` | hero text, very large |
| `title(s)` | page title |
| `heading(s)` | section heading |
| `subheading(s)` | smaller heading |
| `body(s)` | body copy |
| `muted(s)` | secondary text in `muted_foreground` |
| `caption(s)` | small secondary text |
| `label(s)` | small compact label (muted) |
| `field_label(s)` | form label (`text-sm font-medium`) |
| `code_inline(s)` | inline code pill |
| `text(s)` | unstyled text, inherits from its parent |
| `markdown(src)` | headings, paragraphs, lists, quotes, `**bold**`, inline and fenced code, `---` |

```rust
use velt::prelude::*;

let article = col()
    .gap(6.0)
    .child(title("Release notes"))
    .child(muted("Version 0.2 — December 2026"))
    .child(body("Velt now ships a complete guide."))
    .child(row().gap(4.0).child(text("Run")).child(code_inline("velt docs")).child(text("to read it.")))
    .child(markdown("## Highlights\n- **Doc-tested** samples\n- `llms-full.txt` for agents"));
# let _ = article;
```

All text helpers take `impl IntoText`: `&str`, `String`, `&String`, `Cow<str>` or a
`Signal<T: Display>`. Numbers need `.to_string()` or `format!`.

## Buttons

| Function | Variant |
|---|---|
| `button_primary(label)` | filled primary — the main action |
| `button(label)` / `button_outline(label)` | outline — the default for secondary actions |
| `button_secondary(label)` | filled secondary |
| `button_ghost(label)` | transparent, hover background |
| `button_destructive(label)` / `button_danger(label)` | destructive (red) |
| `button_link(label)` | text only, like a link |
| `button_icon(Icon, label)` | primary with a leading icon |
| `button_outline_icon(Icon, label)` | outline with a leading icon |
| `icon_button_vec(Icon)` | square ghost button with an icon |
| `icon_button_outline(Icon)` | square outline button with an icon |
| `icon_button(symbol)` | square ghost button with a text symbol (e.g. `"⋯"`) |

```rust
use velt::prelude::*;

let saved = Signal::new(false);
let toolbar = row()
    .gap(8.0)
    .child(button_primary("Save").test_id("save").on_click(move |_| saved.set(true)))
    .child(button("Cancel"))
    .child(button_destructive("Delete").disabled(true))
    .child(button_icon(Icon::Plus, "New"))
    .child(icon_button_vec(Icon::Settings).tooltip("Settings").aria_label("Settings"));
# let _ = toolbar;
```

Labels are `&str`; for computed labels pass `&format!(..)`. Icon-only buttons need an
`.aria_label(..)` for screen readers.

## Text input

| Function | Purpose |
|---|---|
| `input(value, placeholder)` / `text_input(..)` | single-line field bound to a `Signal<String>` |
| `textarea(value, placeholder)` | multi-line, grows with content; ⌘Enter submits |
| `search_input(value, placeholder)` | field with a leading search icon |
| `raw_input(value, placeholder: String)` (`velt::ui::raw_input`) | unstyled field for your own input widgets |

```rust
use velt::prelude::*;

let name = Signal::new(String::new());
let notes = Signal::new(String::new());
let query = Signal::new(String::new());
let form = col()
    .gap(8.0)
    .child(input(name, "Your name").test_id("name").on_submit(|v| println!("submitted {v}")))
    .child(input(Signal::new(String::new()), "Password").secure())
    .child(textarea(notes, "Notes"))
    .child(search_input(query, "Search …"));
# let _ = form;
```

`.on_submit(|text| ..)` (Enter), `.on_change(|text| ..)`, `.secure()` and `.multiline(rows)`
work on `input`, `text_input`, `textarea` and `raw_input` only — `search_input` returns a row
around the field, so react to its signal instead. See
[Text input and accessibility](crate::guide::text_input_and_accessibility).

## Selection controls

```rust
use velt::prelude::*;

let on = Signal::new(true);
let agree = Signal::new(false);
let volume = Signal::new(0.5_f32); // 0.0 ..= 1.0
let view = Signal::new(0_usize);
let size = Signal::new(1_usize);
let controls = col()
    .gap(12.0)
    .child(row().gap(8.0).child(switch(on)).child(text("Notifications"))) // toggle(on) is the same
    .child(checkbox(agree, "I agree to the terms"))
    .child(slider(volume))
    .child(segmented(&["List", "Board", "Calendar"], view)) // tabs(..) is the same
    .child(select(&["Small", "Medium", "Large"], size));
# let _ = controls;
```

| Function | Value | Notes |
|---|---|---|
| `switch(Signal<bool>)` / `toggle(..)` | on/off | animated knob |
| `checkbox(Signal<bool>, label)` | checked | label is clickable |
| `slider(Signal<f32>)` | `0.0..=1.0` | map to your range yourself |
| `segmented(&[&str], Signal<usize>)` / `tabs(..)` | selected index | sliding pill; render the page yourself |
| `select(&[&str], Signal<usize>)` | selected index | dropdown in a portal |
| `radio_group(&[&str], Signal<usize>)` *kit* | selected index | vertical; `.direction(Direction::Row)` for horizontal |
| `radio_cards(&[(&str, &str)], Signal<usize>)` *kit* | selected index | title + description cards |
| `toggle_group(&[&str], Signal<usize>)` *kit* | selected index | joined toggle buttons |
| `toggle_group_icons(&[Icon], Signal<usize>)` *kit* | selected index | icon-only |
| `toggle_group_multi(&[&str], Signal<Vec<usize>>)` *kit* | selected indices | multi-select |
| `combobox(&[&str], Signal<Option<usize>>, placeholder)` *kit* | selected index | searchable select |
| `number_input(Signal<f64>, min, max, step)` / `stepper(..)` *kit* | number | −/+ buttons, arrow keys |
| `rating(Signal<u8>, max)` *kit* | stars | `rating_display(4.5, 5)` is read-only |
| `tag_input(Signal<Vec<String>>, placeholder)` *kit* | tags | Enter adds, × removes |

```rust
use velt::prelude::*;

let plan = Signal::new(0_usize);
let align = Signal::new(1_usize);
let styles = Signal::new(vec![0_usize]);
let country = Signal::new(None::<usize>);
let qty = Signal::new(1.0_f64);
let stars = Signal::new(4_u8);
let tags = Signal::new(vec![String::from("rust")]);
let kit_controls = col()
    .gap(12.0)
    .child(radio_group(&["Monthly", "Yearly"], plan))
    .child(radio_cards(&[("Hobby", "For side projects"), ("Pro", "For teams")], plan))
    .child(toggle_group(&["Left", "Center", "Right"], align))
    .child(toggle_group_icons(&[Icon::List, Icon::LayoutDashboard], align))
    .child(toggle_group_multi(&["B", "I", "U"], styles))
    .child(combobox(&["Germany", "France", "Italy"], country, "Select a country"))
    .child(number_input(qty, 1.0, 99.0, 1.0))
    .child(rating(stars, 5))
    .child(rating_display(4.5, 5))
    .child(tag_input(tags, "Add a tag"));
# let _ = kit_controls;
```

## Chips *kit*

```rust
use velt::prelude::*;

let tags = Signal::new(vec![String::from("design"), String::from("gpu")]);
let chips = row()
    .gap(6.0)
    .child(chip("static"))
    .child(chip_removable("removable", || println!("removed")))
    .child(chip_list(tags)); // removable chips bound to a Vec<String>
# let _ = chips;
```

## Feedback and status

```rust
use velt::prelude::*;

let t = theme();
let status = col()
    .gap(10.0)
    .child(row().gap(6.0).child(badge_primary("New")).child(badge_secondary("Beta")).child(badge_outline("Draft")))
    .child(row().gap(6.0).child(badge_destructive("Failed")).child(badge("Online", t.success)))
    .child(alert(Icon::Info, "Heads up", "You can add components with `velt add`."))
    .child(alert_destructive("Upload failed", "The file is larger than 10 MB."))
    .child(progress(0.6)) // 0.0 ..= 1.0
    .child(row().gap(8.0).child(spinner(16.0)).child(skeleton(120.0, 12.0)))
    .child(row().gap(8.0).child(avatar("AL", 250.0, 32.0)).child(kbd("⌘K")));
# let _ = status;
```

| Function | Purpose |
|---|---|
| `badge_primary` / `badge_secondary` / `badge_outline` / `badge_destructive(label)` | shadcn badges |
| `badge(label, color)` | tinted status badge in any color |
| `alert(Icon, title, description)` / `alert_destructive(title, description)` | callout card |
| `progress(f32)` | progress bar, `0.0..=1.0` |
| `spinner(size)` | loading indicator, animated on the GPU (no rebuilds) |
| `skeleton(w, h)` | pulsing placeholder |
| `avatar(initials, hue, size)` | round avatar; `hue` in OKLCH degrees |
| `kbd(keys)` | keyboard shortcut cap |
| `empty_state(Icon, title, description)` *kit* | empty list / no results |

```rust
use velt::prelude::*;

let empty = empty_state(Icon::Search, "No results", "Try a different search term.")
    .child(button("Clear filters"));
# let _ = empty;
```

### Toasts *kit*

Mount `toaster()` **once** at the root, then call the `toast*` functions from anywhere on the UI
thread (handlers, timers):

```rust
use velt::prelude::*;

fn root(content: Element) -> Element {
    stack().full().child(content).child(toaster())
}

let ui = root(button_primary("Save").on_click(|_| {
    toast_success("Saved");
}));
# let _ = ui;
```

```rust
use std::time::Duration;
use velt::prelude::*;

toast("Event created");
toast_error("Could not connect");
let id = toast_loading("Uploading …");
update_toast(id, Toast::success("Uploaded").description("report.pdf, 2.1 MB"));
Toast::new("File deleted")
    .description("report.pdf was moved to the trash.")
    .action("Undo", || println!("restore"))
    .duration(Duration::from_secs(6))
    .show();
dismiss_all_toasts();
```

`toast_info`, `toast_warning`, `Toast::error/info/warning/loading`, `.kind(ToastKind::..)`,
`.persistent()` and `dismiss_toast(id)` complete the API. Toasts stay 4 s by default and
pause while hovered.

## Cards and layout helpers

```rust
use velt::prelude::*;

let c = card()
    .w(360.0)
    .child(card_header("Team", "Invite people to collaborate."))
    .child(input(Signal::new(String::new()), "name@example.com"))
    .child(card_footer().child(button("Cancel")).child(button_primary("Invite")));
let kpi = stat_card("Revenue", "12,480 €", "+8.2 % vs. last month", Icon::ArrowUpRight);
let faq = accordion("What is Velt?", body("A GPU-native UI framework in pure Rust."));
# let _ = (c, kpi, faq);
```

| Function | Purpose |
|---|---|
| `card()` | surface with border, radius, padding 20, shadow; stacks children with a gap |
| `card_header(title, description)` / `card_footer()` | header text block / right-aligned action row |
| `card_box![..]` | `card()` with children |
| `stat_card(label, value, delta, Icon)` | dashboard KPI |
| `accordion(title, content)` | collapsible section (own open state) |
| `divider()` / `separator()` | hairline separator |
| `spacer()` | flexible space |
| `titlebar_spacer()` | draggable space of the macOS title bar height (0 on Windows/Linux) |
| `controls_spacer()` | horizontal space for the macOS traffic lights |
| `split_h(Signal<f32>, min, max, left, right)` | draggable horizontal split; the signal is the right pane's width |
| `split_v(Signal<f32>, min, max, top, bottom)` | draggable vertical split; the signal is the bottom pane's height |

```rust
use velt::prelude::*;

let inspector_w = Signal::new(320.0_f32);
let editor = split_h(inspector_w, 240.0, 520.0, col().p(16.0).child(text("Canvas")), col().p(16.0).child(text("Inspector")));
# let _ = editor;
```

## Overlays

### Dialog

```rust
use velt::prelude::*;

let open = Signal::new(false);
let ui = col()
    .child(button_primary("Delete project").on_click(move |_| open.set(true)))
    .child(dialog(
        open,
        "Delete project?",
        "This cannot be undone.",
        body("All files will be removed."),
        row().gap(8.0).justify_end()
            .child(button("Cancel").on_click(move |_| open.set(false)))
            .child(button_destructive("Delete").on_click(move |_| open.set(false))),
    ));
# let _ = ui;
```

`dialog(open, title, description, content, footer)` is modal, centered, closes on Escape and on
a click outside, and keeps Tab inside. Pass `div()` for an empty content or footer.
`dialog_with_width(open, width, ..)` sets the width (default 460).

### Popover

```rust
use velt::prelude::*;

let open = Signal::new(false);
let more = popover(
    open,
    button("Options").on_click(move |_| open.toggle()),
    Placement::BottomStart,
    col()
        .child(menu_item(Some(Icon::Copy), "Duplicate", Some("⌘D")).on_click(move |_| open.set(false)))
        .child(menu_item(None, "Archive", None).on_click(move |_| open.set(false))),
);
# let _ = more;
```

`popover(open, trigger, placement, content)` only shows and hides the panel — toggle `open`
in the trigger's `on_click` and close it from the content. For menus with keyboard navigation
and click-outside handling use `dropdown_menu` (below).

### Sheet, drawer and hover card *kit*

```rust
use velt::prelude::*;

let open = Signal::new(false);
let drawer_open = Signal::new(false);
let ui = col()
    .child(button("Edit profile").on_click(move |_| open.set(true)))
    .child(sheet(open, SheetSide::Right, "Edit profile", "Changes are saved automatically.", col().child(text("…")), div()))
    .child(sheet_with_size(Signal::new(false), SheetSide::Left, 280.0, "Filters", "", div(), div()))
    .child(drawer(drawer_open, "Move goal", "Set your daily activity goal.", div(), button_primary("Submit")))
    .child(hover_card(button_link("@velt"), col().gap(4.0).child(text("Velt")).child(muted("GPU-native UI in Rust"))));
# let _ = ui;
```

`sheet(open, side, title, description, content, footer)` slides in from `SheetSide::Right`
(default), `Left`, `Top` or `Bottom`; `drawer(..)` is a bottom sheet with a handle;
`hover_card(trigger, content)` opens after hovering briefly. All close on Escape and backdrop
clicks and animate out.

### Tooltips

Any element: `.tooltip("Copy to clipboard")` — shown after a short hover.

## Menus *kit*

```rust
use velt::prelude::*;

let menu = dropdown_menu(
    button("Edit"),
    vec![
        MenuEntry::label("Clipboard"),
        MenuEntry::item("Copy").icon(Icon::Copy).shortcut("⌘C").on_select(|| println!("copy")),
        MenuEntry::item("Paste").shortcut("⌘V").disabled(true),
        MenuEntry::separator(),
        MenuEntry::item("Show grid").checked(true).on_select(|| {}),
        MenuEntry::item("Delete").glyph(Glyph::Trash).destructive().on_select(|| {}),
    ],
);
let ctx = context_menu(
    card().h(120.0).center().child(muted("Right-click here")),
    vec![MenuEntry::item("Rename").on_select(|| {}), MenuEntry::item("Duplicate").on_select(|| {})],
);
# let _ = (menu, ctx);
```

`dropdown_menu(trigger, entries)` opens on click below the trigger; `context_menu(area, entries)`
opens on right-click at the pointer. Both support arrow keys, Enter and Escape. With your own
state: `dropdown_menu_with(open, Placement::BottomEnd, trigger, entries)` and
`context_menu_at(Signal<Option<Point>>, area, entries)`.

## Navigation *kit*

```rust
use velt::prelude::*;

let page = Signal::new(1_usize); // 1-based
let selected = Signal::new(Some(String::from("main")));
let nav = col()
    .gap(12.0)
    .child(breadcrumb(&["Home", "Projects", "Velt"], |i| println!("go to level {i}")))
    .child(pagination(page, 12)) // 12 pages
    .child(steps(&["Account", "Profile", "Done"], 1)) // step 1 (0-based) is active
    .child(steps_detailed(&[("Cart", "3 items"), ("Shipping", "Address"), ("Payment", "Card")], 0))
    .child(tree_view(
        &[TreeNode::new("src", "src").expanded(true).children([
            TreeNode::new("main", "main.rs").badge("M"),
            TreeNode::new("lib", "lib.rs"),
        ])],
        selected,
    ));
# let _ = nav;
```

Tabs are `segmented(..)`/`tabs(..)` (above) plus your own `match` on the index; page routing
with history is `Router` ([Routing, forms and i18n](crate::guide::routing_forms_i18n)).

## Dates *kit*

```rust
use velt::prelude::*;

let day = Signal::new(Some(Date::today()));
let due = Signal::new(None::<Date>);
let dates = row().gap(16.0).child(calendar(day)).child(date_picker(due, "Pick a due date"));
# let _ = dates;
let d = Date::ymd(2026, 12, 9);
assert_eq!(d.iso(), "2026-12-09");
assert_eq!(d.add_days(30).iso(), "2027-01-08");
```

`Date` is a small calendar date without time zones: `Date::new(y, m, d)` (checked, `Option`),
`Date::ymd` (clamped), `today()`, `add_days`, `add_months`, `weekday()` (0 = Monday),
`to_days`/`from_days`, `format_long()`/`format_short()` (in the UI language), `iso()`.

## Theme controls

```rust
use velt::prelude::*;

let header = row().gap(8.0).child(theme_switcher()).child(theme_toggle()).child(theme_switcher_width(62.0));
# let _ = header;
```

`theme_switcher()` is a three-way System / Light / Dark control; `theme_toggle()` a compact
light/dark button. See [Theming and motion](crate::guide::theming_and_motion).

## Icons and glyphs

```rust
use velt::prelude::*;

let t = theme();
let icons = row()
    .gap(8.0)
    .child(icon(Icon::Check).icon_size(16.0).color(t.success))
    .child(icon(Icon::Loader).icon_size(16.0).spin())
    .child(glyph(Glyph::Trash, 16.0, t.destructive)) // kit
    .child(star(16.0, 0.5, t.warning, t.muted)); // half star (kit)
# let _ = icons;
```

`Icon` (vector, stroke width via `.icon_stroke(px)`): `Check X Plus Minus Search ChevronRight
ChevronDown ChevronUp ChevronLeft ArrowRight ArrowUpRight Sun Moon Settings Command Layers
Sparkles List Type Sliders Bell Info AlertTriangle CheckCircle Terminal LayoutDashboard Palette
Zap Copy ExternalLink MoreHorizontal Loader`. `Glyph` (kit): `Star Calendar Folder FolderOpen
File CircleX Trash Inbox Home Pencil User Mail ChevronsUpDown Undo`. More than 2,000 more
icons: the Lucide set with the `icons` feature, `icon(lucide::house())` — see
[Images and vector graphics](crate::guide::images_and_vector).

## Images

```rust,no_run
use velt::prelude::*;

let logo = image_file("assets/logo.png").size(64.0, 64.0); // reloads when the file changes
let photo = image_file("~/Pictures/photo.jpg").w(320.0).fit(ImageFit::Contain); // `~` is expanded
# let _ = (logo, photo);
```

`image_bytes(include_bytes!("logo.png"))` embeds an image in the binary, `image_data(bytes)`
shows encoded bytes from memory, `image_rgba(width, height, pixels)` raw RGBA8 pixels (the
content is the cache key) and `image_loader(key, load)` anything slow behind a placeholder.
PNG and JPEG always work; GIF, WebP (animated too) and SVG need the `gif`, `webp` and `svg`
features. Images decode in the background, are cached and fill their box (`ImageFit::Cover`).
Formats, fit modes, animations, SVG, Lucide icons and vector paths:
[Images and vector graphics](crate::guide::images_and_vector).

## Charts

```rust
use velt::prelude::*;

let t = theme();
let visitors: [f32; 4] = [120.0, 180.0, 150.0, 220.0];
let signups: [f32; 4] = [12.0, 30.0, 22.0, 41.0];
let charts = col()
    .gap(16.0)
    .child(line_chart(&[("Mon", 12.0), ("Tue", 18.0), ("Wed", 15.0), ("Thu", 22.0)], 160.0))
    .child(area_chart(&[("Visitors", &visitors), ("Sign-ups", &signups)], &["Q1", "Q2", "Q3", "Q4"], 180.0))
    .child(bar_chart(&[("A", 10.0), ("B", 24.0), ("C", 17.0)], 140.0))
    .child(donut_chart(&[("Rust", 62.0), ("Other", 38.0)], 120.0, "Share", "62 %"))
    .child(ring_gauge(0.72, 72.0, "CPU", t.chart[1]))
    .child(sparkline_curve(&[1.0, 4.0, 3.0, 7.0, 6.0], t.chart[0]))
    .child(sparkline(vec![3.0, 5.0, 2.0, 8.0], t.primary));
# let _ = charts;
```

Charts use `theme().chart[0..5]`, animate on hover (scrubbing with values) and follow the
theme.

## Canvas

```rust
use velt::prelude::*;

let t = theme();
let gauge = canvas(move |c| {
    let center = Point::new(c.width() / 2.0, c.height() / 2.0);
    c.arc(center, 40.0, 32.0, -90.0, 270.0, true, t.primary); // start at 12 o'clock, 270° sweep
    c.line(Point::new(0.0, c.height()), Point::new(c.width(), 0.0), 1.5, t.muted_foreground);
    c.circle(center, 4.0, t.foreground);
})
.size(120.0, 120.0);
# let _ = gauge;
```

`canvas(|c: &mut CanvasCx| ..)` draws with local coordinates in pt: `fill`, `squircle`,
`circle`, `gradient`, `stroke`, `shadow`, `line`, `polyline`, `smooth_curve`, `smooth_area`,
`arc`; `c.width()`, `c.height()`, `c.time` (seconds) and `c.request_frame()` for continuous
animation. Give a canvas a size — it has no content size of its own. With the `vector`
feature, `c.fill_path` and `c.stroke_path` draw any `VectorPath`: Bézier curves, arcs,
dashes, even-odd fills and gradients ([Images and vector graphics](crate::guide::images_and_vector)).
