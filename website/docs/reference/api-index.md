# API index

> Every item in `velt::prelude` with a one-line description, grouped by topic. Items marked *kit*, *updater*, *vector*, *svg* or *icons* need the feature of that name. *Testing* needs the `testing` feature (`velt::testing`, outside the prelude).

Source: https://velt.edgarkessler.de/docs/reference/api-index/

`use velt::prelude::*;` brings all of these into scope. Signatures and details are on the
item pages of the API reference; the chapters linked per group explain how the pieces fit.

## App and runtime

| Item | Description |
|---|---|
| `App` | the application: `App::new(view).title(..).size(w, h).min_size(w, h).locale(..).theme_recipe(f).run()`; `.theme(t)` pins one fixed theme |
| `Cx` | context passed to the view: `viewport()`, `window()`, `time()`, `theme()`, `stats()` |
| `wake_ui()` | wake the UI thread and rebuild; callable from any thread, windowed and headless |
| `spawn_bg(f)` | run `f` on a background thread, then `wake_ui()`; no feature needed |
| `request_rebuild()` | rebuild the view on the next frame |
| `request_frame()` | repaint the next frame without rebuilding |
| `set_timeout(after, f)` | run `f` once on the UI thread after a delay; a signal changed in `f` rebuilds on time, also when idle; returns a `TimerHandle` |
| `set_interval(every, f)` | run `f` on the UI thread every `every` until cancelled (at most once per frame, no catch-up after sleep); returns a `TimerHandle` |
| `TimerHandle` | `Copy` handle of a `set_timeout`/`set_interval` timer: `cancel()` (also from inside the callback), `is_pending()`; dropping it does **not** cancel |
| `velt::core::clock::now()` | monotonic `Instant`: real time in the app, the virtual clock in `velt::testing` tests — use it for your own time logic; `clock::system_now()` is the calendar time (`SystemTime`) |
| `window_metrics()` | current `WindowMetrics` (of the window being built) |
| `WindowMetrics` | safe area, title bar height, traffic-light rect, fullscreen, maximized, focus, system dark/accent, refresh rate, reduce motion |
| `window_action(a)` | ask the window (the one whose handler runs) to drag, maximize, enter fullscreen, minimize or close |
| `WindowAction` | `Drag`, `ToggleMaximize`, `ToggleFullscreen`, `Minimize`, `Close` |
| `ControlsSide` | which side the window controls are on |
| `toggle_inspector()` | show/hide the inspector overlay of the current window (also ⌘⇧I / Ctrl+Shift+I / F12) |
| `open_window(window, view)` | open another window with its own view; returns its `WindowHandle` ([Multiple windows](https://velt.edgarkessler.de/docs/guide/multiple-windows/)) |
| `Window` | settings for `open_window`: `new(title)`, `size(w, h)`, `min_size(w, h)`, `resizable(bool)`, `id("settings")` (at most one, remembered state); placement `monitor(i)`, `centered()`, `position(x, y)`; `always_on_top`, `decorations`, `skip_taskbar`, `fullscreen`, `icon(png)`, `on_open(f)` – all applied before the window is first shown |
| `WindowHandle` | `Copy` handle of a window: `close()`, `focus()` (also in front of other apps), `set_title(..)`, `set_always_on_top(bool)`, `is_always_on_top()`, `raw_window_handle()`, `raw_display_handle()`, `is_open()`, `is_main()`; `WindowHandle::MAIN` |
| `raw_window_handle` | the raw-window-handle 0.6 crate (`RawWindowHandle`, `RawDisplayHandle`) for native calls |
| `current_window()` | the window whose view, handler or timer is running: `current_window().close()` |
| `FrameStats` | timings of the last frame (build, layout, paint, fps, rows built by virtual lists, `paint_replays`) |
| `report_error(msg)` | show an error banner and pass the message to the error hook |
| `set_error_hook(f)` | receive caught panics, reported errors and fatal startup errors |
| `gpu_info()` | the GPU the app draws with (`GpuInfo`), `None` before the first window has one |
| `GpuInfo` | adapter name, backend (`Vulkan`, `Dx12`, `Metal`, `Gl`), device type, driver, PCI ids, present mode(s), surface format |
| `startup_phases()` | where the app start spent its time: one `StartupPhase` (name, ms, end, background thread or not) per step up to the first visible frame |
| `resize_stats()` | the last 256 window resizes: one `ResizeSample` (swapchain configure, draw + present, acquire, present, interval to the previous resize) each |
| `StartupPhase` | `name`, `ms`, `end_ms` (since `App::run`), `background` |
| `cloud` | module: `spawn_bg` (same as above), and with feature `cloud`: `http_get`, `http_get_bytes`, `http_post_json`, `image_url`, `pref_*`, `prefs_*` |
| `os` | module: native dialogs, window control, `open_path`, dropped files, `haptic` and the desktop integration below |
| `clipboard` | module: `set(text)`, `get()` → `Option<String>`, `files()` → `Vec<PathBuf>`, `set_files(paths)`, `image()` → `Option<ClipImage>` and `set_image(img)` (feature `clipboard-image`); nothing without a display |
| `clipboard::ClipImage` | clipboard image `{ w, h, rgba }` (RGBA8): `is_valid`, `is_opaque`, `to_png` |

## State and hooks

| Item | Description |
|---|---|
| `Signal<T>` | `Copy` handle to reactive state: `get`, `with`, `try_get`, `try_with`, `set`, `update`, `set_if_changed`, `toggle`, `dispose` |
| `use_state(init)` | component-local signal, identified by call site |
| `use_timer()`, `Timer` | component-owned timer: `start(after, f)` replaces the pending call, `cancel()` clears it, `is_pending()` queries it |
| `use_memo(deps, compute)` | cached derived value; recomputed only when `deps` or a signal read inside changes |
| `use_resource(key, work)` | run blocking `work` on a background thread; reruns when `key` changes |
| `resource_cancelled()` | inside `use_resource` work: `true` once the run is overtaken (new key, `refetch`) or its component is gone — stop early |
| `Resource<T, E>` | result of `use_resource`: `get`, `with`, `value`, `is_loading`, `refetch` |
| `ResourceState<T, E>` | `Loading(previous value)`, `Ready(value)`, `Error(error)` |
| `with_key(key, f)` | run hooks in `f` under a stable key (lists, conditionals) |
| `memo(key, build)` | cache a subtree until the key or a signal read inside changes |
| `use_id()` | stable `u64` id per call site (for your own state maps) |

## Layout and elements

| Item | Description |
|---|---|
| `row()` | horizontal flex container |
| `col()` | vertical flex container |
| `stack()` | children on top of each other (z-axis) |
| `grid(cols)` | grid with `cols` equal columns |
| `div()` | plain container (vertical); also the empty element |
| `scroll()` | vertical scroll area with momentum |
| `scroll_x()` | horizontal scroll area (children in a row) |
| `virtual_list(count, row_h, build)` | scroll list that builds only visible rows (fixed row height) |
| `virtual_list_measured(count, estimate, build)` | variable-height virtual list: measures visible rows, remembers heights, keeps the scroll anchor; `estimate` for unmeasured rows |
| `ScrollHandle` | scroll a `scroll()`, `scroll_x()` or `virtual_list` from code (`.scroll_handle(h)`): `scroll_to`, `scroll_to_bottom`, `scroll_to_id(test_id, margin)`, `reveal`, `reveal_row`, `offset` … |
| `use_scroll_handle()` | component-local `ScrollHandle` |
| `FindHandle` | find in the text of a `scroll()` like ⌘F in a browser (`.find(h)`): `set_query`, `next`, `prev`, `count`, `current`, `clear`; all matches highlighted, the current one scrolled into view |
| `use_find()` | component-local `FindHandle` |
| `spacer()` | flexible empty space |
| `vstack![..]`, `hstack![..]`, `zstack![..]` | `col()`, `row()`, `stack()` with children |
| `card_box![..]` | `card()` with children |
| `canvas(draw)` | custom drawing with a `CanvasCx` |
| `CanvasCx` | drawing API: `fill`, `circle`, `line`, `arc`, `smooth_curve`, `time`, `request_frame` … |
| `Element` | the UI node; all builder methods live here |
| `IntoText` | anything usable as text: `&str`, `String`, `Cow`, `Signal<T: Display>` |
| `Visual` | style patch used in `.hover(..)`, `.active(..)`, `.focused(..)` closures |
| `Length` | axis size: `Auto`, `Px`, `Fill`, `Percent` |
| `Direction` | how children are laid out: `Column` (default), `Row`, `Stack`, grid |
| `Align` | cross-axis alignment |
| `Justify` | main-axis distribution |
| `Edges` | per-side values (`.padding(Edges)`, safe area) |
| `Corners` | per-corner radii (`.radii(Corners)`) |
| `sides` | bit flags `TOP`, `RIGHT`, `BOTTOM`, `LEFT`, `ALL` (for `.border_sides(..)`, `.border_only(..)`) |
| `Point`, `Size`, `Rect` | geometry in pt |
| `HAIRLINE` | border width meaning "exactly one physical pixel" |

## Styling

| Item | Description |
|---|---|
| `Color` | linear RGBA color: `hex`, `hexa`, `rgb`, `rgba`, `oklch`, `fade`, `TRANSPARENT`, `WHITE`, `BLACK` |
| `palette(name, shade)` | Tailwind palette color, e.g. `palette("blue", 500)` |
| `Background` | solid color or linear gradient |
| `Shadow` | one box shadow; `Shadow::NONE` |
| `Effect` | GPU-clock effects: `Pulse`, `Spin` |
| `Cursor` | mouse cursor shape for `.cursor(..)` |
| `FontFamily` | `Sans`, `Rounded`, `Serif`, `Mono` |
| `TextAlign` | text alignment |

## Theme

| Item | Description |
|---|---|
| `Theme` | all shadcn tokens plus helpers (`radius_lg()`, `shadow_md()`, `token(..)`, `from_css(..)`) |
| `theme()` | the current (possibly fading) theme |
| `target_theme()` | the theme a running fade ends at |
| `ThemeMode` | `System`, `Light`, `Dark` |
| `theme_mode()` / `set_theme_mode(m)` | read / set the mode (animated) |
| `is_dark()` / `set_dark(bool)` | dark mode shortcut |
| `set_system_dark(bool)` | report the OS appearance (the shells call this) |
| `shortcut_text(&str)` / `key_style()` / `set_key_style(Option<KeyStyle>)` | shortcut display: `⌘⇧P` → `Ctrl+Shift+P` off macOS (`VELT_KEYS=mac\|pc`) |
| `set_theme(t)` / `set_theme_instant(t)` | apply one fixed theme (animated / immediately) |
| `set_theme_recipe(f)` | build the theme for light and dark from a function (survives mode switches) |
| `BaseColor` | shadcn base scheme: `Neutral`, `Zinc`, `Slate`, `Stone`, `Gray` |
| `base_color()` / `set_base_color(b)` | read / switch the base scheme |
| `watch_theme_file(path)` | reload a shadcn CSS theme file on change |
| `theme_switcher()` | System / Light / Dark segmented control; `.on_change` gets `"system"`/`"light"`/`"dark"` |
| `theme_switcher_width(cell_w)` | the same with a custom cell width |
| `theme_toggle()` | compact light/dark icon button |

## Motion

| Item | Description |
|---|---|
| `Spring` | spring parameters: `SNAPPY`, `SMOOTH`, `BOUNCY`, `GENTLE`, `INTERACTIVE`, `new(response, damping)` |
| `Enter` | enter animation: `FADE`, `POP`, `slide(dx, dy)` or custom opacity/scale/offset |
| `Exit` | exit animation target: `Exit::FADE` plus `spring` and `to: Enter`; set with `.exit(spring)` / `.exit_to(spring, target)` |

## Text

| Item | Description |
|---|---|
| `text(s)` | plain text |
| `display(s)` | largest heading (32 pt bold) |
| `title(s)` | page title |
| `heading(s)` | section heading |
| `subheading(s)` | smaller heading |
| `body(s)` | body text |
| `muted(s)` | secondary text in `muted_foreground` |
| `caption(s)` | small secondary text |
| `label(s)` | medium-weight label |
| `field_label(s)` | label above a form field |
| `code_inline(s)` | inline code |
| `markdown(src)` | renders headings, lists, emphasis, links and code blocks |
| `kbd(keys)` | keyboard key cap, e.g. `kbd("⌘K")` |
| `kbd_group(keys)` | *kit* key sequence from single caps, e.g. `kbd_group(&["⌘", "⇧", "P"])` |
| `lead(s)` | *kit* larger, muted introduction paragraph |
| `blockquote(s)` | *kit* quotation with a rule on the left |

## Buttons

| Item | Description |
|---|---|
| `button(label)` | outline button (the neutral default) |
| `button_primary(label)` | filled primary button |
| `button_secondary(label)` | secondary button |
| `button_outline(label)` | outline button (same as `button`) |
| `button_ghost(label)` | borderless button |
| `button_destructive(label)` | red button for destructive actions |
| `button_danger(label)` | alias of `button_destructive` |
| `button_link(label)` | text link style |
| `button_icon(icon, label)` | button with icon and label |
| `button_outline_icon(icon, label)` | outline button with icon and label |
| `icon_button(symbol)` | square button with a text symbol |
| `icon_button_vec(icon)` | square button with a vector `Icon` |
| `icon_button_outline(icon)` | square outline button with an `Icon` |
| `toggle_button(on, label)` | *kit* button that stays pressed while `on` is true (`Signal<bool>`) |
| `Toggle` | *kit* builder of `toggle_button`: `icon`, `icon_only`, `outline`, `small`, `large` |
| `button_group(buttons)` | *kit* joins buttons into one bar |
| `button_group_vertical(buttons)` | *kit* joins buttons vertically |

## Inputs and selection

| Item | Description |
|---|---|
| `input(value, placeholder)` | single-line text field bound to `Signal<String>` |
| `text_input(value, placeholder)` | same as `input` |
| `textarea(value, placeholder)` | multi-line text field |
| `search_input(value, placeholder)` | text field with a search icon |
| `input_group(value, placeholder)` | *kit* text field with addons (icon, text, button) inside the border |
| `InputGroup` | *kit* builder: `leading`, `trailing`, `leading_icon`, `leading_text`, `trailing_text`, `secure`, `on_submit` |
| `input_otp(value, length)` | *kit* one-time code boxes over a real text field |
| `InputOtp` | *kit* builder: `groups`, `alphanumeric`, `invalid`, `label`, `on_complete` |
| `raw_input(value, placeholder: String)` | unstyled text field, the base for your own input widgets |
| `InputHandler` | open input/IME protocol for custom widgets: `key(&KeyEvent) -> bool`, `ime_preedit`, `ime_commit`, `ime_cursor_area` |
| `InputHandlerRef` / `shared_input(handler)` | shared `Rc<RefCell<dyn InputHandler>>` for `.input_handler(..)` / `.on_input(..)` |
| `.input_handler(shared)` / `.on_input(handler)` | make an element focusable and route keys and IME to the handler |
| `.key_context(name)` / `.on_action(name, f)` | key context and action handler for Keymap bindings |
| `checkbox(checked, label)` | checkbox with label (`Signal<bool>`) |
| `switch(on)` | on/off switch (`Signal<bool>`) |
| `toggle(on)` | same as `switch` |
| `slider(value)` | slider for `Signal<f32>` in 0.0–1.0 |
| `slider_with(value, min, max, step)` | *kit* slider over your own range, snapping to `step` |
| `slider_range(value, min, max, step)` | *kit* slider with two thumbs (`Signal<(f32, f32)>`) |
| `select(options, selected)` | dropdown select (`Signal<usize>`, or `Signal<Option<usize>>` to start empty) |
| `segmented(options, selected)` | segmented control (`Signal<usize>`) |
| `tabs(options, selected)` | tab bar (`Signal<usize>`) |
| `combobox(options, selected, placeholder)` | *kit* searchable select (`Signal<Option<usize>>`, or `Signal<usize>` that never clears) |
| `SelectedIndex` | what `select` and `combobox` accept: `Signal<usize>` or `Signal<Option<usize>>` |
| `number_input(value, min, max, step)` | *kit* number field (`Signal<f64>`): type a value (clamped to `min..=max` on Enter or blur), − / + buttons named "Decrease"/"Increase", ↑/↓; role `spinbutton` |
| `number_input_labeled(value, min, max, step, label)` | *kit* like `number_input`, with an accessible name for screen readers |
| `stepper(value, min, max, step)` | *kit* same as `number_input` |
| `stepper_labeled(value, min, max, step, label)` | *kit* same as `number_input_labeled` |
| `radio_group(options, selected)` | *kit* radio buttons (`Signal<usize>`) |
| `radio_cards(options, selected)` | *kit* radio choices as cards with title and description |
| `toggle_group(options, selected)` | *kit* single-choice toggle buttons |
| `toggle_group_icons(icons, selected)` | *kit* single-choice toggle buttons with icons |
| `toggle_group_multi(options, selected)` | *kit* multi-choice toggle buttons (`Signal<Vec<usize>>`) |
| `rating(value, max)` | *kit* clickable stars (`Signal<u8>`) |
| `rating_display(value, max)` | *kit* read-only stars, half stars allowed |
| `star(size, fill, on, off)` | *kit* one star shape (fill 0–1) |
| `tag_input(tags, placeholder)` | *kit* tag entry with removable chips (`Signal<Vec<String>>`) |
| `date_picker(selected, placeholder)` | *kit* date field with calendar popover |
| `calendar(selected)` | *kit* month calendar (`Signal<Option<Date>>`) |
| `Date` | *kit* calendar date: `ymd`, `today`, `add_days`, `iso`, `weekday` … |
| `calendar_range(range)` | *kit* two-month calendar for a `Signal<Option<DateRange>>` |
| `date_range_picker(range, placeholder)` | *kit* date range field with calendar popover and presets |
| `DateRange` | *kit* `start ..= end`: `new`, `days`, `contains`, `format_short`, `format_long` |
| `time_picker(value)` | *kit* time field with hour and minute columns (`Signal<Option<Time>>`) |
| `TimePicker` | *kit* builder: `placeholder`, `step`, `hour12` |
| `Time` | *kit* time of day: `new`, `hm`, `parse`, `add_minutes`, `format_24h`, `format_12h`, `iso` |
| `color_picker(value)` | *kit* color field with picker popover (`Signal<Color>`) |
| `color_panel(value)` | *kit* inline color picker: area, hue, alpha, text field, swatches |
| `color_panel_with(value, swatches, alpha)` | *kit* inline picker with your own swatches and optional alpha |
| `color_input(value)` | *kit* text field for a CSS color with preview |
| `color_swatches(value, colors)` | *kit* clickable color swatches |
| `color_swatch(color, size)` | *kit* static color square |
| `.on_paste(\|\| -> bool)` | ⌘V / Ctrl+V in a text field, before the text is inserted; `true` = handled (e.g. attach `clipboard::files()`), `false` = paste the text |
| `.on_change(\|value\| ..)` | after the user changed a text field or a selection widget (`switch`, `checkbox`, `slider`, `select`, `tabs`, `segmented`, `radio_group`, `toggle_group`, `combobox`, `number_input`, `theme_switcher` …); `value` is the text, the chosen label, `"true"`/`"false"`, the number or `"system"`/`"light"`/`"dark"` — the place to save a setting |
| `.on_blur(\|text\| ..)` | a text field lost the keyboard focus (click elsewhere, Tab); validate or commit there |
| `.pass_arrow_keys()` | single-line text field: ↑/↓ and PageUp/PageDown go to `.on_key(..)` handlers instead of moving the cursor (spin buttons, suggestion lists) |

## Display and feedback

| Item | Description |
|---|---|
| `badge(label, color)` | badge in any color |
| `badge_primary(label)` / `badge_secondary(label)` / `badge_outline(label)` / `badge_destructive(label)` | shadcn badge variants |
| `chip(label)` | *kit* small pill |
| `chip_removable(label, on_remove)` | *kit* pill with a remove button |
| `chip_list(tags)` | *kit* wrapping list of removable chips for `Signal<Vec<String>>` |
| `alert(icon, title, description)` | callout card |
| `alert_destructive(title, description)` | red callout card |
| `progress(value)` | progress bar (0.0–1.0) |
| `spinner(size)` | loading spinner (runs without rebuilds) |
| `skeleton(w, h)` | pulsing placeholder, fades in after 150 ms |
| `skeleton_text(max_w, size)` | placeholder for one line of text |
| `skeleton_base()` | placeholder look for your own shape |
| `avatar(initials, hue, size)` | round avatar with initials |
| `empty_state(icon, title, description)` | *kit* placeholder for empty lists and results |
| `progress_circle(value, size)` | *kit* circular progress (0.0–1.0) with percentage |
| `avatar_group(people, size, max)` | *kit* overlapping avatars with "+N" |
| `separator_vertical()` | *kit* vertical hairline separator |
| `drop_zone(title, description)` | *kit* dashed target for dropped files |
| `DropZone` | *kit* builder: `active`, `icon`, `on_browse`, `height` |
| `item(title)` | *kit* list or settings row with media, description and actions |
| `Item` | *kit* builder: `description`, `icon`, `media`, `actions`, `outline`, `muted`, `on_click` |
| `icon(icon)` | vector icon element (`.icon_size(..)`, `.color(..)`, `.spin()`) |
| `Icon` | built-in vector icons (`Check`, `X`, `Plus`, `Search`, `Settings`, `Copy` …) |
| `glyph(g, size, color)` | *kit* extra icon (folder, file, trash, user, mail …) |
| `Glyph` | *kit* the extra icon set |
| `Symbol` | *kit* an `Icon` or a `Glyph` (parameters take `impl Into<Symbol>`) |
| `image_file(path)` | image from disk (PNG, JPEG; GIF, WebP, SVG with their features), reloaded when the file changes |
| `image_bytes(bytes)` | embedded image (`include_bytes!`) |
| `image_data(bytes)` | encoded image bytes from memory (`Vec<u8>`, `Arc<[u8]>` …); the content is the key |
| `image_rgba(w, h, pixels)` | image from raw RGBA8 pixels; the content is the key |
| `image_loader(key, load)` | image from a slow source, loaded on a worker thread behind a placeholder |
| `ImageFit` | how an image fills its box: `.fit(ImageFit::Cover / Contain / Fill)`; also `.tint(..)`, `.playing(..)`, `.image_frame(n)` |
| `svg(source)`, `svg_bytes(bytes)`, `svg_file(path)` | *svg* SVG image, rasterized at the size on screen |
| `lucide` | *icons* the Lucide icon set: `icon(lucide::house())` |
| `VectorPath` | *vector* lines, Béziers, arcs and shapes for `c.fill_path` / `c.stroke_path` in `canvas` |
| `Stroke`, `StrokeCap`, `StrokeJoin` | *vector* stroke width, caps, joins and dashes |

## Cards and layout helpers

| Item | Description |
|---|---|
| `card()` | bordered surface with padding and shadow |
| `card_header(title, description)` | title block for a card |
| `card_footer()` | right-aligned action row for a card |
| `stat_card(label, value, delta, icon)` | KPI card |
| `accordion(title, content)` | collapsible section |
| `accordion_with(open, title, content)` | collapsible section with your `Signal<bool>` |
| `collapsible(open, trigger, content)` | *kit* content shown while `open`; the trigger toggles it |
| `carousel(slides)` | *kit* slides with snapping, arrows, dots and keyboard |
| `Carousel` | *kit* builder: `index`, `height`, `per_view`, `gap`, `looping`, `arrows`, `dots`, `label` |
| `divider()` / `separator()` | hairline separator |
| `titlebar_spacer()` | draggable strip as tall as the macOS title bar |
| `controls_spacer()` | horizontal room for the macOS traffic lights |
| `split_h(width, min, max, left, right)` | horizontal split with a draggable divider |
| `split_v(height, min, max, top, bottom)` | vertical split with a draggable divider |
| `resizable_h(sizes, panes)` | *kit* any number of resizable panes side by side (`Signal<Vec<f32>>` fractions) |
| `resizable_v(sizes, panes)` | *kit* resizable panes stacked |
| `Pane` | *kit* one pane: `new(content)`, `min`, `max` |
| `Resizable` | *kit* a pane group; `with_handle()` shows grips |

## Overlays and menus

| Item | Description |
|---|---|
| `Dialog` | modal dialog: `Dialog::new(open).title(..).description(..).child(..).footer(..).width(..)` |
| `alert_dialog(open, title, description)` | *kit* confirmation dialog that ignores clicks outside |
| `AlertDialog` | *kit* builder: `action`, `cancel`, `destructive` |
| `command(items)` | *kit* searchable command list |
| `command_dialog(open, items)` | *kit* command palette in a modal (bind ⌘K in your app) |
| `CommandItem` | *kit* command: `new(label, action)`, `group`, `icon`, `shortcut`, `keywords`, `disabled` |
| `popover(open, trigger, placement, content)` | floating panel next to a trigger; the trigger toggles it, click outside / Escape close it |
| `menu_item(icon, label, shortcut)` | row for menus and popovers |
| `Sheet` | *kit* panel sliding in from a side: `Sheet::new(open).side(..).width(..)` / `.height(..)`, then `title`, `description`, `child`, `footer` |
| `SheetSide` | *kit* `Right`, `Left`, `Top`, `Bottom` |
| `Sheet::drawer(open)` | *kit* bottom sheet with handle |
| `hover_card(trigger, content)` | *kit* card shown while hovering the trigger |
| `dropdown_menu(trigger, entries)` | *kit* menu opening below a trigger, keyboard navigable |
| `dropdown_menu_with(open, placement, trigger, entries)` | *kit* dropdown menu with your own open state |
| `context_menu(area, entries)` | *kit* right-click menu at the pointer |
| `context_menu_at(open_at, area, entries)` | *kit* context menu with your own state |
| `menubar(menus)` | *kit* in-window menu bar (`Vec<(&str, Vec<MenuEntry>)>`) |
| `MenuEntry` | *kit* menu entry: `item`, `label`, `separator` + `icon`, `glyph`, `shortcut`, `checked`, `disabled`, `destructive`, `on_select` |
| `portal(content)` | render above everything, positioned at the parent |
| `anchored_portal(placement, offset, content)` | portal placed next to its parent |
| `point_portal(pos, content)` | portal at a window position |
| `viewport_portal(content)` | full-window portal, modal by default |
| `Placement` | `BottomStart`, `BottomCenter`, `BottomEnd`, `TopStart`, `TopCenter`, `TopEnd`, `RightStart`, `RightCenter`, `RightEnd`, `LeftStart`, `LeftCenter`, `LeftEnd` (flips to the other side when there is no room) |
| `Anchor` | portal positioning: `Parent`, `Point`, `Viewport` |

## Toasts *kit*

| Item | Description |
|---|---|
| `toast(title)` | neutral toast |
| `toast_success(title)` / `toast_error(title)` / `toast_info(title)` / `toast_warning(title)` | colored toasts |
| `toast_loading(title)` | toast with spinner that stays until updated |
| `update_toast(id, toast)` | replace a shown toast (e.g. loading → success) |
| `dismiss_toast(id)` / `dismiss_all_toasts()` | close toasts |
| `Toast` | toast builder: `description`, `action`, `duration`, `persistent`, `kind`, `show` |
| `ToastId` | handle returned by the toast functions |
| `ToastKind` | `Default`, `Success`, `Error`, `Info`, `Warning`, `Loading` |

## Navigation

| Item | Description |
|---|---|
| `Router<R>` | page state with back/forward history: `current`, `push`, `replace`, `back`, `forward`, `go`, `handle_key` |
| `breadcrumb(items, on_select)` | *kit* breadcrumb trail |
| `pagination(page, total)` | *kit* page selector (1-based `Signal<usize>`) |
| `steps(labels, current)` | *kit* step indicator |
| `steps_detailed(items, current)` | *kit* step indicator with descriptions |
| `tree_view(nodes, selected)` | *kit* expandable tree (`Signal<Option<String>>` of node ids) |
| `TreeNode` | *kit* tree node: `new(id, label)`, `children`, `expanded`, `badge` |
| `navigation_menu(items)` | *kit* top navigation with panels that open on hover |
| `NavItem` | *kit* entry of `navigation_menu`: `link(label, f)`, `menu(label, content)`, `active` |
| `nav_link(title, description, f)` | *kit* two-line link for navigation panels |
| `sidebar()` | *kit* app sidebar with groups, badges and an icon-rail mode |
| `Sidebar` | *kit* builder: `header`, `group`, `items`, `footer`, `collapsed`, `width` |
| `SidebarItem` | *kit* sidebar entry: `new(label)`, `icon`, `badge`, `active`, `on_click` |
| `sidebar_trigger(collapsed)` | *kit* button that collapses and expands the sidebar |

## Tables *kit*

| Item | Description |
|---|---|
| `DataTable` | virtualized table over `Signal<Vec<T>>`: `column`, `state`, `selection`, `checkboxes`, `search`, `filter`, `on_activate`, `loading`, `empty`, `height` … |
| `Column` | column: `text(title, get)`, `new(title, cell)`, `width`, `min_width`, `grow`, `align_end`, `sort_by_key`, `search_text` … |
| `TableState` | selection, sorting, column widths and scrolling of a `DataTable` (`Copy`) |
| `use_table_state()` | component-local `TableState` |
| `SelectionMode` | `None`, `Single`, `Multi` |
| `SortDir` | `Asc`, `Desc` |
| `Table` | static table: `new(headers)`, `row`, `rows`, `align_end`, `footer`, `caption` |
| `table(headers, rows)` | static table in one call |

## Desktop app building blocks *kit*

| Item | Description |
|---|---|
| `toolbar(items)` | row of tool buttons, separators and other controls |
| `toolbar_button(symbol, label)` | 30 × 30 icon button; `label` is tooltip and accessible name |
| `toolbar_toggle(on, symbol, label)` | tool button with pressed state (`Signal<bool>`) |
| `toolbar_separator()` | vertical separator between tool groups |
| `status_bar(left, right)` | status strip along the bottom of a window |
| `status_item(symbol, label)` | status bar entry (`Option<Symbol>`) |
| `status_indicator(color, label)` | colored dot with text |
| `PropertyGrid` | inspector list: `section`, `text`, `string`, `number`, `toggle`, `choice`, `color`, `row` |

## Charts

| Item | Description |
|---|---|
| `line_chart(points, height)` | line chart of labeled values |
| `area_chart(series, labels, height)` | stacked smooth area chart |
| `bar_chart(bars, height)` | bar chart |
| `donut_chart(slices, size, caption, value)` | donut with center text |
| `ring_gauge(value, size, label, color)` | circular gauge (0.0–1.0) |
| `sparkline(values, color)` | tiny line chart (`Vec<f32>`) |
| `sparkline_curve(values, color)` | tiny smooth line chart (`&[f32]`) |

## Forms

| Item | Description |
|---|---|
| `use_form()` | form state (errors shown after edit or submit) |
| `Form` | `field(label, value, placeholder, rules)`, `submit(fields)`, `reset()`, `was_submitted()` |
| `Rule` | `Required`, `MinLen`, `MaxLen`, `Email`, `Number`, `Range`, `Custom` |
| `validate(value, rules)` | check one value: `Ok(())` or the error message |
| `form_valid(fields)` | `true` if all fields pass, without showing errors |
| `parse_number(text)` | number from user input: `1.234,5`, `1234.5`, `1 234,5` → `Some(1234.5)` |

## Translations

| Item | Description |
|---|---|
| `i18n` | module: `load_translations`, `set_fallback_locale`, `language`, `locale_rev` … |
| `t!(key, name = value, ..)` | translated text with placeholders |
| `tr(key)` | translated text |
| `tr_n(key, n)` | translated text with plural forms |
| `locale()` / `set_locale(tag)` | read / switch the UI language (rebuilds) |
| `format_number(value, decimals)` | number with the locale's separators |

## Keymaps and actions

| Item | Description |
|---|---|
| `Keymap` | `Keymap::new().bind(chord, action).bind_in(context, chord, action)` – named action bindings |
| `KeyBinding` | one binding: `chord`, `action`, optional `context` |
| `Chord` / `ChordKey` | parsed shortcut (`Chord::parse("mod-shift-p")`, `.matches(&KeyEvent)`); key names or chars |
| `set_keymap(map)` / `keymap()` / `clear_keymap()` | replace, read or clear the thread-local keymap |
| `bind_action(chord, action)` / `bind_action_in(context, chord, action)` | add a single binding at runtime |
| `ActionEvent` | passed to `.on_action(..)`: `action` and the triggering `key: KeyEvent` |

## Input events

| Item | Description |
|---|---|
| `EventCx` | pointer event data: `pos`, `local`, `rect`, `delta`, `total`, `phase`, `modifiers`, `click_count` |
| `DragPhase` | `Start`, `Move`, `End` |
| `KeyEvent` | key press: `key`, `text`, `modifiers`, `repeat`, `is_char(..)`; a focused text field's own `.on_key(..)` runs before its built-in editing (return `true` to take ↑/↓/Enter for a list) |
| `Key` | `Char(String)`, `Enter`, `Escape`, arrows, `Tab`, `F(n)` … |
| `Modifiers` | `shift`, `ctrl`, `alt`, `cmd`; `primary()` = ⌘ on macOS, Ctrl elsewhere; `word()`, `types_text()` |
| `KeyScheme` | `Mac` / `Pc` keyboard conventions: `current()`, `shortcut_label(shift, key)`, `set_for_thread(..)` |
| `Keymap` | named key bindings with contexts; see [Keymaps and actions](#keymaps-and-actions) and `.key_context(..)` / `.on_action(..)` |
| `focus(test_id)` | move keyboard focus to the element with that `.test_id(..)` (or the first focusable one inside it) on the next frame; `.autofocus()` focuses an element when it appears |
| `focus_end(test_id)` | like `focus(..)`, and puts a text field's cursor at the end (also when it already has focus) – after the app inserts text, e.g. completing a `/command` |

## Accessibility

| Item | Description |
|---|---|
| `Role` | semantic role for `.role(..)` (`Button`, `CheckBox`, `Dialog`, `Heading`, `Grid`, `Row`, `ColumnHeader`, `MenuBar`, `Toolbar`, `Splitter`, `Status`, `Navigation`, `SpinButton`, `ColorWell` …) |
| `A11yTree` | the semantic tree of a window (built while a screen reader runs) |
| `A11yNode` | one node of that tree (role, label, value, states, `adjustable` flag, bounds) |
| `A11yAction` | action requested by assistive technology (click, focus, increment, decrement …) |

## Desktop integration

`App` builder methods and `velt::os` items from [Desktop integration](https://velt.edgarkessler.de/docs/guide/desktop-integration/).
`dialogs` and `window-state` are default features; `desktop` turns on all of them.

| Item | Feature | Description |
|---|---|---|
| `App::app_id(id)` | | stable id for config folder, single-instance lock, autostart entry, notification sender |
| `App::name(name)` | | display name, separate from the window title: notification sender, tray tooltip, autostart and URL entries, macOS app menu |
| `App::hide_on_close(bool)` | | the close button only hides the main window; the app keeps running |
| `App::start_hidden(bool)` | | open no window at start (tray apps, launch at login) |
| `App::remember_window_state()` | `window-state` | restore size, position and maximized state on the next start; also for windows with `Window::id` |
| `App::monitor(i)`, `App::centered()`, `App::position(x, y)` | | place the main window before it is shown (screen index from `os::monitors()`) |
| `App::always_on_top(bool)`, `App::decorations(bool)`, `App::skip_taskbar(bool)`, `App::fullscreen(bool)` | | main window above other apps, without frame, without taskbar entry (Windows), borderless fullscreen |
| `App::icon(png)` | | app icon: title bar, taskbar, Alt+Tab, X11 window list, macOS Dock; Windows defaults to the `.exe` icon |
| `App::on_open(f)` | | runs once the main window is open (drawn, visible); raw handle available |
| `App::tray(os::Tray)` | `tray` | tray / menu bar icon with menu |
| `App::single_instance(f)` | `single-instance` | a second launch hands its arguments to `f` and exits |
| `App::on_open_url(f)` | `deep-link` | `myapp://…` links, at launch and while running |
| `App::global_shortcut(accel, f)` | `global-shortcut` | system-wide shortcut such as `"CmdOrCtrl+Shift+K"` |
| `os::show_window()`, `os::hide_window()`, `os::quit()` | | bring the main window back, hide it, quit cleanly; any thread |
| `os::app_id()` | | the app id in use |
| `os::app_name()` | | the display name in use (`App::name`, else `App::title`) |
| `os::monitors()`, `os::Monitor` | | screens, primary first: `bounds`, `work_area` (pt), `scale`, `primary` |
| `os::idle_time()` | | time since the last user input, system-wide; `None` on Linux |
| `os::pick_file`, `os::pick_files`, `os::pick_folder`, `os::save_file` | `dialogs` | file and folder dialogs in one call |
| `os::FileDialog` | `dialogs` | `title`, `filter`, `directory`, `file_name`, then `pick_file`, `pick_files`, `pick_folder` or `save_file` |
| `os::message`, `os::confirm`, `os::ask` | `dialogs` | OK, OK / Cancel and Yes / No message boxes |
| `os::MessageDialog`, `os::MessageKind` | `dialogs` | message box with `Info`, `Warning` or `Error` icon |
| `os::Tray` | `tray` | `icon` (PNG, JPEG, multi-size `.ico` or SVG), `icons` (several sizes), `template`, `tooltip`, `title`, `menu`, `on_click`; sized per DPI and themed on Windows |
| `os::TrayMenu` | `tray` | `item`, `label`, `check`, `separator`, `submenu` |
| `os::set_tray`, `os::remove_tray` | `tray` | replace or remove the tray icon; before `App::run` it wins over `App::tray` |
| `os::set_tray_icon`, `os::set_tray_tooltip`, `os::set_tray_title` | `tray` | update the tray icon from any thread |
| `os::notify(title, body)` | `notifications` | simple notification; any thread |
| `os::Notification` | `notifications` | `body`, `action(label, f)`, `on_click(f)`, `show()` |
| `os::global_shortcut`, `os::remove_global_shortcut` | `global-shortcut` | register or release a shortcut at runtime, with errors |
| `os::set_autostart(bool)`, `os::autostart_enabled()` | `autostart` | launch at login on or off; current state |
| `os::autostarted()` | `autostart` | was this launch started at login (`--autostart`)? |
| `os::register_url_scheme`, `os::unregister_url_scheme` | `deep-link` | register `myapp://` on Windows and Linux; macOS checks the bundle |

## Updates *updater*

| Item | Description |
|---|---|
| `UpdateStatus` | `Idle`, `Checking`, `UpToDate`, `Available`, `Downloading`, `Verifying`, `ReadyToRestart`, `Error` |
| `update_status()` | current updater status |
| `check_for_updates()` | check the feed now (background) |
| `install_update()` | download and verify; macOS installs the delta, Windows runs the installer when the app quits or restarts (Linux and portable Windows copies report an error) |
| `relaunch_app()` | restart into the new version (Windows: after the silent installer) |
| `dismiss_update()` | reset the status to `Idle` |
| `set_auto_download(bool)` / `auto_download_enabled()` | download updates without asking |
| `update_configured()` | is an updater configured? |
| `App::updater(id, version, feed, key)` | configure in code (otherwise from `velt bundle`: `Info.plist` or built into the binary) |
| `App::auto_check_updates(bool)`, `App::auto_download_updates(bool)` | check after start (default on), download without asking (default off) |
| `App::auto_update()` | no update UI needed: download, install on quit, system notification (same as `auto = true` in `[package.metadata.velt.updates]`) |
| `update_current_version()` | the configured running version |

## UI tests *testing*

Not in the prelude: `use velt::testing::{TestApp, assert_snapshot, assert_tree_snapshot};`
with the feature `testing` under `[dev-dependencies]`.

| Item | Description |
|---|---|
| `TestApp` | a headless app for `cargo test`: `new(view)`, `from_main(main)`, `from_app(app)`; builders `size`, `scale`, `light`, `dark`, `locale`, `title`, `font_dir` |
| `TestApp` actions | `click`, `double_click`, `right_click`, `hover`, `focus`, `type_text`, `type_into`, `fill`, `press("CmdOrCtrl+S")`, `scroll`, `scroll_by`, `drag`, `resize`, `set_dark`, `set_locale`, `run_script` |
| `TestApp` waiting | `settle`, `wait_frames`, `wait_ms` (virtual time), `wait_for`, `wait_gone`, `wait_until`, `try_wait_until` |
| `TestApp` queries | `find`, `try_find`, `exists`, `find_all`, `text`, `focused`, `tree`, `tree_text`, `state`, `inspect`, `errors`, `screenshot`, `viewport`, `closed` |
| `TestApp` windows | `window(target)`, `main_window()` pick the window for actions and queries; `windows()`, `has_window(target)`, `is_always_on_top()`; `monitors(list)` / `TestApp::with_monitors(list)` set what `os::monitors()` returns |
| `TestApp` assertions | `assert_text`, `assert_text_contains`, `assert_visible`, `assert_gone`, `assert_focused`, `assert_no_errors`, `assert_accessibility`; queries include `a11y_tree()` and `a11y_issues()` |
| `assert_snapshot!(app, "name", ..)` | PNG golden in `tests/snapshots/` with a perceptual diff and tolerance |
| `assert_tree_snapshot!(app, "name")` | the semantic tree as a text golden, the same on every system |
| `SnapshotOptions` | `threshold`, `max_diff_ratio`, `count_antialiasing`, `per_os`, `skip_without_gpu`, `same_renderer_only` |
| `Node` | a found element: `role`, `name`, `text`, `test_id`, `value`, `bounds`, `focused`, `disabled`, `checked` … |
| `Image` | RGBA screenshot: `width`, `height`, `pixel`, `save_png`, `load_png` |
| `gpu_available()`, `renderer_info()` | is there a GPU or software renderer for pictures, and which |
| `DevTree`, `DevNode`, `Json` | the `velt devtools` tree and JSON values returned by `tree()`, `state()`, `inspect()` |

## Outside the prelude

`velt::paths` (per-OS config/data/state/cache folders, `write_atomic`),
`velt::ui::ChangeSlot` and `.change_slot(..)` (`.on_change` for your own selection widgets),
`velt::ui::add_root_layer` (a layer on top of every app, like the toast stack),
`velt::ui::decode_image` (pixels of an encoded image; `decode_image_fit` rasterizes an SVG at an exact size),
`velt::ui::set_image_cache_budget` and `velt::ui::image_cache_usage` (image memory),
`velt::secrets` (feature `secrets`), `velt::update`
(feature `updater`: the low-level update crate), `velt::kit` (the whole component kit),
and the engine crates `velt::core`, `velt::ui`, `velt::render`, `velt::text_engine`.
