# Text input and accessibility

> Text fields bound to signals, submit/change events, passwords and multi-line editing; keyboard focus, Tab order and global shortcuts; and the semantic tree that screen readers see.

## Text fields

```rust
use velt::prelude::*;

let draft = Signal::new(String::new());
let messages = Signal::new(Vec::<String>::new());
let composer = row()
    .gap(8.0)
    .child(
        input(draft, "Write a message …")
            .grow(1.0)
            .test_id("composer")
            .on_submit(move |text| {
                // Enter: `text` is the current value
                if !text.trim().is_empty() {
                    messages.update(|m| m.push(text.to_string()));
                    draft.set(String::new());
                }
            }),
    )
    .child(button_primary("Send").on_click(move |_| {
        let text = draft.get();
        if !text.trim().is_empty() {
            messages.update(|m| m.push(text));
            draft.set(String::new());
        }
    }));
# let _ = composer;
```

- The field shows and edits its `Signal<String>`; setting the signal from code updates the field.
- `.on_submit(|text: &str| ..)`: Enter in single-line fields, ⌘Enter / Ctrl+Enter in
  `textarea`.
- `.on_change(|text: &str| ..)`: after every edit (the signal is already updated).
- `.secure()`: password field — shows dots; `--dump-tree` never contains the value.
- `.multiline(rows)`: multi-line with at least `rows` lines, grows with its content
  (`textarea` does this for you).
- `.submit_on_enter()`: chat-style multi-line field — Enter submits, Shift+Enter inserts a
  line break (⌘Enter / Ctrl+Enter submits as well).
- `.on_paste(|| -> bool)`: runs on ⌘V / Ctrl+V before any text is inserted; return `true` when
  you handled it yourself (attach `clipboard::files()` or `clipboard::image()` instead of their
  names), `false` to paste the text as usual.
- These six work on the field (`input`, `text_input`, `textarea`, `raw_input`) and on
  elements that contain one (`search_input`, `form.field`, an `input_group`): there they go to
  the first text field inside. On an element without a text field they do nothing, and debug
  builds log a warning with the call site.

Editing follows the platform's conventions: selection with mouse and Shift+arrows, arrow keys and deletion respect extended grapheme clusters, double-click
selects a word (all in password fields), triple-click selects all, and IME composition (Japanese, Chinese, Korean) with the candidate window at the
cursor.

| Action | macOS | Windows / Linux |
|---|---|---|
| select all, copy, cut, paste | ⌘A, ⌘C, ⌘X, ⌘V | Ctrl+A, Ctrl+C, Ctrl+X (or Shift+Delete), Ctrl+V |
| undo, redo | ⌘Z, ⇧⌘Z or ⌘Y | Ctrl+Z, Ctrl+Y or Ctrl+Shift+Z |
| word left / right | ⌥← / ⌥→ | Ctrl+← / Ctrl+→ |
| delete word before / after | ⌥⌫ / ⌥⌦ | Ctrl+Backspace / Ctrl+Delete |
| line start / end | ⌘← / ⌘→, Home / End | Home / End |
| delete to line start | ⌘⌫ | — |
| start / end of the text | ⌘↑ / ⌘↓, ⌘Home / ⌘End | Ctrl+Home / Ctrl+End |

AltGr characters on Windows (`@`, `€`, `ł` … which Windows reports as Ctrl+Alt) are typed, not
treated as shortcuts. Alt+←/→ is left to the app on Windows/Linux (the router's back/forward).

Build your own input widgets on `raw_input(value, placeholder)`, an unstyled field
without border, height or focus ring:

```rust
use velt::prelude::*;

let query = Signal::new(String::new());
let filter = row()
    .gap(6.0)
    .items_center()
    .child(icon(Icon::Search))
    .child(raw_input(query, "Filter …".into()).grow(1.0));
# let _ = filter;
```

## Custom input widgets and IME

`raw_input` already speaks the full editing protocol, but you can build any other input widget
(hex fields, code editors, command palettes, search bars with custom drawing) by implementing
`InputHandler` and attaching it with `.input_handler(shared)` or `.on_input(handler)`. The
element becomes focusable and receives keys and IME composition through the same routing as
text fields; `Ui::has_focus()`, `Ui::ime_preedit(..)`, `Ui::ime_commit(..)` and
`Ui::ime_cursor_area()` (used by the shells and the headless `TestApp`) work for it as well.

```rust
use velt::prelude::*;

struct HexField {
    value: Signal<String>,
}

impl InputHandler for HexField {
    fn key(&mut self, ev: &KeyEvent) -> bool {
        match &ev.key {
            Key::Char(c) if c.chars().all(|ch| ch.is_ascii_hexdigit()) => {
                self.value.update(|v| v.push_str(c));
                true
            }
            Key::Backspace => {
                self.value.update(|v| {
                    v.pop();
                });
                true
            }
            _ => false,
        }
    }
    fn ime_preedit(&mut self, _text: &str) {}
    fn ime_commit(&mut self, text: &str) {
        self.value.update(|v| v.push_str(text));
    }
}

let field = shared_input(HexField { value: Signal::new(String::new()) });
let editor = canvas(|_| {})
    .size(220.0, 36.0)
    .cursor(Cursor::Text)
    .focused(|v| v.ring(2.5, theme().ring.fade(0.4)))
    .input_handler(field);
# let _ = editor;
```

Keep the handler in a `Signal`/`use_state` (via `shared_input(..)`) so its state survives
rebuilds; `.on_input(Handler { .. })` is convenient only for stateless handlers because it
creates a fresh handler on every build. Return `true` from `key` for consumed keys; unhandled
keys fall through to keymap actions and global shortcuts. Combine it with `.key_context("editor")`
and `.on_action(..)` to bind shortcuts.

## Keymaps and actions

Instead of checking shortcuts in one global `.on_key` handler, name them as **actions** and
bind them in a `Keymap`. A binding only fires in its `key_context` (or everywhere without a
context); the focused element and its ancestors receive the action, and the first matching
`.on_action(..)` consumes it. Text fields see typing keys first; shortcuts they do not use fall
through to the keymap.

```rust
use velt::prelude::*;

let saved = Signal::new(0_u32);
set_keymap(
    Keymap::new()
        .bind("mod-s", "file.save")                         // ⌘S on macOS, Ctrl+S elsewhere
        .bind_in("editor", "mod-shift-k", "editor.kill-line"),
);
let root = col()
    .full()
    .key_context("editor")
    .on_action("file.save", move |_| saved.update(|n| *n += 1))
    .on_action("editor.kill-line", |_| {})
    .child(raw_input(Signal::new(String::new()), "Text".into()));
# let _ = root;
```

`Keymap::new().bind("mod-s", "file.save").bind_in("editor", "mod-shift-k", "editor.kill-line")`
builds bindings; `set_keymap(map)`, `bind_action(chord, action)`,
`bind_action_in(context, chord, action)` and `clear_keymap()` change the thread-local map at
runtime (call them at startup, not on every build). Chords use `+`/`-` separators and the tokens
`mod`/`primary` (⌘ on macOS, Ctrl elsewhere), `cmd`, `ctrl`, `alt`/`opt`, `shift`, plus key names
like `enter`, `escape`, `tab`, `space`, `left`, `f1` or a single character; `Chord::parse`
accepts the same syntax. `.key_context("name")` applies to an element and its descendants while
focus is inside; `.on_action("name", |e: &ActionEvent| ..)` receives the matching `ActionEvent`
with the `KeyEvent`. A focused slider, text field or custom input keeps its own editing keys;
bindings such as `mod-s` or function keys work regardless. Global `.on_key(..)` handlers still
exist as a lower-level escape hatch.

## Focus and Tab order

- Every element with `on_click` and every text field is focusable. Tab / Shift+Tab move
  through them in paint order (top to bottom, left to right as laid out).
- Enter or Space on a focused clickable element triggers its `on_click`.
- Entering a text field with Tab selects its content.
- `.focusable()` adds an element without a click handler; `.no_focus()` removes one (e.g. a
  backdrop that only closes on click).
- Style focus with `.focused(|v| v.ring(2.5, theme().ring.fade(0.4)))`; the built-in widgets
  already have focus rings.
- Modal portals (dialogs, sheets, every `viewport_portal(..)` unless you add `.modal(false)`)
  trap focus: opening one focuses its first text field, Tab stays inside, screen readers see
  only the modal, and focus returns to the previous element when it closes.
- `.autofocus()` focuses an element when it appears: the element itself or the first
  focusable one inside it (the text field of `search_input(..)`). It fires once per appearance, then
  the user decides. Inside a dialog it picks that field instead of the first one.
- `focus("test_id")` moves focus from code, e.g. in a click handler: on the next frame the
  element with that `.test_id(..)` (or the first focusable element inside it) gets focus. An
  unknown or hidden id changes nothing and logs a warning.
- Escape in a text field gives up focus and passes the key on, so one Escape closes a dialog.

```rust
use velt::prelude::*;

let query = Signal::new(String::new());
let folder = Signal::new(String::from("Inbox"));
let renaming = Signal::new(false);
let toolbar = row()
    .gap(8.0)
    .child(input(query, "Search …").grow(1.0).test_id("search"))
    .child(button_ghost("Clear").on_click(move |_| {
        query.set(String::new());
        focus("search"); // back into the field
    }))
    // appears after the click and takes the focus right away
    .child_if(renaming.get(), || input(folder, "Folder name").autofocus())
    .child(button_outline("Rename").on_click(move |_| renaming.set(true)));
# let _ = toolbar;
```

## Keyboard shortcuts

`.on_key(|k: &KeyEvent| -> bool)` handlers are global: on every key press, all handlers of
the current frame are asked from topmost to bottom until one returns `true` (consumed). A
focused text field sees the key first, but it lets ⌘/Ctrl combinations it does not use pass
through (and ⌥⌘↑/↓, which is no text motion). Its *own* `.on_key(..)` runs even before its
built-in editing, like `keydown` before the default action in a browser: return `true` to take
↑/↓ for a result list or Enter/⇧Enter for next/previous, `false` to let the field edit as usual.

```rust
use velt::prelude::*;

let palette_open = Signal::new(false);
let saved = Signal::new(0_u32);
let root = col().full().on_key(move |k| {
    let m = k.modifiers;
    if m.primary() && k.is_char("k") {
        palette_open.toggle(); // ⌘K on macOS, Ctrl+K elsewhere
        return true;
    }
    if m.primary() && k.is_char("s") {
        saved.update(|n| *n += 1);
        return true;
    }
    if k.key == Key::Escape && palette_open.get() {
        palette_open.set(false);
        return true;
    }
    false
});
# let _ = root;
```

- `KeyEvent { key, text, modifiers, repeat }`; `key` is `Key::Char(String)`, `Enter`, `Escape`,
  `Backspace`, `Delete`, `Tab`, `Left`, `Right`, `Up`, `Down`, `Home`, `End`, `PageUp`,
  `PageDown`, `Space`, `F(n)` or `Other`.
- `k.is_char("k")` compares letters case-insensitively.
- `Modifiers { shift, ctrl, alt, cmd }`; `m.primary()` is ⌘ on macOS and Ctrl elsewhere (but not
  Ctrl+Alt, which is AltGr on Windows); `m.word()` is the word-jump key (⌥ on macOS, Ctrl
  elsewhere); `m.types_text()` tells whether the key press types text rather than a shortcut.
- `KeyScheme::current()` says which conventions apply; `shortcut_label(shift, "K")` gives `⌘K` /
  `⇧⌘K` on macOS and `Ctrl+K` / `Ctrl+Shift+K` elsewhere, for menu and button hints.
  `KeyScheme::set_for_thread(Some(KeyScheme::Pc))` lets a test check the other platform.
- Reserved by Velt: ⇧⌘I / Ctrl+Shift+I / F12 (inspector), ⇧⌘B / Ctrl+Shift+B (layout bounds),
  ⌃⌘F (macOS) or F11 (Windows/Linux, unless an `on_key` handler takes it) for fullscreen.

## Pointer events

| Method | Called with |
|---|---|
| `.on_click(\|e: &EventCx\| ..)` | press and release on the element (`e.click_count` for double clicks) |
| `.on_press(\|e\| ..)` | pointer down |
| `.on_drag(\|e\| ..)` | drag; `e.phase` is `DragPhase::Start/Move/End`, `e.delta`, `e.total`, `e.local` |
| `.on_hover(\|inside: bool\| ..)` | pointer enters / leaves |
| `.on_pointer_move(\|e\| ..)` | pointer moves inside (charts, scrubbing) |
| `.on_context_menu(\|e\| ..)` | right click; `e.pos` in window coordinates |

`EventCx` also has `pos` (window), `rect` (the element on screen) and `modifiers`. Handlers
may return a value, which is discarded, so `.on_click(|_| toast("Saved"))` works; a discarded
`Result` logs a warning in debug builds — handle the error instead.
`.opaque()` makes an element swallow pointer events so nothing below reacts;
`.drag_window()` lets the user move the window by dragging the element (custom title bars).

## Accessibility

With the default `a11y` feature Velt exposes a semantic tree to VoiceOver (macOS), Narrator
(Windows) and Orca (Linux) through AccessKit. It is built only while a screen reader is
active, so it costs nothing otherwise.

Roles are inferred: text is a label, text fields are inputs (password / multi-line
variants), images are images, scroll areas are scroll views, and clickable elements are
buttons named after the text inside them. The built-in widgets set the right roles and states
(checkbox, switch, slider, tabs, dialog, menu …). For your own components:

```rust
use velt::prelude::*;

let starred = Signal::new(false);
let star_button = icon_button_vec(Icon::Sparkles)
    .aria_label("Star this project")          // name for icon-only controls
    .aria_checked(starred.get())               // toggle state
    .role(Role::Switch)                        // override the inferred role
    .on_click(move |_| starred.toggle());
let level = div().role(Role::ProgressBar).aria_range(0.4, 0.0, 1.0).aria_value("40 %");
let decoration = icon(Icon::Sparkles).aria_hidden();
let help = input(Signal::new(String::new()), "Email").aria_description("We never share your address.");
# let _ = (star_button, level, decoration, help);
```

| Method | Meaning |
|---|---|
| `.role(Role::..)` | semantic role (`Button`, `Link`, `CheckBox`, `Switch`, `RadioButton`, `Slider`, `ProgressBar`, `TextInput`, `ComboBox`, `Heading`, `Image`, `Tab`, `TabList`, `TabPanel`, `List`, `ListItem`, `Menu`, `MenuItem`, `Dialog`, `Alert`, `Tooltip`, `Tree`, `TreeItem`, `Grid`, `Cell`, `Group` …) |
| `.aria_label(s)` | accessible name (required for icon-only buttons) |
| `.aria_description(s)` | extra description, read after the name |
| `.aria_value(s)` | displayed value ("3 of 10") |
| `.aria_checked(bool)` / `.aria_selected(bool)` / `.aria_expanded(bool)` | states |
| `.aria_range(value, min, max)` | numeric range (sliders, progress) |
| `.aria_hidden()` | decorative, hidden from assistive technology |
| `.tooltip(s)` | hover tooltip |

Checklist: every icon-only control has an `aria_label`; custom toggles set `aria_checked`;
dialogs use `Dialog` or a modal portal; nothing important is conveyed by color alone;
everything clickable is reachable with Tab. Roles, labels and checked/selected states also
appear in `--dump-tree`, so agents can verify them headless.
