# Components

> A component is a plain function that returns an `Element`. Give it parameters for data, signals for two-way binding, closures for events, hooks (`use_state`, `use_memo`, `use_resource`) for local state — and keys when it appears in a list.

## A function is a component

```rust
use velt::prelude::*;

fn stat(label_text: &str, value: impl IntoText) -> Element {
    col().gap(2.0).child(caption(label_text)).child(text(value).text_2xl().semibold().tabular())
}

let kpis = row().gap(24.0).child(stat("Users", "1,204")).child(stat("Revenue", format!("{} €", 12_480)));
# let _ = kpis;
```

There is no component trait, no macro and no registration. Components compose by calling
each other; the view function is just the outermost one. Name parameters so they do not
shadow prelude functions (`label_text` instead of `label`, `title_text` instead of `title`).

## Build a responsive component

This app uses the default `velt` dependency. Each card owns its disclosure state. The view
chooses the number of grid columns based on the window width in logical points.

```rust,no_run
use velt::prelude::*;

#[track_caller]
fn details_card(title_text: &str, details: &str, toggle_id: &str) -> Element {
    let expanded = use_state(|| false);
    let show_details = expanded.get();
    let t = theme();
    col()
        .w_full()
        .p(16.0)
        .gap(8.0)
        .bg(t.card)
        .squircle(t.radius_lg())
        .hairline(t.border)
        .child(
            row()
                .w_full()
                .wrap()
                .gap(8.0)
                .items_center()
                .justify_between()
                .child(heading(title_text))
                .child(
                    button(if show_details { "Hide details" } else { "Show details" })
                        .aria_expanded(show_details)
                        .test_id(toggle_id)
                        .on_click(move |_| expanded.toggle()),
                ),
        )
        .child_if(show_details, || body(details))
}

fn main() {
    App::new(|cx| {
        let columns = if cx.viewport().w < 640.0 { 1 } else { 2 };
        col()
            .full()
            .bg(theme().background)
            .child(titlebar_spacer())
            .child(
                scroll().grow(1.0).w_full().child(
                    grid(columns)
                        .w_full()
                        .max_w(920.0)
                        .mx_auto()
                        .p(20.0)
                        .gap(12.0)
                        .child(details_card("Build", "The release build passed.", "build-details"))
                        .child(details_card("Tests", "All tests passed.", "test-details")),
                ),
            )
    })
    .title("Release status")
    .size(800.0, 480.0)
    .run();
}
```

`#[track_caller]` gives each card its own state at the call site. Put shared state in the
parent and pass a `Signal` when more than one component needs to update the same value.
Save the example as `src/main.rs` to check the narrow layout and the disclosure with one command.

```sh
cargo run -- --size 480x440 --script "click-id build-details; assert-text The release build passed." --screenshot cards.png
```

## Parameters: data, signals, callbacks, slots

```rust
use velt::prelude::*;

/// Two-way binding: pass the Signal, the component reads and writes it.
fn labeled_switch(label_text: &str, on: Signal<bool>) -> Element {
    row().gap(8.0).child(switch(on)).child(text(label_text))
}

/// Events up: take closures. They must be 'static (capture signals by move).
fn confirm_bar(on_confirm: impl Fn() + 'static, on_cancel: impl Fn() + 'static) -> Element {
    row()
        .gap(8.0)
        .justify_end()
        .child(button("Cancel").on_click(move |_| on_cancel()))
        .child(button_primary("Confirm").on_click(move |_| on_confirm()))
}

/// Slots: take Elements.
fn section(title_text: &str, body_el: Element) -> Element {
    col().gap(8.0).child(heading(title_text)).child(body_el)
}

let notify = Signal::new(true);
let saved = Signal::new(0);
let ui = section(
    "Notifications",
    col()
        .gap(12.0)
        .child(labeled_switch("Email me", notify))
        .child(confirm_bar(move || saved.update(|n| *n += 1), || {})),
);
# let _ = ui;
```

A closure can only be moved into one handler. To call the same callback from two places,
wrap it in an `Rc`:

```rust
use std::rc::Rc;
use velt::prelude::*;

fn save_buttons(on_save: impl Fn() + 'static) -> Element {
    let on_save = Rc::new(on_save);
    let again = on_save.clone();
    row()
        .gap(8.0)
        .child(button("Save").on_click(move |_| on_save()))
        .child(button_primary("Save & close").on_click(move |_| again()))
}
# let _ = save_buttons(|| {});
```

## Reusable styles

Write a function `Element -> Element` and apply it with `.map(..)`:

```rust
use velt::prelude::*;

fn elevated(e: Element) -> Element {
    let t = theme();
    e.bg(t.card).squircle(t.radius_xl()).hairline(t.border).shadows(t.shadow_md())
}

let panel = col().p(16.0).map(elevated).child(text("Inside an elevated panel"));
# let _ = panel;
```

## Local state: `use_state`

```rust
use velt::prelude::*;

#[track_caller]
fn counter(label_text: &str) -> Element {
    let n = use_state(|| 0); // same Signal on every rebuild
    row()
        .gap(8.0)
        .items_center()
        .child(text(format!("{label_text}: {}", n.get())))
        .child(button("+1").on_click(move |_| n.update(|v| *v += 1)))
}

let ui = col().gap(8.0).child(counter("Apples")).child(counter("Pears")); // independent counters
# let _ = ui;
```

`use_state(init)` returns a `Signal<T>`; `init` runs only the first time. The state is
identified by:

1. **the call site** of `use_state` in the source (file, line, column),
2. **how many times** that call site was already reached during this build,
3. the enclosing **`with_key`** scopes.

Rules that follow from this (the same as React hooks):

- Call hooks unconditionally and in the same order on every build — not inside `if` or early
  returns that change between builds.
- Mark components that use hooks with `#[track_caller]`. Then the call site is where the
  *component* is called, so `counter("Apples")` and `counter("Pears")` written on different
  lines can never swap state, even if one of them is shown conditionally.
- State that is not requested during a build is dropped. A component that is not built
  (`child_if(false, ..)`, another page) loses its state. Keep state that must survive in a
  signal owned by a parent or in `main()`, or keep the component built and use
  `.hidden(true)`.
- `use_memo()`, `use_resource()`, `use_form()` and `use_id()` follow the same rules.

Other hooks: `use_memo(deps, || ..)` caches an expensive derived value, `use_resource(key, ..)`
loads data on a background thread with loading and error states — both in
[State and data](crate::guide::state_and_data).

## Lists: `with_key` and `.key`

In loops, the "how many times" part of the identity is the position in the list. When items
are inserted, removed or reordered, state would move to the wrong row. Give each item a key:

```rust
use velt::prelude::*;

#[derive(Clone, PartialEq)]
struct Todo {
    id: u64,
    title: String,
}

#[track_caller]
fn todo_row(todo: &Todo, todos: Signal<Vec<Todo>>) -> Element {
    let expanded = use_state(|| false); // per-row state, keyed below
    let id = todo.id;
    col()
        .key(id) // element identity: animations, focus, scroll follow the item
        .child(
            row()
                .gap(8.0)
                .child(text(todo.title.clone()).grow(1.0))
                .child(button_ghost(if expanded.get() { "Less" } else { "More" }).on_click(move |_| expanded.toggle()))
                .child(button_ghost("Delete").on_click(move |_| todos.update(|v| v.retain(|t| t.id != id)))),
        )
        .child_if(expanded.get(), || muted(format!("Todo #{id}")))
}

let todos = Signal::new(vec![Todo { id: 1, title: "Write docs".into() }, Todo { id: 2, title: "Ship".into() }]);
let list = col().gap(4.0).children(todos.get().iter().map(|t| with_key(t.id, || todo_row(t, todos))));
# let _ = list;
```

Two different keys, two jobs:

| | Keys | Use for |
|---|---|---|
| `with_key(k, \|\| ..)` | hook state (`use_state`, `use_memo`, `use_resource`, `use_form`, `memo`) inside the closure | per-item component state |
| `.key(k)` on an element | element identity: springs, enter animations, layout animation, focus, text cursor, scroll offset | list rows that move, appear or disappear |

Use both for dynamic lists of stateful rows.

## `memo`: skip rebuilding expensive subtrees

Every signal change rebuilds the whole view. For big subtrees that rarely change, wrap them in
`memo(key, || ..)`:

```rust
use velt::prelude::*;

let query = Signal::new(String::new());
let items: Vec<String> = (0..2_000).map(|i| format!("Item {i}")).collect();

let view = col()
    .gap(8.0)
    .child(search_input(query, "Filter …"))
    .child(memo("results", || {
        // Rebuilt only when `query` (read inside) changes — not when anything else does.
        let q = query.get().to_lowercase();
        col().children(items.iter().filter(|s| s.to_lowercase().contains(&q)).take(100).map(|s| text(s)))
    }));
# let _ = view;
```

A memo is rebuilt when:

- a signal **read inside** the closure changed (reads are tracked automatically),
- the theme changed, or `velt dev` live-patched a literal,
- the **key** changed.

Plain values captured from outside are *not* tracked. If the subtree depends on such a value,
put it into the key: `memo(("chart", range_days), || ..)`. Text from `tr(..)` depends on the
locale — include `i18n::locale_rev()` in the key of memos with translated text.

For very long lists, `virtual_list(count, row_height, |i| ..)` builds only the visible rows
and is usually the better tool. When rows have different heights, use
`virtual_list_measured(count, estimate, |i| ..)`: it measures visible rows and keeps the scroll
anchor stable when heights change (see [Layout and styling](crate::guide::layout_and_styling)).

## `use_id`

`use_id()` returns a stable `u64` for this call site (same identity rules as `use_state`) —
handy for ids of your own `thread_local!` caches or for linking elements.

## Built-in components are just functions

Every widget in the [Widgets catalog](crate::guide::widgets_catalog) is written this way. The
returned `Element` can be styled further like any other:

```rust
use velt::prelude::*;

let wide_button = button_primary("Continue").w_full().h(40.0).test_id("continue");
# let _ = wide_button;
```
