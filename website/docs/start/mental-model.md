# Mental model

> One view function builds the whole UI from your state; Velt lays it out, paints it into one GPU scene, and repeats that work only when something actually changed.

Source: https://velt.edgarkessler.de/docs/start/mental-model/

## The frame

```text
input event / timer / wake_ui() / resize
  └─ your handler changes a Signal ─────────► UI marked dirty
next frame:
  1. build   view(&mut Cx) returns a fresh Element tree     (only if dirty)
  2. layout  flex / grid / stack, text shaping              (only after build, resize, virtual scroll)
  3. paint   one Scene of GPU instances, springs advance, hit regions recorded
  4. render  one render pass, presented with vsync
nothing changed and nothing animating → no frame at all (0 % CPU while idle)
```

Hover, press and focus effects, springs, scroll momentum and spinners run in step 3 — they
repaint without calling your view function again.

## The view function

```rust
use velt::prelude::*;

fn main() {
    let name = Signal::new(String::from("Ada"));
    App::new(move |_cx| {
        // Read state, return elements. No side effects, no I/O, no Signal::new here.
        col().p(24.0).gap(8.0).child(heading(format!("Hello, {}!", name.get()))).child(input(name, "Your name"))
    })
    .run();
}
```

- `App::new` takes `FnMut(&mut Cx) -> Element`. It runs on the UI thread, once at start and
  then after every change — never "every frame" unless something keeps changing.
- It returns a **fresh tree each time**. Elements are plain structs, so rebuilding the whole tree
  is the normal case, not an exception.
- Velt matches the new tree against the previous one by **position** (or by `.key(..)`), so
  animations, scroll positions, text cursors and focus survive rebuilds.
- `Cx` gives you the viewport size (`cx.viewport()`), window metrics (`cx.window()`), the
  current theme (`cx.theme()`), elapsed seconds (`cx.time()`) and frame stats (`cx.stats()`).

## Elements

Everything on screen is an `Element`, created by a function and configured with chained
methods that take and return `self`:

```rust
use velt::prelude::*;

let card_el = col()
    .p(16.0)
    .gap(8.0)
    .bg(theme().card)
    .radius(12.0)
    .child(text("Title").semibold())
    .child(muted("Some description"));
```

- Containers: `col()`, `row()`, `stack()`, `grid(n)`, `scroll()`, `scroll_x()`, `virtual_list(..)`.
- Content: `text(..)`, `icon(..)`, `image_*(..)`, `canvas(..)` and all widgets (`button_primary`,
  `input`, `checkbox`, …) which are just functions returning styled elements.
- `Element` is not `Clone`. To reuse a piece of UI, write a function that returns it.

## State lives in signals

```rust
use velt::prelude::*;

let count = Signal::new(0);       // create
let c = count;                    // Copy — no clone(), no Rc<RefCell<..>>
c.set(5);                         // write → marks the UI dirty
count.update(|n| *n += 1);        // modify in place
assert_eq!(count.get(), 6);       // read (clones the value)
let len = count.with(|n| n.to_string().len()); // read by reference
assert_eq!(len, 1);
```

There are three places for state:

| Kind | Create with | Lives |
|---|---|---|
| App state (data, settings, current page) | `Signal::new(..)` in `main()` before `App::new` | for the whole app |
| Component state (an open flag, a draft text) | `use_state(\|\| ..)` inside a view/component function | as long as the component is built |
| Element state (scroll offset, focus, springs, text cursor) | automatic | as long as the element exists at the same position or key |

Never call `Signal::new` inside the view function: it would create a new signal on every
rebuild (resetting the value and leaking the old slot). Use `use_state` there — debug builds
log a warning with the call site when a view creates signals.

## What triggers a rebuild

| Trigger | Rebuild (view runs) | Repaint only |
|---|---|---|
| `Signal::set` / `update` / `toggle` / `set_if_changed` (if different) — in a handler, a `set_timeout` callback or the view | yes | |
| `request_rebuild()` | yes | |
| A `use_resource` result arrives | yes | |
| Theme change or theme fade (`set_theme*`, `set_dark`, `set_theme_mode`, OS appearance) | yes, every frame of the fade | |
| `set_locale(..)`, loading translations | yes | |
| Window resize, scale change, window metrics (fullscreen, maximized, focus) | yes | |
| `wake_ui()` from another thread (also after `spawn_bg`) | yes | |
| Live patch from `velt dev` | yes | |
| Hover, press, focus ring, tooltip | | yes |
| Springs (`.transition`, `.enter`, `.animate_layout`), scrolling, `spinner()`, `.pulse()` | | yes |
| `request_frame()` | | yes |

A rebuild always runs the **whole** view function. Two tools keep that cheap for big UIs:
`memo(key, || ..)` reuses a subtree until a signal read inside it changes, and
`virtual_list(..)` builds only the visible rows. See [Components](https://velt.edgarkessler.de/docs/guide/components/).

## Event handlers

Handlers are `'static` closures. Capture signals by `move` (they are `Copy`):

```rust
use velt::prelude::*;

let open = Signal::new(false);
let ui = row()
    .gap(8.0)
    .child(button("Toggle").on_click(move |_| open.toggle()))
    .child(button("Close").on_click(open.set_to(false)))
    .child(text(if open.get() { "open" } else { "closed" }));
```

`on_click` receives an `&EventCx` (position, modifiers, click count) — write `|_|` when you
don't need it. Handlers run on the UI thread while the input is processed; the rebuild they
cause happens in the next frame. A panic inside a handler or the view is caught and shown as a small error banner (with
`panic = "unwind"`, the default and what `velt new` configures), the app keeps running.

## Threads

Everything UI-related — signals, hooks, theme, elements — lives on the UI thread
(thread-local, `!Send`). Load data with `use_resource`, which runs a closure on a background
thread and rebuilds when the result is there. For other blocking work, send results back
through a channel; `spawn_bg` runs a closure in the background and wakes the UI
afterwards. See [State and data](https://velt.edgarkessler.de/docs/guide/state-and-data/).

## Coordinates and units

All sizes are in **points** (pt), like CSS pixels: 1 pt = 2 physical pixels on a Retina
display. Colors are `Color` values (sRGB with alpha, mixed in OKLab). Layout is
flexbox-like: `col()` stacks vertically, `row()` horizontally, `stack()` on top of each other.
