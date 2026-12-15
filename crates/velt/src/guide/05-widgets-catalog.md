# Widgets catalog

> Every built-in widget and every kit component with a short example: text styles, buttons and button groups, inputs, sliders, color pickers, feedback, cards, split panes, carousel, overlays, command palette, menus, navigation, sidebar, dates and times, data tables, toolbar, status bar, property grid, charts, images and canvas.

All widgets are functions in `velt::prelude` that return an `Element`, so you can keep styling
them (`.w_full()`, `.tw("…")`, `.test_id("…")`, `.tooltip("…")`). Stateful widgets take a
`Signal` that holds their value — create it once in `main()` or with `use_state` in a
component. For components marked *kit*, run `velt add kit` or enable `features = ["kit"]`
on your `velt` dependency.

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
| `lead(s)` *kit* | introduction paragraph: larger, muted |
| `blockquote(s)` *kit* | quotation with a rule on the left |

```rust
use velt::prelude::*;

let article = col()
    .gap(6.0)
    .child(title("Release notes"))
    .child(muted("Version 0.3 — December 2026"))
    .child(body("Velt now ships a complete guide."))
    .child(row().gap(4.0).child(text("Run")).child(code_inline("velt docs")).child(text("to read it.")))
    .child(markdown("## Highlights\n- **Doc-tested** samples\n- `llms-full.txt` for agents"));
# let _ = article;
```

All text helpers take `impl IntoText`: `&str`, `String`, `&String`, `Cow<str>` or a
`Signal<T: Display>`. Numbers need `.to_string()` or `format!`.
The kit's `lead(s)` and `blockquote(s)` take a `&str`:

```rust
# velt::__doc_kit! {
use velt::prelude::*;

let intro = col()
    .gap(12.0)
    .child(lead("A modal dialog that interrupts the user with important content."))
    .child(blockquote("After all, everyone enjoys a good joke."));
# let _ = intro;
# }
```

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

### Toggle buttons and button groups *kit*

```rust
# velt::__doc_kit! {
use velt::prelude::*;

let bold = Signal::new(false);
let bar = row()
    .gap(8.0)
    .child(toggle_button(bold, "Bold").icon(Glyph::Bold).icon_only())
    .child(toggle_button(Signal::new(true), "Italic").icon(Glyph::Italic).outline())
    .child(button_group(vec![button_outline("Archive"), button_outline("Report"), button_outline("Snooze")]))
    .child(button_group_vertical(vec![icon_button_outline(Icon::ChevronUp), icon_button_outline(Icon::ChevronDown)]));
# let _ = bar;
# }
```

`toggle_button(on, label)` (shadcn Toggle) stays pressed while `on` is `true`. Variants:
`.icon(..)` (an `Icon` or a kit `Glyph`), `.icon_only()` (the label becomes tooltip and
accessible name), `.outline()`, `.small()`, `.large()`. `button_group(buttons)` and
`button_group_vertical(buttons)` join buttons into one bar with shared borders and rounded outer
corners. They use `.border_only(sides)`, which keeps an element's border on the given sides only
— handy for your own joined controls. For one choice out of several use `toggle_group` (below).

## Text input

| Function | Purpose |
|---|---|
| `input(value, placeholder)` / `text_input(..)` | single-line field bound to a `Signal<String>` |
| `textarea(value, placeholder)` | multi-line, grows with content; ⌘Enter / Ctrl+Enter submits |
| `search_input(value, placeholder)` | field with a leading search icon |
| `raw_input(value, placeholder: String)` | unstyled field for your own input widgets |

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

`.on_submit(|text| ..)` (Enter), `.on_change(|text| ..)`, `.secure()`, `.multiline(rows)` and
`.submit_on_enter()` (chat input: Enter submits, Shift+Enter breaks the line) work on every text field, and on elements that contain one (`search_input`, `form.field`): there
they go to the field inside. See
[Text input and accessibility](crate::guide::text_input_and_accessibility).

### Input groups and one-time codes *kit*

```rust
# velt::__doc_kit! {
use velt::prelude::*;

let url = Signal::new(String::new());
let code = Signal::new(String::new());
let fields = col()
    .gap(12.0)
    .child(input_group(url, "example.com").leading_text("https://").trailing(kbd("⌘L")))
    .child(input_group(Signal::new(String::new()), "Search …").leading_icon(Icon::Search).trailing_text("12 results"))
    .child(input_otp(code, 6).groups(&[3, 3]).on_complete(|c| println!("verify {c}")));
# let _ = fields;
# }
```

`input_group(value, placeholder)` puts addons inside the field border: `.leading_icon(..)`,
`.leading_text("https://")`, `.trailing_text("EUR")` or any element with `.leading(..)` /
`.trailing(..)` (a `kbd`, a small `button_ghost`). The text field spans the whole group, so a click
on a text addon focuses it; `.secure()` and `.on_submit(..)` work as on `input`.

`input_otp(value, length)` shows one box per character on top of a real, invisible text field —
typing, ⌫, paste (`123-456` too), Tab and screen readers behave as in any input.
`.groups(&[3, 3])` adds a separator, `.alphanumeric()` allows letters, `.invalid(true)` shows the
error state, `.label(..)` names the field for screen readers and `.on_complete(|code| ..)` runs
once every box is filled.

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
| `select(&[&str], Signal<usize>)` | selected index | dropdown in a portal; `Signal<Option<usize>>` starts empty |
| `radio_group(&[&str], Signal<usize>)` *kit* | selected index | vertical; `.direction(Direction::Row)` for horizontal |
| `radio_cards(&[(&str, &str)], Signal<usize>)` *kit* | selected index | title + description cards |
| `toggle_group(&[&str], Signal<usize>)` *kit* | selected index | joined toggle buttons |
| `toggle_group_icons(&[Icon], Signal<usize>)` *kit* | selected index | icon-only |
| `toggle_group_multi(&[&str], Signal<Vec<usize>>)` *kit* | selected indices | multi-select |
| `combobox(&[&str], Signal<Option<usize>>, placeholder)` *kit* | selected index | searchable select; `Signal<usize>` works too |
| `number_input(Signal<f64>, min, max, step)` / `stepper(..)` *kit* | number | type a value, −/+ buttons, ↑/↓ |
| `rating(Signal<u8>, max)` *kit* | stars | `rating_display(4.5, 5)` is read-only |
| `tag_input(Signal<Vec<String>>, placeholder)` *kit* | tags | Enter adds, × removes |
| `slider_with(Signal<f32>, min, max, step)` *kit* | value in `min..=max` | snaps to `step` (`0.0` = continuous) |
| `slider_range(Signal<(f32, f32)>, min, max, step)` *kit* | `(from, to)` | two thumbs |
| `toggle_button(Signal<bool>, label)` *kit* | pressed | see Buttons above |

`select` and `combobox` take either signal type. A `Signal<usize>` always has an option chosen.
A `Signal<Option<usize>>` starts empty (`Signal::new(None)`) and shows a placeholder until the
user picks something: `select` shows "Select …" (translated), `combobox` its `placeholder`;
choosing the current option of a `combobox` again clears it back to `None`.

```rust
# velt::__doc_kit! {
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
# }
```

```rust
# velt::__doc_kit! {
use velt::prelude::*;

let temperature = Signal::new(21.5_f32);
let price = Signal::new((20.0_f32, 80.0_f32));
let sliders = col()
    .gap(12.0)
    .child(slider_with(temperature, 16.0, 28.0, 0.5)) // °C in half steps
    .child(slider_range(price, 0.0, 100.0, 5.0)); // from/to with two thumbs
# let _ = sliders;
# }
```

Both work with the keyboard: ←/↓ and →/↑ move one step (⇧ ten), PageUp/PageDown ten steps,
Home/End jump to the ends. A click on the track of `slider_range` moves the closer thumb; the
thumbs cannot cross.

### Reacting to a change

The signal is the value: read it in the view, and the control updates when you set it from code.
For a side effect when the user changes it (save a setting, reload a list), add
`.on_change(|value| ..)` — the same method as on text fields. It runs after the signal was
updated, only when the value really changed (also by keyboard), and gets the new value as text:

| Widget | `value` |
|---|---|
| `switch`, `toggle`, `checkbox` | `"true"` / `"false"` |
| `slider`, `slider_with` *kit*, `number_input` *kit* | the number, e.g. `"0.25"` |
| `select`, `segmented`, `tabs`, `radio_group` *kit*, `toggle_group` *kit*, `combobox` *kit* | label of the chosen option (`combobox`: `""` when cleared) |
| `radio_cards` *kit* | title of the chosen card |
| `toggle_group_icons` *kit* | index of the chosen icon (`"0"`, `"1"` …) |
| `theme_switcher` | `"system"`, `"light"` or `"dark"` |

```rust
use velt::prelude::*;

let wifi = Signal::new(true);
let sort = Signal::new(0_usize);
let status = Signal::new(String::new());
let settings = col()
    .gap(12.0)
    .child(switch(wifi).on_change(|on| println!("Wi-Fi: {on}"))) // "true" / "false"
    .child(
        select(&["Newest", "Oldest", "Name"], sort)
            .on_change(move |label| status.set(format!("Sorted by {label}"))),
    );
# let _ = settings;
```

On a wrapper (a `row` with a label and a `switch`, a form row) `.on_change` goes to the first
control inside. The other widgets in the table above (`slider_range`, the date and color
pickers …) have no `on_change` yet: read their signal. Building your own control:
`velt::ui::ChangeSlot` connects `.on_change` to your handlers.

`.on_change` is the place for side effects such as saving a setting (recipe "Settings that
save" in [Recipes](crate::guide::recipes)). The view itself only reads signals; don't compare old
and new values there to trigger work.

### Number field *kit*

`number_input(value, min, max, step)` is a text field between − and + buttons. Typing a valid
number inside `min..=max` sets the signal right away; anything else shows a red border and
leaves the signal alone. Enter or leaving the field (`.on_blur`) commits: the text is parsed
(`1.5` and `1,5` both work), clamped to the range and rounded to the decimals of `step`; text
that is not a number goes back to the current value. ↑/↓ step once, PageUp/PageDown ten steps.

For screen readers and tests the field has the role `spinbutton` with value, minimum and
maximum, and the buttons are named "Decrease" and "Increase" (i18n keys `kit.decrease`,
`kit.increase`). Only the field is in the Tab order. `number_input_labeled(value, min, max, step,
label)` / `stepper_labeled(..)` set the accessible name of the field (`.aria_label` on the outer
control does not reach the inner input).

```rust
# velt::__doc_kit! {
# velt::__doc_testing! {
use velt::prelude::*;
use velt::testing::TestApp;

let minutes = Signal::new(10.0);
let mut app = TestApp::new(move |_| number_input(minutes, 5.0, 120.0, 5.0).test_id("minutes"));
app.fill("#minutes", "45"); // the test id sits on the control; `fill` finds the field inside
assert_eq!(minutes.get(), 45.0);
app.click("Increase");
assert_eq!(minutes.get(), 50.0);
let field = app.find("role:spinbutton");
assert_eq!(field.range, Some((50.0, 5.0, 120.0)));
# }
# }
```

## Chips *kit*

```rust
# velt::__doc_kit! {
use velt::prelude::*;

let tags = Signal::new(vec![String::from("design"), String::from("gpu")]);
let chips = row()
    .gap(6.0)
    .child(chip("static"))
    .child(chip_removable("removable", || println!("removed")))
    .child(chip_list(tags)); // removable chips bound to a Vec<String>
# let _ = chips;
# }
```

## Color *kit*

```rust
# velt::__doc_kit! {
use velt::prelude::*;

let brand = Signal::new(Color::hex(0x3b82f6));
let t = theme();
let colors = col()
    .gap(12.0)
    .child(color_picker(brand)) // swatch + hex value; the picker opens in a popover
    .child(color_input(brand)) // #hex, rgb(), hsl() or oklch()
    .child(color_swatches(brand, &[t.chart[0], t.chart[1], t.chart[2], t.chart[3]]))
    .child(color_panel_with(brand, &[], false)); // inline, without swatches and alpha
# let _ = colors;
# }
```

| Function | Purpose |
|---|---|
| `color_picker(Signal<Color>)` | field with swatch and hex value; the picker opens in a popover |
| `color_panel(Signal<Color>)` | the picker inline: saturation/brightness area, hue and alpha sliders, text field, swatches |
| `color_panel_with(value, swatches, alpha)` | the same with your own swatches (`&[]` = none) and optional alpha |
| `color_input(Signal<Color>)` | text field for a CSS color with a preview in front |
| `color_swatches(Signal<Color>, &[Color])` | clickable swatches; the current color is ringed |
| `color_swatch(Color, size)` | static color square (tables, property grids) |

The area and the sliders follow the arrow keys (⇧ for bigger steps); the sliders also take
Home/End.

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
| `skeleton(w, h)` | pulsing placeholder, fades in after 150 ms |
| `skeleton_text(max_w, size)` | placeholder for one line of text |
| `skeleton_base()` | placeholder look for your own shape |
| `avatar(initials, hue, size)` | round avatar; `hue` in OKLCH degrees |
| `kbd(keys)` | keyboard shortcut cap; write Mac symbols (`⌘K`), Windows and Linux show `Ctrl+K` / `Strg+K` |
| `empty_state(Icon, title, description)` *kit* | empty list / no results |
| `progress_circle(f32, size)` *kit* | circular progress, `0.0..=1.0`; shows the percentage from 40 pt |
| `avatar_group(&[(initials, hue)], size, max)` *kit* | overlapping avatars, "+N" beyond `max` |
| `kbd_group(&[&str])` *kit* | key sequence from single caps |
| `separator_vertical()` *kit* | vertical hairline; give it a height |
| `drop_zone(title, description)` *kit* | dashed target for dropped files (below) |

```rust
# velt::__doc_kit! {
use velt::prelude::*;

let empty = empty_state(Icon::Search, "No results", "Try a different search term.")
    .child(button("Clear filters"));
# let _ = empty;
# }
```

```rust
# velt::__doc_kit! {
use velt::prelude::*;

let team = row()
    .gap(12.0)
    .items_center()
    .child(progress_circle(0.66, 48.0))
    .child(avatar_group(&[("AL", 250.0), ("MK", 30.0), ("JS", 140.0), ("TR", 320.0)], 32.0, 3))
    .child(separator_vertical().h(20.0))
    .child(kbd_group(&["⌘", "⇧", "P"]));
# let _ = team;
# }
```

### File drop zone *kit*

```rust
# velt::__doc_kit! {
use velt::prelude::*;

let zone = drop_zone("Drop files here", "PNG, JPG or PDF, up to 10 MB")
    .active(velt::os::hovered_file().is_some())
    .on_browse(|| {
        let _ = velt::os::pick_file("Choose a file");
    });
# let _ = Element::from(zone);
# }
```

`drop_zone(title, description)` draws the dashed target and leaves the files to you: pass
`.active(true)` while a file hovers over the window (`velt::os::hovered_file()`), collect drops
with `velt::os::take_dropped_files()`, and make it clickable with `.on_browse(..)` (Enter and
Space too). `.icon(..)` and `.height(..)` (default 168) adjust it.

### Toasts *kit*

Call the `toast*` functions from anywhere on the UI thread (handlers, timers). The toast stack
appears on top of the app by itself, bottom right; there is nothing to mount:

```rust
# velt::__doc_kit! {
use velt::prelude::*;

let ui = button_primary("Save").on_click(|_| toast_success("Saved"));
# let _ = ui;
# }
```

```rust
# velt::__doc_kit! {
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
# }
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
let details_open = Signal::new(true);
let details = accordion_with(details_open, "Details", body("Starts open; set the signal to fold it."));
# let _ = (c, kpi, faq, details);
```

| Function | Purpose |
|---|---|
| `card()` | surface with border, radius, padding 20, shadow; stacks children with a gap |
| `card_header(title, description)` / `card_footer()` | header text block / right-aligned action row |
| `card_box![..]` | `card()` with children |
| `stat_card(label, value, delta, Icon)` | dashboard KPI |
| `accordion(title, content)` | collapsible section (own open state) |
| `accordion_with(Signal<bool>, title, content)` | the same with your open state (start open, "expand all", only one open) |
| `collapsible(Signal<bool>, trigger, content)` *kit* | content shown while open; a click on the trigger toggles |
| `item(title)` *kit* | list or settings row with icon or media, description and actions |
| `divider()` / `separator()` | hairline separator |
| `spacer()` | flexible space |
| `titlebar_spacer()` | draggable space of the macOS title bar height (0 on Windows/Linux) |
| `controls_spacer()` | horizontal space for the macOS traffic lights |
| `split_h(Signal<f32>, min, max, left, right)` | draggable horizontal split; the signal is the right pane's width |
| `split_v(Signal<f32>, min, max, top, bottom)` | draggable vertical split; the signal is the bottom pane's height |
| `resizable_h(sizes, panes)` / `resizable_v(..)` *kit* | any number of resizable panes (below) |
| `carousel(slides)` *kit* | slides with snapping, arrows and dots (below) |

```rust
use velt::prelude::*;

let inspector_w = Signal::new(320.0_f32);
let editor = split_h(inspector_w, 240.0, 520.0, col().p(16.0).child(text("Canvas")), col().p(16.0).child(text("Inspector")));
# let _ = editor;
```

```rust
# velt::__doc_kit! {
use velt::prelude::*;

let open = Signal::new(false);
let details = collapsible(open, button_ghost("Show details"), col().gap(4.0).child(text("Build 412")).child(text("Signed")));
let security = item("Two-factor authentication")
    .description("Protect your account with a second step at sign-in.")
    .icon(Icon::Settings)
    .outline()
    .actions(button_outline("Enable"));
let video = div().w(320.0).aspect(16.0 / 9.0).bg(theme().muted); // shadcn Aspect Ratio
# let _ = (details, security, video);
# }
```

`item(title)` (shadcn Item) takes `.description(..)`, `.icon(..)` (in a small tile) or
`.media(..)` (avatar, image), `.actions(..)` (button, switch, badge), the `.outline()` and
`.muted()` variants and `.on_click(..)`, which makes the whole row a button. For a fixed aspect
ratio, size one axis and add `.aspect(width / height)`.

### Resizable panes *kit*

```rust
# velt::__doc_kit! {
use velt::prelude::*;

let sizes = Signal::new(vec![0.25_f32, 0.5, 0.25]); // shares, sum 1
let panes = vec![
    Pane::new(text("Files")).min(160.0),
    Pane::new(text("Editor")),
    Pane::new(text("Inspector")).min(200.0).max(420.0),
];
let workspace = resizable_h(sizes, panes).with_handle();
# let _ = Element::from(workspace);
# }
```

`resizable_h(sizes, panes)` (side by side) and `resizable_v(..)` (stacked) share their space by
the fractions in `sizes`; a wrong length or sum is corrected on the first drag. Dragging a handle
only moves its two neighbors, within their `Pane::min` / `Pane::max` in pt (default minimum 48).
Handles are focusable splitters: the arrow keys move them (⇧ in bigger steps), Home/End go to the
limits, Enter or a double-click restores the initial sizes. `.with_handle()` shows a grip. For
two panes with one fixed-size side, `split_h` / `split_v` above are enough.

### Carousel *kit*

```rust
# velt::__doc_kit! {
use velt::prelude::*;

let slides: Vec<Element> = (1..=5).map(|i| card().center().child(heading(format!("Slide {i}")))).collect();
let index = Signal::new(0_usize);
let gallery = carousel(slides).index(index).per_view(2).height(180.0).looping(true);
# let _ = Element::from(gallery);
# }
```

`carousel(slides)` pages through elements: dragging snaps to the nearest slide, the arrow buttons
and dots page (`.arrows(false)` and `.dots(false)` hide them), and after a click or Tab
←/→/Home/End work as well. `.per_view(n)` shows several slides at once, `.gap(..)` (default 16),
`.height(..)` (default 220), `.looping(true)` starts over after the last slide, `.index(signal)`
reads or sets the position and `.label(..)` names it for screen readers.

## Overlays

### Dialog

```rust
use velt::prelude::*;

let open = Signal::new(false);
let ui = col()
    .child(button_primary("Delete project").on_click(move |_| open.set(true)))
    .child(
        Dialog::new(open)
            .title("Delete project?")
            .description("This cannot be undone.")
            .child(body("All files will be removed."))
            .footer(button("Cancel").on_click(move |_| open.set(false)))
            .footer(button_destructive("Delete").on_click(move |_| open.set(false))),
    );
# let _ = ui;
```

`Dialog::new(open)` is modal, centered, closes on Escape, on a click outside and with its ×
button, and keeps Tab inside. Add what you need: `.title(..)`, `.description(..)`, content with
`.child(..)` (several stack up), buttons with `.footer(..)` (bottom right, side by side) and
`.width(..)` (default 460); leave out the rest. It is not an `Element` itself: pass it to
`.child(..)`, or end a function that returns `Element` with `.into()`.

### Alert dialog *kit*

```rust
# velt::__doc_kit! {
use velt::prelude::*;

let open = Signal::new(false);
let confirm = alert_dialog(open, "Delete this project?", "This permanently removes the project and its files.")
    .action("Delete", || println!("deleted"))
    .destructive();
let ui = col().child(button_destructive("Delete").on_click(move |_| open.set(true))).child(confirm);
# let _ = ui;
# }
```

`alert_dialog(open, title, description)` asks for a confirmation. Unlike `Dialog` it does not
close on a click outside — only through its buttons or Escape. `.action(label, f)` sets the main
button (runs `f`, then closes), `.cancel(label)` renames the cancel button and `.destructive()`
makes the main button red.

### Popover

```rust
use velt::prelude::*;

let open = Signal::new(false);
let more = popover(
    open,
    button("Options"),
    Placement::BottomStart,
    col()
        .child(menu_item(Some(Icon::Copy), "Duplicate", Some("⌘D")).on_click(move |_| open.set(false)))
        .child(menu_item(None, "Archive", None).on_click(move |_| open.set(false))),
);
# let _ = more;
```

`popover(open, trigger, placement, content)`: a click on the trigger opens and closes it, a
click outside or Escape closes it; close it from the content with `open.set(false)`. (A trigger
that toggles `open` in its own `on_click` still toggles only once.) `Placement` has `Bottom*`,
`Top*`, `Right*` and `Left*` with `Start`/`Center`/`End`; the panel flips to the other side
when there is no room. For menus with keyboard navigation use `dropdown_menu` (below).

### Sheet, drawer and hover card *kit*

```rust
# velt::__doc_kit! {
use velt::prelude::*;

let open = Signal::new(false);
let filters_open = Signal::new(false);
let drawer_open = Signal::new(false);
let ui = col()
    .child(button("Edit profile").on_click(move |_| open.set(true)))
    .child(
        Sheet::new(open)
            .title("Edit profile")
            .description("Changes are saved automatically.")
            .child(text("…")),
    )
    .child(Sheet::new(filters_open).side(SheetSide::Left).width(280.0).title("Filters"))
    .child(
        Sheet::drawer(drawer_open)
            .title("Move goal")
            .description("Set your daily activity goal.")
            .footer(button_primary("Submit")),
    )
    .child(hover_card(button_link("@velt"), col().gap(4.0).child(text("Velt")).child(muted("GPU-native UI in Rust"))));
# let _ = ui;
# }
```

`Sheet::new(open)` slides in from `SheetSide::Right` (default); `.side(..)` picks `Left`, `Top`
or `Bottom`, `.width(..)` sets the width of a side panel (default 400) and `.height(..)` the
height of a top or bottom one (default: its content). `Sheet::drawer(open)` is a bottom sheet
with a handle. Title, description, `.child(..)` and `.footer(..)` work as on `Dialog`.
`hover_card(trigger, content)` opens after hovering briefly. All close on Escape and backdrop
clicks and animate out.

### Tooltips

Any element: `.tooltip("Copy to clipboard")` — shown after a short hover.

## Menus *kit*

```rust
# velt::__doc_kit! {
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
# }
```

`dropdown_menu(trigger, entries)` opens on click below the trigger; `context_menu(area, entries)`
opens on right-click at the pointer. Both support arrow keys, Enter and Escape. With your own
state: `dropdown_menu_with(open, Placement::BottomEnd, trigger, entries)` and
`context_menu_at(Signal<Option<Point>>, area, entries)`.

```rust
# velt::__doc_kit! {
use velt::prelude::*;

let file = vec![
    MenuEntry::item("New window").shortcut("⌘N").on_select(|| {}),
    MenuEntry::separator(),
    MenuEntry::item("Quit").shortcut("⌘Q").on_select(|| {}),
];
let edit = vec![MenuEntry::item("Undo").shortcut("⌘Z").on_select(|| {})];
let bar = menubar(vec![("File", file), ("Edit", edit)]);
# let _ = bar;
# }
```

`menubar(menus)` is the in-window menu bar of desktop apps (shadcn Menubar): a click opens a
menu, then hovering switches between menus; ←/→ move between menus, ↓ or Enter opens, Escape
closes. Shortcuts in entries are labels only — handle the keys yourself with `.on_key(..)`.

## Command palette *kit*

```rust
# velt::__doc_kit! {
use velt::prelude::*;

let open = Signal::new(false);
let items = vec![
    CommandItem::new("New file", || println!("new")).group("File").icon(Icon::Plus).shortcut("⌘N"),
    CommandItem::new("Settings", || println!("settings")).group("App").icon(Icon::Settings).keywords(&["preferences"]),
];
let app = stack()
    .full()
    .child(command(items.clone()).w(320.0)) // inline list
    .child(command_dialog(open, items)) // modal palette while `open` is true
    .on_key(move |k| {
        let hit = k.is_char("k") && k.modifiers.primary(); // ⌘K / Ctrl+K
        if hit {
            open.set(true);
        }
        hit
    });
# let _ = app;
# }
```

`command(items)` (shadcn Command) is a searchable command list: typing filters and ranks the
items (prefix, word start, substring, then letters in order; `.keywords(..)` adds hidden
synonyms), ↑/↓ move, Enter runs the highlighted item. It takes the keyboard after a click or
Tab. `command_dialog(open, items)` shows the list as a modal palette while `open` is `true`;
Escape, a click outside or running a command closes it, and the next opening starts with an
empty search. The kit does not bind ⌘K itself — add the shortcut where it fits your app, as
above. `CommandItem`: `.group(..)` (heading; items of a group stay together), `.icon(..)`,
`.shortcut(..)` (display only), `.disabled(true)`.

## Navigation *kit*

```rust
# velt::__doc_kit! {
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
# }
```

Tabs are `segmented(..)`/`tabs(..)` (above) plus your own `match` on the index; page routing
with history is `Router` ([Routing, forms and i18n](crate::guide::routing_forms_i18n)).

### Navigation menu

```rust
# velt::__doc_kit! {
use velt::prelude::*;

let docs = col()
    .w(300.0)
    .child(nav_link("Introduction", "What Velt is and how it renders.", || {}))
    .child(nav_link("Installation", "Add Velt to a new or existing project.", || {}));
let nav = navigation_menu(vec![NavItem::menu("Getting started", docs), NavItem::link("Blog", || {}).active(true)]);
# let _ = nav;
# }
```

`navigation_menu(items)` (shadcn Navigation Menu) is a website-style top navigation:
`NavItem::menu(label, content)` opens its panel on hover or click and closes it shortly after the
pointer leaves, `NavItem::link(label, f)` is a plain link and `.active(true)` marks the current
page. `nav_link(title, description, f)` is the two-line entry for panels. Keyboard: ←/→ between
items, Enter or ↓ opens, Escape closes.

### Sidebar

```rust
# velt::__doc_kit! {
use velt::prelude::*;

let collapsed = Signal::new(false);
let nav = sidebar()
    .collapsed(collapsed) // true = icon rail
    .header(text("Acme Inc.").semibold())
    .group("Workspace", vec![
        SidebarItem::new("Inbox").icon(Glyph::Inbox).badge("12").active(true).on_click(|| {}),
        SidebarItem::new("Projects").icon(Glyph::Folder).on_click(|| {}),
    ]);
let shell = row().full().child(nav).child(col().grow(1.0).p(12.0).child(sidebar_trigger(collapsed)));
# let _ = shell;
# }
```

`sidebar()` (shadcn Sidebar) is the navigation column of an app: `.group(label, items)` or
`.items(items)` without a heading, `.header(..)` and `.footer(..)` areas and `.width(..)`
(default 240). `SidebarItem::new(label)` takes `.icon(..)`, `.badge(..)` (a count),
`.active(true)` and `.on_click(..)`; items are links you can reach with Tab. With
`.collapsed(signal)` set to `true` the sidebar shrinks to an icon rail (labels become tooltips,
header and footer hide); `sidebar_trigger(signal)` is the matching toggle button.

## Dates *kit*

```rust
# velt::__doc_kit! {
use velt::prelude::*;

let day = Signal::new(Some(Date::today()));
let due = Signal::new(None::<Date>);
let dates = row().gap(16.0).child(calendar(day)).child(date_picker(due, "Pick a due date"));
# let _ = dates;
let d = Date::ymd(2026, 12, 9);
assert_eq!(d.iso(), "2026-12-09");
assert_eq!(d.add_days(30).iso(), "2027-01-08");
# }
```

`Date` is a small calendar date without time zones: `Date::new(y, m, d)` (checked, `Option`),
`Date::ymd` (clamped), `today()`, `add_days`, `add_months`, `weekday()` (0 = Monday),
`to_days`/`from_days`, `format_long()`/`format_short()` (in the UI language), `iso()`.

### Date ranges and times

```rust
# velt::__doc_kit! {
use velt::prelude::*;

let stay = Signal::new(Some(DateRange::new(Date::ymd(2026, 12, 1), Date::ymd(2026, 12, 14))));
let report = Signal::new(None::<DateRange>);
let pickers = col().gap(12.0).child(calendar_range(stay)).child(date_range_picker(report, "Pick a date range"));
# let _ = pickers;
assert_eq!(stay.get().map(|r| r.days()), Some(14));
# }
```

`calendar_range(range)` shows two months: the first click sets the start, the second the end,
with a preview while hovering. After a click or Tab the arrow keys, PageUp/PageDown and Enter
work; Escape cancels a started range. `date_range_picker(range, placeholder)` is a field with
that calendar in a popover plus presets (today, last 7 or 30 days, this or last month).
`DateRange { start, end }`: `new(a, b)` (any order), `days()` (both ends included),
`contains(d)`, `format_short()`, `format_long()`.

```rust
# velt::__doc_kit! {
use velt::prelude::*;

let alarm = Signal::new(Time::new(7, 30));
let start = Signal::new(None::<Time>);
let times = row().gap(12.0).child(time_picker(alarm).step(15)).child(time_picker(start).hour12().placeholder("Start"));
# let _ = times;
assert_eq!(Time::parse("2:05 pm"), Time::new(14, 5));
assert_eq!(Time::hm(23, 30).add_minutes(45).format_24h(), "00:15");
# }
```

`time_picker(value)` opens hour and minute columns in a popover (↑/↓ change the value, ←/→ or Tab
switch columns, Enter or Escape close it). `.step(minutes)` sets the minute grid (default 5),
`.hour12()` adds an AM/PM column. `Time { hour, minute }`: `new(h, m)` (checked), `hm(h, m)`
(clamped), `parse("14:05" | "1405" | "2:05 pm")`, `add_minutes`, `minutes()`, `format_24h()`,
`format_12h()`, `iso()`.

## Tables *kit*

```rust
# velt::__doc_kit! {
use velt::prelude::*;

#[derive(Clone)]
struct User { name: String, role: String, logins: u32 }

let users = Signal::new(vec![User { name: "Ada".into(), role: "Admin".into(), logins: 42 }]);
let query = Signal::new(String::new());
let users_table = DataTable::new(users)
    .column(Column::text("Name", |u: &User| u.name.clone()).grow())
    .column(Column::new("Role", |u: &User| badge_secondary(&u.role)).sort_by_key(|u: &User| u.role.clone()))
    .column(Column::text("Logins", |u: &User| u.logins.to_string()).width(90.0).align_end())
    .search(query)
    .on_activate(|row| println!("open user {row}"))
    .height(320.0);
# let _ = Element::from(users_table);
# }
```

`DataTable::new(rows)` (shadcn Data Table) shows a `Signal<Vec<T>>` and builds only the visible
rows, so 100 000 rows scroll smoothly. `rows` stays the source of truth — sorting and filtering
only change the view.

| Column builder | Effect |
|---|---|
| `Column::text(title, get)` | text cell, also searched and sorted in natural order ("2" before "10") |
| `Column::new(title, cell)` | any element per cell; opt in with `.sort_by(cmp)` / `.sort_by_key(key)` and `.search_text(get)` |
| `.width(pt)`, `.min_width(pt)`, `.max_width(pt)`, `.grow()` | sizing; drag a header edge to resize, double-click resets |
| `.align_end()`, `.align_center()` | cell alignment (numbers to the right) |
| `.unsortable()` | header click does not sort |

A click on a header sorts ascending, then descending, then back to the order of `rows`.
`.selection(SelectionMode::Multi)` (default: ⌘/Ctrl-click toggles, ⇧-click selects a range),
`Single` or `None` choose the selection; `.checkboxes()` adds a checkbox column. After a click or
Tab the keyboard works: ↑/↓, PageUp/PageDown, Home/End, Space (select), ⌘A / Ctrl+A, Enter
(`.on_activate`, like a double-click), Escape (clear) and ←/→ (scroll wide tables). Further
options: `.search(signal)` (case-insensitive over the text columns), `.filter(|row| ..)` (signals
read inside are tracked, other inputs go into `.filter_key(..)`), `.loading(true)` (skeleton
rows), `.empty(title, description)`, `.height(pt)` (otherwise it fills its parent),
`.row_height(pt)` (default 36), `.borderless()` for panes and `.label(..)` for screen readers.

To read or change selection and sorting from outside, pass a `TableState` with `.state(..)` —
`use_table_state()` in a component, `TableState::new()` elsewhere:

```rust
# velt::__doc_kit! {
use velt::prelude::*;

let state = TableState::new();
state.set_sort(Some((0, SortDir::Desc)));
state.set_selected(vec![3, 1]);
assert_eq!(state.selected(), vec![1, 3]); // indices into `rows`, sorted
state.clear_selection();
# }
```

It also offers `selected_count()`, `is_selected(i)`, `sort()`, `active()` (the keyboard row),
`reset_widths()` and `scroll()` (the body's `ScrollHandle`). For a few rows without sorting or
selection, the static `Table` (shadcn Table) is enough:

```rust
# velt::__doc_kit! {
use velt::prelude::*;

let invoices = Table::new(&["Invoice", "Status", "Amount"])
    .align_end(2)
    .row(vec![text("INV001"), badge_outline("Paid"), text("$250.00")])
    .row(vec![text("INV002"), badge_secondary("Pending"), text("$150.00")])
    .footer(vec![text("Total"), div(), text("$400.00")])
    .caption("A list of your recent invoices.");
# let _ = Element::from(invoices);
# }
```

`table(headers, rows)` builds the same in one call.

### Scrolling from code

```rust
use velt::prelude::*;

let handle = ScrollHandle::new(); // in a component: use_scroll_handle()
let log = scroll().h(240.0).scroll_handle(handle).children((0..200).map(|i| text(format!("Line {i}"))));
handle.scroll_to_bottom(); // applied on the next layout
# let _ = log;
```

Attach a `ScrollHandle` (part of the core, no `kit` needed) to `scroll()` or `virtual_list(..)`
with `.scroll_handle(h)`; it is `Copy`, so handlers can capture it. `scroll_to(pt)`, `scroll_to_top()`, `scroll_to_bottom()`,
`reveal(top, height)` and `reveal_row(index)` (virtual lists; both scroll as little as needed)
take effect on the next frame; `scroll_to_id("msg-12", 8.0)` brings the element with that
`.test_id(..)` to the top (8 pt below the edge), e.g. for a "jump to message" list.
`offset()`, `viewport_height()` and `content_height()` report the last layout.

### Find in text

```rust
use velt::prelude::*;

let find = FindHandle::new(); // in a component: use_find()
let query = Signal::new(String::new());
let page = scroll().h(400.0).find(find).children((0..200).map(|i| text(format!("Line {i}"))));
let bar = row()
    .gap(8.0)
    .child(input(query, "Find").on_change(move |q| find.set_query(&q)).on_key(move |k| {
        if k.key == Key::Enter {
            if k.modifiers.shift { find.prev() } else { find.next() }
            return true;
        }
        false
    }))
    .child(text(format!("{}/{}", find.current().map_or(0, |i| i + 1), find.count())));
# let _ = (page, bar);
```

`.find(h)` on a `scroll()` searches its laid-out text (also inside `markdown(..)` and `memo`),
case-insensitively, like ⌘F in a browser: every match gets a soft highlight, the current one a
strong one, and the area scrolls it into view. A new query starts at the first match from the
visible top; `next()`/`prev()` wrap around; `count()`/`current()` report the last layout and the
view is rebuilt when they change. A match does not span two text elements. While the query is
empty nothing is searched.

## Toolbar, status bar and property grid *kit*

```rust
# velt::__doc_kit! {
use velt::prelude::*;

let bold = Signal::new(false);
let tools = toolbar(vec![
    toolbar_button(Glyph::Undo, "Undo").on_click(|_| {}),
    toolbar_button(Glyph::Redo, "Redo"),
    toolbar_separator(),
    toolbar_toggle(bold, Glyph::Bold, "Bold"),
]);
let status = status_bar(
    vec![status_indicator(theme().success, "Connected"), status_item(Some(Glyph::Clock.into()), "Saved")],
    vec![status_item(None, "Ln 12, Col 4"), status_item(None, "UTF-8")],
);
# let _ = (tools, status);
# }
```

`toolbar(items)` lays out `toolbar_button(symbol, label)` (30 × 30; the label is tooltip and
accessible name), `toolbar_toggle(signal, symbol, label)` (pressed state), `toolbar_separator()`
and any other element (a search field, a `select`). It brings no background or border — the app
decides where it sits. `status_bar(left, right)` is the strip along the bottom of a window with
`status_item(symbol, label)` entries and `status_indicator(color, label)` (dot and text).

```rust
# velt::__doc_kit! {
use velt::prelude::*;

let name = Signal::new(String::from("Header"));
let opacity = Signal::new(1.0_f64);
let fill = Signal::new(Color::hex(0x3b82f6));
let props = PropertyGrid::new()
    .section("Layer")
    .string("Name", name)
    .number("Opacity", opacity, 0.0, 1.0, 0.05)
    .toggle("Visible", Signal::new(true))
    .choice("Blend", &["Normal", "Multiply", "Screen"], Signal::new(0))
    .section("Fill")
    .color("Color", fill)
    .text("Type", "Rectangle");
# let _ = Element::from(props);
# }
```

`PropertyGrid` is the inspector of design tools and IDEs: a label column (`.label_width(0.42)`)
and one editor per row — `.text` (read-only), `.string`, `.number` (drag left/right to scrub;
after a click ↑/↓, ⇧ for ten steps), `.toggle`, `.choice` (menu), `.color` (swatch with a picker
popover) or `.row(label, element)` for anything else. `.section(title)` starts a section that
collapses on click.

## Theme controls

```rust
use velt::prelude::*;

let header = row().gap(8.0).child(theme_switcher()).child(theme_toggle()).child(theme_switcher_width(62.0));
# let _ = header;
```

`theme_switcher()` is a three-way System / Light / Dark control; `.on_change(|mode| ..)` gets
`"system"`, `"light"` or `"dark"` to save the choice. `theme_toggle()` is a compact light/dark
button. See [Theming and motion](crate::guide::theming_and_motion).

## Icons and glyphs

```rust
# velt::__doc_kit! {
use velt::prelude::*;

let t = theme();
let icons = row()
    .gap(8.0)
    .child(icon(Icon::Check).icon_size(16.0).color(t.success))
    .child(icon(Icon::Loader).icon_size(16.0).spin())
    .child(glyph(Glyph::Trash, 16.0, t.destructive)) // kit
    .child(star(16.0, 0.5, t.warning, t.muted)); // half star (kit)
# let _ = icons;
# }
```

`Icon` (vector, stroke width via `.icon_stroke(px)`): `Check X Plus Minus Search ChevronRight
ChevronDown ChevronUp ChevronLeft ArrowRight ArrowUpRight Sun Moon Settings Command Layers
Sparkles List Type Sliders Bell Info AlertTriangle CheckCircle Terminal LayoutDashboard Palette
Zap Copy ExternalLink MoreHorizontal Loader`. `Glyph` (kit): `Star Calendar Folder FolderOpen
File CircleX Trash Inbox Home Pencil User Mail ChevronsUpDown Undo Redo ArrowUp ArrowDown
ArrowUpDown GripVertical GripHorizontal Clock Upload Download PanelLeft Filter Columns Bold Italic
Underline AlignLeft AlignCenter AlignRight`. Kit parameters of type `impl Into<Symbol>` take both. More than 2,000 more icons: the Lucide set
with the `icons` feature, `icon(lucide::house())` — see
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
