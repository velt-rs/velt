<picture>
  <source media="(prefers-color-scheme: dark)" srcset="brand/readme-header-dark.svg">
  <img alt="Velt: GPU-native desktop UI in pure Rust" src="brand/readme-header-light.svg" width="880">
</picture>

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
cargo run --release -p showcase          # die große Demo (7 Seiten inkl. Komponenten-Kit)
cargo run --release -p hello             # das Minimal-Beispiel von oben
```

In der App: **⌘⇧I** öffnet den Inspector (FPS, Frame-Zeiten, Instanzen, Draw-Calls),
**⌘⇧B** zeigt die Layout-Rahmen, **⌘1–7** wechselt die Seiten.

Eigenes Projekt mit der CLI:

```bash
cargo install --path crates/velt-cli     # installiert `velt`
velt doctor                              # prüft Rust & Werkzeuge (Exit-Code ≠ 0, wenn etwas fehlt)
velt new meine-app --template dashboard  # minimal | dashboard | ai-chat | plugin
cd meine-app && velt dev                 # Hot-Reload: Abstände, Farben, Texte ohne Neustart
velt add command-palette auth-modal      # fertige Bausteine; eigene Änderungen werden nie überschrieben
velt bundle                              # für dieses System: .app/.dmg · .zip/Installer · .tar.gz/.deb/AppImage
velt bundle --dmg --sign "Developer ID Application: …" --notarize mein-profil   # macOS signiert
```

## Pakete – wie npm, nur für Velt

Velt ist schlank, alles Weitere ist ein Paket:

```bash
velt search charts       # Velt-Pakete auf crates.io finden (Keyword `velt-plugin`)
velt add kit             # das optionale Komponenten-Kit aktivieren
velt add charts          # installiert `velt-charts` per cargo add
velt add command-palette # Vorlage: Quelltext landet in deinem Projekt (wie shadcn)
velt list                # alles, was es gibt
```

`velt` bringt Layout, Styling, State und Kern-Widgets mit. Eigene Komponenten sind Rust-Funktionen
mit `Element` als Rückgabewert. Ein ausführbares Beispiel findest du mit `velt docs components`.
Das Kit kannst du auch mit `features = ["kit"]` an der `velt`-Abhängigkeit in der Cargo.toml aktivieren.

**Eigenes UI-Paket bauen und veröffentlichen:**

```bash
velt new kpi --template plugin   # legt `velt-kpi` an: Komponente, Demo, Test, README
cd kpi && cargo run --example demo
cargo publish                    # ab jetzt: `velt add kpi` für alle
```

## Was schon drin ist (v0.1)

| Bereich | Inhalt |
|---|---|
| **Renderer** (`velt-render`) | wgpu (Metal/DX12/Vulkan) · SDF-Flächen mit **Squircles** (Apple „continuous corners“) · 1-px-Haarlinien · **OKLab-Verläufe** mit Dithering · **analytische Gauß-Schatten** (O(1), kein Blur-Pass) · **Milchglas** per gebündeltem Scissor-Dual-Kawase-Blur (lazy Pipelines) · Glyphen-Atlas (Maske + Farbe/Emoji) · Clipping mit runden Ecken · Headless-Capture |
| **Text** (`velt-text`) | Shaping, Kerning, Ligaturen, Bidi, Emoji, Fallback (Arabisch, Japanisch …) · SF Pro / Rounded / New York / SF Mono · variable Gewichte 100–900 · tabellarische Ziffern · Layout-Cache (≈ 0,1 µs pro Treffer) · Schnellstart mit 6 Kernschriften in ~1 ms, voller Fallback im Hintergrund |
| **Layout** (`velt-ui`) | Eigenes Flex- & **Grid-Modell**: Spalte/Zeile/Stack/`grid(N)`, `flex-wrap`, `gap`, Padding, Margin (`ml-auto`/`mx-auto`), `grow`, Prozent, Min/Max, Aspect-Ratio, absolute Positionierung · Scroll-Container · **virtuelle Listen** (1.000.000 Zeilen, f64-genau) · **Portale** (Dialog, Popover, ⌘K-Palette – auch verschachtelt, z. B. Combobox im Dialog; `.modal(bool)`) · Measure-Cache & gecachtes Layout |
| **Zustand** | `Signal<T>` (Copy, 8 Byte, veraltete Handles abgesichert) · Hooks `use_state` / `use_memo` / `use_resource` (Laden im Hintergrund) / `with_key` · Rebuild nur bei Änderung · **0 % CPU im Leerlauf** (kein Event → kein Frame) |
| **Motion** | Analytische **Federn** (exakt bei jeder Bildrate, unterbrechbar) · `.transition()` animiert Farbe/Deckkraft/Skalierung/Versatz · **Layout-Animationen** (FLIP) mit `key` · Erscheinen-Animationen · Theme-Überblendung in OKLab |
| **Interaktion** | Hover/Press/Fokus/Group-Hover/Disabled-Varianten · Klick, Rechtsklick, Drag, Doppelklick · Tab-Fokusnavigation mit **Fokusfalle in Dialogen** (Fokus kommt nach dem Schließen zurück) · Tooltips · Trackpad-Scroll mit Momentum & **Gummiband** · Tastatur-Handler |
| **Text-Eingabe** | Einzeilig & **mehrzeilig** (`textarea`, wächst mit dem Inhalt) · Cursor, Auswahl, ⌘A/C/X/V, ⌥-Wortsprünge, ↑/↓ nach sichtbaren Zeilen · **Undo/Redo** (⌘Z / ⇧⌘Z, Tippen wird gebündelt) · **IME** für Chinesisch/Japanisch/Koreanisch (Vorschautext unterstrichen am Cursor) · Passwortfelder geben ihren Inhalt nirgends preis – nicht beim Kopieren, nicht im Tree-Dump, nicht an Screenreader |
| **Barrierefreiheit** | **AccessKit** standardmäßig an: VoiceOver (macOS), Narrator (Windows), Orca (Linux) · Rollen, Namen, Zustände (an/aus, ausgewählt, aufgeklappt, Wertebereich) werden aus den Widgets abgeleitet, eigene per `.role()` / `.aria_label()` · Dialoge sind modal · kostet nichts, solange kein Screenreader läuft |
| **Bilder & Vektorgrafik** | `image_file("~/foto.jpg")`, `image_bytes(include_bytes!(…))`, `image_data(…)`, `image_rgba(w, h, …)`, `image_loader(…)` · PNG & JPEG, mit Features **GIF & WebP** (auch animiert) und **SVG** (resvg, scharf in jeder Größe) · im Hintergrund dekodiert, Platzhalter & Einblenden, LRU-Cache, Mip-Stufen · `ImageFit` (cover/contain/fill), `.tint()` · **Lucide-Icons** (2000+, nur benutzte im Binary) · **Vektorpfade** im Canvas (Béziers, Bögen, Strichelung, Verläufe) |
| **Robustheit** | Ein `panic!` in einem Klick-Handler, Timer oder View **beendet die App nicht**: Velt fängt ihn ab, zeigt einen Fehlerhinweis und läuft mit dem letzten guten Zustand weiter · `set_error_hook` für eigenes Crash-Reporting · `report_error` für eigene Fehler |
| **Sicherheit** | `velt::secrets` (Feature `secrets`): API-Keys & Tokens im **System-Schlüsselbund** (Keychain / Credential Manager / Secret Service) statt in Dateien · Updates: Ed25519-Signatur wird **vor** jedem Schreibzugriff geprüft, Pfad-Traversal & Symlink-Tricks werden abgewiesen, kein Downgrade, öffentlicher Schlüssel im Release nicht per Umgebung austauschbar |
| **Design-System** | **shadcn/ui (Zinc/Neutral/Slate/Stone) als Standard** · semantische OKLCH-Tokens (`background`, `card`, `primary`, `muted`, `border`, `ring` …) · **Tailwind-Klassen `.tw("…")`** (gecacht) · 1:1 Import von shadcn-CSS-Themes (`Theme::from_css`) inkl. Live-Reload (`VELT_THEME_FILE`) |
| **Widgets & Icons** | shadcn-Buttons (6 Varianten), Card, Stat-Card, Alert, Switch, Checkbox, Slider, Tabs, Input/Search/Textarea, Progress, Skeleton, Spinner, Badges (5 Varianten), Avatar, Kbd, Separator, Dialog, Popover/Menü, ⌘K Command-Palette, Sparkline, Canvas & 30+ scharfe GPU-Vektor-Icons |
| **Komponenten-Kit** (`velt-kit`, optional) | Toasts (Erfolg/Fehler/Laden/Update) · Kontext- & Dropdown-Menüs · Combobox · Datepicker & Kalender · Sheet/Drawer · Hover-Card · Baumansicht · Breadcrumb · Pagination · Stepper · Radio-Gruppe & Radio-Karten · Toggle-Gruppe · Tag-Eingabe & Chips · Zahlenfeld · Bewertung · Empty-State – alle mit Tastatur & Screenreader-Rollen |
| **Apps bauen** | **Router** mit Verlauf (`Router::new(Seite::Start)`, `push`/`back`/`forward`, ⌘[ ⌘] bzw. Alt+←/→) · **Formulare** mit Prüfregeln (`Rule::Required`, `MinLen`, `Email`, `Number`, `Range`, eigene) – Fehler erst nach Bearbeiten oder Absenden, rot markiert & für Screenreader angesagt · **i18n**: Kataloge (`schlüssel = Text`), `t!("hallo", name = …)`, Plural (`tr_n`), Zahlen im Landesformat (`1.234,50` / `1,234.50`), Systemsprache, Sprachwechsel zur Laufzeit |
| **Dev & Ops** | Inspector-Overlay (`⌘⇧I`) · `--screenshot` headless mit `--script` und Exit-Codes (für CI) · `--dump-tree` (UI-Baum als JSON für KI-Agents) · `VELT_BENCH` · `VELT_TRACE` · `velt-update` (Ed25519-signierte bsdiff-Delta-Updates mit Auto-Rollback – installiert in 0.2 nur in macOS-`.app`-Bundles, unter Windows/Linux nur Update-Prüfung) · `velt bundle` je System: macOS `.app`/`.dmg` mit Developer-ID-Signatur & Notarisierung, Windows `.zip` + Installer (Inno Setup), Linux `.tar.gz`/`.deb`/AppImage |
| **Plattformen** | macOS (Metal) im täglichen Einsatz · Windows (DX12) & Linux (Vulkan) bauen in der CI ohne Warnungen – auf echten Windows-/Linux-Rechnern noch wenig erprobt |

## Gemessen (MacBook Air M1, Retina 2640×1680, Release)

Eigene Messung auf einem Gerät – keine Vergleichszahlen gegen andere Frameworks. Nachmessen
geht mit den Befehlen unten. CPU-Zeit pro Frame – Build + Layout + Paint + GPU-Submit (Median, echtes Fenster):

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

Schritte (mit `;` oder Zeilenumbruch getrennt, `#` = Kommentar, `--script @datei.txt` liest aus Datei):
`click x y`, `click-id ID`, `click-text TEXT`, `right-click x y` / `right-click-id` / `right-click-text`,
`move x y`, `drag x1 y1 x2 y2`, `scroll x y dy`, `wheel x y dy`, `type TEXT`,
`key NAME [cmd+shift+alt+ctrl]`, `wait N` (Frames) bzw. `wait 400ms` / `wait 1.5s` (Echtzeit), `resize B H`,
`theme light|dark|system`, `assert-id ID`, `assert-text TEXT`. Optionen: `--inspector`, `--frames N`,
`--dump-tree baum.json`, `--locale de-DE` (Sprache festnageln – sonst gilt wie im Fenster die
Systemsprache).

Das Script wird vor dem ersten Frame komplett geprüft (Tippfehler → Vorschlag). Exit-Codes:
**0** alles bestanden, **1** eine Prüfung ist fehlgeschlagen, **2** Script-Fehler – so laufen
UI-Tests direkt in der CI:

```bash
hello --screenshot flow.png --script "click-text +1; wait 10; assert-text 1; click-text Dialog testen; assert-text Live-Patch Testdialog"
```

## Velt Check – Velt auf einem Windows-PC prüfen

`examples/velt-check` ist ein Testprogramm zum Durchklicken: eine einzelne `.exe`, keine
Installation, Oberfläche auf Deutsch. Acht Schritte führen durch Darstellung (Schrift mit Umlauten,
Linien, Ecken, Schatten, Verläufe bei der eingestellten Skalierung), Eingabe, Scrollen, Fenstergröße
und Maximieren, Timer und Zwischenablage sowie eine Leistungsmessung (Frame-Zeiten im Fenster und
offscreen je Grafikschnittstelle, aufgeteilt in Build/Layout/Paint/Render). Am Ende steht ein
Textbericht mit `schlüssel: wert`-Zeilen – System, GPU, Backend, Treiber, Present-Mode, Monitore,
Kaltstart, Ergebnisse, abgefangene Fehler und die Notizen des Testers. „Bericht kopieren“ legt ihn in
die Zwischenablage und als `velt-check-bericht.txt` neben die `.exe`. Startet das Programm nicht oder
stürzt es ab, erscheint trotzdem eine Meldung, und der Bericht wird gesichert.

Bauen auf dem Mac mit [cargo-xwin](https://github.com/rust-cross/cargo-xwin) (holt das Windows-SDK
beim ersten Lauf; velt-check braucht keinen C-Compiler):

```bash
rustup target add x86_64-pc-windows-msvc
RUSTFLAGS="-C target-feature=+crt-static" \
  cargo xwin build --release --target x86_64-pc-windows-msvc -p velt-check
# → target/x86_64-pc-windows-msvc/release/velt-check.exe – ohne Konsolenfenster, ohne Zusatz-DLLs
```

Auf Windows selbst: `cargo build --release -p velt-check` (für eine eigenständige `.exe` ebenfalls mit
`+crt-static`). Headless läuft der Ablauf wie jede
Velt-App mit `--screenshot`/`--script` (dann ohne Meldungsfenster und ohne die echte Zwischenablage).

## Struktur

```
crates/
  velt-core     Geometrie, OKLCH-Farben, Signals, Feder-Physik – 0 Dependencies
  velt-render   wgpu-Renderer, WGSL-Shader, Glyphen-Atlas, Blur, Capture
  velt-text     Schriften, Shaping, Layout-Cache (cosmic-text)
  velt-ui       Elemente, Layout, Paint, Events, Animationen, Widgets, Theme, Inspector,
                Router, Formulare, i18n
  velt-kit      Komponenten-Kit (Toasts, Menüs, Combobox, Datepicker …) – optional
  velt-shell    Fenster & Event-Loop (winit), Frame-Pacing, Headless, Bench
  velt-update   Signierte Delta-Updates (Ed25519 + bsdiff) mit Auto-Rollback (Installieren: macOS)
  velt          Fassade: `use velt::prelude::*;`
  velt-cli      `velt` – new, dev, add, search, bundle, install, keygen, release, doctor
  velt-build    build.rs-Helfer: Icon und Versionsinfo in die Windows-.exe
examples/
  showcase      Die Demo-App
  hello         Minimal-Beispiel
  good-harness  Größere Beispiel-App (Editor-Layout, Diff, Updater)
  harness       Good Harness als echter Chat: Claude, ChatGPT (Codex) und Antigravity über ihre CLIs
  bench-app     Mess-App für die eigenen Frame-Zeiten
  velt-check    Windows-Testprogramm: geführte Prüfungen, Messung, Bericht zum Kopieren
```

Mehr zum Innenleben: [ARCHITECTURE.md](ARCHITECTURE.md).

## Feature-Flags (`velt`)

| Feature | Standard | Inhalt |
|---|---|---|
| `a11y` | an | Screenreader über AccessKit |
| `kit` | aus | Komponenten-Kit (`velt-kit`) mit Menüs, Datentabellen, Datepickern und Toasts |
| `cloud` | aus | HTTP-Client (rustls) & JSON-Preferences |
| `updater` | aus | Eingebauter Delta-Updater |
| `secrets` | aus | System-Schlüsselbund |
| `vector` | aus | Vektorpfade im Canvas (`VectorPath`, tiny-skia) |
| `svg` | aus | SVG über resvg (`svg(…)`, SVG in `image_*`, `Icon::svg`); enthält `vector` |
| `icons` | aus | Lucide-Iconset als `lucide::name()`; enthält `svg` |
| `gif` / `webp` | aus | GIF bzw. WebP, auch animiert |
| `media` | aus | `svg` + `icons` + `gif` + `webp` |
| `full` | aus | `kit` + `cloud` + `updater` + `secrets` + `media` + `desktop` |

## Roadmap (ehrlich: was noch fehlt)

- **Mehrere Fenster**, Tray-Icon, System-Benachrichtigungen, native Menüs über die App-Leiste hinaus
- Popover-Inhalt mit `w_full()`/`grow` misst sich heute an der Fensterbreite statt am Auslöser
  (Kit-Menüs umgehen das); Scroll-into-view für Listen; gestrichelte Rahmen
- Bilder größer als ein halber Atlas (heute bis ≈ 1665 × 1249 px bei 4:3), AVIF, Text in SVGs
- **Feinere Reaktivität:** nur betroffene Teilbäume neu bauen (heute: ganzer View, mit Memo & Layout-Cache)
- **Windows & Linux** auf echter Hardware durchtesten (baut bereits in der CI)
- **Kaltstart < 100 ms**, Blur nur im Bereich der Glasflächen, Timestamp-Queries im Inspector
- VoiceOver/Narrator mit echten Nutzern prüfen (der Baum wird in Tests gegen AccessKit validiert)

## Lizenz

MIT oder Apache-2.0
