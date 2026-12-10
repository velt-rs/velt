# Routing, forms and i18n

> Type-safe page navigation with back/forward history, validated forms with inline errors, and translations with placeholders, plurals and locale-aware number formats.

Source: https://velt.edgarkessler.de/docs/guide/routing-forms-i18n/

## Routing

A `Router<R>` is a `Copy` handle on a signal holding the current page and its history. The
page type is your own enum:

```rust
use velt::prelude::*;

#[derive(Clone, PartialEq)]
enum Page {
    Home,
    Project(u32),
    Settings,
}

fn main() {
    let router = Router::new(Page::Home); // once, in main — not in the view
    App::new(move |_cx| {
        col()
            .full()
            .on_key(move |k| router.handle_key(k)) // ⌘[ / ⌘] on macOS, Alt+←/→ elsewhere
            .child(
                row()
                    .gap(4.0)
                    .p(8.0)
                    .child(button_ghost("Back").disabled(!router.can_back()).on_click(move |_| {
                        router.back();
                    }))
                    .child(button_ghost("Home").on_click(router.go(Page::Home)))
                    .child(button_ghost("Settings").on_click(router.go(Page::Settings))),
            )
            .child(match router.current() {
                Page::Home => home(router),
                Page::Project(id) => title(format!("Project {id}")),
                Page::Settings => title("Settings"),
            })
    })
    .run();
}

fn home(router: Router<Page>) -> Element {
    col().p(16.0).gap(8.0).child(title("Home")).child(button("Open project 7").on_click(router.go(Page::Project(7))))
}
```

| Method | Does |
|---|---|
| `Router::new(start)` | create (once per app) |
| `router.current()` / `router.is(&page)` | read the page (the view depends on it) |
| `router.push(page)` | navigate; drops the forward history; same page = no-op |
| `router.replace(page)` | navigate without a history entry (e.g. after login) |
| `router.back()` / `router.forward()` | move in history; return `false` at the end |
| `router.can_back()` / `router.can_forward()` | for enabling buttons |
| `router.go(page)` | ready-made click handler: `.on_click(router.go(Page::Settings))` |
| `router.history()` | `(Vec<R>, index)` for breadcrumbs |
| `router.handle_key(&KeyEvent)` | standard back/forward shortcuts; use in `.on_key(..)` |

The history keeps the last 100 entries. Page state that must survive navigation belongs in
signals outside the page function (hooks inside a page are dropped when it is not shown).

## Forms

`use_form()` returns a `Form` that knows whether the user already tried to submit. Each
`form.field(..)` renders a label, an input and its error message:

```rust
use velt::prelude::*;

let name = Signal::new(String::new());
let email = Signal::new(String::new());

// Inside the view function:
let form = use_form();
let name_rules = [Rule::Required, Rule::MinLen(2)];
let email_rules = [Rule::Required, Rule::Email];
let ui = col()
    .gap(12.0)
    .w(360.0)
    .child(form.field("Name", name, "Ada Lovelace", &name_rules))
    .child(form.field("Email", email, "ada@example.com", &email_rules))
    .child(
        button_primary("Create account")
            .disabled(!form_valid(&[(name, &name_rules[..]), (email, &email_rules[..])]))
            .on_click(move |_| {
                if form.submit(&[(name, &name_rules[..]), (email, &email_rules[..])]) {
                    println!("save {} <{}>", name.get(), email.get());
                    form.reset();
                }
            }),
    );
```

- Errors appear once a field was edited, or for all fields after `form.submit(..)`.
- `form.submit(fields)` shows all errors and returns `true` if everything is valid;
  `form.reset()` hides the errors again (after saving); `form.was_submitted()`.
- `form_valid(fields)` checks without showing anything (e.g. to disable the button).
- Required fields get a `*` after the label.

Rules (`Rule`): `Required`, `MinLen(n)`, `MaxLen(n)`, `Email`, `Number` (accepts `1.234,5`,
`1,234.5`, `1 234,5`), `Range(min, max)`, `Custom(fn(&str) -> Result<(), String>)`. Empty
fields pass every rule except `Required`, so optional fields just omit it.

```rust
use velt::prelude::*;

let no_spaces = Rule::Custom(|s| if s.contains(' ') { Err("No spaces, please.".into()) } else { Ok(()) });
assert!(validate("velt-app", &[Rule::Required, no_spaces.clone()]).is_ok());
assert!(validate("velt app", &[no_spaces]).is_err());
assert!(validate("", &[Rule::Email]).is_ok()); // optional
```

For controls other than text fields (checkboxes, selects, dates) validate their signals
yourself and show messages with `text(..).color(theme().destructive)`.

## Translations

Texts live in catalogs, one per language, in a simple `key = text` format:

```text
# locales/de.txt
save = Speichern
welcome = Willkommen, {name}!
files.one = {n} Datei
files.other = {n} Dateien
```

```rust
use velt::prelude::*;

// Usually: i18n::load_translations("de", include_str!("../locales/de.txt"))
i18n::load_translations("en", "save = Save\nwelcome = Welcome, {name}!\nfiles.one = {n} file\nfiles.other = {n} files")
    .expect("valid catalog");
i18n::load_translations("de", "save = Speichern\nwelcome = Willkommen, {name}!\nfiles.one = {n} Datei\nfiles.other = {n} Dateien")
    .expect("valid catalog");

set_locale("de");
assert_eq!(tr("save"), "Speichern");
assert_eq!(t!("welcome", name = "Ada"), "Willkommen, Ada!");
assert_eq!(tr_n("files", 1), "1 Datei");
assert_eq!(tr_n("files", 1200), "1.200 Dateien");
assert_eq!(format_number(1234.5, 2), "1.234,50");

set_locale("en-US");
assert_eq!(tr("save"), "Save"); // en-US → en
assert_eq!(format_number(1234.5, 2), "1,234.50");
assert_eq!(tr("missing.key"), "missing.key"); // missing texts show their key
assert_eq!(parse_number("1.234,5"), Some(1234.5)); // user input, either separator style
```

- Lookup order: exact locale (`de-AT`) → language (`de`) → fallback (`en`,
  `i18n::set_fallback_locale(..)`) → the key itself.
- `t!("key")` = `tr("key")`; `t!("key", name = value, ..)` replaces `{name}` placeholders.
- `tr_n(key, n)` picks `key.zero` (0), `key.one` (1) or `key.other` and replaces `{n}`
  formatted for the locale.
- `format_number(value, decimals)` uses the locale's separators (`de` 1.234,50, `en`
  1,234.50, `fr` 1 234,50, `de-CH` 1’234.50); negative numbers use the typographic minus `−`.
- `parse_number(text)` reads numbers typed by the user in any of these styles (`1.234,5`,
  `1,234.5`, `1 234,5`, `−3`); with both `.` and `,` the last one is the decimal separator, a
  lone one is always read as decimal (`1.234` → 1.234). `Rule::Number` and `Rule::Range` use it.
- The start locale is the system language. Fix it with `App::new(..).locale("en")`, for
  headless runs with `--locale de-DE`; switch at runtime with `set_locale(..)` (rebuilds the
  view); `locale()` returns the active tag, `i18n::language()` just the language.
- `memo` subtrees that contain translated text should include `i18n::locale_rev()` in their key.

Built-in widgets and the kit ship English and German texts (`validate.required`,
`widget.close`, `kit.*`, `date.*` …). Override any of them by putting the same key into your own
catalog.
