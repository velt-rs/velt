# Theming and motion

> Themes are sets of shadcn design tokens in OKLCH; light/dark mode follows the OS and cross-fades smoothly. Every visual property can animate with springs: transitions, enter animations and layout (FLIP) animations.

## The default theme

Out of the box Velt uses the shadcn **zinc** theme and follows the operating system's
appearance (`ThemeMode::System`). Read the current theme anywhere on the UI thread:

```rust
use velt::prelude::*;

let t = theme(); // Theme is Copy; read it at the start of a view/component
let panel = col().bg(t.card).color(t.card_foreground).hairline(t.border).squircle(t.radius_lg());
# let _ = panel;
```

`theme()` is the *current* theme, which is in-between values while a theme change fades;
`target_theme()` is where it is going; `is_dark()` tells the target mode. Widgets read
`theme()` when they are built, and a theme change rebuilds the view every frame of the fade,
so everything follows automatically.

## Light, dark, system

```rust
use velt::prelude::*;

set_theme_mode(ThemeMode::Dark);   // fixed dark (animated)
set_theme_mode(ThemeMode::Light);  // fixed light
set_theme_mode(ThemeMode::System); // follow the OS (default)
set_dark(true);                    // shorthand for Dark / Light
assert_eq!(theme_mode(), ThemeMode::Dark);

let controls = row().gap(8.0).child(theme_switcher()).child(theme_toggle());
# let _ = controls;
```

`theme_switcher()` is a three-way System/Light/Dark control, `theme_toggle()` a compact
light/dark button. Headless scripts switch with `theme light|dark|system`.

## Your own theme

Describe the theme for both modes with a **recipe**; mode switches and OS appearance changes
rebuild it from the recipe. Hand it to the app, so the first frame already uses it:

```rust,no_run
use velt::prelude::*;

App::new(|_cx| text("Hello"))
    .theme_recipe(|dark| Theme::zinc(dark).with_primary("blue").with_radius(8.0))
    .run();
```

`set_theme_recipe(f)` does the same at runtime (animated). `App::new(..).theme(t)` starts with
exactly one `Theme` and pins its mode (`t.dark`), so the OS appearance no longer switches it;
if the app switches itself (`set_dark`), the other mode uses the default theme.

| Constructor / modifier | Result |
|---|---|
| `Theme::neutral(dark)`, `zinc`, `slate`, `stone`, `gray` | shadcn base schemes |
| `Theme::shadcn(BaseColor::Slate, dark)` | same, with the base color as a value |
| `Theme::velt(dark, hue)`, `Theme::dark(hue)`, `Theme::light(hue)` | Velt look: tinted surfaces, strong brand color |
| `.with_primary("violet")` | brand color from the Tailwind palette (600 light / 500 dark) |
| `.with_hue(250.0)` | brand color from an OKLCH hue |
| `.with_radius(8.0)` | base radius (`radius_sm/md/lg/xl` derive from it; default 10) |

`set_base_color(BaseColor::Stone)` switches between the shadcn base schemes (and clears a
recipe); `BaseColor::ALL` lists them. `set_theme(t)` (animated) and `set_theme_instant(t)`
apply one fixed `Theme` — the next mode switch replaces it, so prefer a recipe.

### From shadcn CSS

Themes from ui.shadcn.com/themes, tweakcn and similar tools can be used directly:

```rust
use velt::prelude::*;

let css = r#"
:root { --primary: oklch(0.55 0.2 262); --radius: 0.5rem; }
.dark { --primary: oklch(0.7 0.16 262); }
"#;
let light = Theme::from_css(css, false).expect("valid theme CSS");
let dark = Theme::from_css(css, true).expect("valid theme CSS");
set_theme_recipe(move |is_dark| if is_dark { dark } else { light });
```

`from_css` understands `oklch()`, `hsl()`, bare HSL triples, `#hex`, `rgb()` and `--radius`
in rem/px; missing variables come from the neutral scheme. During development,
`watch_theme_file("theme.css")` (or the environment variable `VELT_THEME_FILE=theme.css`)
reloads the theme whenever the file changes.

## Tokens and helpers

`Theme` fields are the shadcn variables in snake_case (`muted_foreground`, `chart[0..5]`, …;
full list in [Layout and styling](crate::guide::layout_and_styling)). Helpers:

| Method | Returns |
|---|---|
| `radius_sm()`, `radius_md()`, `radius_lg()`, `radius_xl()` | radii derived from `radius` |
| `shadow_2xs()`, `shadow_xs()`, `shadow_sm()`, `shadow_md()`, `shadow_lg()`, `shadow_xl()`, `shadow_2xl()` | `[Shadow; 2]` for `.shadows(..)` |
| `focus_ring()` | the shadcn focus ring as a `Shadow` |
| `surface_control()`, `surface_input()`, `surface_pill()`, `switch_track()` | surfaces used by the widgets |
| `elevated_border()` | border for floating surfaces (dialogs, popovers) |
| `secondary_hover()`, `input_hover()` | hover colors |
| `token("muted-foreground")` | a token by its shadcn name (`Option<Color>`) |
| `lerp(&other, t)` | mix two themes in OKLab |

```rust
use velt::prelude::*;

let t = theme();
assert_eq!(t.token("muted-foreground"), Some(t.muted_foreground));
let floating = col().bg(t.popover).hairline(t.elevated_border()).shadows(t.shadow_lg()).squircle(t.radius_lg());
# let _ = floating;
```

## Springs

All motion in Velt is spring-based. A `Spring` has a `response` (period in seconds) and a
`damping` ratio (1.0 = no overshoot):

| Preset | response, damping | Use for |
|---|---|---|
| `Spring::SNAPPY` | 0.26, 0.86 | hover, press, toggles (the default for `.animate()`) |
| `Spring::SMOOTH` | 0.42, 1.0 | layout changes, fades (the default for `.enter(..)`) |
| `Spring::BOUNCY` | 0.5, 0.6 | playful accents |
| `Spring::GENTLE` | 0.7, 0.92 | slow, calm movement |
| `Spring::INTERACTIVE` | 0.14, 0.92 | following the pointer |
| `Spring::new(r, d)` | custom | |

Springs keep their velocity when the target changes mid-flight, so interrupted animations
never jump.

## Transitions

`.transition(spring)` (or `.animate()` = `SNAPPY`) animates every visual change of the element:
background, border color, text color, opacity, scale and offset — whether the change comes from
a rebuild with new values or from `.hover/.active/.focused` variants.

```rust
use velt::prelude::*;

let t = theme();
let selected = Signal::new(false);
let chip_el = row()
    .px(12.0)
    .py(6.0)
    .rounded_full()
    .bg(if selected.get() { t.primary } else { t.secondary })
    .color(if selected.get() { t.primary_foreground } else { t.secondary_foreground })
    .scale(if selected.get() { 1.05 } else { 1.0 })
    .transition(Spring::SNAPPY)
    .on_click(move |_| selected.toggle())
    .child(text("Selectable"));
# let _ = chip_el;
```

## Layout animations

`.animate_layout(spring)` animates position and size changes caused by layout (FLIP): items
moving when a list is reordered, a panel growing, a sidebar collapsing.

```rust
use velt::prelude::*;

let collapsed = Signal::new(false);
let sidebar = col()
    .w(if collapsed.get() { 64.0 } else { 240.0 })
    .h_full()
    .clip()
    .animate_layout(Spring::SMOOTH)
    .child(button_ghost("☰").on_click(move |_| collapsed.toggle()));
# let _ = sidebar;
```

Give list items a `.key(id)` so the animation follows the item, not the position.

## Enter animations

`.enter(Enter)` animates an element the first time it appears:

```rust
use velt::prelude::*;

let fresh = col()
    .gap(6.0)
    .child(card().enter(Enter::FADE).child(text("fades in")))
    .child(card().enter(Enter::POP).child(text("fades in and grows")))
    .child(card().enter(Enter::slide(0.0, 12.0)).child(text("slides up")))
    .child(card().enter(Enter { opacity: 0.0, scale: 0.9, offset: Point::new(-20.0, 0.0) }).child(text("custom")))
    .child(card().appear().child(text("default: fade, scale 0.96, 6 pt up")));
# let _ = fresh;
```

## Exit animations

Give an element `.exit(spring)` (or `.exit_to(spring, Enter { .. })` for custom target values)
and it no longer disappears abruptly when it leaves the tree: Velt keeps it as a short-lived
ghost that fades (or shrinks/slides to `Enter`) with that spring, drawn above the tree and below
portals/dialogs. It works for removed children, list items and elements replaced by another
kind.

```rust
use velt::prelude::*;

let visible = Signal::new(true);
let actions = col().gap(8.0).child_if(visible.get(), || {
    row()
        .gap(8.0)
        .px(12.0)
        .py(8.0)
        .bg(theme().card)
        .squircle(theme().radius_md())
        .exit(Spring::SMOOTH)
        .child(text("Saved"))
});
# let _ = actions;
```

`Enter::FADE` is the default target (opacity 0); a custom target such as
`Enter { opacity: 0.0, scale: 0.92, offset: Point::new(0.0, -6.0) }` lets items shrink and slide
away. Ghosts are visual only (no clicks, focus or screen-reader entries) and are skipped when
"reduce motion" is on. Kit overlays (sheet, drawer, toasts, hover card) already animate their
own exit.

## Effects without rebuilds

- `spinner(size)`, `.spin()` (icons, canvas) and `.pulse()` (skeletons) run on the GPU clock
  without rebuilding.
- In a `canvas`, use `c.time` (seconds) and call `c.request_frame()` to keep animating.
- In the view, `cx.time()` gives seconds since start; combined with `request_rebuild()` it
  animates via rebuilds — use this only for small subtrees.

## Automatic paint replay

Unchanged subtrees that only draw (containers, backgrounds, shadows and text — no handlers,
hover/focus/active variants, animations, inputs, scroll areas, images, canvases or portals) are
cached automatically in a frame: after the first paint Velt copies their GPU instances from the
previous frame instead of walking the tree and resolving glyphs again. Any change to geometry,
text, colors, font set or atlas generation invalidates the cache entry; layout-animated or
stateful elements are never cached. `FrameStats::paint_replays` reports how many subtrees were
replayed in the last frame. No API is required; keeping purely visual parts free of hover
handlers is all it takes to benefit.

## Reduced motion

When the OS setting "reduce motion" is on, theme changes switch instantly. Check
`window_metrics().reduce_motion` to tone down your own animations. On macOS and Windows this
follows the system setting (Windows: "Animation effects"); `window_metrics().system_accent` holds
the user's accent colour there too.
