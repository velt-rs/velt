# Layout and styling

> Rows, columns, stacks and grids; sizing, spacing and alignment; colors, borders, shadows and typography — with builder methods or Tailwind classes via `.tw()`, including the complete class table.

All sizes are in points (pt). Every method below exists on every `Element`, so containers,
text and widgets are styled the same way.

## Containers

| Function | Lays out children | Notes |
|---|---|---|
| `col()` | top to bottom | default cross alignment: stretch |
| `row()` | left to right | default cross alignment: center |
| `stack()` | on top of each other (z-stack) | later children are drawn on top |
| `grid(n)` | `n` equal columns, then wraps | `.col_span(k)` on a child spans `k` columns |
| `scroll()` | top to bottom, scrolls vertically | needs a bounded height (`.grow(1.0)`, `.h(..)`) |
| `scroll_x()` | left to right, scrolls horizontally | needs a bounded width (`.w_full()`, `.w(..)`); height comes from the content |
| `virtual_list(count, row_h, \|i\| ..)` | only the visible rows | fixed row height, millions of rows |
| `virtual_list_measured(count, estimate, \|i\| ..)` | only the visible rows | variable row heights (measured, scroll anchor kept), needs a bounded height |
| `div()` | same as `col()` | |
| `spacer()` | — | takes all free space along the parent's main axis |

```rust
use velt::prelude::*;

let page = col()
    .full()                       // fill the window
    .child(row().h(48.0).px(16.0).child(heading("Inbox")).child(spacer()).child(button("New")))
    .child(divider())
    .child(
        scroll().grow(1.0).w_full().child(
            col().p(16.0).gap(8.0).children((1..=50).map(|i| text(format!("Message {i}")))),
        ),
    );
# let _ = page;
```

Every scroll area brings an overlay scroll bar: it appears while scrolling (on Windows and Linux
also when the pointer moves over the area), widens under the pointer, its thumb can be dragged and a
click beside the thumb pages by 90 % of the area. The bar sits on top of the content along the
trailing 14 pt, so keep a little right padding in scroll areas with controls at the edge.

`scroll_x()` is the horizontal counterpart — a strip of cards or a wide table. Inside a vertical
`scroll()` a horizontal swipe scrolls the strip and a vertical one the page; the plain mouse
wheel scrolls the strip only when nothing around it scrolls vertically (Shift+wheel always does):

```rust
use velt::prelude::*;

let strip = scroll_x()
    .w_full()
    .gap(12.0)
    .children((1..=20).map(|i| card().w(160.0).child(text(format!("Card {i}")))));
# let _ = strip;
```

For rows of **varying height** (wrapped text, cards, expandable items), use
`virtual_list_measured(count, estimate, |i| ..)`: each built row is measured at the list's
width, its height is remembered, and rows not seen yet use `estimate` until measured. When
heights above the viewport change, the top visible row stays anchored at its screen position;
scrolling to the end keeps the last row visible. It needs a bounded height like `scroll()`
and costs O(log n) per row; keep `virtual_list` for large fixed-height lists.

```rust
use velt::prelude::*;

let messages = Signal::new((0..500).map(|i| format!("Message {i} with some wrapping text that may span two lines.")).collect::<Vec<_>>());
let list = virtual_list_measured(500, 48.0, move |i| {
    card().w_full().child(body(messages.with(|m| m.get(i).cloned().unwrap_or_default())))
})
.grow(1.0)
.w_full();
# let _ = list;
```

The macros `vstack![a, b, c]`, `hstack![..]`, `zstack![..]` and `card_box![..]` are shorthands
for `col()`, `row()`, `stack()` and `card()` with those children:

```rust
use velt::prelude::*;

let el = vstack![heading("Title"), muted("Subtitle"), hstack![button("Cancel"), button_primary("OK")].gap(8.0)].gap(4.0);
# let _ = el;
```

Children: `.child(el)` (also accepts `&str`, `String` and `Signal<T>` as text),
`.children(iter)` (alias `.kids(iter)`), `.child_if(cond, || el)`, `.child_opt(Option<el>)`.
Conditional building: `.when(cond, |e| e.bg(..))` and `.map(|e| ..)`.

## Sizing

| Method | Meaning |
|---|---|
| `.w(v)` / `.h(v)` / `.size(w, h)` / `.square(v)` | fixed size in pt |
| `.w_full()` / `.h_full()` / `.full()` | fill the available space (along the parent's main axis it acts like `grow(1.0)`) |
| `.w_pct(f)` / `.h_pct(f)` | fraction of the parent's content box — `0.5` is half (not `50`) |
| `.width(Length)` / `.height(Length)` | `Length::Auto`, `Px(v)`, `Fill`, `Percent(f)` |
| `.min_w(v)` `.max_w(v)` `.min_h(v)` `.max_h(v)` | clamp |
| `.aspect(r)` | width / height ratio (`1.0` square, `16.0 / 9.0` video) |
| `.grow(g)` / `.flex_1()` | share of free space along the parent's main axis |
| `.hidden(true)` | not laid out, not drawn, keeps its slot (stable positions for siblings) |

Without a size, an element is as big as its content. Text wraps at the available width.

```rust
use velt::prelude::*;

let layout = row()
    .full()
    .child(col().w(240.0).h_full().bg(theme().sidebar))   // fixed sidebar
    .child(col().grow(1.0).h_full().p(24.0).child(        // the rest
        col().w_full().max_w(720.0).mx_auto().child(title("Centered column, max 720 pt")),
    ));
# let _ = layout;
```

## Spacing

| Method | Meaning |
|---|---|
| `.p(v)` `.px(v)` `.py(v)` `.pt(v)` `.pr(v)` `.pb(v)` `.pl(v)` | padding (inside) |
| `.padding(Edges::new(top, right, bottom, left))` | padding per side (`Edges::all`, `Edges::xy(x, y)`) |
| `.m(v)` `.mx(v)` `.my(v)` `.mt(v)` `.mr(v)` `.mb(v)` `.ml(v)` | margin (outside) |
| `.ml_auto()` `.mr_auto()` `.mt_auto()` `.mb_auto()` `.mx_auto()` | auto margins: push to the end / center |
| `.gap(v)` | space between children (both axes in grids and wrapped rows) |
| `.row_gap(v)` | space between wrapped lines / grid rows only |
| `.safe_area()` / `.safe_area_top()` | add the OS safe area (title bar, notch) to the padding |

## Alignment

| Method | Meaning |
|---|---|
| `.items_start()` `.items_center()` `.items_end()` `.items_stretch()` | children on the cross axis (`.align(Align::..)`) |
| `.justify_center()` `.justify_end()` `.justify_between()` `.justify_around()` `.justify_evenly()` | children on the main axis (`.justify(Justify::..)`, default `Start`) |
| `.center()` | both axes centered |
| `.self_align(Align::..)` | override for one child |

`Align::Auto` (the default) means stretch in a column and center in a row.

## Grid and wrapping

```rust
use velt::prelude::*;

let gallery = grid(3).gap(12.0).children((0..9).map(|i| {
    card().h(80.0).center().child(text(format!("Tile {i}"))).when(i == 0, |c| c.col_span(2))
}));
let tags = row().wrap().gap(6.0).row_gap(6.0).children(["rust", "gpu", "ui", "desktop"].map(badge_secondary));
# let _ = (gallery, tags);
```

## Overlap and absolute positioning

`stack()` puts children on top of each other. `.absolute()` takes a child out of the flow and
positions it relative to its parent with `.top(v)`, `.right(v)`, `.bottom(v)`, `.left(v)`;
`.inset(v)` sets all four.

```rust
use velt::prelude::*;

let avatar_with_dot = stack()
    .square(40.0)
    .child(avatar("AL", 250.0, 40.0))
    .child(div().absolute().right(0.0).bottom(0.0).square(10.0).rounded_full().bg(theme().success));
# let _ = avatar_with_dot;
```

Menus, popovers and dialogs are not positioned with `absolute()` but with portals, which draw
above everything: `portal(el)`, `anchored_portal(Placement::BottomStart, 6.0, el)`,
`point_portal(Point::new(x, y), el)` and `viewport_portal(el)` (full window, modal).

## Visual properties

| Method | Meaning |
|---|---|
| `.bg(color)` | background (`Color` or `Background`) |
| `.gradient(angle, from, to)` | linear gradient in OKLab (CSS angles: 90 = to the right, 180 = down) |
| `.radius(r)` / `.radii(Corners::new(tl, tr, br, bl))` | circular corners |
| `.squircle(r)` | continuous (Apple-style) corners — what the widgets use |
| `.rounded_full()` | pill / circle |
| `.border(w, color)` / `.border_t/_r/_b/_l(w, color)` / `.border_sides(w, color, sides::TOP \| sides::BOTTOM)` | borders (partial borders are drawn square) |
| `.hairline(color)` | exactly one physical pixel, also on Retina (`HAIRLINE` as width does the same) |
| `.ring(w, color)` | ring outside the border (focus, selection) |
| `.shadow(Shadow::new(color, x, y, blur, spread))` / `.shadows(theme().shadow_md())` | up to two shadows |
| `.opacity(o)` / `.scale(s)` / `.offset(x, y)` | transform-like, animatable |
| `.glass(tint)` | frosted glass: blurs what is behind the element |
| `.clip()` | clip children to the rounded bounds |
| `.color(c)` | text color, inherited by all text inside |
| `.cursor(Cursor::Pointer)` | mouse cursor over the element |

## Typography

Text properties are **inherited** like in CSS: set them on a container and every text inside
uses them. Defaults: 14 pt, weight 400, system sans-serif, color inherited (root:
`theme().foreground`).

| Method | Meaning |
|---|---|
| `.font_size(pt)` | size |
| `.text_xs()` `.text_sm()` `.text_base()` `.text_lg()` `.text_xl()` `.text_2xl()` `.text_3xl()` `.text_4xl()` | Tailwind sizes with matching line heights (12/16 … 36/40) |
| `.light()` `.normal()` `.medium()` `.semibold()` `.bold()` `.heavy()` / `.weight(n)` | weight 300 … 800 |
| `.mono()` `.serif()` `.rounded()` / `.family(FontFamily::..)` | font family (`.rounded()` is the rounded system font, **not** corner radius) |
| `.tabular()` | equal-width digits for counters and tables |
| `.italic()` `.uppercase()` | style |
| `.line_height(m)` | multiple of the font size |
| `.tracking(em)` | letter spacing, e.g. `-0.02` for big headlines |
| `.text_center()` `.text_right()` / `.text_align(TextAlign::..)` | alignment inside the text box |
| `.nowrap()` / `.truncate()` | no wrapping / single line ending in "…" |

Ready-made text styles: `display`, `title`, `heading`, `subheading`, `body`, `muted`,
`caption`, `label`, `field_label`, `code_inline` (see the
[Widgets catalog](crate::guide::widgets_catalog)).

### Fonts per platform

Velt draws with the fonts installed on the system. Each family picks the first one it finds:

| Family | macOS | Windows | Linux |
|---|---|---|---|
| sans (default) | SF Pro | Segoe UI | Inter, Noto Sans, DejaVu Sans, Liberation Sans … |
| `.rounded()` | SF Pro Rounded | like sans | Nunito, else like sans |
| `.serif()` | New York | Georgia | Noto Serif, DejaVu Serif, Liberation Serif … |
| `.mono()` | SF Mono | Cascadia Mono, Consolas | DejaVu Sans Mono, Noto Sans Mono, Liberation Mono … |
| emoji | Apple Color Emoji | Segoe UI Emoji | Noto Color Emoji |

Text widths differ slightly between platforms, so leave some room in fixed-width layouts.
Characters that Unicode shows as emoji by default (🚀, ⚡, ✅ …) always come from the colour emoji
font; symbols such as ☺ or © stay plain text unless followed by U+FE0F (`"☺\u{FE0F}"`). If a system
has no usable font at all, for example a bare Linux container, Velt uses a built-in copy of Inter
(Latin, Greek, Cyrillic) instead of drawing nothing; the default feature `fallback-font` adds it
(about 300 KB).

## Colors

Use the theme's semantic tokens so light/dark mode and custom themes work automatically:

```rust
use velt::prelude::*;

let t = theme();
let el = col()
    .bg(t.card)
    .color(t.card_foreground)
    .hairline(t.border)
    .child(text("Danger zone").color(t.destructive))
    .child(text("Hint").color(t.muted_foreground));
# let _ = el;
```

Tokens (fields of `Theme`, shadcn names in snake_case): `background`, `foreground`, `card`,
`card_foreground`, `popover`, `popover_foreground`, `primary`, `primary_foreground`,
`secondary`, `secondary_foreground`, `muted`, `muted_foreground`, `accent`,
`accent_foreground`, `destructive`, `destructive_foreground`, `border`, `input`, `ring`,
`chart[0..5]`, `sidebar`, `sidebar_foreground`, `sidebar_primary`,
`sidebar_primary_foreground`, `sidebar_accent`, `sidebar_accent_foreground`,
`sidebar_border`, `sidebar_ring`, `success`, `success_foreground`, `warning`,
`warning_foreground`, `info`, `info_foreground`, `shadow`, `overlay`, `glass`.

Fixed colors: `Color::hex(0x7C5CFF)`, `Color::hexa(0x7C5CFF80)`, `Color::rgb(r, g, b)` and
`Color::rgba(r, g, b, a)` (0.0–1.0), `Color::oklch(l, c, h)`, `Color::WHITE`/`BLACK`/
`TRANSPARENT`, the Tailwind palette `palette("blue", 500)` (returns `Option<Color>`).
Adjust with `.fade(f)` (multiply alpha), `.with_alpha(a)`, `.mix(other, t)`,
`.lighten(x)`, `.darken(x)`.

## Interaction styles

| Method | Applies while |
|---|---|
| `.hover(\|v\| v.bg(..))` | the pointer is over the element |
| `.active(\|v\| v.scale(0.97))` | the element is pressed |
| `.focused(\|v\| v.ring(2.0, ..))` | it has keyboard focus |
| `.group()` + `.group_hover(\|v\| ..)` on a descendant | the pointer is over the group |
| `.disabled(true)` (+ `.disabled_style(\|v\| ..)`) | no clicks, no hover, half opacity by default |

The closures map a `Visual` (background, border color, opacity, scale, offset, text color,
shadows, ring) to the variant's look. Add `.transition(Spring::SNAPPY)` to animate between
states; without it the change is instant.

Small scales (a press at 0.97, a pop-in at 0.95, a hover at 1.04) shrink the box but keep text
and icons at full size on whole pixels: only their center follows, so labels stay sharp at 100 %
display scaling and don't jitter while the spring runs. From about ±12 % on, the content scales
along smoothly (a checkmark growing from 0.45 to 1 scales as a whole).

```rust
use velt::prelude::*;

let t = theme();
let tile = col()
    .p(12.0)
    .squircle(10.0)
    .bg(t.card)
    .cursor(Cursor::Pointer)
    .hover(move |v| v.bg(t.accent))
    .active(|v| v.scale(0.98))
    .transition(Spring::SNAPPY)
    .on_click(|_| {})
    .child(text("Hover me"));
# let _ = tile;
```

## Tailwind classes: `.tw("…")`

`.tw()` accepts a subset of Tailwind v4 with shadcn tokens. Each class string is parsed once
and cached, then applied like the equivalent builder calls — in order, so later classes and
later builder calls win. Theme colors are resolved at build time and follow light/dark mode.
Unknown classes are ignored; debug builds log a warning once per class with the call site and
the closest known class (``class `space-y4` in .tw(..) is unknown … Did you mean `space-y-4`?``) — check this
table when a class has no effect.

```rust
use velt::prelude::*;

let el = row()
    .tw("items-center justify-between gap-3 px-4 py-3 rounded-lg border bg-card shadow-sm hover:bg-accent transition")
    .child(text("Settings").tw("text-sm font-medium"))
    .child(badge_outline("New"));
# let _ = el;
```

`.tw()` takes any string — a literal, a `String` or a `&str`, so
`.tw(format!("gap-{n}"))` works. (`tw_dyn` is a deprecated alias.)

### Values

- Spacing scale `N` = `N × 4` pt: `p-4` = 16 pt, `gap-2.5` = 10 pt; `px` = 1 pt;
  arbitrary values `[18px]`, `[1.5rem]` (×16) or `[18]`.
- Lengths (`w-`, `h-`, `size-`): spacing values, `auto`, `full`, `1/2`, `1/3`, `2/3`, `1/4`, `3/4`.
- Colors (`bg-`, `text-`, `border-`, `ring-`): every color token of the theme in kebab-case
  (`Theme::token_names()` lists them in snake_case): `background`, `foreground`, `card`,
  `card-foreground`, `popover`, `popover-foreground`, `primary`, `primary-foreground`,
  `secondary`, `secondary-foreground`, `muted`, `muted-foreground`, `accent`,
  `accent-foreground`, `destructive`, `destructive-foreground`, `border`, `input`, `ring`,
  `sidebar`, `sidebar-foreground`, `sidebar-primary`, `sidebar-primary-foreground`,
  `sidebar-accent`, `sidebar-accent-foreground`, `sidebar-border`, `sidebar-ring`, `success`,
  `success-foreground`, `warning`, `warning-foreground`, `info`, `info-foreground`, `shadow`,
  `overlay`, `glass`, `chart-1` … `chart-5`; the palette `<name>-<shade>` with names
  `slate gray zinc neutral stone taupe mauve mist olive red orange amber yellow lime green
  emerald teal cyan sky blue indigo violet purple fuchsia pink rose` and shades `50 100 200 …
  900 950`; `white`, `black`, `transparent`; arbitrary CSS colors `[#18181b]`,
  `[oklch(0.7_0.1_250)]` (underscores for spaces, as in Tailwind). Any color takes an opacity
  suffix: `bg-primary/10`, `text-white/70`.

### Variants

`hover:`, `active:`, `focus:`, `focus-visible:` (same as `focus:`), `group-hover:` and
`disabled:` prefix a class. These state variants work for visual classes only: `bg-*`,
`text-<color>`, `border-<color>`, `ring*`, `opacity-*`, `scale-*`, `translate-y-*`, `shadow-*`.

`dark:` applies any class only in dark mode and combines with the others
(`dark:hover:bg-zinc-800`). As in Tailwind it wins over the same class without `dark:`,
whatever the order. Semantic tokens switch with the mode on their own, so `dark:` is only
needed for palette colors and layout differences.

### Complete class table

| Class | Effect |
|---|---|
| `flex`, `flex-row`, `inline-flex` | direction row (Velt has no inline flow) |
| `flex-col` | direction column |
| `grid` | grid direction (combine with `grid-cols-N`) |
| `grid-cols-N` | N equal columns |
| `col-span-N` | span N grid columns |
| `flex-wrap` | wrap children |
| `flex-1`, `grow` | grow 1 |
| `grow-0`, `flex-none` | grow 0 (the default) |
| `hidden` | hidden |
| `items-start`, `items-center`, `items-end`, `items-stretch` | cross-axis alignment of children |
| `self-start`, `self-center`, `self-end`, `self-stretch` | own cross-axis alignment |
| `justify-start`, `justify-center`, `justify-end`, `justify-between`, `justify-around`, `justify-evenly` | main-axis distribution |
| `absolute` | absolute positioning |
| `inset-N`, `top-N`, `right-N`, `bottom-N`, `left-N` | offsets (spacing values) |
| `overflow-hidden`, `overflow-clip` | clip children |
| `w-L`, `h-L`, `size-L` | width, height, both (lengths) |
| `min-w-N`, `min-h-N`, `max-h-N` | limits (spacing values) |
| `max-w-N`, `max-w-xs` … `max-w-7xl`, `max-w-full`, `max-w-none` | max width; `xs` 320, `sm` 384, `md` 448, `lg` 512, `xl` 576, `2xl` 672, `3xl` 768, `4xl` 896, `5xl` 1024, `6xl` 1152, `7xl` 1280 |
| `aspect-square`, `aspect-video` | aspect ratio 1 or 16/9 |
| `p-N`, `px-N`, `py-N`, `pt-N`, `pr-N`, `pb-N`, `pl-N` | padding |
| `m-N`, `mx-N`, `my-N`, `mt-N`, `mr-N`, `mb-N`, `ml-N` | margin |
| `m-auto`, `mx-auto`, `my-auto`, `mt-auto`, `mr-auto`, `mb-auto`, `ml-auto` | auto margins |
| `gap-N` | gap |
| `gap-x-N`, `gap-y-N` | horizontal / vertical gap: in a column `gap-y` spaces the children; in a row or grid `gap-x` spaces the columns and `gap-y` the wrapped lines / grid rows |
| `space-x-N`, `space-y-N` | same as `gap-x-N` / `gap-y-N` (Velt spaces children with gaps, not margins) |
| `bg-C` | background color |
| `text-C` | text color |
| `text-[Npx]` | font size N pt |
| `border` | hairline border (theme `border` color unless a border color was set before) |
| `border-N`, `border-[Npx]` | border width N pt (`border-0`, `border-2`, `border-4`, `border-8` …) |
| `border-t`, `border-r`, `border-b`, `border-l`, `border-x`, `border-y` | hairline on these sides; several combine (`border-t border-b`) |
| `border-t-N` … `border-y-N` | width N on these sides (one width applies to all bordered sides); `border-t-0` removes a side |
| `border-C` | border color (also turns on a 1 pt border if there was none) |
| `ring`, `ring-1`, `ring-2`, `ring-3`, `ring-4`, `ring-[3px]`, `ring-0` | ring width (color: theme `ring` at 50 %) |
| `ring-C` | ring color (2 pt if no width was set) |
| `rounded-none`, `rounded-sm`, `rounded`, `rounded-md`, `rounded-lg`, `rounded-xl` | radius from the theme (`radius_sm/md/lg/xl`) |
| `rounded-2xl`, `rounded-3xl`, `rounded-full`, `rounded-N`, `rounded-[6px]` | 16 pt, 24 pt, pill, spacing value |
| `rounded-t-*`, `rounded-b-*`, `rounded-l-*`, `rounded-r-*`, `rounded-tl-*`, `rounded-tr-*`, `rounded-br-*`, `rounded-bl-*` | the same radii on some corners (`rounded-t-lg`, `rounded-br-none`) |
| `shadow-none`, `shadow-2xs`, `shadow-xs`, `shadow`, `shadow-sm`, `shadow-md`, `shadow-lg`, `shadow-xl`, `shadow-2xl` | theme shadows |
| `opacity-N` | opacity N % |
| `scale-N` | scale N % (`scale-95`) |
| `translate-y-N`, `-translate-y-N` | vertical offset |
| `transition`, `transition-all`, `transition-colors` | animate changes with `Spring::SNAPPY` |
| `animate-pulse`, `animate-spin` | pulsing opacity / rotation (icons, canvas) |
| `cursor-pointer`, `cursor-default`, `cursor-text`, `cursor-not-allowed` | mouse cursor |
| `group` | hover group for `group-hover:` |
| `text-xs`, `text-sm`, `text-base`, `text-lg`, `text-xl`, `text-2xl`, `text-3xl`, `text-4xl`, `text-5xl`, `text-6xl` | font size + line height |
| `font-thin`, `font-extralight`, `font-light`, `font-normal`, `font-medium`, `font-semibold`, `font-bold`, `font-extrabold`, `font-black` | weight 100–900 |
| `font-sans`, `font-serif`, `font-mono` | family |
| `tracking-tighter`, `tracking-tight`, `tracking-normal`, `tracking-wide`, `tracking-wider`, `tracking-widest` | letter spacing −0.04 … 0.08 em |
| `leading-none`, `leading-tight`, `leading-snug`, `leading-normal`, `leading-relaxed`, `leading-loose` | line height 1.0 … 2.0 |
| `text-left`, `text-center`, `text-right` | text alignment |
| `whitespace-nowrap`, `truncate` | no wrap / ellipsis |
| `tabular-nums`, `italic`, `uppercase`, `lowercase`, `capitalize` | text style |
| `relative`, `shrink-0`, `flex-shrink-0`, `outline-none`, `outline-hidden`, `select-none` | accepted, nothing to do: absolute children are always placed relative to their parent, children never shrink below their content, there is no browser outline and only inputs select text |

Common Tailwind classes that do **not** exist (debug builds say what to use instead): `block`
and `inline-block` (every element is a flex container), `fixed`/`sticky` (use `absolute` or an
overlay), `z-*` (later siblings paint on top), `overflow-auto`/`overflow-y-scroll` (use
`scroll()`), `w-screen`/`h-screen` (use `w-full`/`h-full`), `translate-x-*` and negative margins
(use `.offset(x, y)`), per-side border colors, `sm:`/`md:` breakpoints (read `cx.viewport()` in
the view instead) and `data-[…]:`/`aria-…:` variants.
