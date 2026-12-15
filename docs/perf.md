# Performance – Messmethode und Stand (v0.3)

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
| `stress-insert` | dito, jedes Zeichen setzt eine neue Zeile oben in die Liste (Zeilen ohne Schlüssel) |
| `stress-filter` | dito, jedes Zeichen blendet jede dritte Zeile aus bzw. wieder ein (Zeilen mit Schlüssel) |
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
`EventLoop::build` und `create_window`, nicht Velt (siehe „Start bis zum ersten Frame“).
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
- `Element` wird nicht größer als 384 Byte (64 Bit; v0.1: 760, vor der Aufteilung 728, in der 0.3-Runde 408 → 384):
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

## Tempo-Runde 2026-12-10 gesamt (Messung)

Alle Maßnahmen dieses Tages zusammen: Stand vor der Runde (`8caab50`) gegen `main` mit
Glyphen-Cache, kleinerem `Element` und Start-Überlappung (`0ae473c`). `scripts/bench.sh --ab -n 7
--no-rss`, verschränkt, Release-Profil (nicht `dist`), M1 Air, Load beim Start 30–40, am Ende 4.

| Szenario | Instruktionen/Frame | Takte/Frame | Frame-CPU p50 | Paint p50 |
|---|---:|---:|---:|---:|
| Übersicht, nur Paint | 1,28 → 1,01 Mio. (−21 %) | −27 % | 0,209 → 0,125 ms (−40 %) | −62 % |
| Übersicht, Rebuild je Frame | 2,36 → 2,07 Mio. (−12 %) | −21 % | 0,369 → 0,286 ms (−23 %) | −60 % |
| Stressszene, nur Paint | 1,76 → 1,08 Mio. (−39 %) | −37 % | 0,362 → 0,128 ms (−65 %) | −82 % |
| Stressszene, Rebuild je Frame | 38,3 → 30,5 Mio. (−20 %) | −35 % | 4,79 → 3,64 ms (−24 %) | −71 % |
| Stressszene, Tippen | 39,1 → 31,1 Mio. (−20 %) | −31 % | 4,85 → 3,59 ms (−26 %) | −65 % |
| Stressszene, Scrollen | 3,13 → 2,49 Mio. (−21 %) | ±0 % | 0,697 → 0,233 ms (−67 %) | −80 % |
| Längster Frame nach 700 Paint-Frames | – | – | 16,9 → 11,0 ms (−35 %) | – |

Start bis zum sichtbaren Frame unverändert (Hello 106,1 → 105,4 ms, Showcase 105,1 → 105,4 ms,
Stress 127,7 → 132,0 ms im Median; p95 streut um ±8 %) – auf macOS bestimmt AppKit den Start.
Footprint beim ersten Frame der Stressszene 92,3 → 85,5 MB (−7 %). Binaries im Release-Profil
+0,6…1,4 %; mit `--profile dist` 15–18 % kleiner (siehe „Release-Profil für Apps“).

## Glyphen beim Zeichnen (Messung)

Stand vorher: `draw_text` baute für jede Glyphe jedes Texts in jedem Frame einen `CacheKey`
(cosmic-text: Lage per `mul_add`, zwei Subpixel-Bins) und schlug ihn im Atlas nach (FxHash über
den Schlüssel, Hash-Tabelle). Profil der Stressszene, nur Paint (`sample`, `profiling`-Build):
85 % der Paint-Samples lagen in `draw_text`, knapp zwei Drittel der Paint-Phase entfielen auf
Schlüssel und Nachschlagen, 18 % auf das Schreiben der Instanz.

Jetzt merkt sich jedes `TextLayout` je Glyphe den Atlas-Eintrag, die Subpixel-Bins, für die er
gilt, und die Pixel-Lage beim letzten Zeichnen – dazu Skalierung, Ursprung und Atlas-Generation
(`TextLayout::draw_glyphs` in velt-text, aufgerufen aus `paint::draw_text`):

| Fall | Arbeit je Glyphe |
|---|---|
| gleicher Ursprung, oder nur ganzzahlig senkrecht verschoben (Scrollen) und keine Glyphe mit eigenem y-Versatz | Lage aus dem Cache + Instanz – kein `CacheKey`, kein Nachschlagen |
| sonst (waagerecht verschoben, Diakritika mit y-Versatz, gebrochener Ursprung) | `CacheKey` wie bisher von cosmic-text; den Atlas fragt nur eine Glyphe, deren Bin sich geändert hat |
| erstes Zeichnen, andere Skalierung, neue Atlas-Generation | wie bisher; das Ergebnis wird gespeichert |

Warum das dieselben Pixel ergibt: Die Bins kommen immer aus cosmic-text selbst
(`LayoutGlyph::physical`); der Cache spart nur, wo das Ergebnis nachweislich gleich ist. x: nur
bei bitgleichem Ursprung (dieselbe Rechnung). y: cosmic-text rechnet
`trunc((y − y_offset).mul_add(s, oy))` – ist `y − y_offset` für alle Glyphen 0 und `oy`
ganzzahlig, ist das genau `oy`, Bin `Zero`. Eine naive Verschiebung („Lage + Δ, Bin bleibt“)
wäre falsch: `mul_add(s, ox)` rundet je nach `ox` anders und trifft bei großen Koordinaten
andere Bins – der Unit-Test hat genau diese Variante gefangen.

Den Cache macht `GlyphAtlas::generation` (velt-render) ungültig: über alle Atlanten eindeutig,
neu beim Leeren und sobald ein Eintrag keinen Platz fand (dessen `None` gilt nur bis zum Leeren).
Speicher: 48 Byte je Glyphe eines gezeichneten Layouts; gleiche Texte teilen sich Layout und
Cache. Stressszene, nur Paint: Footprint +0,4 MB (86,4 → 86,8 MB, Median aus 7 Läufen).

`scripts/bench.sh --ab <vorher> <nachher> -n 7`, verschränkt, Release-Build, M1 Air bei
Load 5,6–8,8 (für diese Maschine ruhig):

| Szenario | Messwert | vorher | nachher | Δ |
|---|---|---:|---:|---:|
| Stressszene, nur Paint | Paint p50 | 0,245 ms | 0,048 ms | −80 % |
| | Frame-CPU p50 / p95 | 0,319 / 0,430 ms | 0,128 / 0,197 ms | −60 % / −54 % |
| | Instruktionen/Frame | 1,74 Mio. | 1,07 Mio. | −38 % |
| Stressszene, Scrollen | Paint p50 | 0,228 ms | 0,047 ms | −79 % |
| | Frame-CPU p50 / p95 | 0,335 / 0,712 ms | 0,162 / 0,526 ms | −52 % / −26 % |
| | Instruktionen/Schritt¹ | 3,10 Mio. | 2,45 Mio. | −21 % |
| Übersicht, nur Paint | Paint p50 | 0,086 ms | 0,033 ms | −62 % |
| | Frame-CPU p50 / p95 | 0,155 / 0,278 ms | 0,095 / 0,141 ms | −39 % / −49 % |
| | Instruktionen/Frame | 1,22 Mio. | 1,04 Mio. | −15 % |
| Übersicht, Rebuild in jedem Frame | Paint p50 | 0,101 ms | 0,039 ms | −61 % |
| | Frame-CPU p50 | 0,345 ms | 0,253 ms | −27 % |
| Stressszene, Rebuild in jedem Frame | Paint p50 | 0,195 ms | 0,056 ms | −71 % |
| | Frame-CPU p50 / Instruktionen | 4,71 ms / 38,0 Mio. | 4,76 ms / 37,4 Mio. | im Rauschen² |
| Stressszene, Tippen | Paint p50 | 0,207 ms | 0,082 ms | −60 % |
| | Frame-CPU p50 / p95 | 4,84 / 5,47 ms | 4,73 / 5,09 ms | −2 % / −7 % |
| Erster Tastendruck nach 700 Paint-Frames (n = 15) | längster Frame (CPU) | 10,7 ms | 10,7 ms | ±0 |

¹ Ganzer Prozess je Scroll-Schritt, also auch der Script-Schritt selbst (`scroll` sucht sein Ziel
im ganzen Baum). Der absolute Gewinn (−0,65 Mio.) ist derselbe wie beim reinen Paint (−0,67 Mio.).
² Build und Layout-Übernahme dominieren diesen Frame (siehe „Element kleiner“, „Verschobene Kinder, Text-Stile, Effekte“ und „Was noch offen ist“, Punkt 2).

Gegenprobe unter starker Last (Load 32–41, n = 5): Paint −41 / −63 / −62 %, Frame-CPU p50
−18 / −34 / −32 %, Instruktionen −21 / −36 / −18 % (Übersicht / Stressszene / Scrollen). Im
Fenster (`VELT_BENCH=3`, je dreimal verschränkt, Load 18–30): Stressszene Paint p50
244–249 → 67–71 µs, Frame-CPU p50 661–671 → 502–503 µs; Showcase-Übersicht Paint p50
158–159 → 79–82 µs, Frame-CPU p50 578–589 → 502–510 µs. Takte je Frame streuen in beiden
Richtungen (Scrollen +7 % bzw. −7 %) – sie hängen am Kerntyp. Erwartet waren Paint −30 % und
Scroll-Frames −15…20 %; das Profil danach zeigt `draw_text` bei 46 % statt 85 % der
Paint-Samples, fast nur noch das Schreiben der 160-Byte-Instanz (`CacheKey::new`: 3 statt
97 Samples).

Bildgleichheit (`scripts/bench-shots.sh`, Exit 0): 17 von 27 Bildern Bit für Bit gleich (jeder
Kanal), die übrigen 10 sind die uhrabhängigen Seiten (Übersicht ×4, Komponenten ×3, Glas ×3) – dort
liegen alle Abweichungen in Bereichen, die schon zwischen zwei Läufen desselben Binaries schwanken.

Tests: `velt-text` `cached_glyph_placement_matches_cosmic_text_at_fractional_offsets` (Glyphe für
Glyphe gegen den Weg ohne Cache: sechs Skalierungen von 1 bis 3, gebrochene, negative und sehr
große Ursprünge, ein Layout mit y-Versatz je Glyphe; Scrollen fragt den Atlas nicht) und
`glyph_cache_invalidates_with_the_atlas_generation` (neue Generation oder Skalierung löst alles
neu auf, ein abgebrochenes Füllen gilt nicht); `velt-render`
`generation_changes_exactly_when_entries_become_invalid`; `velt-ui/tests/glyph_cache.rs`: ein `Ui`
mit Cache zeichnet bei Scrollen, Hover-Versatz und Skalier-Animation (Skalierung 1,5) jede Glyphe
genau wie eines, dessen Atlas vor jedem Frame geleert wird, und löst nach dem Leeren alles neu auf.

## Start bis zum ersten Frame (Messung)

Gemessen wird von Prozessstart (inkl. dyld) bis das Fenster mit dem ersten präsentierten Frame
sichtbar wird (`VELT_BENCH_STARTUP=1`: `process_ms`; `run_ms` zählt ab `App::run`). Die Phasen
kommen aus `VELT_TRACE=1`. Das Fenster wird wie bisher erst nach dem ersten präsentierten Frame
sichtbar: kein weißer oder schwarzer Blitz, das erste Bild ist die echte Oberfläche.

```sh
scripts/bench.sh --ab <A> <B> -n 30 --only startup-hello,startup-showcase,startup-stress --no-rss
VELT_TRACE=1 VELT_BENCH_STARTUP=1 target/release/hello     # Phasen einzeln
```

### Wohin die Zeit geht

Median aus 20 verschränkten Läufen mit `VELT_TRACE=1` (die Ausgabe kostet selbst, die absoluten
Werte liegen über den ungetraceten unten), Release, Apple Silicon, macOS 27, Load 6–8. „vorher“
= Stand vor dieser Arbeit, „nachher“ = jetzt. Alle Werte in ms.

| Phase (Haupt-Thread) | Hello vorher | nachher | Showcase vorher | nachher | Stress vorher | nachher |
|---|---:|---:|---:|---:|---:|---:|
| `EventLoop::build` (NSApplication) | 46,7 | 54,2 | 48,7 | 56,1 | 48,7 | 57,1 |
| `create_window` (NSWindow) | 51,8 | 44,3 | 54,0 | 46,8 | 54,5 | 45,8 |
| erster Frame: Build, Layout, Paint (CPU) | 6,1¹ | 1,6 | 18,0¹ | 7,7 | 48,5¹ | 40,5 |
| erster Frame: Surface, Submit, Present | ¹ | 3,0 | ¹ | 3,5 | ¹ | 3,6 |
| `set_visible` | 5,3 | 5,9 | 5,8 | 5,2 | 5,5 | 5,7 |
| **`run_ms`** | 110,0 | 109,2 | 127,1 | 120,8 | 157,3 | 155,2 |
| **`process_ms`** (dazu dyld und `main`) | 120,0 | 119,2 | 138,3 | 131,7 | 168,4 | 165,9 |

¹ vorher eine Phase: Surface, Erscheinungsbild, Build, Layout, Paint und GPU zusammen.

Nebenläufig (nachher, Zeitpunkt seit `App::run`): Schriften fertig nach 1,9 ms, aufgewärmt nach
3,8 ms; wgpu-Adapter und -Gerät nach 30 ms, Renderer mit UI-Pipeline nach 32 ms – lange bevor das
Fenster nach ≈ 100 ms steht. Die Effekt- und Blur-Pipelines kompilieren parallel auf einem
eigenen Thread.

**Fazit:** Gut 85 % der Zeit bis zum ersten Frame sind AppKit auf dem Haupt-Thread (NSApplication
und NSWindow zusammen ≈ 100 ms bei Load 6; im Profil vor allem Frameworks, die AppKit erst beim
ersten Gebrauch lädt – SwiftUI für die Fensterknöpfe, AppIntents, Writing Tools, ViewBridge –
und deren Initialisierung). Velts eigener Anteil am ersten Frame ist 4,6 ms (Hello), 11 ms
(Showcase) und 44 ms (Stress, ≈ 16.000 Elemente).

### Vorher / nachher (ohne Trace)

Verschränkt, 30 Läufe je Variante, Load 5,3–5,8:

| Start → sichtbarer Frame | vorher p50 / p90 | nachher p50 / p90 | Δ p50 |
|---|---:|---:|---:|
| Hello | 94,5 / 95,9 ms | **90,0 / 93,7 ms** | −4,8 % |
| Showcase-Übersicht | 103,5 / 108,1 ms | **96,8 / 99,0 ms** | −6,5 % |
| Stresstest | 155,8 / 163,0 ms | 150,9 / 162,5 ms | −3,1 % |

`scripts/bench.sh --ab -n 15` unter Last (Load 16–18): Hello 160,4 → 154,9 ms (p90 166,6 →
162,8), Showcase 178,6 → 166,9 ms (p90 192,1 → 185,2), Stress 220,5 → 214,3 ms (p90 232,7 →
234,3). Ein Showcase-Lauf mit 508 ms war der erste Start des neuen Binaries (dyld/Gatekeeper
354 ms vor `main`, `run_ms` normal); `bench.sh` wärmt die Showcase seitdem vor der Messung auf.
Footprint beim ersten Frame ±0,5 MB, Binary +0,06 MB. `scripts/bench-shots.sh`: identisch
(zweiter Lauf 0 abweichende Pixel außerhalb der Uhr-abhängigen Bereiche).

**Nachtrag:** Diese Messungen enthalten noch das Framework-Vorladen unter macOS (Hello
−3,6…−4,5 ms), das vor dem Merge herausgenommen wurde (siehe Tabelle der Maßnahmen). Ohne es
bleibt auf dem Mac nur ein kleiner Gewinn (Hello ≈ −1 ms, Showcase ≈ −4 ms, geschätzt aus beiden
Serien, nicht neu gemessen); der Nutzen der übrigen Maßnahmen liegt vor allem bei Windows und Linux
(Shader-Übersetzung und Schriftenordner abseits des kritischen Pfads). Neu messen auf ruhiger
Maschine, dazu Velt Check auf Windows (`process_to_first_frame_ms`).

Ziel „unter 100 ms bei warmem OS-Cache“: Hello und Showcase erreichen es auf einer ruhigen
Maschine (Hello lag schon vorher bei 94,5 ms p50); unter Last nicht – die AppKit-Phasen wachsen
mit der Last.

### Was gemacht wurde

| Maßnahme | Wirkung |
|---|---|
| **Erster Frame vor dem Warten auf die GPU.** Nach `create_window` baut, layoutet und zeichnet der Haupt-Thread den ersten Frame (in einen eigenen Glyphen-Atlas), erst danach wartet er auf den GPU-Thread und präsentiert. Auf macOS ist der GPU-Thread längst fertig; unter Windows (DX12, FXC/DXC) und Linux (Vulkan), wo Gerät und Shader länger brauchen können als das Fenster, überlappt der CPU-Frame damit. | macOS: Reihenfolge, kein messbarer Gewinn allein |
| **Pipelines vom kritischen Pfad.** `Renderer::new_warm` startet die Effekt- und Blur-Pipelines auf einem eigenen Thread, während der GPU-Thread die UI-Pipeline baut. Vorher kompilierte die Blur-Pipeline beim ersten Glas-Element auf dem Haupt-Thread, die Effekt-Pipeline erst nach dem ersten Frame. | erster Frame Showcase 18,0 → 11,2 ms (zusammen mit den beiden nächsten Zeilen) |
| **Schriften vorwärmen.** Der Schrift-Thread setzt und rastert nach dem Laden je einen Mustertext in Sans 400–700 und Mono (cosmic-text-Caches, Font-Matching), danach wird der Glyphen-Cache geleert – sichtbar ändert sich nichts (Test `warm_up_changes_nothing_visible`). | CPU-Teil erster Frame −0,6…0,8 ms |
| **Atlas-Uploads zusammengelegt.** Benachbarte Glyphen einer Regalzeile gehen in einem `write_texture` hoch statt einzeln – jeder Aufruf legte einen eigenen Staging-Puffer an. Jeder Slot reserviert seine Spalte über die ganze Zeilenhöhe, das zusammengelegte Rechteck berührt also nur eigene Pixel (Test gegen eine CPU-Leinwand mit 600 Zufallsglyphen). | erster Frame, ebenso nach Schrift- oder Größenwechsel |
| **Windows: nur die Schriften, die Velt wählt.** Statt des ganzen Fonts-Ordners (oft > 1.000 Dateien) lädt der Start nur die Familien, die `Families::resolve` nimmt (Segoe UI, Cascadia, Consolas, Georgia, Nunito); die volle Datenbank folgt im Hintergrund, wie auf macOS. | nicht gemessen (kein Windows-Rechner) |
| **macOS: Frameworks vorladen – gemessen, verworfen.** Ein Hintergrund-Thread lud per `dlopen` die sieben Frameworks vor, die AppKit sonst während `EventLoop::build`/`create_window` nachlädt (SwiftUI, AppIntents, ViewBridge, WritingToolsUI …). Herausgenommen: der Gewinn liegt knapp über dem Rauschen, dafür stünden feste Pfade zu privaten Apple-Frameworks im Binary (Prüfung im Mac App Store, Bruch mit neuen macOS-Versionen) und fremder Framework-Code liefe auf einem Nebenthread. | Hello −3,6 / −4,5 ms, Showcase +0,5 / −2,3 ms – nicht übernommen |

Nicht möglich: den View *während* `create_window` bauen. Auf macOS laufen beide auf dem
Haupt-Thread (AppKit verlangt ihn, Signale sind `!Send`), und der View braucht Größe,
Skalierung und Fenster-Metriken, die erst mit dem Fenster feststehen.

### Release-Profil für Apps (Messung)

Dieselben Quellen, drei Profile; Größe gestrippt, Start verschränkt (30 Läufe, Load 5,4–6,3),
Instruktionen je Frame mit `scripts/bench.sh --ab -n 5` gegen `release`:

| | `release` (thin, 4 CGU) | `dist` (fat, 1 CGU) | `dist` + `opt-level = "s"` |
|---|---:|---:|---:|
| Binary Hello / Showcase / Bench-App | 10,19 / 12,46 / 10,51 MB | 8,35 / 10,59 / 8,70 MB (−15…18 %) | 6,87 / 8,48 / 7,11 MB (−32 %) |
| Instruktionen/Frame Übersicht / Stress-Rebuild / Tippen | 1,25 / 38,5 / 39,1 Mio. | −9,0 / −7,9 / −7,6 % | +10,8 / +15,5 / +15,0 % |
| Frame-CPU p50 Übersicht / Stress-Rebuild / Tippen | 0,136 / 6,35 / 6,21 ms | −16 / −3 / −5 % | streut, eher langsamer |
| Start p50 Hello / Showcase / Stress | 89,5 / 97,2 / 120,8 ms | 88,9 / 96,5 / 119,6 ms | 89,7 / 97,5 / 124,5 ms |
| Neubau nach Änderung an `hello` (3 Jobs, Load 7–8) | 46 s | 138 s | – |

Der Start ändert sich nicht (er hängt an AppKit), Größe und Frame-Kosten deutlich – aber jeder
Neubau verlinkt das ganze Programm in einer Einheit. Deshalb bleibt `release` schnell, und
`velt new` legt zusätzlich `[profile.dist]` an (`inherits = "release"`, `lto = "fat"`,
`codegen-units = 1`); `velt bundle`/`velt install` bauen damit, sobald die Wurzel-Cargo.toml es
definiert, sonst wie bisher mit `--release`. Der Workspace hier hat dasselbe Profil.
`opt-level = "s"` bleibt eine Option für Apps, bei denen die Downloadgröße zählt.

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

`size_of::<Element>()` (64 Bit): **728 → 544 → 408 → 384 Byte** (`ea975e6` Aussehen und Bewegung,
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

## Verschobene Kinder, Text-Stile, Effekte (Messung)

Stand vorher: der Commit mit den neuen Szenarien `stress-insert` und `stress-filter` (`9ff47d8`),
nachher dieser Stand – beide gemessen vor dem Rebase auf den `main` vom 2026-12-11. `scripts/bench.sh --ab -n 7 --no-rss`, verschränkt, Release-Profil, M1 Air, Load
beim Start 30, am Ende 7. Neue Szenarien: je Zeichen im Suchfeld eine neue Zeile oben in der
2.000-Zeilen-Liste, ohne Schlüssel (`stress-insert`), bzw. jede dritte Zeile aus- und wieder
eingeblendet, mit Schlüssel (`stress-filter`).

| Szenario | Instruktionen/Frame | Takte/Frame | Frame-CPU p50 | Layout p50 |
|---|---:|---:|---:|---:|
| Stressszene, Zeile oben einfügen | 44,39 → 40,55 Mio. (−8,7 %) | −12,0 % | 4,50 → 4,18 ms (−7,1 %) | 1,203 → 0,677 ms (−44 %) |
| Stressszene, Filtern | 37,03 → 36,49 Mio. (−1,5 %) | −9,4 % | 4,14 → 3,77 ms (−8,8 %) | 0,911 → 0,533 ms (−42 %) |
| Stressszene, Rebuild je Frame | 30,50 → 30,90 Mio. (+1,3 %)¹ | −1,4 % | 3,36 → 3,27 ms (−2,9 %) | 0,005 ms (±0) |
| Stressszene, Tippen | 30,98 → 31,41 Mio. (+1,4 %)¹ | +1,9 % | 3,48 → 3,28 ms (−5,7 %) | 0,042 → 0,041 ms |
| Übersicht, Rebuild je Frame | 2,11 → 1,97 Mio. (−6,4 %)² | −0,5 % | 0,279 → 0,264 ms (−5,4 %) | −5 % |
| Übersicht, nur Paint | 1,04 → 0,99 Mio. (−4,8 %)² | +9,6 % | 0,127 → 0,123 ms (−3,1 %) | – |
| Stressszene, nur Paint | 1,12 → 1,11 Mio. (−0,4 %) | +22 %³ | 0,120 → 0,123 ms (+2,5 %) | – |

¹ Die Einzelläufe überlappen fast: vorher 29,9–30,7, nachher 30,6–31,1 Mio. Der Abgleich nach
Schlüssel kostet im unveränderten Baum je Element einen Schlüsselvergleich mehr.
² Weniger Draw-Calls: die Übersicht zeichnet 5 statt 11 (Schatten der Karten, siehe unten).
³ Takte streuen bei Paint-Frames stark mit dem Kerntyp (Einzelläufe ±30 %).

Velt Check, Szene `effects` (Verläufe, `shadow_lg`, Glas, 1280 × 720, Metal auf dem M1, Release),
drei Prozesse je Variante verschränkt mit je fünf Messungen à 90 Frames, Median:

| `effects` | vorher | nachher | Δ |
|---|---:|---:|---:|
| Draw-Calls | 91 | 11 | −88 % |
| `Renderer::render` (CPU) | 172 µs | 142 µs | −17 % |
| bis zur Übergabe an die GPU | 0,184 ms | 0,155 ms | −16 % |
| Frame bis die GPU fertig ist | 2,06 ms | 2,05 ms | ±0 (GPU-gebunden) |

Die übrigen 11 Draw-Calls sind die Blur-Durchgänge des Glas-Panels. Die Szene `static` bleibt bei
einem Draw-Call (34 → 35 µs).

### Was gemacht wurde

| Maßnahme | Wirkung |
|---|---|
| **Layout-Übernahme nach Schlüssel.** `reuse_layout` ordnet die Kinder wie React zu: gleiche Anzahl und Schlüssel an gleicher Stelle wie bisher nach Index (inline), sonst (`reuse_moved`) zuerst die gleichen Enden, dazwischen nach `key`, Kinder ohne Schlüssel der Reihe nach. Ohne Schlüssel endet ein Ende am ersten ungleichen Paar; welches Ende zuerst kommt, entscheidet eine nur lesende Probe am ersten Kind (oben eingefügt oder unten angehängt). Die Zuordnung entscheidet nur, wie viel übernommen wird – jedes Paar wird weiter vollständig verglichen, `arrange` rechnet Lage und (ohne Schlüssel) Id neu. | Einfügen oben: Layout −44 %, Filtern: −42 % |
| **Text-Stile im selben Durchgang.** `reuse_layout` löst die Stile des neuen Baums Element für Element selbst auf (`resolve_node`), statt dass `resolve_text` vorher einmal über den ganzen Baum läuft; neue Kinder ohne Partner werden nur aufgelöst. | −1,5 % Instruktionen (Rebuild und Tippen), erwartet waren −10…13 % |
| **Gleicher Fall ohne Umweg.** Die erste Fassung ging für jedes Element durch die allgemeine Zuordnung: +3,6 % Instruktionen beim unveränderten Rebuild. Jetzt prüft eine kleine Schleife inline Index für Index und gibt erst ab dem ersten anderen Schlüssel ab. | −1,4 % gegenüber der ersten Fassung |
| **Effekte bündeln.** fx.wgsl baut auf ui.wgsl auf: die FX-Pipeline kann auch Flächen, Glyphen und Linien zeichnen, mit demselben Code. `compute_runs` gibt „ui“-Läufe mit höchstens 128 Instanzen zwischen zwei FX-Läufen an „fx“ – gleiche Reihenfolge, ein Draw-Call statt drei je Karte mit Schatten. Längere Strecken (Text) bleiben bei der schlanken „ui“-Pipeline. | `effects` 91 → 11 Draw-Calls, Übersicht 11 → 5 |

Warum die Text-Stile so wenig brachten: Der neue Baum liegt nach dem Build noch im Cache; die 14 %
im Profil waren die Arbeit selbst (`merge`, `to_style`, Zurückschreiben), nicht der zweite Lauf.
Nur Geändertes aufzulösen, hieße die eigenen Text-Eigenschaften neben den aufgelösten aufzuheben
(heute überschreibt `resolve_text` sie) – 44 Byte mehr je Element oder eine weitere Box. Nicht
gemacht.

**Gemessen bzw. geprüft und nicht übernommen:**

| Versuch | Warum nicht |
|---|---|
| **Instanzen umsortieren** (klassisches Batching: eine Instanz rückt zum letzten Lauf ihrer Pipeline vor, wenn sie nichts dazwischen überdeckt) | In `effects` (und überall mit `shadow_lg` im Raster) überdeckt jeder Schatten die Nachbarkarte: er reicht 30 pt über die Karte hinaus (σ = 11, Rand 3σ + 1, `spread` −4), der Abstand ist 18 pt. Am Körper der Nachbarkarte hat er noch ≈ 0,7/255 Deckkraft – umsortiert änderte sich das Bild. |
| **Schatten in die „ui“-Pipeline** | Nicht versucht: „ui“ bleibt bewusst schlank (Registerlast, Kompilierzeit beim Start); die Schatten kosten dort jeden Pixel jeder Fläche. |
| **`#[inline]` auf `resolve_node`** | Instruktionen +1,5 % / −1,1 % (Rebuild / Tippen, n = 3) – kein Unterschied, zurückgenommen. |
| **Verschobene Teilbäume nur verschieben** | Nicht exakt: `arrange` rechnet Kind-Positionen als `inner.y + pos`; ein verschobenes Kind auf `y_alt + Δ` zu setzen, rundet in f32 anders als `(y_neu + innen) + pos`. Bliebe nur mit Positionen relativ zum Elternelement (siehe unten, Punkt 1). |

Bildgleichheit: `scripts/bench-shots.sh` vorher gegen jetzt, Exit 0: 19 von 27 Bildern pixelgleich
(innerhalb 2/255), die übrigen sind die uhrabhängigen Seiten (Übersicht ×4, Glas ×3, Komponenten
mit Rebuild). Außerhalb der schwankenden Bereiche weichen nur die Übersicht (≈ 2.000 Pixel, 0,05 %)
und die Komponenten mit Rebuild (48 Pixel) ab: die Übersicht zeigt ihre eigenen Messwerte an –
„5 Draw-Calls“ statt „11 Draw-Calls“ –, bei den Komponenten sind es der Lade-Spinner und der
Shimmer der Platzhalter darunter (beide uhrabhängig, nur knapp außerhalb des erkannten Bereichs). Velt Check `effects`
in 2× gerendert und Pixel für Pixel verglichen: 1 von 3.686.400 Pixeln weicht um 1/255 in einem
Kanal ab (unter dem Glas-Panel) – die Flächen zwischen den Schatten zeichnet jetzt der Shader der
FX-Pipeline, der Compiler darf dort minimal anders runden; `static` ist bitgleich.

Tests: `layout::tests::reuse_follows_keys_and_shifted_ends` (zwölf Fälle – oben, unten, in der
Mitte eingefügt, herausgefiltert, umgedreht, vertauscht, mit und ohne Schlüssel, feste und
inhaltsabhängige Zeilenhöhe, Stile vorher oder im Durchgang aufgelöst: Ids und Rechtecke gleichen
einem frischen Layout, und bei fester Zeilenhöhe fragt der Rebuild höchstens die Text-Layouts der
neuen Zeilen ab), `ui::tests::moved_children_paint_like_a_fresh_ui_and_keep_focus_and_scroll`
(gescrollte Liste mit umbrechendem Text: nach jeder Umordnung exakt dieselben Instanzen wie ein
frisches `Ui`; Fokus, Eingabe und Scroll-Position bleiben beim Umordnen mit Schlüssel am Feld),
`velt-render` `short_ui_runs_between_effects_join_the_fx_run`.

Profil der Stressszene beim Filtern danach (`sample`, Profil `profiling`): View bauen 44 %,
Layout übernehmen samt Text-Stilen und Abräumen 31 %, `arrange` 20 % (fast nur die verschobenen
Zeilen), Rendern 4 %.

## Was noch offen ist

Nach erwartetem Gewinn und Aufwand sortiert; die Schätzungen beruhen auf den Profilen der
Stressszene (`sample` auf `cargo build --profile profiling`) und sind nicht gemessen. Erledigt
(Messungen oben): Glyphen beim Zeichnen, `Element` 728 → 408 Byte, Start-Überlappung,
Release-Profil `dist`, Layout-Übernahme bei verschobenen Kindern, Text-Stile im Durchgang der
Übernahme, Effekte bündeln; gemessen und verworfen: Pools/Arena für die Allokationen des Baums,
Instanzen umsortieren.

1. **Verschobene Teilbäume nur verschieben.** Nach Einfügen oder Filtern übernimmt die Liste jetzt
   alle Messungen, aber `arrange` legt jede verschobene Zeile samt Kindern neu an (Filtern: 20 %
   des Frames, Layout 0,53 ms statt 0,005 ms beim unveränderten Rebuild). Ein verschobener,
   gleich großer Teilbaum ließe sich in einem Lauf verschieben – exakt aber nur, wenn die Lage
   relativ zum Elternelement gespeichert ist (siehe „Gemessen bzw. geprüft“ oben). Erwartet:
   Filtern/Einfügen −10…15 % je Frame.
2. **Element weiter verkleinern.** `memmove` ist noch 31 % des Builds. Im Element liegen noch
   das Aussehen (88 Byte, vor allem Farben und Ecken), die Text-Eigenschaften (44 Byte, die die
   meisten Container nicht setzen) und `Kind` (80 Byte, Text inline). 728 → 408 Byte brachten
   je 100 Byte etwa −5…7 % Instruktionen im Rebuild-Frame; jede neue Box kostet aber ein
   `malloc` bei den Elementen, die sie brauchen (siehe „Element als Box“ oben).
   Erwartet bei ≈ 300 Byte: −5…8 %.
3. **Kleinere Glyphen-Instanzen.** In Paint-Frames bleibt nach dem Glyphen-Cache vor allem das
   Schreiben der 160-Byte-Instanz je Glyphe; eine eigene, schmale Glyphen-Instanz würde Paint
   und GPU-Upload weiter senken.
4. **Start, Rest.** Erledigt ist die Überlappung, soweit sie geht (siehe „Start bis zum ersten
   Frame“). Offen: (a) Glyphen des ersten Frames parallel rastern – der Stresstest verbringt
   40 ms im CPU-Teil des ersten Frames, großteils beim Setzen und Rastern von Text; braucht einen
   `Send`-fähigen Rasterpfad in velt-text. (b) Windows: der erste Lauf von Velt Check auf einem
   Ryzen 5 4600G (AMD-iGPU, Vulkan) brauchte 1033 ms bis zum ersten Frame – zehnmal so lange wie
   macOS, bei sonst einwandfreien Frames (60 fps, 0,4–0,7 ms CPU je Frame). Wo die Zeit hängt, ist
   noch offen: seit 2026-12-10 trägt die Shell jede Startphase in `velt::startup_phases()` ein
   (auch die Hintergrund-Threads), und Velt Check startet sich zum Messen selbst neu (Standard,
   DirectX 12, Vulkan + DirectX 12 gemeinsam). Schon geändert: die Hintergrund-GPU fragt unter
   Windows erst Vulkan allein, DirectX 12 nur ohne Vulkan – die gemeinsame Instanz legte für jede
   Karte zusätzlich ein DirectX-12-Probedevice an (~150 ms auf der AMD-iGPU). Linux ist ungemessen.
7. **Fenstergröße ziehen unter Windows.** Gemeldet von derselben AMD-iGPU: „nicht so smooth“.
   Geändert: Nach jeder Größenänderung schickt Windows noch WM_PAINT; Velt zeichnete das Bild
   derselben Größe ein zweites Mal (ein weiteres Swapchain-Bild, ggf. Warten auf VSync). Jetzt
   fällt dieses Bild weg, wenn sich nichts geändert hat (macOS unverändert). Gemessen wird jeder
   Schritt in `velt::resize_stats()` (Swapchain anpassen, zeichnen, anzeigen, Abstand), Velt Check
   schreibt ihn in den Bericht und zieht das Fenster in einem Neustart selbst (`VELT_BENCH_RESIZE=1`,
   Standard und DirectX 12). Verdacht: Vulkan legt die Swapchain bei jeder Größe neu an (beim Start
   ~40 ms auf dieser Karte), DirectX 12 passt nur die Puffer an (`ResizeBuffers`). Entscheidung
   über die Schnittstelle unter Windows, sobald der nächste Bericht die Zahlen zeigt.

## Tempo-Runde 0.3 (2026-12-15)

A/B-Messung des Arbeitsstands v0.3.0 vor und nach dieser Runde (Baseline: `target/bench/baseline`,
Release-Profil, Apple Silicon, ruhige Maschine ohne parallele Builds/Tests):

```sh
cargo build --release --locked -p hello -p showcase -p velt-bench-app
scripts/bench.sh --ab target/bench/baseline target/release \
  --only overview-rebuild,stress-rebuild,stress-typing,stress-repaint,stress-scroll --no-rss -n 5
```

| Szenario | Messwert | vorher | nachher | Δ |
|---|---|---:|---:|---:|
| Übersicht, Rebuild je Frame | Instruktionen/Frame | 2,06 Mio. | 1,94 Mio. | −5,6 % |
| | Frame-CPU p50 / p95 | 0,177 / 0,631 ms | 0,165 / 0,303 ms | −6,8 % / −52 % |
| | Layout p50 | 0,026 ms | 0,019 ms | −27 % |
| Stress, nur Paint | Instruktionen/Frame | 1,13 Mio. | 1,09 Mio. | −3,6 % |
| | Frame-CPU p50 / p95 | 0,083 / 0,126 ms | 0,079 / 0,089 ms | −4,8 % / −29 % |
| | Paint p50 | 0,033 ms | 0,030 ms | −9,1 % |
| Stress, Rebuild je Frame | Frame-CPU p50 / p95 | 3,185 / 3,304 ms | 2,811 / 2,925 ms | −11,7 % / −11,5 % |
| | Instruktionen/Frame | 31,54 Mio. | 31,54 Mio. | ±0 % |
| | Takte/Frame | 9,38 Mio. | 9,14 Mio. | −2,5 % |
| | Paint p50 | 0,054 ms | 0,048 ms | −11 % |
| Stress, Tippen | Frame-CPU p50 / p95 | 2,935 / 3,283 ms | 2,857 / 3,003 ms | −2,7 % / −8,5 % |
| | Instruktionen/Frame | 32,08 Mio. | 32,01 Mio. | −0,2 % |
| | Layout / Paint p50 | 0,041 / 0,069 ms | 0,037 / 0,063 ms | −9,8 % / −8,7 % |
| Stress, Scrollen | Frame-CPU p50 / p95 | 0,114 / 0,188 ms | 0,106 / 0,160 ms | −7,0 % / −14,9 % |
| | Instruktionen/Frame | 2,52 Mio. | 2,46 Mio. | −2,2 % |
| | Paint p50 | 0,036 ms | 0,033 ms | −8,3 % |

Umgesetzt (Details im Audit-Bericht `docs/research/audit-2026-12-15.md`): Text-Auflösung und
Layout-Übernahme in einem Durchgang statt zweier Baumdurchläufe; `Element` 408 → 384 Byte (Name
und Scroll-Inhaltsgröße liegen jetzt in der seltenen `extra`-Box);
Hover-/Pointer-Scratch ohne Allokation im Leerlauf-Frame; Signal-Tracking-Fastpath ohne
TLS-Borrow; Kürzungs-Puffer wiederverwendet; `flex_sizes` ohne zweite Vec-Allokation;
`theme()` inline. Die Instruktionszahl im Voll-Rebuild bleibt fast gleich – der Gewinn kommt
dort aus weniger Speicher-/Cache-Arbeit (Takte −2,5 %, CPU −11,7 %), während Layout- und
Paint-Zeiten über alle Szenarien sinken.

### Paint-Replay (Runde 2, 15. Dezember 2026)

Automatische Paint-Replay-Grenzen (`crates/velt-ui/src/paint_cache.rs`): rein darstellende
Teilbäume (mindestens 8 Elemente, ohne Händler, Varianten, Animationen, Effekte, Eingaben,
Scroll, Bilder, Canvas oder Portale) werden einmal in Scene-Instanzen übersetzt und bei
unverändertem Inhalt/Kontext wiederverwendet. Gemessen gegen dieselbe Baseline wie oben
(`scripts/bench.sh --ab target/bench/baseline target/release --only
overview-repaint,overview-rebuild,stress-repaint,stress-typing,stress-rebuild --no-rss -n 5`,
Release, Apple Silicon, Anteile teils mit Systemlast):

| Szenario | Messwert | vorher | nachher | Δ |
|---|---|---:|---:|---:|
| Übersicht, nur Paint | Frame-CPU p50 | 0,119 ms | 0,104 ms | −12,6 % |
| | Paint p50 | 0,046 ms | 0,042 ms | −8,7 % |
| Übersicht, Rebuild | Instruktionen/Frame | 2,07 Mio. | 2,01 Mio. | −3,0 % |
| Stress, nur Paint | Instruktionen/Frame | 1,14 Mio. | 1,12 Mio. | −1,1 % |
| Stress, Rebuild | Frame-CPU p50 / p95 | 3,432 / 3,933 ms | 3,196 / 3,524 ms | −6,9 % / −10,4 % |
| | Instruktionen/Frame | 31,56 Mio. | 32,30 Mio. | +2,4 % |
| Stress, Tippen | Frame-CPU p50 | 3,440 ms | 3,406 ms | −1,0 % |
| | Instruktionen/Frame | 32,20 Mio. | 32,39 Mio. | +0,6 % |

Die automatische Grenze hilft vor allem in ruhigen Paint-Frames und bei großen statischen
Bereichen; im 16k-Stress-Rebuild kostet das Auffinden/Hashen der cachefähigen Wurzeln fast
genau das, was das Wiederholen der (dort wenigen) statischen Textseite spart – der große
Tipp-Gewinn von GPUI (30–60 %) käme erst mit Build-Replay ganzer Komponenten-Grenzen.
`FrameStats::paint_replays` zählt die Treffer; Layout wird dabei nicht angefasst.
