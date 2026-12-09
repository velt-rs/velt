# Velt

**GPU-native Desktop-UI in reinem Rust.** Kein WebView, kein JavaScript, kein Electron –
eigener Renderer, eigenes Layout, eigene Animations-Engine. Gebaut als schnellere, schlankere
Alternative zu Tauri für Apps, die sich anfühlen sollen wie Linear, Figma oder Zed.

```rust
use velt::prelude::*;

fn main() {
    let count = Signal::new(0); // Copy-Handle, einfach in Closures moven

    App::new(move |_cx| {
        col().full().center().gap(16.0)
            .child(text(count.get().to_string()).font_size(72.0).bold().tabular())
            .child(button_primary("+1").on_click(move |_| count.update(|n| *n += 1)))
    })
    .title("Hallo Velt")
    .run();
}
```

| | |
|---|---|
| ![Übersicht](docs/screenshots/shadcn-overview.png) | ![Komponenten](docs/screenshots/shadcn-components.png) |
| ![Light-Mode mit Dialog](docs/screenshots/shadcn-light-dialog.png) | ![Command-Palette](docs/screenshots/shadcn-cmd.png) |
| ![1 Mio. Zeilen](docs/screenshots/liste-1m.png) | ![Glas](docs/screenshots/glas.png) |

*Alle Bilder headless von Velt selbst gerendert (`--screenshot`).*

## Schnellstart

```bash
cargo run --release -p showcase          # die große Demo (6 Seiten)
cargo run --release -p hello             # das Minimal-Beispiel von oben
```

In der App: **⌘⇧I** öffnet den Inspector (FPS, Frame-Zeiten, Instanzen, Draw-Calls),
**⌘⇧B** zeigt die Layout-Rahmen, **⌘1–6** wechselt die Seiten.

## Was schon drin ist (v0.1)

| Bereich | Inhalt |
|---|---|
| **Renderer** (`velt-render`) | wgpu (Metal/DX12/Vulkan) · SDF-Flächen mit **Squircles** (Apple „continuous corners“) · 1-px-Haarlinien · **OKLab-Verläufe** mit Dithering · **analytische Gauß-Schatten** (O(1), kein Blur-Pass) · **Milchglas** per gebündeltem Scissor-Dual-Kawase-Blur (lazy Pipelines) · Glyphen-Atlas (Maske + Farbe/Emoji) · Clipping mit runden Ecken · Headless-Capture |
| **Text** (`velt-text`) | Shaping, Kerning, Ligaturen, Bidi, Emoji, Fallback (Arabisch, Japanisch …) · SF Pro / Rounded / New York / SF Mono · variable Gewichte 100–900 · tabellarische Ziffern · Layout-Cache (≈ 0,1 µs pro Treffer) · Schnellstart mit 6 Kernschriften in ~1 ms, voller Fallback im Hintergrund |
| **Layout** (`velt-ui`) | Eigenes Flex- & **Grid-Modell**: Spalte/Zeile/Stack/`grid(N)`, `flex-wrap`, `gap`, Padding, Margin (`ml-auto`/`mx-auto`), `grow`, Prozent, Min/Max, Aspect-Ratio, absolute Positionierung · Scroll-Container · **virtuelle Listen** (1.000.000 Zeilen, f64-genau) · **Portale** (Dialog, Popover, ⌘K-Palette) · Measure-Cache & gecachtes Layout |
| **Zustand** | `Signal<T>` (Copy, 4 Byte) · `use_state` / `with_key` Hooks · Rebuild nur bei Änderung · **0 % CPU im Leerlauf** (kein Event → kein Frame) |
| **Motion** | Analytische **Federn** (exakt bei jeder Bildrate, unterbrechbar) · `.transition()` animiert Farbe/Deckkraft/Skalierung/Versatz · **Layout-Animationen** (FLIP) mit `key` · Erscheinen-Animationen · Theme-Überblendung in OKLab |
| **Interaktion** | Hover/Press/Fokus/Group-Hover/Disabled-Varianten · Klick, Rechtsklick, Drag, Doppelklick · Tab-Fokusnavigation · Tooltips · Trackpad-Scroll mit Momentum & **Gummiband** · Textfelder (Cursor, Auswahl, Passwort, ⌘A/C/X/V, ⌥-Wortsprünge) · Tastatur-Handler |
| **Design-System** | **shadcn/ui (Zinc/Neutral/Slate/Stone) als Standard** · semantische OKLCH-Tokens (`background`, `card`, `primary`, `muted`, `border`, `ring` …) · **Tailwind-Klassen `.tw("…")`** (gecacht) · 1:1 Import von shadcn-CSS-Themes (`Theme::from_css`) inkl. Live-Reload (`VELT_THEME_FILE`) |
| **Widgets & Icons** | shadcn-Buttons (6 Varianten), Card, Stat-Card, Alert, Switch, Checkbox, Slider, Tabs, Input/Search, Progress, Skeleton, Spinner, Badges (5 Varianten), Avatar, Kbd, Separator, Dialog, Popover/Menü, ⌘K Command-Palette, Sparkline, Canvas & 30+ scharfe GPU-Vektor-Icons |
| **Dev & Ops** | Inspector-Overlay (`⌘⇧I`) · `--screenshot` headless mit `--script` · `VELT_BENCH` · `VELT_TRACE` · `velt-update` (Ed25519-signierte bsdiff-Delta-Updates mit Auto-Rollback) |

## Gemessen (MacBook Air M1, Retina 2640×1680, Release)

CPU-Zeit pro Frame – Build + Layout + Paint + GPU-Submit (Median, echtes Fenster):

| Szene | Elemente | GPU-Instanzen | CPU/Frame |
|---|---:|---:|---:|
| Listen (1 Mio. Zeilen, virtualisiert) | 253 | 945 | **0,48 ms** |
| Übersicht (mit Glas-Chip) | 216 | 915 | **0,64 ms** |
| Glas (2 Blur-Ketten, Live-Hintergrund) | 106 | 415 | **1,27 ms** |
| Stresstest: 2.188 Elemente **jeden Frame komplett neu gebaut** | 2.188 | 1.075 | **1,39 ms** |

Budget bei 120 Hz: 8,33 ms. Layout liegt bei 25–250 µs, Paint bei ~85 µs.
Kaltstart bis zum ersten Pixel: 180–300 ms (warm) – Ziel sind < 100 ms (siehe Roadmap).
Die GPU-Zeiten werden gerade noch optimiert; eigene Messungen gehen so:

```bash
VELT_BENCH=5 cargo run --release -p showcase -- --page lists         # 5 s messen, Statistik ausgeben
VELT_BENCH=5 VELT_BENCH_GPU=1 cargo run --release -p showcase        # + GPU-Ausführungszeit
VELT_BENCH=5 VELT_BENCH_REBUILD=1 VELT_NO_VSYNC=1 cargo run --release -p showcase   # Worst Case
VELT_TRACE=1 cargo run --release -p showcase                         # Startphasen
cargo run --release -p velt-render --example gpu_bench                # GPU-Mikrobenchmark je Primitiv
```

## Headless-Screenshots & visuelle Tests

Jede Velt-App kann ohne Fenster in ein PNG rendern – inklusive abgespielter Eingaben:

```bash
# Motion-Seite: „Abspielen“ klicken, Federn 30 Frames laufen lassen, dann fotografieren
showcase --screenshot out.png --size 1320x840 --scale 2 --page motion --script "click 1231 100; wait 30"
```

Schritte: `click x y`, `move x y`, `drag x1 y1 x2 y2`, `scroll x y dy`, `wheel x y dy`,
`type TEXT`, `key NAME [cmd|shift|alt|ctrl]`, `wait N` (Frames). Optionen: `--inspector`, `--frames N`.

## Struktur

```
crates/
  velt-core     Geometrie, OKLCH-Farben, Signals, Feder-Physik – 0 Dependencies
  velt-render   wgpu-Renderer, WGSL-Shader, Glyphen-Atlas, Blur, Capture
  velt-text     Schriften, Shaping, Layout-Cache (cosmic-text)
  velt-ui       Elemente, Layout, Paint, Events, Animationen, Widgets, Theme, Inspector
  velt-shell    Fenster & Event-Loop (winit), Frame-Pacing, Headless, Bench
  velt-update   Signierte Delta-Updates (Ed25519 + bsdiff) mit Auto-Rollback
  velt          Fassade: `use velt::prelude::*;`
examples/
  showcase      Die Demo-App
  hello         Minimal-Beispiel
```

Mehr zum Innenleben: [ARCHITECTURE.md](ARCHITECTURE.md).

## Roadmap

- **GPU-Feinschliff:** Blur nur im Bereich der Glasflächen, Blur-Wiederverwendung bei nicht
  überlappenden Glasflächen, kompakteres Instanzformat, Timestamp-Queries im Inspector
- **Kaltstart < 100 ms:** Pipeline-Cache auf Platte, Fensteraufbau parallelisieren
- **Ops:** `velt` CLI (`new`, `dev` mit Hot-Reload, `bundle`, `sign`, `release`) · signierte
  Delta-Updates (Ed25519) mit Auto-Rollback · Crash-Reports
- **Plattformen:** Windows (DX12) & Linux (Vulkan) – die Architektur ist bereits plattformneutral
- **Mehr UI:** Bilder/SVG, Menüs & Kontextmenüs, Tooltips, Popover, Command Palette,
  Tabellen mit Spalten-Resize, mehrzeiliger Editor, IME, Barrierefreiheit (AccessKit)
- **Fine-grained Reaktivität:** nur betroffene Teilbäume neu bauen (heute: ganzer View bei Änderung)

## Lizenz

MIT oder Apache-2.0
