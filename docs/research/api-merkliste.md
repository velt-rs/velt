# API issue list (v0.2 consistency pass)

Collected by the docs agent while writing the guide (2026-12-09). Each item has a proposed fix.
Agents that fix an item mark it `[x]` and add the commit or a short note. Items marked
**owner:** belong to a specific agent and should not be touched by others.

**Theme**
- [x] 1. `App::theme(t)` is overwritten in windowed mode (it works headless) → have it install a recipe, or add `App::theme_recipe`. — done (api-1): `App::theme(t)` installs `t` as a recipe and pins its mode (also fixed in `velt::testing`, which had the same bug); new `App::theme_recipe(|dark| ..)`.
- [x] 2. `token_names()` returns snake_case but `token()` expects kebab-case → accept both. — done (api-1): `token()` already took both; now without allocating, documented on both functions and tested for every name; `.tw` colors take both too.
- [ ] 3. `ThemeMode::label()` returns German only → go through i18n keys.

**Tailwind (`.tw`)**
- [x] 4. Unknown classes are silently ignored (`inline-flex`, `space-y-*`, `gap-x-*`, `border-4`, `rounded-t-*`, `dark:` …) → warn in debug builds and add aliases. — done (api-1): debug builds log `velt tw: …` once per class with call site and hint (closest class, or how Velt does `block`/`z-*`/`overflow-auto`/breakpoints); all listed classes plus `dark:` added; no-ops like `relative`/`shrink-0` accepted.
- [x] 5. The color whitelist misses `sidebar-primary-foreground`, `sidebar-accent-foreground`, `sidebar-ring`, `success/warning/info-foreground`, `shadow`, `overlay`, `glass` → derive it from `Theme::token_names()`. — done (api-1): `.tw` colors resolve through the same token list as `Theme::token`; a test covers every token.
- [x] 6. `tw` only takes `&'static str` → error message pointing to `tw_dyn`. — done differently (api-1): `tw` takes any string (`impl AsRef<str>`; cached by address with a content check, then by content), so there is no error to explain; `tw_dyn` is deprecated.

**Naming and signatures**
- [ ] 7. `Element::shadows([Shadow; 2])` but `Visual::shadows(a, b)` → one signature.
- [ ] 8. Many aliases: `input`/`text_input`, `switch`/`toggle`, `separator`/`divider`, `button_danger`/`button_destructive`, `stepper`/`number_input`, `kids`/`children`, `animate`/`transition`, `appear`/`enter` → one canonical name each plus `#[doc(alias)]`.
- [ ] 9. `button()` is the outline style → keep it, but say so in its doc comment.
- [ ] 10. `icon_button(&str)` vs `icon_button_vec(Icon)`, and `button_icon` vs `icon_button` → `icon_button(Icon)` and `icon_button_text(&str)`.
- [ ] 11. Widget labels take `&str`, text helpers take `impl IntoText` → let labels take `impl IntoText` too.
- [ ] 12. `IntoText` is not implemented for numbers → implement it for integers and floats.
- [ ] 13. `alert(icon, title, desc)` vs `alert_destructive(title, desc)` → same arity.
- [ ] 14. `raw_input` takes a `String` placeholder; `input` takes `&str` → take `&str`.
- [ ] 15. `sparkline(Vec<f32>)` vs `sparkline_curve(&[f32])` → both take `&[f32]`.
- [ ] 16. `image_rgba` needs a manual id and an `Arc<Vec<u8>>` → hash the content and accept `impl Into<Arc<[u8]>>`.
- [ ] 17. `Element::rounded()` sets the rounded font, while Tailwind `rounded` sets the radius → rename to `font_rounded()`.
- [ ] 18. `w_pct`/`h_pct` take fractions, not percentages → rename to `w_frac`, or accept 0–100.
- [ ] 19. `HAIRLINE` is a magic `-1.0` → a `Border::Hairline` value or a `.hairline_border()` method.
- [ ] 20. Prelude names are easily shadowed by local variables (`text`, `title`, `label`, `input`, `card`, `select`, …) → document it; long term, consider namespacing.

**Widgets**
- [x] 21. `select` uses `Signal<usize>` but `combobox` uses `Signal<Option<usize>>` → unify, or add `select_opt`. — done (api-1): both take `impl SelectedIndex` (sealed, implemented for `Signal<usize>` and `Signal<Option<usize>>`; `Signal::new(0)` / `Signal::new(None)` infer without annotations). `None` shows a placeholder (`select`: translated "Select …", `combobox`: its argument); only an `Option` signal clears on re-choosing in `combobox`. No `select_opt`; a custom `select` placeholder is left for a later builder.
- [x] 22. `slider` is fixed to 0..1 → add `slider_range(min, max, step)`. — already done (`355a823`): `slider_with(value, min, max, step)` for one value, `slider_range(Signal<(f32, f32)>, min, max, step)` for two thumbs (velt-kit).
- [x] 23. Selection widgets (`switch`, `select`, `segmented`, `tabs`, `slider`, `radio_group`, `combobox`) have no change callback → add `.on_change`. — done (api-1): the same `.on_change(|value: &str| ..)` as on text fields (one name and signature, so closures infer without annotations); fires after the signal was set, only on a real change, also by keyboard; `value` = chosen label / `"true"`/`"false"` / number. Also `checkbox`, `slider_with`, `radio_cards`, `toggle_group(_icons)`. Custom widgets: `ChangeSlot` + `.change_slot(..)`. Not yet: `slider_range`, `toggle_group_multi`, number/date/color pickers (read the signal).
- [x] 24. `on_submit`, `on_change`, `secure` and `multiline` silently do nothing on non-input elements (`search_input`, `form.field`) → forward them to the inner input, or panic in debug. — done (api-1): they go to the first text field inside; with none, debug builds log a warning once per call site (no panic: a wrong modifier should not kill the app).
- [x] 25. There is no way to move focus from code (only modals auto-focus) → `.autofocus()` / `focus(test_id)`. — done (api-1): `Element::autofocus()` (once per appearance, also inside dialogs; targets the first focusable element inside, e.g. the field of `input(..)`) and `focus(test_id)` (next frame, warning in the log if nothing matches).
- [x] 26. `popover` has no outside-click or Escape handling and no self-toggle → handle both like `dropdown_menu_with`. — done (api-1): trigger toggles (wrapping an existing `on_click`, so old call sites toggle once), dismiss layer + Escape close, trigger reports expanded/collapsed.
- [x] 27. `Placement` lacks `RightEnd` and `LeftEnd` → add them. — done (api-1): plus horizontal flip for `Right*`/`Left*` when there is no room.
- [x] 28. `toaster()` must be mounted by hand, otherwise toasts are invisible → mount it automatically in `App`. — done (api-1): the first toast registers the stack as a root layer (`velt_ui::add_root_layer`, works windowed, headless and in `TestApp` without a velt-shell → velt-kit dependency); `toaster()` is a deprecated no-op so old `.child(toaster())` code cannot draw toasts twice.
- [x] 29. The toast functions return `ToastId`, so `.on_click(|_| toast(..))` does not compile → let handlers accept any return type, or return `()` and add `toast_with_id`. — done (api-1): handlers accept any return type and discard it (`on_click`, `on_press`, `on_drag`, `on_hover`, `on_pointer_move`, `on_context_menu`, `on_submit`, `on_change` and the kit callbacks: `on_select`, `action`, `on_activate`, `on_complete`, `on_browse`, `NavItem::link`, `CommandItem::new` …); a discarded `Result` logs a debug warning with the call site. Toast functions keep returning `ToastId`.
- [x] 30. `dialog` and `sheet` take many positional `&str`s and need `div()` for empty slots → a builder: `Dialog::new(open).title(..).footer(..)`. — done (api-1): `Dialog::new(open)` and kit `Sheet::new(open)` / `Sheet::drawer(open)` with `.title` (live-patchable), `.description`, `.child`/`.children`, `.footer` (right-aligned, repeatable), `.width` (and `.side`/`.height` on sheets); `Into<Element>`. `dialog`, `dialog_with_width`, `sheet`, `sheet_with_size`, `drawer` stay as `#[deprecated]` wrappers with unchanged output.
- [x] 31. `accordion` has no external open state → `accordion_with(open, ..)`. — done (api-1): `accordion_with(open: Signal<bool>, title, content)`; `accordion` calls it with `use_state`.
- [x] 32. `line_chart` contains dead code (`let _ = c;`) → clean up. — done (api-1): removed.
- [x] 33. `ImageFit` is exported but there is no `.fit()` builder, and the image module docs mention `.fit()` → add it. — already done (`5e3625b`): `image(..).fit(ImageFit::Cover)`.
- [x] 34. Scrolling is vertical only → add `scroll_x()`. — done (api-1): `scroll_x()` (children in a row, height from content), horizontal scrollbar, gesture latching, cross-axis gestures go to an outer scroller of the other axis, the plain wheel scrolls a strip when nothing outside scrolls vertically; `ScrollHandle` works on it.

**State, hooks and forms**
- [x] 35. `Signal::new` inside the view leaks silently → a debug warning when called during a build. **owner:** state agent — done (`dfc6179`): debug builds warn once per call site when the same `Signal::new` runs in a second build (a lazily created global is fine), pointing to `use_state`; hook initializers and code outside builds stay silent; no cost in release builds.
- [x] 36. Signals have no generation check, so after `dispose` a slot can be reused and an old handle (for example in a timer) changes the wrong signal → store a generation counter in the handle. **owner:** state agent — done (`dfc6179`): handles carry a generation (8 bytes, `Option<Signal>` too). Stale `set`/`update` are no-ops with a one-time debug note, stale `get`/`with` panic with cause and fix, new `try_get`/`try_with` return `None`.
- [x] 37. `Signal::live_count()` needs a type parameter → a free function. **owner:** state agent — done (`dfc6179`): `velt::core::signal_count()`; `Signal::live_count()` stays as a deprecated alias.
- [x] 38. `set_timeout` callbacks don't trigger a rebuild → document it, or rebuild after timers. **owner:** state agent — done (`4a631ca`, tests in `1e1aae0`): timers, `wake_ui()` and background results are processed outside rendering (`Ui::run_pending`) and rebuild on time, windowed and headless (scripts, devtools server); `wake_ui()` now also works headless.
- [x] 39. `Element::key` docs mention component state, but hooks only follow `with_key` → fix the docs, or make `.key` scope hooks. **owner:** state agent — done (`a10ac5f`): docs now say what follows `.key` (element identity) and that hook state needs `with_key`; guide table lists `use_memo`/`use_resource` too.
- [ ] 40. The form API makes you repeat the rules in `submit`, `Rule::Custom` only accepts fn pointers, and `form.field` returns a container, so `test_id`/`on_submit` don't reach the input → `form.field(..)` returns a handle; `Rule::custom(impl Fn)`.
- [ ] 41. `Cx` duplicates globals (`cx.theme()` vs `theme()`, `cx.window()` vs `window_metrics()`) → pick one.
- [ ] 42. The `t!` macro name clashes visually with the common `let t = theme();` → document it.

**Platform, i18n and runtime strings**
- [x] 43. `Date::month_name`/`weekday_short` are German only, alongside `*_label` → remove them or route through i18n. — done: both deprecated in favour of `month_label`/`weekday_label`.
- [ ] 44. The `os` module docs mention `dropped_files` (real name: `take_dropped_files`); file dialogs return `None` off macOS → fix the docs, use `rfd` on Windows/Linux. **owner:** desktop agent
- [x] 45. `prefs_path` uses the macOS path on every OS; `prefs_save` is documented as atomic but uses plain `fs::write` → per-OS directories, write to a temp file and rename. **owner:** platform agent — done in ab4e100: new `velt::paths` (config/data/state/cache per OS, `write_atomic` with temp file + `sync_all` + rename); `prefs_save` uses it, old macOS-style path is still read on Windows/Linux.
- [x] 46. `spawn_bg` lives in the `cloud` module although it needs no feature → re-export it at the root. **owner:** platform agent — done: `velt_shell::spawn_bg`, re-exported as `velt::spawn_bg` and in the prelude; `cloud::spawn_bg` stays as the same function.
- [x] 47. Panic texts, the headless summary and cloud errors are German, while the docs are English → English, or translated via i18n. — done: everything users read is English (CLI, runtime messages, test failures, devtools/MCP).

**Headless runner**
- [ ] 48. `find_by_text` uses the layout rectangle but `find_by_test_id` the painted one, so `assert-text` passes for text scrolled out of view → use painted rectangles for both.
- [ ] 49. Scripts accept only `cmd` as modifier → add a `primary` alias (⌘ on macOS, Ctrl elsewhere).

**CLI and updater**
- [ ] 50. `velt --help` omits `keygen --id` and `release --notes/--id` → add them.
- [x] 51. `velt add kit` exists although `kit` is a default feature. — done (api-2): `kit` is opt-in; `velt add kit` enables it and reports manifest errors.
- [x] 52. `velt bundle` never writes `VeltUpdateURL`/`VeltUpdatePublicKey`, though the velt-update docs say it does, and has no custom icon option → `--update-url`, `--update-key`, `--icon`. **owner:** packaging agent — done: `velt bundle` packages for the host OS (macOS `.app`/`.dmg`, Windows `.zip` + Inno Setup installer, Linux `.tar.gz`/`.deb`/AppImage) with `--icon`, `--update-url`/`--update-key` (Info.plist on macOS, built into the binary everywhere via `velt-update/build.rs` → `Config::embedded`) and `--url-scheme`; icon and version info in the Windows `.exe` through the new `velt-build` crate (`velt new` adds `build.rs`). Commits `42bcf76` (velt-build), `13d7ce2` (embedded config), `f7663d6` (bundle for Windows/Linux, flags), `d1c2a24` (docs), `6cf437a` (release smoke test).
- [x] 53. In-app update installs need a macOS `.app` bundle, but the README claims macOS/Windows/Linux → fix the README, or support plain binaries. **owner:** packaging agent — done (option b): README, guide ch. 12, velt-update docs and crate description say install/rollback is macOS-only in 0.2, Windows/Linux check only; `download` fails early with a message that says so, auto-download stays at `Available`. Design for plain binaries: `docs/research/updater-plain-binaries.md`. Commits `13d7ce2`, `d1c2a24`.
- [x] 54. Not in the prelude: `clipboard`, `raw_input`, `parse_number` → add them. **owner:** platform agent — done: all three in the prelude (`parse_number` also at `velt::ui` root); no name clashes with widgets or kit.
