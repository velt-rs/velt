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
           │              Headless, Devtools, Bench, Trace  │
           │ velt-ui      Element → Layout → Paint → Events │
           │              Federn, Widgets, Theme, Inspector │
           │ velt-text    Shaping + Layout-Cache            │  cosmic-text
           │ velt-render  Szene → GPU (Shader, Atlas, Blur) │  wgpu
           │ velt-core    Geometrie, OKLCH, Signals, Federn │  (keine Deps)
           └───────────────────────────────────────────────┘
```

Abhängigkeiten zeigen nur nach unten. `velt-core` hat null Dependencies und kompiliert in
Sekunden. Daneben: `velt-kit` (Komponenten-Kit, Feature `kit`), `velt-update` (signierte
Delta-Updates, Feature `updater`; macOS: Bundle-Tausch, Windows: Installer aus `velt bundle` still
ausführen, Linux nur prüfen), `velt-build` (build.rs-Helfer: Icon und Versionsinfo in die Windows-`.exe`, ohne
Abhängigkeiten) und `velt-cli` (das Werkzeug `velt`, siehe unten).

Das Dev-Profil baut alles mit `opt-level = 0` – kein LLVM-Optimieren von 100+ Crates, schneller
Kalt-Build und Edit-Compile-Loop; nur der Glyphen-Rasterer swash bekommt `opt-level = 1`, damit
das erste Shaping flüssig bleibt. Release: thin LTO, `panic = "unwind"` (Panics in Handlern
werden abgefangen und angezeigt statt die App zu beenden).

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
- **Glyphen-Atlas**: Shelf-Packing, 2048² R8 + 2048² RGBA; jede Glyphe wird genau einmal
  gerastert. Während Skalier-Animationen werden Glyphen gestreckt statt neu gerastert. Jedes
  Text-Layout merkt sich die Atlas-Einträge seiner Glyphen je Subpixel-Lage
  (`TextLayout::draw_glyphs`): Neu zeichnen und Scrollen kosten je Glyphe nur noch die Instanz,
  kein `CacheKey` und kein Nachschlagen; die Generation des Atlas macht den Cache beim Leeren ungültig.
  Bilder (Mip-Stufe passend zur Anzeigegröße), SVGs und Vektorpfade liegen im selben Atlas;
  je Frame dürfen sie höchstens die Hälfte einer Seite belegen, sonst nehmen sie kleinere Stufen.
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
- **Schnellstart**: Beim Start werden nur die Kernschriften geladen (macOS 7 Dateien, Windows
  die Dateien der gewählten Familien; ~1 ms, parallel zum GPU-Aufbau) und mit einem Mustertext
  vorgewärmt. Die volle Systemdatenbank (~800 Schnitte) lädt ein Hintergrund-Thread; sie wird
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

`velt-shell` kapselt winit + wgpu-Surface. Start: Schriften-Thread und GPU-Thread (Adapter,
Gerät, UI-Pipeline; Effekt- und Blur-Pipelines auf einem weiteren Thread) laufen, während der
Haupt-Thread das Fenster (unsichtbar) anlegt → erster Frame auf der CPU → erst dann auf die GPU
warten, Surface, präsentieren → Fenster zeigen (kein weißer Blitz). Auf macOS: transparente Titelleiste
mit Inhalt darunter, Ampel-Buttons bleiben; `.drag_window()` macht eigene Flächen ziehbar.
Event-Loop schläft mit `ControlFlow::Wait`/`WaitUntil`; gerendert wird nur bei Bedarf.

## Headless, Devtools & KI-Agents

- **Offscreen-GPU** (`velt-render/offscreen.rs`): Headless-Läufe (`--screenshot`, `--script`,
  `--dump-tree`, `--headless`) rendern auf demselben Pfad wie das Fenster in eine Textur. Echte
  GPUs gehen vor; ohne GPU (CI, Container, Cloud-Agents) rendert Mesa lavapipe bzw. llvmpipe auf
  der CPU, `VELT_GPU=software` erzwingt das für überall gleiche Bilder. Kein X11/Wayland nötig.
- **Ein Befehls-Ausführer** (`velt-shell/devtools_exec.rs`) für Script-Schritte und Live-Befehle:
  jeder Befehl ist eine kleine Zustandsmaschine (`Exec::poll`), Warten blockiert die Event-Loop
  nie. Ziele (test_id, Text, Rolle, Knoten, Punkt) löst `velt-ui/devtools.rs` im zuletzt
  gezeichneten Baum auf.
- **Devtools-Endpunkt** (`velt-shell/devtools.rs`, Entdeckung in `velt-core/devtools.rs`):
  JSON-Zeilen über einen Unix-Socket (Windows: `127.0.0.1`) mit 128-Bit-Token aus einer privaten
  Entdeckungsdatei; ausgeführt wird auf dem UI-Thread. An unter `velt dev` (Debug-Build), mit
  `VELT_DEVTOOLS=1` und im Headless-Server (`VELT_HEADLESS=1`) – sonst kein Thread, kein Socket.
- **Clients** in der CLI: `velt devtools` (ein Befehl je Aufruf, für Menschen und Skripte) und
  `velt mcp` (MCP-Server über stdio: baut mit Cargo, startet die App oder dockt an ein laufendes
  `velt dev` an und reicht Werkzeugaufrufe als Devtools-Befehle durch). Doku: `docs/ai/`.

## Die CLI (`velt-cli`)

Ein Binary ohne GPU- und Fenster-Abhängigkeiten (nur `velt-core`, `velt-update`, `serde_json`,
`png`, `flate2`, `crc32fast`). Hilfe und Meldungen sind deutsch; der Guide und die Projekt-Extras (README, AGENTS.md,
CI, Devcontainer) englisch, weil Agents und Mitwirkende sie weltweit lesen.

| Modul | Aufgabe |
|---|---|
| `new.rs`, `extras.rs`, `templates/project-extras/` | `velt new`: Template plus Projekt-Extras (AGENTS.md, CLAUDE.md, .mcp.json, CI, Devcontainer), per `build.rs` eingebettet; Platzhalter wie `{{name}}`, `{{run}}` |
| `registry.rs`, `plugin.rs` | `velt add/list/search`: Quellcode-Pakete mit Lock-Datei (eigene Änderungen bleiben), Kit, Plugins `velt-*`; Template `plugin` |
| `dev.rs` | `velt dev`: beobachtet Dateien; ändern sich nur Literale, landet ein Hot-Patch (`velt-core/hot.rs`) in der Datei aus `VELT_HOT_PATCH`, sonst Neubau im Hintergrund. Strg+C/SIGTERM beenden die App mit und löschen die Patch-Datei |
| `docs.rs`, `guide/` | `velt docs`: der Guide (`velt::guide`, Quelle der Wahrheit, doc-getestet) als eingebettete Kopien; `scripts/build-llms.sh` erzeugt sie und `website/llms*.txt` |
| `devtools_cli.rs`, `mcp.rs`, `mcp/` | `velt devtools`, `velt mcp` (siehe oben) |
| `doctor.rs` | `velt doctor`: Rust (MSRV = `rust-version`), C-Toolchain, Linux-Bibliotheken, GPU, PATH, velt-Quelle, Werkzeuge für `velt bundle` je System – Text oder `--json` |
| `selfupdate.rs` | `velt self-update`: erkennt den Installationsweg (Installer, `cargo install`, Checkout) und aktualisiert auf demselben |
| `bundle/` | `velt bundle`/`velt install` für das laufende System: `macos.rs` (.app/.dmg, Signatur, Notarisierung), `windows.rs` (portables .zip, Inno-Setup-Skript und -Installer), `linux.rs` (.tar.gz mit install.sh, .deb in reinem Rust mit Abhängigkeiten aus dem ELF, AppImage über `appimagetool`), `icon.rs` (ein Icon → icns/ico/PNG-Größen), `archive.rs` (zip, tar.gz, ar); Update-URL/-Schlüssel gehen über `VELT_BUNDLE_*` beim Bauen ins Programm (`velt-update/build.rs`) |
| `appmeta.rs` | `[package.metadata.velt]` der App (aus `cargo metadata`): `id`, `name`, Feed (`github` oder `url`), `public-key`, `auto` – Vorgaben für `velt bundle`/`velt publish`; schreibt `velt updates init` zeilenweise, damit Kommentare bleiben |
| `updates.rs` | `velt updates init`: Schlüssel, Metadaten, Features `updater`/`notifications`, GitHub-Workflow (erstes System legt das Release als Entwurf an, die anderen ergänzen, ein letzter Job veröffentlicht) |
| `publish.rs`, `github.rs` | `velt publish`: bauen, Manifest des Tags laden/prüfen/ergänzen/neu signieren, hochladen. GitHub: flache Assets, absolute URLs des einen Tags im Manifest, Vorversion für die Patches aus dem letzten veröffentlichten Release; REST-API über `curl` (Token über die Standardeingabe). Eigener Host: klassisches Layout, Vorversion aus dem Live-Feed. `Mirror` spielt GitHub in einem Ordner nach (Tests) |
| `main.rs`, `release.rs` | Befehle und Hilfe, `keygen`; `velt release` (Ed25519 + bsdiff über `velt-update`) mit den Bausteinen, die auch `velt publish` nutzt |

Ausgeliefert wird über `scripts/release.sh` (prüfen, Version setzen, taggen) und
`.github/workflows/release.yml` (Binaries für fünf Plattformen, Installer-Probe, crates.io,
GitHub-Release mit `install.sh`/`install.ps1`); `scripts/release-rehearsal.sh` spielt das Ganze
lokal als frischer Nutzer durch. Das Dev-Image für Container und Cloud-Agents baut
`docker/dev/Dockerfile` (`.github/workflows/docker.yml`).

## Werkzeuge

| Werkzeug | Zweck |
|---|---|
| Inspector (⌘⇧I) | FPS, CPU-Zeit je Phase, Sparkline gegen das 120-Hz-Budget, Instanzen, Draw-Calls, Atlas, Caches |
| ⌘⇧B | Layout-Rahmen aller Elemente |
| `--screenshot` + `--script` | Headless rendern mit abgespielten Eingaben – Basis für visuelle Regressionstests |
| `velt devtools`, `velt mcp` | Laufende App (Fenster oder headless) sehen und steuern – Menschen, Skripte, KI-Agents |
| `VELT_BENCH`, `VELT_BENCH_GPU`, `VELT_BENCH_REBUILD`, `VELT_NO_VSYNC` | Messung im echten Fenster |
| `VELT_TRACE`, `VELT_BENCH_STARTUP` | Dauer jeder Startphase; Zeit bis zum ersten sichtbaren Frame (docs/perf.md) |
| `examples/gpu_bench`, `shader_check`, `msl_dump` | GPU-Kosten je Primitiv, WGSL-Validierung, erzeugtes Metal ansehen |

## Bekannte Grenzen

- Ganze View-Funktion wird bei jeder Signal-Änderung neu gebaut (bei 2.000 Elementen ~0,8 ms).
  Fine-grained Updates nur der betroffenen Teilbäume sind der nächste Schritt.
- Blur läuft über das ganze Fenster, auch für kleine Glasflächen.
- Keine Austritts-Animationen (Elemente verschwinden sofort).
- Zwischenablage nur für Text (`arboard`: NSPasteboard, Win32, Wayland/X11); keine Bilder.
- Im Fenster vor allem auf macOS (Metal) erprobt. Windows und Linux bauen und testen in der CI;
  Linux rendert dort headless per Software (lavapipe).
