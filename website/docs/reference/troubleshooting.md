# Troubleshooting

> The compiler errors you will meet with Velt and their fixes, runtime mistakes that compile but misbehave, and performance pitfalls.

Source: https://velt.edgarkessler.de/docs/reference/troubleshooting/

## Compiler errors

### "use of moved value" / "cannot move out of … in an `Fn` closure"

Handlers are `Fn` closures that run many times. Values that are not `Copy` (`String`, `Vec`,
`Rc`) can be moved into only one closure, and inside a handler you must clone before giving
them away:

```rust
use velt::prelude::*;

let name = String::from("report.pdf");
let selected = Signal::new(String::new());
let name_for_click = name.clone(); // one clone per closure
let row_el = row()
    .child(text(name.as_str()))
    .on_click(move |_| selected.set(name_for_click.clone())); // clone inside: the handler runs again
```

Signals are `Copy`: share state between handlers through signals and these problems
disappear.

### "closure may outlive the current function, but it borrows …" (E0373)

Add `move`: `.on_click(move |_| count.set(0))`. Handlers are stored in the element tree and
must own what they use.

### "closure is expected to take 1 argument, but it takes 0 arguments" (E0593)

`on_click`, `on_press`, `on_drag` and `on_context_menu` pass an `&EventCx`; write `|_|` when
you don't need it. `App::new` passes `&mut Cx`: `App::new(|_cx| view())`. `on_select` of a
`MenuEntry`, `set_timeout` and `Toast::action` take closures without arguments.

### "mismatched types: expected `&str`, found `String`" (E0308)

Widget labels take `&str`; text helpers take anything text-like:

```rust
use velt::prelude::*;

let name = String::from("Ada");
let a = button(&name);         // &str: borrow the String
let b = text(name.clone());    // text(), title(), label(), muted() …: String, &str or a Signal
let c = badge_secondary(&format!("{} new", 3));
```

### "the trait `IntoText` is not implemented for `i32`" (E0277)

Numbers are not text: `text(count.to_string())`, `text(format!("{count} items"))`, or pass the
signal itself — `text(count_signal)` works for any `Signal<T: Display>`.

### "expected `f32`, found integer" (E0308)

All sizes are `f32`: `.p(16.0)`, `.gap(8.0)`, `.w(320.0)`.

### "`*const …` cannot be sent between threads safely" (E0277)

`Signal` is `!Send`: it cannot move into `std::thread::spawn` or `spawn_bg`. Send the
result back through a channel and set the signal on the UI thread
([State and data](https://velt.edgarkessler.de/docs/guide/state-and-data/)).

### "type annotations needed"

Empty collections and `None` need a type: `Signal::new(Vec::<String>::new())`,
`Signal::new(None::<u32>)`.

### "`if` may be missing an `else` clause" (E0317)

Every branch must return an `Element`. Use `.child_if(cond, || el)`, `.child_opt(option)`,
`.when(cond, |e| e.bg(..))`, or `div()` / `div().hidden(true)` as the empty branch.

### "expected function, found `String`" (E0618)

A local variable shadows a prelude function: `let text = …; text("Hi")`. Common victims:
`text`, `title`, `label`, `body`, `input`, `select`, `toggle`, `row`, `col`, `card`. Rename
the variable.

### "expected fn pointer, found closure" for `Rule::Custom`

`Rule::Custom` takes a plain `fn(&str) -> Result<(), String>`: the closure must not capture
anything. Write a separate `fn` for complex checks.

### "the trait bound `Element: Clone` is not satisfied"

Elements are built, not cloned. Call the function that builds them twice.

### "cannot find function `http_get` in module `cloud`" (or `update_status`, `velt::secrets`)

Feature-gated: add `features = ["cloud"]`, `["updater"]` or `["secrets"]` to the `velt`
dependency.

### "cannot find function `toast_success`" (or `combobox`, `date_picker`, `DataTable`)

Enable the optional component kit with `velt add kit` or add `"kit"` to the `features` list
of the `velt` dependency in `Cargo.toml`. Code migrating from Velt 0.1 needs this opt-in if
it used these components. The same names are available in `velt::prelude` once the feature is on.

### "cannot find function `svg`" (or `lucide`, `VectorPath`, `Stroke`)

Feature-gated as well: `svg`, `icons` and `vector`, or all media features at once with
`features = ["media"]`.

## Runtime mistakes

| Symptom | Cause | Fix |
|---|---|---|
| State resets on every click, memory grows | `Signal::new` inside the view or a component (debug builds log a warning with the call site) | create signals in `main()`, use `use_state` in components |
| Panic "Signal#… wurde nach `dispose` gelesen" (read after dispose) | a timer or callback outlived its component and reads its `use_state` signal, or a disposed signal is still in use | read with `try_get()` / `try_with(..)` there, start the timer with `use_timer()` (it dies with the component), or keep the state in a parent or in `main()` |
| A handler panics with "already borrowed" | reading a signal inside its own `update` closure | read first, then `update`; use the `&mut` value you get |
| CPU busy, view rebuilds every frame | setting a signal unconditionally in the view | set signals in handlers; in the view only with a change check (`set_if_changed`) |
| Focus, animations or input text jump between list rows | elements identified by position | `.key(item.id)` on rows; wrap rows that call `use_state` in `with_key(id, \|\| ..)` |
| Component state belongs to the wrong item after a condition changes | `use_state` identity is the call site plus call order | call hooks unconditionally, or wrap in `with_key` |
| Background result never shows | UI not woken | load with `use_resource`, use `spawn_bg` (wakes automatically) or call `wake_ui()` after sending; in a `TestApp` test, wake a `velt::core::wake::current()` handle from your own threads instead |
| `set_timeout` callback seems to do nothing | it changes nothing the view reads, or its component is gone (writes to disposed signals are ignored) | set a signal the view reads (or call `request_rebuild()`); keep state that timers need in a parent or in `main()`, or use `use_timer()` so the callback goes with its component |
| `.w_pct(50.0)` is huge | percent helpers take fractions | `.w_pct(0.5)` |
| `.rounded()` didn't round the corners | `rounded()` selects the rounded font family | `.radius(8.0)`, `.squircle(12.0)`, `.rounded_full()` |
| A Tailwind class has no effect | unsupported classes are ignored | debug builds log `velt tw: Klasse … ist unbekannt` once per class with the call site and a suggestion; the class table is in [Layout and styling](https://velt.edgarkessler.de/docs/guide/layout-and-styling/) |
| Custom theme lost after switching light/dark | `App::theme(t)` and `set_theme(t)` are one fixed theme for one mode | `App::theme_recipe(\|dark\| ..)` or `set_theme_recipe` |
| Translated text stays in the old language inside `memo` | memo key doesn't change with the locale | add `i18n::locale_rev()` to the key |
| `on_submit` / `on_change` never fire | attached to an element without a text field (debug builds log `.on_submit(..) wirkt hier nicht`) | attach it to the field or to a wrapper that contains one (`search_input`, `form.field`) |
| Other shortcuts stop working | an `on_key` handler returns `true` for keys it ignores | return `false` for unhandled keys |
| Handler panicked, red banner appears | panic caught by Velt | read stderr or `set_error_hook`; keep `panic = "unwind"` in release |
| Window stays blank on Linux | no Vulkan driver | install the GPU's Vulkan driver (`mesa-vulkan-drivers`) |
| Rendering glitches or crashes on one Windows PC only | a driver problem in the chosen graphics API (Velt takes Vulkan before DirectX 12 when both exist) | `gpu_info()` tells which GPU and API draw; start with `WGPU_BACKEND=dx12` (or `vulkan`) to compare |
| An image stays an empty gray box | it could not be decoded — the red banner says why (often GIF, WebP or SVG without its feature) | enable `gif`, `webp` or `svg`, or convert the file (AVIF, HEIC, BMP and TIFF are not supported) |
| Text inside an SVG is missing | SVG `<text>` is not rendered | convert text to paths when exporting the SVG |
| A large photo looks soft | images are decoded to at most 2044 px per side and half the image atlas (a 4:3 photo about 1665 × 1249 px), and a frame with many large images falls back to smaller mip levels | use SVG for large artwork; show fewer full-size images at once |

### Headless runs

| Symptom | Fix |
|---|---|
| exit code 2, nothing happened | the script has an error: read the list on stderr (it suggests the right step name) |
| `click-id` / `assert-id` fails although the element exists | it is scrolled out of view or clipped — scroll first or use a taller `--size` |
| screenshot shows a half-finished animation | add `wait 30` or raise `--frames` |
| popover, tooltip or timer content missing | wait in real time: `wait 400ms` |
| text matches the wrong element | `click-text` takes the topmost match; use `click-id` with a test id |
| screenshot language differs between machines | pin it: `--locale en` |

## Performance pitfalls

Velt rebuilds the whole view on every state change, which is fast for normal UIs. When it is
not:

- **Long lists**: more than a few hundred rows → `virtual_list(count, row_height, ..)`.
- **Expensive derived data in the view**: cache it with `use_memo(deps, || ..)`, compute it
  once in the handler that changes the input and store it in a signal, or wrap the subtree in
  `memo(key, ..)`.
- **Cloning big collections**: `items.get()` clones; read with `items.with(|v| ..)`.
- **Animating through rebuilds**: `cx.time()` + `request_rebuild()` rebuilds every frame.
  Prefer `.transition(..)`, `.animate_layout(..)`, `.enter(..)` and `canvas` with
  `c.request_frame()`, which animate without rebuilding.
- **Debug builds**: text shaping is slow at `opt-level = 0`. Keep the
  `[profile.dev.package.swash] opt-level = 1` section from `velt new`, and measure with
  `--release`.
- **Images**: images decode once in the background and stay cached. `image_rgba` and
  `image_data` use their content as the key: passing the same `Arc<[u8]>` again is free,
  a new `Vec` with the same bytes costs one hash per build — keep large buffers in an `Arc`.
  Animated GIF/WebP wake the UI only when a frame changes; `.playing(false)` stops them.
- **Animated vector paths**: a `VectorPath` that changes every frame is rasterized every
  frame. For charts with many points, `c.polyline` / `c.smooth_curve` are cheaper.

Measuring: the inspector (⌘⇧I / Ctrl+Shift+I / F12) shows fps, CPU time per frame and the build/layout/paint split;
`VELT_TRACE=1` prints startup timings (in the app: `startup_phases()`, also on Windows where a GUI app has no console); `VELT_BENCH=5` runs the app for five seconds and prints
frame statistics (`VELT_BENCH_REBUILD=1` forces a rebuild every frame, `VELT_BENCH_GPU=1` adds
GPU times). Headless runs print element counts and layout/paint times on stderr.
Resizing that feels sluggish: `resize_stats()` holds the last 256 window resizes with the time to
reconfigure the swapchain, draw and present each one, and the interval between them while
dragging; `VELT_BENCH_RESIZE=1` resizes the main window 40 times by itself after the first frame,
prints `velt-resize-step:` lines and exits (compare `WGPU_BACKEND=vulkan` and `dx12` on Windows).
