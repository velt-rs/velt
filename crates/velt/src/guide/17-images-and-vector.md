# Images and vector graphics

> PNG, JPEG, GIF and WebP (animated too), SVG, the Lucide icon set and vector paths in `canvas`: loading in the background, fit modes, tinting, caching, feature flags and what they cost.

Everything here is drawn by the GPU renderer: pixels go into a texture atlas once and are
reused every frame. PNG and JPEG work out of the box; the rest is behind feature flags so
apps that don't need it don't pay for it:

```toml
[dependencies]
velt = { version = "0.2", features = ["media"] } # svg + icons + gif + webp
```

| Feature | Adds | Release binary |
|---|---|---|
| *(none)* | PNG, JPEG, `image_*`, `ImageFit`, the built-in `Icon`s | – |
| `gif` | GIF, animated or not | +60 KB |
| `webp` | WebP: lossy, lossless, alpha, animated | +230 KB |
| `vector` | `VectorPath`, `c.fill_path`, `c.stroke_path` in `canvas` (tiny-skia) | +220 KB |
| `svg` | `svg(…)`, `svg_file(…)`, SVG in every `image_*`, `Icon::svg`; includes `vector` | +920 KB |
| `icons` | the Lucide set as `lucide::name()`; includes `svg` | about 0.2 KB per icon you use |
| `media` | all of the above | +1.2 MB |

Sizes: a small app built with the release profile from
[Packaging and updates](crate::guide::packaging_and_updates) on macOS (arm64), compared with
the same app without the feature (embedded sample images not counted); the app itself is
8.3 MB. Icons you don't call are not in the binary.

Build time: `media` adds 22 small crates (resvg, usvg, tiny-skia, kurbo, image-webp, gif …),
about 45 s of CPU time in a clean release build on an M1, most of it in parallel with the
rest of Velt. Like every dependency they compile once, not on each rebuild of your app.

## Raster images

```rust,no_run
use velt::prelude::*;

# /*
const LOGO: &[u8] = include_bytes!("../assets/logo.png");
# */
# const LOGO: &[u8] = &[];
let header = row()
    .gap(12.0)
    .items_center()
    .child(image_bytes(LOGO).size(32.0, 32.0)) // embedded in the binary
    .child(image_file("~/Pictures/cover.jpg").w(240.0).radius(12.0)); // height follows the aspect ratio
# let _ = header;
```

| Function | Source |
|---|---|
| `image_bytes(&'static [u8])` | embedded bytes (`include_bytes!`) |
| `image_file(path)` | a file; `~` is expanded, a changed file is reloaded |
| `image_data(bytes)` | encoded bytes you got at runtime (`Vec<u8>`, `Arc<[u8]>` …) |
| `image_rgba(w, h, pixels)` | raw RGBA8 pixels, `w × h × 4` bytes |
| `image_loader(key, load)` | anything slow (network, database): `load` runs on a worker thread |
| `cloud::image_url(url)` | an HTTP(S) URL (feature `cloud`) |

The format is detected from the content, not from the file name. An image knows its natural
size from the file header before it is decoded: give it a width *or* a height and the other
side follows the aspect ratio; give it neither and it takes its natural size in pt.

```rust,no_run
use velt::prelude::*;

let t = theme();
let fits = row()
    .gap(8.0)
    .child(image_file("photo.jpg").size(96.0, 96.0).fit(ImageFit::Cover).radius(12.0)) // fill, crop (default)
    .child(image_file("photo.jpg").size(96.0, 96.0).fit(ImageFit::Contain).bg(t.muted)) // letterbox
    .child(image_file("photo.jpg").size(96.0, 96.0).fit(ImageFit::Fill)) // stretch
    .child(image_file("mask.png").size(24.0, 24.0).tint(t.primary)); // alpha as a one-color silhouette
# let _ = fits;
```

Rounded corners (`.radius`, `.rounded_full()`), `.opacity()` and transforms clip and fade the
image like any other element.

### Pixels and bytes from your own code

The content is the cache key: there are no ids to manage. Passing the same bytes again is
free; new bytes show up as a new image on the next frame.

```rust,no_run
use velt::prelude::*;

// Encoded bytes (PNG, JPEG, GIF, WebP, SVG) from a database or a download.
let bytes: Vec<u8> = std::fs::read("avatar.webp").unwrap_or_default();
let avatar = image_data(bytes).size(40.0, 40.0).rounded_full();

// Raw RGBA8 pixels, e.g. a generated preview.
let (w, h) = (64u32, 32u32);
let pixels: Vec<u8> = (0..w * h).flat_map(|i| [(i % w * 4) as u8, 80, 200, 255]).collect();
let preview = image_rgba(w, h, pixels).w(128.0);
# let _ = (avatar, preview);
```

`velt::ui::decode_image(&bytes)` gives you the pixels of the first frame as
`DecodedImage { width, height, rgba }` when you want to process them yourself.
`velt::ui::decode_image_fit(&bytes, edge)` does the same but rasterizes an SVG so that its longer
side is exactly `edge` pixels (feature `svg`), which keeps small icons sharp.

### Loading in the background

Decoding never blocks the UI thread. While an image loads, its box shows a softly pulsing
placeholder in `theme().muted`; when it is ready it fades in. `image_loader` does the same for
any slow source; the key identifies the image (change it to load something else):

```rust,no_run
use velt::prelude::*;

let id = 42;
let cover = image_loader(("cover", id), move || {
    std::fs::read(format!("/tmp/covers/{id}.jpg")).map_err(|e| e.to_string())
})
.size(200.0, 200.0)
.radius(16.0);
# let _ = cover;
```

With the `cloud` feature, `cloud::image_url("https://…")` is `image_loader` plus an HTTP GET.
A failed load keeps the placeholder and shows the reason in the error banner
(`report_error`). Headless runs (`--screenshot`, `--script`, tests) decode synchronously, so
screenshots never catch a placeholder.

### Animated GIF and WebP

```rust,no_run
use velt::prelude::*;

# /*
const SPINNER: &[u8] = include_bytes!("../assets/spinner.gif"); // feature `gif`
# */
# const SPINNER: &[u8] = &[];
let playing = Signal::new(true);
let anim = row()
    .gap(12.0)
    .items_center()
    .child(image_bytes(SPINNER).size(64.0, 64.0).playing(playing.get()))
    .child(image_bytes(SPINNER).size(32.0, 32.0).image_frame(0)) // a still frame
    .child(switch(playing));
# let _ = anim;
```

Frames play with the timing from the file (a delay of 10 ms or less counts as 100 ms, as in
browsers) and loop as often as the file says. An animation wakes the UI exactly when the next
frame is due and costs nothing while it is paused, scrolled out of view or the system asks for
reduced motion (then it stands still).

### How images are cached

- Decoded images live in a memory cache with a budget, 256 MB by default; least recently
  used images are dropped first. `velt::ui::set_image_cache_budget(bytes)` changes it,
  `velt::ui::image_cache_usage()` returns `(images, bytes)`.
- Images are scaled down when decoded to the largest size a frame can actually draw: at most
  2044 pixels per side and at most half of the 2048 × 2048 atlas. A 4032 × 3024 photo becomes
  about 1665 × 1249 px, sharp up to about 830 pt wide on a 2× display, and takes about 11 MB
  of the cache budget with its mip chain. JPEG EXIF orientation is applied.
- The GPU gets the mip level that matches the size on screen, so a small thumbnail of a big
  photo is sharp and cheap. Images share a 2048 × 2048 texture atlas with emoji, colored SVGs
  and gradients; when one frame shows more than half of it, the remaining images use a smaller
  mip level instead of overflowing the atlas.

## SVG (feature `svg`)

```rust,no_run
# velt::__doc_media! {
use velt::prelude::*;

const BADGE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <circle cx="12" cy="12" r="10" fill="#22c55e"/>
  <path d="m7 12 3 3 7-7" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round"/>
</svg>"##;

let t = theme();
let badges = row()
    .gap(12.0)
    .items_center()
    .child(svg(BADGE).w(48.0)) // 48 × 48, from the viewBox
    .child(svg(BADGE).w(24.0).color(t.background)) // currentColor = the element's text color
    .child(svg(BADGE).w(24.0).tint(t.primary)) // the whole shape in one color
    .child(svg_file("assets/illustration.svg").w(320.0));
# let _ = badges;
# }
```

`svg(&str)`, `svg_bytes(&[u8])` and `svg_file(path)` create SVG elements; `image_bytes`,
`image_file` and `image_data` recognize SVG content too. An SVG is parsed once and rasterized
by [resvg](https://github.com/linebender/resvg) at the exact pixel size on screen, so it is
sharp at 1× and 2× and at every size; a new size or scale factor rasterizes it again, the
result is cached.

- `currentColor` takes the element's text color: `.color(…)`, inherited from the parent, or
  `theme().foreground`. SVGs that only use `currentColor` are recolored for free, like icons.
- `.tint(color)` paints the silhouette (all non-transparent pixels) in one color.
- `.fit(…)` works as for raster images.
- Not supported: `<text>` elements (convert text to paths when you export) and SVGs loaded
  through `image_loader`/`image_url`, which are rasterized once at twice their natural size.

## Lucide icons (feature `icons`)

The [Lucide](https://lucide.dev) set (2,181 icons) as functions that return an `Icon`. Only
the icons you call end up in your binary.

```rust,no_run
# velt::__doc_media! {
use velt::prelude::*;

let t = theme();
let toolbar = row()
    .gap(10.0)
    .items_center()
    .child(icon(lucide::house()).icon_size(18.0))
    .child(icon(lucide::git_branch()).icon_size(18.0).color(t.primary))
    .child(icon(lucide::loader_circle()).icon_size(18.0).spin())
    .child(icon(lucide::activity()).icon_size(24.0).icon_stroke(1.5))
    .child(button_icon(lucide::share_2(), "Share"));
# let _ = toolbar;
# }
```

- Names are the Lucide names with `_` instead of `-` (`arrow-up-right` → `arrow_up_right`);
  Rust keywords get a trailing `_` (`box_`, `move_`, `type_`). Renamed icons keep their old
  name as an alias (`lucide::home()` is `lucide::house()`). Search the set at
  <https://lucide.dev/icons>.
- `.icon_size()`, `.icon_stroke()`, `.color()` and `.spin()` work as for the built-in `Icon`s.
  The stroke width is in units of the 24 × 24 grid; the default 1.75 matches the built-in icons
  (Lucide's own default is 2), and small icons never get thinner than 1.25 pixels.
- The built-in `Icon::Check`, `Icon::Search` … stay as they are and need no feature.
- Lucide is licensed under ISC (parts under MIT from Feather): when you ship an app that uses
  it, include the notice from `velt-ui/src/lucide/LICENSE`, e.g. in your about dialog.

Your own SVG works as an icon too. Keep it single-color with `currentColor` so `.color()`
applies:

```rust,no_run
# velt::__doc_media! {
use velt::prelude::*;

const BOLT: Icon = Icon::svg(
    "bolt",
    r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="currentColor" d="M13.5 2 4 14h7l-1.5 8L20 10h-7z"/></svg>"#,
);
let warning = icon(BOLT).icon_size(20.0).color(theme().warning);
# let _ = warning;
# }
```

## Vector paths in `canvas` (feature `vector`)

`VectorPath` describes lines, Bézier curves, arcs and shapes in canvas coordinates (pt);
`c.fill_path`, `c.stroke_path` and `c.fill_path_gradient` draw it with anti-aliasing at the
device's resolution ([tiny-skia](https://github.com/linebender/tiny-skia)).

```rust,no_run
# velt::__doc_media! {
use velt::prelude::*;

let t = theme();
let sketch = canvas(move |c| {
    // A dashed Bézier curve.
    let curve = VectorPath::new()
        .move_to(Point::new(10.0, 80.0))
        .cubic_to(Point::new(60.0, 0.0), Point::new(120.0, 140.0), Point::new(180.0, 40.0));
    c.stroke_path(&curve, Stroke::new(2.0).dash(6.0, 4.0), t.foreground);

    // Shapes: filled, stroked (a plain width works too) and with a gradient.
    c.fill_path(&VectorPath::circle(Point::new(40.0, 40.0), 16.0), t.primary);
    c.stroke_path(&VectorPath::rounded_rect(Rect::new(80.0, 20.0, 60.0, 40.0), 8.0), 1.5, t.border);
    let star = VectorPath::polygon(&[
        Point::new(220.0, 10.0),
        Point::new(240.0, 70.0),
        Point::new(190.0, 32.0),
        Point::new(250.0, 32.0),
        Point::new(200.0, 70.0),
    ]);
    c.fill_path_gradient(&star.even_odd(), 135.0, t.chart[0], t.chart[1]);

    // An arc: start and sweep in degrees, 0° = 3 o'clock, clockwise.
    let gauge = VectorPath::new().arc(Point::new(300.0, 50.0), 30.0, 135.0, 270.0);
    c.stroke_path(&gauge, Stroke::new(6.0).cap(StrokeCap::Round), t.muted);

    // SVG path data (needs the `svg` feature).
    if let Ok(heart) = VectorPath::from_svg("M12 21 3 12a5 5 0 0 1 9-6 5 5 0 0 1 9 6Z") {
        c.fill_path(&heart.scale(2.0).translate(Point::new(350.0, 10.0)), t.destructive);
    }
})
.size(420.0, 100.0);
# let _ = sketch;
# }
```

| | |
|---|---|
| Build a path | `VectorPath::new()`, `.move_to(p)`, `.line_to(p)`, `.quad_to(c, p)`, `.cubic_to(c1, c2, p)`, `.arc(center, radius, start_deg, sweep_deg)`, `.close()` |
| Shapes | `VectorPath::rect`, `rounded_rect`, `circle`, `ellipse`, `polygon`, `polyline` |
| Change it | `.translate(offset)`, `.scale(factor)`, `.even_odd()` (fill rule), `.bounds()` |
| Strokes | `Stroke::new(width)` with `.cap(StrokeCap::…)`, `.join(StrokeJoin::…)`, `.dash(on, off)`; round caps and joins by default |

A shape that stays the same is rasterized once and then costs nothing; moving it by whole
pixels or changing its color is free too. A shape that changes every frame (an animation)
is rasterized again in each frame, into the same atlas slot. For charts with many points that
update often, the SDF primitives `c.line`, `c.polyline`, `c.smooth_curve` and `c.arc` (no
feature needed) are cheaper.

## Formats at a glance

| Format | Feature | Notes |
|---|---|---|
| PNG | always | all color types, 16 bit is reduced to 8 bit |
| JPEG | always | baseline and progressive, EXIF orientation |
| GIF | `gif` | animated, transparency, loop count |
| WebP | `webp` | lossy, lossless, alpha, animated |
| SVG | `svg` | everything resvg renders except text |
| AVIF, HEIC, BMP, TIFF, ICO | – | not supported; convert them, or decode yourself and use `image_rgba` |

AVIF is left out on purpose: the only complete decoders are written in C (dav1d, libaom) or
make builds noticeably slower, and every AVIF can be shipped as WebP instead.
