# Velt – Architektur

Velt ist ein Desktop-UI-Framework, das **jeden Pixel selbst auf der GPU zeichnet**. Es gibt
keinen Browser, keinen DOM und keine Skriptsprache. Diese Datei beschreibt, wie die Teile
zusammenspielen und warum sie so gebaut sind.

## Schichten

```
           ┌──────────────────────────────────────────────┐
  App      │  View-Funktion: |cx| -> Element               │
           └──────────────────────────────────────────────┘
           ┌─────────────── velt (Fassade / prelude) ──────┐
           │ velt-shell   Fenster, Event-Loop, Frame-Pacing,│  winit
           │              Headless, Bench, Trace            │
           │ velt-ui      Element → Layout → Paint → Events │
           │              Federn, Widgets, Theme, Inspector │
           │ velt-text    Shaping + Layout-Cache            │  cosmic-text
           │ velt-render  Szene → GPU (Shader, Atlas, Blur) │  wgpu
           │ velt-core    Geometrie, OKLCH, Signals, Federn │  (keine Deps)
           └───────────────────────────────────────────────┘
```

Abhängigkeiten zeigen nur nach unten. `velt-core` hat null Dependencies und kompiliert in
Sekunden; die schweren Crates (wgpu, cosmic-text) werden im Dev-Profil mit `opt-level = 3`
gebaut, der eigene Code mit `opt-level = 1` – schneller Edit-Compile-Loop, trotzdem flüssige
Debug-Builds.

## Ein Frame

```
Event (Maus, Taste, Timer) ─► Handler setzt Signal ─► „dirty“
                                                         │
about_to_wait: needs_frame()? ── nein ─► schlafen (0 % CPU, ggf. WaitUntil für Timer/Cursor-Blinken)
                │ ja
                ▼
 1. Timer, Theme-Feder, Scroll-Physik            (velt-ui · ui.rs)
 2. Build   – View-Funktion NUR wenn dirty        → Element-Baum
 3. Layout  – immer (billig; virtuelle Listen      → Rechtecke, IDs, Text-Layouts
              hängen vom Scroll ab)
 4. Paint   – Hover/Press/Fokus anwenden, Federn   → Scene (flache Instanzliste)
              simulieren, Transforms, Clips,           + Hit-Regionen
              Glyphen in den Atlas
 5. Render  – Upload, 1–2 Pipelines, Blur bei Glas → Swapchain (velt-render)
 6. Hover-Abgleich mit den neuen Hit-Regionen (Inhalt kann unter der Maus wegscrollen)
```

Bei reinen Animations-Frames (Hover-Feder, Scroll) entfällt Schritt 2 – der Baum bleibt,
nur Layout und Paint laufen.

## Zustand & IDs

- **`Signal<T>`** ist ein `Copy`-Handle (Index in eine thread-lokale Arena). `set`/`update`
  markieren die UI als dirty. Signals lassen sich ohne `clone()` in jede Closure moven.
- **Element-IDs** entstehen beim Layout aus Eltern-ID + Kind-Index bzw. explizitem `key`.
  Damit überlebt Zustand den Rebuild: Federn, Scroll-Positionen, Textcursor liegen im
  `StateStore` (ID → Zustand) und werden eingesammelt, wenn eine ID 240 Frames nicht
  mehr gezeichnet wurde.
- Hover/Press/Fokus sind *keine* Signals – sie ändern nur das Aussehen und lösen daher
  nur ein Repaint aus, keinen Rebuild.

## Layout

Eigenes Flex-Modell in zwei Pässen (`layout.rs`):

1. **measure(el, verfügbar) → Größe** – mit einem 4-Einträge-Cache pro Element.
2. **arrange(el, rect)** – verteilt freien Platz (`grow`, Basis 0 wie `flex: 1`),
   richtet quer aus (`Auto` = Stretch in Spalten, Center in Zeilen), `justify`, Prozente,
   Min/Max, absolute Kinder relativ zum Eltern-Rechteck.

Wichtiges Detail: `flex_sizes` misst `grow`-Kinder *mit ihrer endgültigen Breite* nach – so
bekommt umbrechender Text in einer Zeile die richtige Höhe (sonst überlappt er Geschwister).
Text wird zuerst ohne Umbruch gemessen; passt er, wird dieses Layout wiederverwendet.

**Virtuelle Listen** bauen nur sichtbare Zeilen (+2 Puffer) und positionieren sie relativ zum
Scroll-Offset in `f64` – auch Zeile 999.999 liegt pixelgenau.

## Rendering

Die Szene ist eine flache `Vec<Instance>` (160 Byte je Instanz) in Zeichenreihenfolge.
Alles ist dieselbe Struktur: Fläche, Schatten, Glyphe, Farb-Glyphe, Glas.

- **Instanzdaten im Storage-Buffer.** Der Vertex-Shader baut aus `instance_index` ein Quad;
  der Fragment-Shader bekommt nur Position, UV und den Index interpoliert und lädt die Felder,
  die sein Zweig braucht. *Gemessen:* 11 interpolierte Vec4-Varyings pro Pixel waren auf der
  M1-GPU teurer als die gesamte SDF-Mathematik – der Umbau brachte in unseren Messungen Faktor 2–3.
- **Zwei Pipelines**: `ui` (Flächen + Glyphen, schlank) und `fx` (Schatten + Glas, schwer).
  Ein einziger Uber-Shader zwang die Register-Belegung des schwersten Zweigs auf alle Pixel;
  getrennt wurden Glyphen ~10× schneller. Aufeinanderfolgende Instanzen gleicher Pipeline
  werden zu einem Draw-Call gebündelt (Übersicht: ~50 Draw-Calls für ~900 Instanzen).
- **SDF-Antialiasing** auf 1 Pixel genau; Rechtecke werden auf physische Pixel gesnappt →
  scharfe Kanten und echte 1-px-Haarlinien (`.hairline()`).
- **Squircles**: Superellipsen-Ecke (L^n-Norm, n bis 4) mit 1,6× Radius – optisch wie Apples
  „continuous corners“. Bei Pillen läuft die Glättung automatisch gegen einen Kreis.
- **Schatten**: geschlossene Gauß-Lösung einer abgerundeten Box (erf + 4 Samples), kein
  Blur-Pass. Unter deckenden Flächen wird das Innere übersprungen, unter Glas ausgestanzt.
- **Verläufe** werden in OKLab interpoliert (keine grauen Mitten) und gedithert (kein Banding).
- **Glas**: An jeder Glasfläche wird der bisherige Frame per Dual-Kawase (4 Stufen bis 1/16)
  geblurt, gesättigt und eingefärbt; danach geht es im selben Ziel weiter.
- **Glyphen-Atlas**: Shelf-Packing, 2048² R8 + 1024² RGBA; jede Glyphe wird genau einmal
  gerastert. Während Skalier-Animationen werden Glyphen gestreckt statt neu gerastert.
- Farben bleiben im **sRGB-Gamma-Raum** (Nicht-sRGB-Swapchain): Blending verhält sich wie in
  Browsern/Figma, Designs sehen 1:1 aus. Helle Schrift bekommt einen leichten Kontrastausgleich.

## Motion

- **Federn** (`velt-core/motion.rs`) im SwiftUI-Stil (`response`, `damping`) mit
  **analytischer Lösung** für unter-, kritisch und überdämpft: ein Schritt über 50 ms ist
  exakt so genau wie 50 Schritte à 1 ms. Kein Zittern bei Framedrops, kein Aufschaukeln bei
  240 Hz. Neues Ziel → Geschwindigkeit bleibt erhalten (unterbrechbar wie iOS).
- `Animated<T>` für `f32`, `Point`, `Size`, `Rect`, `Color` (Farben in vormultipliziertem OKLab).
- `.transition(spring)` animiert Hintergrund, Rahmenfarbe, Textfarbe, Deckkraft, Skalierung,
  Versatz. `.animate_layout(spring)` federt Positions-/Größenänderungen aus dem Layout
  (relativ zum Eltern-Element, damit Scrollen und Fenster-Resize nichts auslösen).
- `.enter(…)` lässt Elemente beim ersten Erscheinen einfedern (Modals, Toasts, Seiten).

## Events

Beim Zeichnen wird für jedes interaktive Element eine **Hit-Region** mit seinem *tatsächlichen*
Bildschirm-Rechteck (nach Transform, Scroll, Federn) und Clip aufgezeichnet – in Zeichen-
reihenfolge, also oben zuletzt. Treffer = letzte Region unter dem Zeiger; ihre Eltern-Kette
ergibt Hover-Zustände und Cursor. Klicks gehen an die oberste klickbare Region der Kette;
`.opaque()` stoppt die Suche (Modal-Fläche über klickbarem Hintergrund).

## Text

cosmic-text übernimmt Shaping (HarfBuzz-Port), Umbruch, Bidi und Fallback. Velt ergänzt:
- **Schnellstart**: Beim Start werden nur 7 Kernschriften geladen (~1 ms, parallel zum
  GPU-Aufbau). Die volle Systemdatenbank (~800 Schnitte) lädt ein Hintergrund-Thread; sie wird
  danach **eingemischt**, nicht ausgetauscht – Font-IDs bleiben gültig, der Atlas bleibt warm.
- **Layout-Cache** über (Text, Stil, Breite) → `Arc<TextLayout>`; Einträge altern nach Frames.
- **Familien je System** (`velt-text/src/families.rs`): macOS über die Dateien von SF Pro/New York/
  SF Mono, Windows Segoe UI/Georgia/Cascadia Mono, Linux die erste installierte aus Inter, Noto,
  DejaVu, Liberation …; fehlt Rounded/Serif/Mono, springt Sans ein.
- **Emoji nach Unicode** (`emoji.rs`): Grapheme mit Emoji_Presentation, VS16 oder Keycap werden
  ausdrücklich mit der Farb-Emoji-Schrift gesetzt (im Gewicht der Schrift). cosmic-text allein
  nimmt die erste Fallback-Schrift mit Glyphe – Menlo bzw. DejaVu Sans liefern `⚡` einfarbig.
- **Ersatzschrift** (Feature `fallback-font`, Standard): Inter Regular (OFL, ~300 KB) im Programm,
  nur gewählt, wenn keine Systemschrift passt. Ohne jede Schrift bleibt Text leer statt abzustürzen.

## Plattform & Shell

`velt-shell` kapselt winit + wgpu-Surface. Start: Schriften-Thread → Fenster (unsichtbar) →
GPU → erster Frame → Fenster zeigen (kein weißer Blitz). Auf macOS: transparente Titelleiste
mit Inhalt darunter, Ampel-Buttons bleiben; `.drag_window()` macht eigene Flächen ziehbar.
Event-Loop schläft mit `ControlFlow::Wait`/`WaitUntil`; gerendert wird nur bei Bedarf.

## Werkzeuge

| Werkzeug | Zweck |
|---|---|
| Inspector (⌘⇧I) | FPS, CPU-Zeit je Phase, Sparkline gegen das 120-Hz-Budget, Instanzen, Draw-Calls, Atlas, Caches |
| ⌘⇧B | Layout-Rahmen aller Elemente |
| `--screenshot` + `--script` | Headless rendern mit abgespielten Eingaben – Basis für visuelle Regressionstests |
| `VELT_BENCH`, `VELT_BENCH_GPU`, `VELT_BENCH_REBUILD`, `VELT_NO_VSYNC` | Messung im echten Fenster |
| `VELT_TRACE` | Dauer jeder Startphase |
| `examples/gpu_bench`, `shader_check`, `msl_dump` | GPU-Kosten je Primitiv, WGSL-Validierung, erzeugtes Metal ansehen |

## Bekannte Grenzen (v0.1)

- Ganze View-Funktion wird bei jeder Signal-Änderung neu gebaut (bei 2.000 Elementen ~0,8 ms).
  Fine-grained Updates nur der betroffenen Teilbäume sind der nächste Schritt.
- Blur läuft über das ganze Fenster, auch für kleine Glasflächen.
- Keine Austritts-Animationen (Elemente verschwinden sofort), keine Bilder/SVG, kein IME-Composing.
- Zwischenablage nur für Text (`arboard`: NSPasteboard, Win32, Wayland/X11); keine Bilder.
- Getestet auf macOS (Metal). Windows/Linux sind vorgesehen, aber noch nicht geprüft.
