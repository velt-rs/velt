# Performance – Messmethode und Stand (v0.2)

Velt bleibt bei winit + wgpu + cosmic-text; alles hier ist interne Arbeit ohne Änderung der
öffentlichen API. Ziel für v0.2: messbar schneller beim Tippen, Scrollen und Neuaufbauen großer
Bäume, keine Ruckler nach langen Animationsphasen – und kein Pixel anders als vorher.

## Messmethode

Alle Zahlen stammen aus `scripts/bench.sh` (Release-Build, macOS, Apple Silicon). Die Maschine
war während der Messungen stark ausgelastet (Load 20–130 durch parallele Builds) – deshalb:

- **Verschränkt:** jedes Szenario läuft N-mal abwechselnd A-B, B-A, … – Lastschwankungen treffen
  beide Varianten gleich. Ausgewertet wird der Median über die Läufe.
- **Instruktionen je Frame (Hauptgröße):** zwei Läufe je Messung – nur Aufwärmen und Aufwärmen
  plus N gemessene Schritte –, die `instructions retired` aus `/usr/bin/time -l` voneinander
  abgezogen und durch N geteilt. Start, Schriften und Aufwärmen fallen heraus. Die Zahl hängt
  nicht davon ab, ob der Thread auf einem P- oder E-Kern lief und wie hoch der gerade taktete;
  sie streut zwischen Läufen um ±2–5 %. Gezählt wird der ganze Prozess (UI-Thread und
  Metal-Treiber) – das, was ein Frame wirklich kostet.
- **Takte je Frame:** dieselbe Differenz für `cycles elapsed`. Takte enthalten anders als
  Instruktionen die Wartezeit auf den Speicher – sie zeigen, wenn eine Änderung Instruktionen
  gegen Cache-Fehlgriffe tauscht (oder umgekehrt). Sie streuen mit dem Kerntyp (±10–20 %).
- **Thread-CPU-Zeit:** die CPU-Zeit des UI-Threads je Frame
  (`clock_gettime(CLOCK_THREAD_CPUTIME_ID)`, Build + Layout + Paint + GPU-Submit). Wartezeit auf
  einen belegten Kern fällt heraus, der Wechsel zwischen P- und E-Kernen nicht: unter Last
  streut sie um bis zu ±50 %. Die Phasen (Layout, Paint, Submit) sind Wanduhr-Werte.
- **Headless für Frames:** Frame-Szenarien laufen ohne Fenster über `--script`, mit Aufwärm-Frames
  (`VELT_BENCH_WARMUP`) und GPU-Sync nach jedem Frame außerhalb der Messung.
- **Fenster für Start und Speicher:** Start bis zum ersten sichtbaren Frame (seit Prozessstart)
  mit `VELT_BENCH_STARTUP=1`, Speicher (RSS und `phys_footprint`) nach 3 s und nach 60 s.

```sh
scripts/bench.sh                                 # baut --release, misst target/release
scripts/bench.sh --ab <ordnerA> <ordnerB> -n 7   # zwei Stände vergleichen
scripts/bench-shots.sh <ordnerA> <ordnerB>       # Pixelvergleich aller Showcase-Seiten
cargo build --profile profiling -p showcase      # Release mit Symbolen für sample/xctrace
```

### Szenarien

| Szenario | Was |
|---|---|
| `startup-*` | Prozessstart bis zum ersten sichtbaren Frame (Hello, Showcase-Übersicht, Stresstest) |
| `overview-repaint` | Showcase-Übersicht, Frames ohne Änderung (nur Paint + Submit) |
| `overview-rebuild` | dito, jeder Frame baut den ganzen View neu |
| `stress-*` | `velt-bench-app --scene stress`: 2.000 Zeilen + 300 Karten + Textseite (≈16.000 Elemente) |
| `stress-typing` | Tippen ins Suchfeld oben im großen Baum, ein Frame je Taste |
| `stress-scroll` | Dauer-Scrollen der 2.000-Zeilen-Liste |
| `stress-hitch` | längster Frame beim Tippen nach 700 reinen Paint-Frames |
| `rss` | Speicher nach Start und nach 60 s Leerlauf im Fenster |
| `size` | Größe der Release-Binaries |

## Vorher / nachher

v0.1 (Stand vor dem Sprint, nur um die Messpunkte ergänzt) gegen den Stand dieses Sprints:
`scripts/bench.sh --ab <v0.1> <v0.2> -n 5`, Median aus fünf verschränkten Läufen, Release-Build,
Apple Silicon unter starker Last (Load 40–70). Instruktionen streuen um ±2–5 %, Takte und
Frame-CPU deutlich mehr – maßgeblich sind die Instruktionen, die Zeiten zeigen die Richtung.

| Szenario | Messwert | v0.1 | v0.2 | Δ |
|---|---|---:|---:|---:|
| Übersicht, nur Paint | Instruktionen/Frame | 1,52 Mio. | 1,14 Mio. | −25 % |
| | Frame-CPU p50 / p95 | 0,75 / 0,83 ms | 0,39 / 0,61 ms | −48 % / −27 % |
| Übersicht, Rebuild in jedem Frame | Instruktionen/Frame | 2,94 Mio. | 2,32 Mio. | −21 % |
| | Frame-CPU p50 / p95 | 1,14 / 1,54 ms | 0,72 / 1,19 ms | −37 % / −23 % |
| Stressszene, nur Paint | Instruktionen/Frame | 2,91 Mio. | 1,77 Mio. | −39 % |
| | Frame-CPU p50 / p95 | 0,93 / 1,35 ms | 0,73 / 0,79 ms | −21 % / −42 % |
| Stressszene, Rebuild in jedem Frame | Instruktionen/Frame | 59,6 Mio. | 38,2 Mio. | −36 % |
| | Takte/Frame | 22,1 Mio. | 14,6 Mio. | −34 % |
| | Frame-CPU p50 / p95 | 12,4 / 17,6 ms | 7,4 / 8,0 ms | −41 % / −54 % |
| | davon Layout p50 | 4,21 ms | 0,007 ms | −99,8 % |
| Stressszene, Tippen | Instruktionen/Frame | 59,2 Mio. | 39,0 Mio. | −34 % |
| | Takte/Frame | 25,4 Mio. | 15,2 Mio. | −40 % |
| | Frame-CPU p50 / p95 | 13,2 / 15,9 ms | 6,2 / 7,2 ms | −53 % / −55 % |
| | davon Layout p50 | 3,63 ms | 0,05 ms | −98,6 % |
| Stressszene, Scrollen | Instruktionen/Frame | 2,97 Mio. | 1,70 Mio. | −43 % |
| | Frame-CPU p50 / p95 | 0,70 / 1,30 ms | 0,34 / 0,71 ms | −52 % / −45 % |
| Erster Tastendruck nach 700 Paint-Frames | längster Frame (Wanduhr) | 78 ms | 15 ms | −81 % |
| Start bis zum ersten Frame (Fenster) | Median Hello / Showcase / Stress | 177 / 249 / 250 ms | 181 / 203 / 289 ms | im Rauschen¹ |
| Speicher | Footprint beim ersten Frame (Hello / Showcase / Stress) | 35,4 / 54,5 / 79,0 MB | 35,9 / 55,1 / 79,9 MB | +0,5…0,9 MB² |
| | RSS nach 60 s im Fenster (Showcase / Stress)³ | 69,9 / 68,6 MB | 69,1 / 68,5 MB | ±1 % |
| Binary (stripped) | Hello / Showcase / Bench-App | 7,84 / 8,84 / 8,14 MB | 7,86 / 8,86 / 8,16 MB | +0,2 % |

¹ Einzelwerte desselben Binaries liegen zwischen 109 und 384 ms; den Start bestimmen
`EventLoop::build` und `create_window`, nicht Velt (siehe „Was noch offen ist“, Punkt 5).
² Der wiederverwendete Upload-Ring des Renderers bleibt gemappt (bewusst, spart den Staging-Puffer
je Frame).
³ Ein Lauf: alle vier Fenster (v0.1 und v0.2, je Showcase und Stresstest) gleichzeitig.

Ein Tastendruck in einem Baum mit 16.000 Elementen kostet damit 6 statt 13 ms CPU (auf der
ausgelasteten Messmaschine) und passt auch bei 120 Hz (8,3 ms Budget) in einen Frame.

## Was gemacht wurde

Ein Commit je Maßnahme, jeweils mit eigener A/B-Messung gegen den Stand davor (Details in den
Commit-Nachrichten). Erst gemessen, dann profiliert (`sample` auf dem `profiling`-Build), dann
geändert.

| Maßnahme | Wirkung (Median, A/B gegen den Stand davor) |
|---|---|
| **Renderer: Upload-Ring statt neuem Staging-Puffer je Frame.** `queue.write_buffer` legte für Globals und Instanzen jeden Frame einen neuen Metal-Puffer an und schickte einen zweiten Command-Buffer mit. Jetzt eine wiederverwendete `StagingBelt` im Command-Buffer des Frames; Globals nur bei Änderung. | GPU-Submit −18…−44 %, Frame-CPU Stress-Scrollen −17 %, Übersicht p95 −27 %; Footprint +0,6…1,2 MB (gemappter Ring) |
| **Leerlauf-Frames ohne Allokation.** Pfad-Puffer des Layout-Kontexts nur noch bei Bedarf, Eingabefeld-Wert beim Zeichnen ohne Kopie. | 2 → 0 Allokationen je Leerlauf-Frame (CI-Test) |
| **Text-Cache verwirft keine Layouts mehr, die der Baum noch hält.** Nach 600 reinen Paint-Frames musste der nächste Rebuild jeden Text neu setzen; großer Cache wird nur noch nach Verdopplung durchkämmt statt in jedem Frame. | Ruckler beim ersten Tastendruck nach langer Animation: 318 → 27 ms (−91 %) |
| **Scroll-Position überlebt lange Paint-Phasen** (Fehler gefunden beim Messen): der Store warf Scroll-Zustände nach 240 Frames ohne Layout weg, die Liste sprang an den Anfang. | Showcase „Listen“ nach 400 Frames pixelgleich mit dem Bild nach 60 Frames (vorher 10,9 % der Pixel anders) |
| **Layout übernimmt unveränderte Teilbäume nach einem Rebuild** (`reuse_layout`): gleiche Art, Layout-Stil, Text und Kinder → Messungen, Rechtecke und Text-Layouts werden übernommen, `arrange` überspringt sie bei gleichem Rechteck. | Tippen in der Stressszene −31 % Instruktionen, Layout 4,2 → 0,06 ms |
| **Paint: Binärsuche über lange, geordnete Kinderlisten** statt jedes von 2.000 Kindern einzeln zu transformieren und zu verwerfen. | Paint −29…32 %, Stress-Scrollen −15 %, Stress-Repaint −22 % Instruktionen |
| **`Element` kleiner:** nie gelesenes 44-Byte-Feld entfernt – Builder-Ketten kopieren das Element bei jedem Aufruf. | Voll-Rebuild −3 % Instruktionen; 760 → 720 Byte trotz drei neuer Felder (danach weiter auf 408 Byte, siehe „Element kleiner“) |
| **Alten Baum im selben Durchgang abräumen.** `reuse_layout` gibt jedes alte Kind frei, sobald sein Teilbaum verglichen ist und es noch im Cache liegt; Text-Layouts wandern herüber statt per `Arc` geklont und gleich wieder freigegeben zu werden. Vorher folgte ein zweiter Durchgang über ≈11 MB kalten Speicher. | Tippen: Takte −11,7 %, Frame-CPU p95 −14 %; Voll-Rebuild: Frame-CPU p95 −15 %; Instruktionen gleich |
| **Messwerkzeuge:** Thread-CPU je Frame, Instruktionen je Frame, RSS/Footprint, Stressszene, längster Frame, `scripts/bench.sh`, Pixelvergleich `scripts/bench-shots.sh`, Profil `profiling`. | – |

Profil der Stressszene beim Voll-Rebuild nach diesen Änderungen (`sample`, Anteile an der
Frame-Arbeit ohne GPU-Wartezeit): View bauen 48 % (davon 42 % `memmove`), Layout-Übernahme
vergleichen und alten Baum abräumen 30 % (davon gut ein Viertel Freigeben), Text-Stile auflösen 15 %,
Zeichnen 4 %, GPU-Submit 2,5 %, Layout 0,1 %.

## Bildgleichheit

`scripts/bench-shots.sh <A> <B>` rendert headless (2560 × 1640 px) jede Showcase-Seite
(Übersicht, Komponenten, Bewegung, Listen, Typografie, Glas, Kit) dunkel und hell, sechs davon
zusätzlich mit Rebuild in jedem Frame (prüft die Layout-Übernahme), dazu Befehlspalette, Modal,
die gescrollte Liste, Hello mit und ohne Dialog und den Stresstest – frisch und nach Tippen und
Scrollen: 27 Bilder. Ein Pixel gilt als abweichend, wenn ein Kanal um mehr als 2/255 abweicht.

Manche Inhalte hängen an der Uhr statt am Frame – Live-Messwerte der Übersicht, der Shimmer der
Skeleton-Platzhalter, die animierte Glas-Seite: schon zwei Läufe desselben Binaries weichen dort
um bis zu 12,6 % der Pixel ab. Das Skript rendert A deshalb zweimal und zählt Bereiche, die schon
zwischen den beiden A-Läufen schwanken, nicht als Abweichung.

Ergebnis v0.1 gegen den Stand dieses Sprints:

- **19 von 27 Bildern pixelgleich** (0 abweichende Pixel), darunter Listen, Typografie, Kit und
  Bewegung jeweils auch mit Rebuild in jedem Frame, die gescrollte Liste und der Stresstest nach
  Tippen und Scrollen.
- **8 Bilder weichen nur in den schwankenden Bereichen ab** (Übersicht ×3: Messwerte;
  Komponenten ×2: Shimmer; Glas ×3: Animation) – **außerhalb davon 0 Pixel**.
- Die Korrektur der Scroll-Position ist bewusst sichtbar: Showcase „Listen“ nach 400 Frames wich
  in v0.1 um 10,9 % der Pixel vom Bild nach 60 Frames ab (Liste sprang an den Anfang), jetzt 0.

## Regressionsschutz in CI

`crates/velt-ui/tests/idle_frames.rs` zählt Ereignisse statt Zeit (deterministisch, auf allen
CI-Plattformen):

- Ein Frame ohne Änderung baut nicht neu, layoutet nicht neu, zeichnet dasselbe und alloziert
  **nichts** (zählender globaler Allokator, nur auf dem Test-Thread).
- Hover und Scrollen sind reine Paint-Frames.
- Eine echte Änderung baut genau einmal neu.
- `Element` wird nicht größer als 408 Byte (64 Bit; v0.1: 760, vor der Aufteilung 728):
  Builder-Ketten kopieren das Element bei jedem Aufruf (siehe „Element kleiner“).

Dazu Unit-Tests in `velt-ui` für die neuen Abkürzungen – jeweils gegen das Ergebnis ohne sie:

- `layout::tests::rebuild_reuses_layout_of_unchanged_subtrees`: ein unveränderter Rebuild fragt
  kein einziges Text-Layout ab, ein geänderter Titel genau eins; nach anderer Breite und nach
  neuen Schriften wird korrekt neu umbrochen.
- `ui::tests::layout_reuse_paints_like_a_fresh_ui`: nach Umbruch, Verschieben und eingeschobenen
  Kindern zeichnet der Rebuild exakt dieselbe Szene wie ein frisch aufgebautes `Ui`.
- `ui::tests::culling_long_lists_paints_the_same_scene`: lange Listen mit Binärsuche zeichnen
  exakt dieselbe Szene wie ohne.
- `state::tests::scroll_state_of_current_tree_survives_paint_only_frames`,
  `velt-text`: `held_layouts_survive_long_paint_only_phases`.
- `element::tests::common_builders_stay_inline`: häufige Builder (Fläche, Rahmen, Ecken,
  Innenabstand, Text) legen keine Box an; `element::tests::full_visual_round_trips`:
  `.visual(..)` gibt das ganze `Visual` verlustfrei zurück.

## Bilder: Auflösung statt 1000 px (Messung)

Stand vorher: `MAX_IMAGE_PX = 1000` stammte aus der Zeit des 1024²-Farbatlas; der Atlas ist
2048². Ein Foto mit 800 pt Breite braucht auf einem Retina-Display 1600 px, bekam aber 1000 px
und wurde hochskaliert. Jetzt: `MAX_IMAGE_PX = COLOR_ATLAS_SIZE − 4` (2044: Bild- und Regalrand je
2 px) **und** `fit_edge`: Stufe 0 passt allein ins Atlas-Budget eines Frames (die halbe Seite).
Eine größere Stufe 0 könnte nie gezeichnet werden – `paint_image` fiele auf die halbe Stufe
zurück, und die große läge nur im Speicher. SVG-Bytes werden unverändert höchstens 1000 px groß
gerastert.

```sh
VELT_BENCH_RUNS=9 cargo test --release -p velt-ui --lib image_pipeline_bench -- --ignored --nocapture
```

Synthetisches 4032×3024-Bild mit feiner Textur (Streifen + Rauschen: ungünstiger Fall), Median
aus 9 Läufen, Release-Build, Apple Silicon bei Load 50–60 – **die Zeiten zeigen nur die
Größenordnung**; Speicher und PSNR sind deterministisch.

| Obergrenze | Ergebnis | Verkleinern | Mips | Ausbluten | Cache je Bild | PSNR bei 1600×1200 |
|---:|---|---:|---:|---:|---:|---:|
| 1000 | 1000×750 | 26 ms | 1,6 ms | 0,4 ms | 3,8 MiB | 22,7 dB |
| 2046 | 2046×1535 | 35 ms | 7,3 ms | 1,9 ms | 16,0 MiB | 24,8 dB |

Zweite Messung (2026-12-10, Load ≈ 30, 7 Läufe) mit `fit_edge` und schnellem Pfad für deckende
Bilder (das synthetische Bild ist deckend):

| Obergrenze | Ergebnis | Verkleinern | Mips | Ausbluten | Cache je Bild | PSNR bei 1600×1200 |
|---:|---|---:|---:|---:|---:|---:|
| 1000 | 1000×750 | 18,6 ms | 1,4 ms | 0,3 ms | 3,8 MiB | 22,7 dB |
| 2044 (nur Kante) | 2044×1533 | 26,1 ms | 5,8 ms | 1,3 ms | 15,9 MiB | 25,5 dB* |
| `fit_edge` = 1665 | 1665×1249 | 23,2 ms | 3,9 ms | 0,9 ms | 10,6 MiB | 24,7 dB |

\* nur theoretisch: 2044×1533 passt nicht ins Atlas-Budget eines Frames, gezeichnet würde die
halbe Stufe (1022×766). `fit_edge` ist die schärfste Stufe, die wirklich auf den Bildschirm kommt.

PSNR: Anzeige mit 1600×1200 px (bilinear, wie die GPU) gegen dieselbe Fläche direkt aus der
Quelle. Kosten gegenüber 1000 px: ≈ 2,8× Cache-Speicher und ≈ +40 % Dekodier-Zeit je großem
Foto; das Cache-Budget (256 MiB, LRU) bleibt die Grenze. Bilder bis 1000 px und Vorschaubilder
großer Fotos zahlen den Mehrpreis im Cache trotzdem (Stufe 0 bleibt im Speicher) – eine
Dekodiergröße je Anzeigegröße wäre der nächste Schritt. Nicht gemessen: GPU-Upload und
Frame-Zeit mit großen Bildern.

## Element kleiner, Allokationen des Baums (Messung)

Stand vorher: jede Builder-Methode nimmt das `Element` per Wert und gibt es zurück. LLVM setzt die
Methoden inline ein, lässt zwischen den Zwischenwerten aber Kopien stehen – eine Listenzeile der
Stressszene kopierte das 728-Byte-Element 17-mal, `memmove` war 42 % der Build-Phase. Jetzt liegt
im Element nur noch, was fast jedes Element setzt; der Rest liegt hinter je einer `Option<Box<_>>`,
die erst der Builder anlegt, der sie braucht:

| Teil | direkt im Element | hinter einer Box (nur wenn gesetzt) |
|---|---|---|
| Aussehen | Vollton-Fläche, Rahmen, Ecken, Glättung, Deckkraft, Textfarbe (88 Byte) | Verlauf, Schatten, Ring, Glas, Skalierung, Versatz, Feder, Layout-Animation, Erscheinen, Effekt (204 Byte) |
| Layout-Stil | Richtung, Breite, Höhe, Innenabstand, `gap`, `grow`, Ausrichtung, `hidden`, `wrap` (56 statt 132 Byte) | Mindest-/Höchstmaße, Außenabstand, `auto`-Margins, `row_gap`, absolute Lage, Seitenverhältnis, Raster (`LayoutRare`, 88 Byte) |
| Messungen | – | Mess-Cache (68 Byte): entsteht beim ersten Messen, wandert beim Rebuild ins neue Element und wird bei Änderung geleert weiterbenutzt (kein `malloc`/`free` je Rebuild) |
| Inhalt | Container, Text, Icon (`Kind` 80 statt 96 Byte) | Eingabefeld, Bild (je 88 Byte) |

`size_of::<Element>()` (64 Bit): **728 → 544 → 408 Byte** (`ea975e6` Aussehen und Bewegung,
`d2fc43a` Layout-Stil, Messungen; `crates/velt-ui/tests/idle_frames.rs` hält die Grenze). Das
öffentliche `Visual` bleibt, wie es war: `.visual(|v| ..)`, Paint, Varianten und Devtools sehen über
`Element::full_visual()` weiter das ganze Visual. `LayoutStyle` hat die seltenen Felder an
`LayoutRare` abgegeben (`LayoutStyle::rare()`), siehe `docs/research/breaking-0.2.md`.

Nebenbefund: nach dem Aufteilen von `LayoutStyle` brauchten Paint-Frames 8–10 % mehr Instruktionen,
ohne dass sich an Paint etwas geändert hatte. Der Inliner setzte `GlyphAtlas::get_or_insert` (je
Glyphe und Frame) bei der neuen Aufteilung der Codegen-Einheiten nicht mehr in `draw_text` ein
(im Disassembly nachgesehen). Jetzt ist der Treffer `#[inline]` und das seltene Einfügen
`#[inline(never)]` (`bd3d061`); Paint hängt nicht mehr am Zufall des Inliners.

A/B vorher (`8caab50`) gegen jetzt: `scripts/bench.sh --ab -n 5`, Median, Release-Build, Apple
Silicon (M1 Air) bei Load 4,9–5,7.

| Szenario | Messwert | vorher | jetzt | Δ |
|---|---|---:|---:|---:|
| Stressszene, Rebuild in jedem Frame | Instruktionen/Frame | 38,24 Mio. | 30,93 Mio. | −19,1 % |
| | Takte/Frame | 13,20 Mio. | 9,30 Mio. | −29,6 % |
| | Frame-CPU p50 / p95 | 4,82 / 5,06 ms | 3,61 / 3,84 ms | −25 % / −24 % |
| | davon Build¹ p50 | 4,45 ms | 3,30 ms | −26 % |
| Stressszene, Tippen | Instruktionen/Frame | 38,74 Mio. | 31,50 Mio. | −18,7 % |
| | Takte/Frame | 13,16 Mio. | 8,93 Mio. | −32,2 % |
| | Frame-CPU p50 / p95 | 4,88 / 5,18 ms | 3,72 / 4,19 ms | −24 % / −19 % |
| Übersicht, Rebuild in jedem Frame | Instruktionen/Frame | 2,38 Mio. | 2,22 Mio. | −6,7 % |
| | Frame-CPU p50 / p95 | 0,40 / 0,70 ms | 0,34 / 0,55 ms | −16 % / −21 % |
| Stressszene, nur Paint | Instruktionen/Frame | 1,76 Mio. | 1,62 Mio. | −7,8 % |
| Übersicht, nur Paint | Instruktionen/Frame | 1,26 Mio. | 1,21 Mio. | −4,2 %² |
| Stressszene, Scrollen | Instruktionen/Frame | 3,13 Mio. | 2,99 Mio. | −4,7 %³ |
| Erster Tastendruck nach 700 Paint-Frames | längster Frame (Wanduhr) | 17,1 ms | 9,2 ms | −46 %⁴ |
| Speicher (Stressszene) | RSS nur Paint / mit Rebuild | 54,4 / 74,5 MB | 47,0 / 58,8 MB | −14 % / −21 % |
| | Footprint nur Paint / mit Rebuild | 88,5 / 90,9 MB | 81,1 / 92,9 MB | −8 % / +2 %⁵ |

¹ View bauen, Text-Stile auflösen, Layout übernehmen, alten Baum abräumen.
² Paint-Instruktionen der Übersicht streuen zwischen Läufen desselben Binaries um bis zu ±12 %.
³ Das Szenario misst zum großen Teil den Bench-Treiber: jeder Scroll-Schritt sucht über die
Devtools (`scroll x y`) den sichtbaren Scroll-Container und läuft dazu durch alle 16.000 Elemente.
Die Takte streuen hier stark (Einzelläufe vorher 3,9–4,2, jetzt 3,9–4,9 Mio.).
⁴ Ein einzelner Frame je Lauf, streut stark (Zwischenmessung nach dem ersten Schritt: 10,0 → 8,0 ms).
⁵ Nicht untersucht; der Footprint zählt auch Seiten, die der Allokator nach dem Abräumen behält.

Bildgleichheit (`scripts/bench-shots.sh` vorher gegen jetzt, Exit 0): 19 von 27 Bildern
pixelgleich, 8 weichen nur in den schwankenden Bereichen ab (Übersicht ×4, Komponenten ×1, Glas
×3) – außerhalb davon 0 Pixel.

Profil der Stressszene beim Voll-Rebuild danach: View bauen 52 % (davon `memmove` 31 % statt 42 %,
`malloc` ≈ 15 %), Layout übernehmen und alten Baum abräumen 30 % (davon ≈ 30 % `free`, 12 %
`memcmp`), Text-Stile auflösen 14 %, Zeichnen 4 %.

**Gemessen und nicht übernommen** – jeweils zurückgenommen:

| Versuch | Wirkung (Median, A/B) |
|---|---|
| **`Element` als Box um seinen Inhalt** (8 Byte; Builder-Ketten verschieben nur noch einen Zeiger) | gegen 408 Byte inline: Instruktionen +3,8 % / +4,3 % (Rebuild / Tippen), Takte −5,3 % / −4,3 % (7 Läufe, Load ≈ 5). Ein `malloc` und ein `free` je Element kosten mehr, als die kürzeren Kopien sparen. |
| **Pool für die Knoten** (auf der Box: der abgeräumte Baum gibt seine Knoten an den nächsten Build; einmal sicher mit leerem Element, einmal mit `drop_in_place` + `Box::write`) | Instruktionen −11…13 %, Takte aber +18…28 % (Fassung mit `unsafe`: 7 Läufe, jeder in dieselbe Richtung) |
| **Pool für Kinder-Vektoren** (der alte Baum gibt seine Kinder-Vektoren nach Größenklassen an `child()`/`children()` zurück) | gegen jetzt: Instruktionen −2,2 % / −2,1 %, Takte +1,5 % / +7,5 %, Frame-CPU p50 +4,6 % / +6,4 % (5 Läufe, Load 5–7) |

Beide Pools sparen Instruktionen und kosten trotzdem Zeit. Vermutlich liegt Speicher aus dem Pool
in der Reihenfolge des Abräumens verstreut, während frischer Speicher vom Allokator (macOS:
xzone-Malloc mit Thread-Caches) dichter liegt. Eine Arena je Build würde das umgehen, verlangt aber
Lebensdauern oder `unsafe` im ganzen Baum – für noch rund 17 % Allokationskosten im
Rebuild-Frame nicht einfach und sicher genug.

## Was noch offen ist

Nach erwartetem Gewinn und Aufwand sortiert; die Schätzungen beruhen auf den Profilen der
Stressszene (`sample` auf `cargo build --profile profiling`) und sind nicht gemessen.

1. **Glyphen beim Zeichnen.** In Scroll- und Animations-Frames ist Paint die Hälfte bis zwei
   Drittel der CPU-Zeit (Stress-Scrollen: 0,22 von 0,34 ms). Je Glyphe und Frame entstehen ein
   `CacheKey` und ein Atlas-Lookup (zusammen rund 45 % der Paint-Phase in textlastigen Szenen).
   Ein Cache der Atlas-Einträge je Text-Layout und Subpixel-Lage spart das meiste davon – er muss
   aber exakt dieselben Subpixel-Bins treffen wie cosmic-text, sonst ändern sich Pixel
   (`scripts/bench-shots.sh` prüft das). Erwartet: Paint −30 %, Scroll-Frames −15…20 %.
2. **Text-Stile nur für Geändertes auflösen.** `resolve_text` läuft vor der Layout-Übernahme
   über den ganzen neuen Baum (14 % des Rebuild-Frames), weil `reuse_layout` die aufgelösten
   Stile vergleicht. Vergleicht die Übernahme stattdessen die eigenen Text-Eigenschaften plus
   die geerbten des Elternelements, muss nur noch Geändertes aufgelöst werden – in einem
   gemeinsamen Durchgang. Erwartet: −10…13 % im Rebuild-Frame.
3. **Element weiter verkleinern.** `memmove` ist noch 31 % des Builds. Im Element liegen noch
   das Aussehen (88 Byte, vor allem Farben und Ecken), die Text-Eigenschaften (44 Byte, die die
   meisten Container nicht setzen) und `Kind` (80 Byte, Text inline). 728 → 408 Byte brachten
   je 100 Byte etwa −5…7 % Instruktionen im Rebuild-Frame; jede neue Box kostet aber ein
   `malloc` bei den Elementen, die sie brauchen (siehe „Element als Box“ oben).
   Erwartet bei ≈ 300 Byte: −5…8 %.
4. **Layout-Übernahme auch bei verschobenen Kindern.** `reuse_layout` vergleicht Kinder nach
   Index: wird oben eine Zeile eingefügt oder eine Liste gefiltert, wird alles dahinter neu
   vermessen. Abgleich über `key` (und Präfix/Suffix bei Kindern ohne Schlüssel) wie in React:
   beim Filtern großer Listen fällt das Layout auf das Niveau eines unveränderten Rebuilds
   (Stressszene: 4 ms → < 0,1 ms je Frame).
5. **Start.** Den größten Teil bis zum ersten Frame verbringt das System in
   `EventLoop::build` und `create_window` (unter Last je bis zu 1 s); Velts eigener erster Frame
   dauert rund 30 ms. Den View schon bauen und layouten, während das Fenster entsteht:
   −10…20 ms.
6. **Release-Profil für Apps.** `lto = "fat"`, `codegen-units = 1` bringt typischerweise
   −5…10 % CPU und kleinere Binaries, verlängert aber jeden Release-Build deutlich. Im
   Workspace-Profil wirkt es nur auf die Beispiele – sinnvoller als Empfehlung in der
   App-Dokumentation.
