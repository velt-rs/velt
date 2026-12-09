# API index

> Every item in `velt::prelude` with a one-line description, grouped by topic. Items marked *kit* need the default `kit` feature, *updater* the `updater` feature.

`use velt::prelude::*;` brings all of these into scope. Signatures and details are on the
item pages of the API reference; the chapters linked per group explain how the pieces fit.

## App and runtime

| Item | Description |
|---|---|
| `App` | the application: `App::new(view).title(..).size(w, h).min_size(w, h).locale(..).run()` |
| `Cx` | context passed to the view: `viewport()`, `window()`, `time()`, `theme()`, `stats()` |
| `wake_ui()` | wake the UI thread and rebuild; callable from any thread |
| `request_rebuild()` | rebuild the view on the next frame |
| `request_frame()` | repaint the next frame without rebuilding |
| `set_timeout(after, f)` | run `f` once on the UI thread after a delay (does not rebuild by itself) |
| `window_metrics()` | current `WindowMetrics` |
| `WindowMetrics` | safe area, title bar height, traffic-light rect, fullscreen, focus, system dark/accent, refresh rate, reduce motion |
| `window_action(a)` | ask the window to drag, maximize, enter fullscreen, minimize or close |
| `WindowAction` | `Drag`, `ToggleMaximize`, `ToggleFullscreen`, `Minimize`, `Close` |
| `ControlsSide` | which side the window controls are on |
| `toggle_inspector()` | show/hide the inspector overlay (also ⌘⇧I / Ctrl+Shift+I / F12) |
| `FrameStats` | timings of the last frame (build, layout, paint, fps) |
| `report_error(msg)` | show an error banner and pass the message to the error hook |
| `set_error_hook(f)` | receive every caught panic and reported error (logging) |
| `cloud` | module: `spawn_bg`, and with feature `cloud`: `http_get`, `http_post_json`, `pref_*`, `prefs_*` |
| `os` | module: native dialogs, window control, `open_path`, dropped files, `haptic` and the desktop integration below |

## State and hooks

| Item | Description |
|---|---|
| `Signal<T>` | `Copy` handle to reactive state: `get`, `with`, `set`, `update`, `set_if_changed`, `toggle`, `dispose` |
| `use_state(init)` | component-local signal, identified by call site |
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
| `virtual_list(count, row_h, build)` | scroll list that builds only visible rows |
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
| `sides` | bit flags `TOP`, `RIGHT`, `BOTTOM`, `LEFT`, `ALL` |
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
| `set_theme(t)` / `set_theme_instant(t)` | apply one fixed theme (animated / immediately) |
| `set_theme_recipe(f)` | build the theme for light and dark from a function (survives mode switches) |
| `BaseColor` | shadcn base scheme: `Neutral`, `Zinc`, `Slate`, `Stone`, `Gray` |
| `base_color()` / `set_base_color(b)` | read / switch the base scheme |
| `watch_theme_file(path)` | reload a shadcn CSS theme file on change |
| `theme_switcher()` | System / Light / Dark segmented control |
| `theme_switcher_width(cell_w)` | the same with a custom cell width |
| `theme_toggle()` | compact light/dark icon button |

## Motion

| Item | Description |
|---|---|
| `Spring` | spring parameters: `SNAPPY`, `SMOOTH`, `BOUNCY`, `GENTLE`, `INTERACTIVE`, `new(response, damping)` |
| `Enter` | enter animation: `FADE`, `POP`, `slide(dx, dy)` or custom opacity/scale/offset |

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

## Inputs and selection

| Item | Description |
|---|---|
| `input(value, placeholder)` | single-line text field bound to `Signal<String>` |
| `text_input(value, placeholder)` | same as `input` |
| `textarea(value, placeholder)` | multi-line text field |
| `search_input(value, placeholder)` | text field with a search icon |
| `checkbox(checked, label)` | checkbox with label (`Signal<bool>`) |
| `switch(on)` | on/off switch (`Signal<bool>`) |
| `toggle(on)` | same as `switch` |
| `slider(value)` | slider for `Signal<f32>` in 0.0–1.0 |
| `select(options, selected)` | dropdown select (`Signal<usize>`) |
| `segmented(options, selected)` | segmented control (`Signal<usize>`) |
| `tabs(options, selected)` | tab bar (`Signal<usize>`) |
| `combobox(options, selected, placeholder)` | *kit* searchable select (`Signal<Option<usize>>`) |
| `number_input(value, min, max, step)` | *kit* number field with − / + (`Signal<f64>`) |
| `stepper(value, min, max, step)` | *kit* same as `number_input` |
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
| `skeleton(w, h)` | pulsing placeholder |
| `avatar(initials, hue, size)` | round avatar with initials |
| `empty_state(icon, title, description)` | *kit* placeholder for empty lists and results |
| `icon(icon)` | vector icon element (`.icon_size(..)`, `.color(..)`, `.spin()`) |
| `Icon` | built-in vector icons (`Check`, `X`, `Plus`, `Search`, `Settings`, `Copy` …) |
| `glyph(g, size, color)` | *kit* extra icon (folder, file, trash, user, mail …) |
| `Glyph` | *kit* the extra icon set |
| `image_file(path)` | PNG/JPEG from disk, reloaded when the file changes |
| `image_bytes(bytes)` | embedded PNG/JPEG (`include_bytes!`) |
| `image_rgba(id, w, h, pixels)` | image from raw RGBA8 pixels (`Arc<Vec<u8>>`, `id` identifies the content) |
| `ImageFit` | how an image fills its box |

## Cards and layout helpers

| Item | Description |
|---|---|
| `card()` | bordered surface with padding and shadow |
| `card_header(title, description)` | title block for a card |
| `card_footer()` | right-aligned action row for a card |
| `stat_card(label, value, delta, icon)` | KPI card |
| `accordion(title, content)` | collapsible section |
| `divider()` / `separator()` | hairline separator |
| `titlebar_spacer()` | draggable strip as tall as the macOS title bar |
| `controls_spacer()` | horizontal room for the macOS traffic lights |
| `split_h(width, min, max, left, right)` | horizontal split with a draggable divider |
| `split_v(height, min, max, top, bottom)` | vertical split with a draggable divider |

## Overlays and menus

| Item | Description |
|---|---|
| `dialog(open, title, description, content, footer)` | modal dialog |
| `dialog_with_width(open, width, ..)` | modal dialog with a custom width |
| `popover(open, trigger, placement, content)` | floating panel next to a trigger |
| `menu_item(icon, label, shortcut)` | row for menus and popovers |
| `sheet(open, side, title, description, content, footer)` | *kit* panel sliding in from a side |
| `sheet_with_size(open, side, size, ..)` | *kit* sheet with a custom width/height |
| `SheetSide` | *kit* `Right`, `Left`, `Top`, `Bottom` |
| `drawer(open, title, description, content, footer)` | *kit* bottom sheet with handle |
| `hover_card(trigger, content)` | *kit* card shown while hovering the trigger |
| `dropdown_menu(trigger, entries)` | *kit* menu opening below a trigger, keyboard navigable |
| `dropdown_menu_with(open, placement, trigger, entries)` | *kit* dropdown menu with your own open state |
| `context_menu(area, entries)` | *kit* right-click menu at the pointer |
| `context_menu_at(open_at, area, entries)` | *kit* context menu with your own state |
| `MenuEntry` | *kit* menu entry: `item`, `label`, `separator` + `icon`, `glyph`, `shortcut`, `checked`, `disabled`, `destructive`, `on_select` |
| `portal(content)` | render above everything, positioned at the parent |
| `anchored_portal(placement, offset, content)` | portal placed next to its parent |
| `point_portal(pos, content)` | portal at a window position |
| `viewport_portal(content)` | full-window portal, modal by default |
| `Placement` | `BottomStart`, `BottomCenter`, `BottomEnd`, `TopStart`, `TopCenter`, `TopEnd`, `RightStart`, `RightCenter`, `LeftStart`, `LeftCenter` |
| `Anchor` | portal positioning: `Parent`, `Point`, `Viewport` |

## Toasts *kit*

| Item | Description |
|---|---|
| `toaster()` | the toast stack; mount once at the root |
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

## Translations

| Item | Description |
|---|---|
| `i18n` | module: `load_translations`, `set_fallback_locale`, `language`, `locale_rev` … |
| `t!(key, name = value, ..)` | translated text with placeholders |
| `tr(key)` | translated text |
| `tr_n(key, n)` | translated text with plural forms |
| `locale()` / `set_locale(tag)` | read / switch the UI language (rebuilds) |
| `format_number(value, decimals)` | number with the locale's separators |

## Input events

| Item | Description |
|---|---|
| `EventCx` | pointer event data: `pos`, `local`, `rect`, `delta`, `total`, `phase`, `modifiers`, `click_count` |
| `DragPhase` | `Start`, `Move`, `End` |
| `KeyEvent` | key press: `key`, `text`, `modifiers`, `repeat`, `is_char(..)` |
| `Key` | `Char(String)`, `Enter`, `Escape`, arrows, `Tab`, `F(n)` … |
| `Modifiers` | `shift`, `ctrl`, `alt`, `cmd`; `primary()` = ⌘ on macOS, Ctrl elsewhere |

## Accessibility

| Item | Description |
|---|---|
| `Role` | semantic role for `.role(..)` (`Button`, `CheckBox`, `Dialog`, `Heading` …) |
| `A11yTree` | the semantic tree of a window (built while a screen reader runs) |
| `A11yNode` | one node of that tree |
| `A11yAction` | action requested by assistive technology (click, focus …) |

## Desktop integration

`App` builder methods and `velt::os` items from [Desktop integration](https://docs.rs/velt/latest/velt/guide/desktop_integration/index.html).
`dialogs` and `window-state` are default features; `desktop` turns on all of them.

| Item | Feature | Description |
|---|---|---|
| `App::app_id(id)` | | stable id for config folder, single-instance lock, autostart entry, notification sender |
| `App::hide_on_close(bool)` | | the close button only hides the window; the app keeps running |
| `App::start_hidden(bool)` | | open no window at start (tray apps, launch at login) |
| `App::remember_window_state()` | `window-state` | restore size, position and maximized state on the next start |
| `App::tray(os::Tray)` | `tray` | tray / menu bar icon with menu |
| `App::single_instance(f)` | `single-instance` | a second launch hands its arguments to `f` and exits |
| `App::on_open_url(f)` | `deep-link` | `myapp://…` links, at launch and while running |
| `App::global_shortcut(accel, f)` | `global-shortcut` | system-wide shortcut such as `"CmdOrCtrl+Shift+K"` |
| `os::show_window()`, `os::hide_window()`, `os::quit()` | | bring the window back, hide it, quit cleanly; any thread |
| `os::app_id()` | | the app id in use |
| `os::pick_file`, `os::pick_files`, `os::pick_folder`, `os::save_file` | `dialogs` | file and folder dialogs in one call |
| `os::FileDialog` | `dialogs` | `title`, `filter`, `directory`, `file_name`, then `pick_file`, `pick_files`, `pick_folder` or `save_file` |
| `os::message`, `os::confirm`, `os::ask` | `dialogs` | OK, OK / Cancel and Yes / No message boxes |
| `os::MessageDialog`, `os::MessageKind` | `dialogs` | message box with `Info`, `Warning` or `Error` icon |
| `os::Tray` | `tray` | `icon` (PNG bytes), `template`, `tooltip`, `title`, `menu`, `on_click` |
| `os::TrayMenu` | `tray` | `item`, `label`, `check`, `separator`, `submenu` |
| `os::set_tray`, `os::remove_tray` | `tray` | replace or remove the tray icon at runtime |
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
| `install_update()` | download, verify and install |
| `relaunch_app()` | restart into the new version |
| `dismiss_update()` | reset the status to `Idle` |
| `set_auto_download(bool)` / `auto_download_enabled()` | download updates without asking |
| `update_configured()` | is an updater configured? |
| `update_current_version()` | the configured running version |

## Outside the prelude

`velt::ui::clipboard` (`set`, `get`), `velt::ui::raw_input` (unstyled text field),
`velt::ui::form::parse_number`, `velt::secrets` (feature `secrets`), `velt::update`
(feature `updater`: the low-level update crate), `velt::kit` (the whole component kit),
and the engine crates `velt::core`, `velt::ui`, `velt::render`, `velt::text_engine`.
