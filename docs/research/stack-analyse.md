# Velt – Stack-Analyse (Stand 9. Dezember 2026)

Frage des Owners: *Ist unser Stack wirklich das Beste? Was nutzen die anderen? Was ersetzen, was behalten?*

**Methode.** Cargo-Manifeste und Quellcode gelesen (`cargo tree`, kein Build). Versionen und Aktivität aus der crates.io-API und der GitHub-API vom 9.12.2026 gezogen. Projektstatus per Web-Recherche geprüft (Quellen am Ende). Wo etwas **nicht** frisch verifiziert ist, steht „(Einschätzung)". Messwerte zu Kompilierzeit habe ich nicht erhoben (kein Build erlaubt). Zahlen zur Binärgröße stammen aus einem früheren Release-Build im Repo.

**Ehrliche Vorbemerkung.** Velt ist 30.750 Zeilen Rust in den Crates. Der Stack ist insgesamt **kein Fehlgriff**: wgpu, winit, AccessKit und cosmic-text sind dieselben Bausteine, die der Rest des Rust-Ökosystems nutzt. Die größten Schwächen sind nicht „falsche Crate gewählt", sondern **drei Lücken**: (1) kein Pfad-/SVG-Renderer, (2) macOS-lastige Plattformschicht (Updater nur `.app`, SF-Schriftpfade, Menü nur macOS, ein Fenster), (3) Web/iOS/Android nicht angefasst. Und: der „Hot Patch" ist **kein Code-Patching**, sondern Literal-Austausch (siehe Abschnitt 14).

---

## 0. Inventar (Ist-Zustand)

| Crate | Version | Rolle | Eintrag |
|---|---|---|---|
| wgpu | 31.0.1 (aktuell, 5.12.2026) | GPU-API; Features `std`, `wgsl`; macOS `metal`, Windows `dx12`+`vulkan`, Linux `vulkan`+`gles` | `velt-render/Cargo.toml` |
| winit | 0.30.13 (aktuell stabil; 0.31.0-beta.5 existiert) | Fenster, Eventloop, IME-Events, Drop | `velt-shell` |
| cosmic-text | 0.19.0 (22.4.2026) | Shaping/Layout/Fallback; zieht harfrust 0.5.2, swash 0.2.10, skrifa 0.40, fontdb 0.23, unicode-bidi | `velt-text` |
| accesskit | 0.25.2; `accesskit_macos` 0.27.3, `accesskit_winit` 0.34 (nicht-macOS) | Screenreader | optional |
| objc2 0.5 / objc2-app-kit 0.2 | **veraltet** (aktuell objc2 0.6.5) | Menü, Panels, Fenster-Metriken (`macos.rs`, 532 Zeilen) | `velt-shell` |
| png 0.18, zune-jpeg 0.4 | | Bilder (PNG immer, JPEG optional) | `velt-ui` |
| ureq 3.6 + rustls 0.23 (ring, platform-verifier) | | HTTP/TLS | optional `cloud`/`updater` |
| keyring 3.6.3 | **4.2.0 existiert** | Schlüsselbund | optional `secrets` |
| ed25519-dalek, sha2, qbsdiff, serde_json, base64, getrandom, libc | | Updater | `velt-update` |
| pollster, bytemuck | | Hilfen | |
| velt-core | **null Dependencies** | Signale, Geometrie, OKLCH, Hot-Patch | |

Eigenbau (alles, was andere als Bibliothek zukaufen): Layout (`layout.rs`, 970 Zeilen), Tailwind-Parser (`tw.rs`, 826), Zustand/Hooks, Federn, Router, i18n, Formulare, Inspector, Headless-Runner (907), Updater (962), Zwischenablage (`clipboard.rs`), SDF-Renderer (3 WGSL-Dateien, 522 Zeilen; `renderer.rs`, 869).

**Dependency-Größe** (`cargo tree --prefix none | sort -u | wc -l`, Dev- und Build-Deps inklusive Duplikate nach Version): `hello` **174** Crates, `good-harness` (mit `full`) **246**, `velt-ui` 134, `velt-render` 101, `velt-text` 47, `velt-update` 83. Release-Binary von `good-harness`: **8,5 MB** (stripped, thin LTO; früherer Build). Zum Vergleich (Einschätzung, nicht frisch gemessen): Tauri-Hello ca. 3–10 MB plus WebView des Systems, Electron ca. 80–150 MB, Flutter-Desktop ca. 15–25 MB, egui/eframe ca. 5–10 MB.

**Doppelte Versionen im Baum** (aus `cargo tree -d`): `objc2` 0.5 **und** 0.6, `objc2-foundation` 0.2 und 0.3, `block2` 0.5/0.6, `skrifa` 0.40 und 0.44, `read-fonts` 0.37 und 0.41, `font-types` 0.11/0.12, `smol_str` 0.2/0.3, `rustc-hash` 1/2, `bitflags` 1/2, `miniz_oxide` 0.8/0.9, `syn` 2/3. Ursache für objc2: unsere `objc2 0.5` gegen wgpu/winit mit 0.6. Ursache für skrifa/read-fonts: cosmic-text hängt an 0.40, eine andere Abhängigkeit zieht 0.44.

---

## 1. Executive Summary

| Schicht | Heute | Alternativen | Urteil | Aufwand | Nutzen |
|---|---|---|---|---|---|
| Fenster / Eventloop | winit 0.30.13 | winit 0.31 (beta.5), eigene Plattformschicht (GPUI, Makepad), SDL3 | **Behalten**, 0.31 beobachten | S (Migration 0.31: M) | Mittel (Multi-Window, API-Hygiene) |
| GPU-API | wgpu 31.0.1 | Metal/D3D/Vulkan direkt (GPUI nativ auf macOS/Windows), Skia Graphite, Impeller | **Behalten** | – | Hoch (Web/Mobile-Pfad offen) |
| 2D-Renderer | eigener SDF-Uber-Shader, 1 Draw-Call, Kawase-Glas | Vello (Compute), Vello Hybrid, Skia/Ganesh/Graphite, tiny-skia, lyon | **Behalten** + **Pfad-Ebene ergänzen** | M | Hoch (SVG, Icons, Charts, Canvas) |
| Shader | WGSL, 522 Zeilen | – (naga/WGSL ist Standard) | **Behalten** | – | – |
| Text: Shaping/Layout | cosmic-text 0.19 (harfrust 0.5.2) | Parley 0.14 + Fontique, Plattform-Text (CoreText/DirectWrite) | **Behalten**, Parley beobachten | L (Wechsel) | Niedrig heute |
| Text: Rasterung | swash 0.2.10 (Maske, Atlas) | Skrifa direkt, Vello-Glyphen, CoreText | **Behalten** | M (Skrifa) | Niedrig |
| Schriften laden | fontdb + harte macOS-Pfade in `new_fast` | Fontique, Systemlisten pro OS | **Verbessern** (Windows/Linux-Standardschrift) | S–M | Hoch für Plattformreichweite |
| Layout | eigenes Flex+Grid | Taffy 0.16.1 (Flex, Grid, Block) | **Behalten**, Differenztest gegen Taffy | S (Test) / L (Ersatz) | Mittel (Absicherung) |
| Reaktivität | `Signal<T>` Copy, Arena, ganzer View-Rebuild bei dirty | feingranular (Leptos/Floem/Dioxus), Xilem-Diff | **Behalten**, später Teilbaum-Rebuild | M | Mittel |
| Styling | `.tw("…")` eigener Parser | CSS-Subset (Blitz/Stylo), Slint-DSL, Rust-Builder | **Behalten** (Alleinstellung) | – | – |
| Animation | Federn im StateStore | – | **Behalten** | – | – |
| Barrierefreiheit | AccessKit 0.25 | – (Standard) | **Behalten**, mit echten Screenreadern testen | M | Hoch (Vertrauen) |
| IME / Zwischenablage / Drag&Drop | winit-IME; `pbcopy`/`xclip`/PowerShell-Subprozesse; nur Drop-in | `arboard`, objc2-NSPasteboard, `clipboard-rs` | **Ersetzen** (Zwischenablage), IME prüfen | S–M | Hoch (Bilder, Datei-Drag, Robustheit) |
| Bilder / SVG | png + zune-jpeg, Atlas bis 1000 px, **kein SVG** | resvg 0.51, `image`, vello | **Ergänzen** (resvg → Atlas) | M | Hoch |
| Netzwerk / TLS | ureq 3 + rustls (ring) + platform-verifier | reqwest, hyper, Plattform-HTTP (NSURLSession) | **Behalten** | – | – |
| Secrets | keyring 3.6.3 | keyring 4.2.0 | **Aktualisieren** | S | Niedrig |
| Auto-Update | eigener Delta-Updater (ed25519, bsdiff), **nur macOS `.app`** | Velopack, Sparkle 2, Tauri-Updater, cargo-packager | **Behalten für macOS**, für Windows/Linux Velopack evaluieren | M–L | Hoch (Windows-Launch) |
| Packaging / Signing | `velt`-CLI (Bundle) | cargo-packager 0.11.8, cargo-bundle, Velopack `vpk` | **Behalten**, Windows/Linux nachziehen | M | Hoch |
| Hot Reload | Literal-Patching (`velt dev`) | Dioxus subsecond (echtes Code-Patching), Compose Hot Reload, Flutter | **Behalten** + ehrlich benennen; subsecond **beobachten** | M (Integration) | Mittel |
| Headless / Screenshots | eigener Runner, echte GPU | Vello CPU (Masonry-Testharness), egui_kittest | **Behalten**, Software-Fallback ergänzen | S–M | Hoch (CI auf Linux ohne GPU) |
| i18n | eigene Kataloge, `t!`, Plural | fluent-rs, ICU4X | **Behalten**, ICU4X für Plural/Zahlen beobachten | S | Niedrig |
| CLI / Scaffolding | `velt` (1.387 + 1.760 Zeilen Registry) | cargo-generate, `dx` | **Behalten** | – | – |
| Web / iOS / Android | nicht vorhanden | s. Abschnitt 17 | **Planen**, nicht für v0.2 | L je Ziel | Strategisch |

---

## 2. Fenster und Eventloop – winit

**Heute.** winit 0.30.13 mit `ApplicationHandler`, `EventLoop::with_user_event`, macOS-Extensions (transparente Titelleiste, `with_default_menu(false)`). Eigenes Menü per objc2 (`macos.rs::install_menu_bar`). IME: `Ime::Commit`, `Preedit`, `Disabled` werden verarbeitet; `set_ime_cursor_area` wird gesetzt (`lib.rs:1030–1101`) – also gut abgedeckt. Datei-Drop (`DroppedFile`, `HoveredFile`) vorhanden. Ein Fenster.

**Andere.**
- **Iced, egui (eframe), Slint, Floem, Freya, Xilem/Masonry, Bevy**: alle winit (Slint hat zusätzlich eigene Backends; Dioxus Desktop nutzt tao/wry – Tauri-Fork von winit; Dioxus 0.8 alpha.3 hebt auf tao 0.37/wry 0.57).
- **GPUI/Zed**: eigene Plattformschicht je OS (AppKit, Win32, Wayland/X11). Zed ist damit seit Jahren in der Lage, native Menüs, Mehrfenster, Dock, Tabs, `NSTextInputClient` sauber zu liefern. Preis: sehr viel Plattformcode.
- **Makepad**: eigene Plattformschicht (`makepad-platform`), inklusive Android/iOS/Web.
- **Flutter / Compose / Electron / Tauri**: eigene bzw. Chromium/WebView-Hülle.

**Status winit.** 0.30.13 ist die aktuelle stabile Version (Update 8.12.2026), 0.31.0-beta.5 liegt auf crates.io, Repo-Aktivität täglich, 6.3k Sterne. Seit 0.30 ist die API (`ApplicationHandler`) stabil genug. Die 0.31-Linie bringt u. a. neue Cursor-/Icon-APIs und macOS-Extension-Traits (laut Release-Notes der Betas).

**Was wir mit winit verlieren.** (a) Native Menüs außerhalb macOS (haben wir ohnehin nicht), (b) feine NSWindow-Kontrolle (haben wir per objc2 zusätzlich geholt), (c) Mehrfenster ist in winit möglich, **Velt** hat es nur noch nicht (Roadmap). (d) Startzeit: 45 ms NSApplication + 45 ms NSWindow sind überwiegend AppKit selbst, nicht winit; eine eigene Schicht spart hier wenig (Einschätzung: <10 ms).

**Was wir gewinnen.** Windows, Linux (X11+Wayland), später iOS/Android/Web mit einer Codebasis; AccessKit-Adapter existieren (`accesskit_winit`).

**Urteil: BEHALTEN.** Eine eigene Plattformschicht (GPUI-Weg) kostet pro OS ein Mannjahr-Bruchteil und ist für ein Ein-Personen/Kleinteam-Projekt nicht tragbar. Aufwand/Nutzen spricht klar für winit. **Aktion:** objc2 auf 0.6 heben (winit/wgpu ziehen es ohnehin; spart ein Duplikat), 0.31 nach stabilem Release migrieren (M, wegen Trait-Änderungen).

## 3. GPU-API – wgpu

**Heute.** wgpu 31.0.1, WGSL, nur Metal/DX12/Vulkan zur Laufzeit (`Backends::PRIMARY`), Linux zusätzlich `gles` als Feature kompiliert, aber durch `PRIMARY` nie gewählt. LowPower-Adapter als Vorgabe (`VELT_GPU=high`).

**Andere.** Iced (wgpu + tiny-skia-Fallback), egui (wgpu oder glow), Bevy (wgpu), Vello/Xilem (wgpu), Dioxus Native/Blitz (Vello über wgpu), **GPUI** (Metal nativ auf macOS; Linux **seit Februar 2026 wgpu** statt Blade, PR #46758; Windows nativ – laut Berichten), Slint (femtovg/Skia/Software), Freya (Skia), Flutter (Impeller: Metal, Vulkan; seit Flutter 3.47 Standard auch auf Windows/Linux/macOS), Compose (Skia/Skiko).

**Befund.** wgpu ist die De-facto-Wahl; Zed selbst ist 2026 auf Linux dorthin gewechselt (mit gemeldetem Mehrverbrauch an Speicher unter Windows ≈ 100 MB vs. 10 MB – ein bekannter wgpu-Nachteil). WebGPU ist laut web.dev seit November 2025 in Chrome, Edge, Safari 26 und Firefox (Windows/ARM-Mac) verfügbar, Linux/Intel-Mac in Firefox teilweise noch offen.

**Zu trimmen.** Feature `gles` unter Linux: entweder entfernen (spart Compile-Zeit; naga-GLSL-Backend) oder als echten Fallback aktivieren (`Backends::PRIMARY | GL`). Heute ist es toter Ballast **und** es fehlt der Fallback für alte Linux-GPUs. Entscheidung: **GL als Fallback aktivieren**, weil Linux-Treiberlandschaft heterogen ist.

**Urteil: BEHALTEN.** Hoher Nutzen: einziger realistischer Weg zu Web (WebGPU) und Mobile mit einem Renderer.

## 4. 2D-Renderer-Architektur – SDF-Uber-Shader vs. Vello / Skia / GPUI

**Heute.** `Scene` = flache `Vec<Instance>` (160 Byte), Arten: `QUAD, SHADOW, GLYPH, COLOR_GLYPH, BACKDROP, LINE, AREA, ARC` (`scene.rs:11–18`). Ein Uber-Shader (`ui.wgsl`, `fx.wgsl`), ein Draw-Call pro Pass; Glas = Offscreen + Dual-Kawase-Blur (4 Stufen, Rgba16Float). Squircles, analytische Schatten, Gradient-Flag, Clip-Flag (abgerundet). Gemessen (README, M1 Air): 0,48–1,39 ms pro Frame in den Benchmarks.

**Andere.**
- **GPUI**: ebenfalls primitiv-basiert (Quads, Shadows, Underlines, Sprites, Pfade nur grob); Metal/wgpu. Linebender kritisiert öffentlich, GPUIs 2D-Engine habe weder vollständige Gradienten noch Blending noch Filter („Advice for the next 100 Rust GUIs", 21.11.2026). Gleiche Klasse wie unser Ansatz.
- **Iced**: wgpu-Renderer mit Quads/Meshes/Text, plus `tiny-skia`-Softwarerenderer.
- **egui**: tessellierte Dreiecke (epaint), CPU-Tessellierung jeden Frame.
- **Vello 0.12.1** (7.12.2026): Compute-basiert, Pfad-Füllung/Stroke/Gradienten/Blend/Clip auf der GPU; benötigt Compute-Shader (Web: WebGPU ok, WebGL2 nicht). Vello Hybrid 0.2.0 (Aug 2026): Sparse-Strips, **kein Compute**, läuft auf WebGL2. Vello CPU 0.5.0 (7.12.2026) als Software-Fallback. Xilem/Masonry nutzen Vello; die Masonry-Testharness nutzt Vello CPU für deterministische Screenshots.
- **Skia** (Freya, Slint-Option, Compose, Flutter bis Impeller, Chromium): vollständig, aber ~15–30 MB Binärzuwachs und schwerer Build (`skia-safe` 0.158, lädt/baut C++).
- **Impeller** (Flutter): vorkompilierte Shader, tessellationsbasiert; Standard auf Desktop seit 3.47.

**Richtige Entscheidung?** Für ein *Widget-UI* (Rechtecke, Rundungen, Schatten, Text, Icons): **ja**. Das ist genau der Bereich, in dem SDF-Primitive Pfad-Renderer schlagen: kein Tessellieren, kein Binning, 1 Draw-Call, pixelscharfe Kanten bei jeder Skalierung, trivial zu batchen, gute Zeiten auf integrierten GPUs. Squircles und analytische Schatten sind mit einem Pfad-Renderer deutlich teurer.

**Wo bricht es zusammen.**
1. **Beliebige Pfade/SVG.** Nur Linien, Flächenstreifen (`area_strip`) und Bögen. Icons sind 30+ handgebaute SDF-Primitiv-Kompositionen (`icons.rs`). Jedes neue Icon heißt Handarbeit. **Kein SVG** (Roadmap). Das ist der größte Funktionslücke gegenüber allen Mitbewerbern.
2. **Große Textmengen/Skalierung.** Glyphen kommen aus einem 2048²-Maskenatlas (Shelf-Packing) und werden pro Größe und Subpixel-Position gerastert. Bei Zoom/Transformationen, riesiger Schrift (>~200 px) oder vielen verschiedenen Größen läuft der Atlas voll; LRU/Evict-Strategie und Fallback fehlen soweit erkennbar. Kein Text-auf-Pfad, keine Text-Effekte.
3. **Echte Vektorgrafik/Charts mit Füllungen**, Blending-Modi, Masken, komplexe Clips. Ein `FLAG_CLIP` für abgerundete Rechtecke ist das einzige Clip-Primitiv.
4. **Glas:** Blur immer volles Offscreen (Roadmap: „nur im Bereich der Glasflächen"). Teurer als nötig auf Retina.
5. **Bilder** bis 1000 px Kante im gemeinsamen 1024²-Farbatlas – große Fotos sind nicht möglich.

**Empfohlene Ergänzung (statt Ersatz).** Eine **zweite, optionale Ebene für Pfade**: 
- Variante A (klein, M): `usvg`/`resvg` (0.51.0, aktiv) rastern SVG/Icons einmal pro Größe/Skalierung in den Farb-/Maskenatlas (wie Glyphen). Funktioniert überall (auch Web), kostet kaum Frame-Zeit, löst Icons und Logos. Schwäche: Zoom/Animation → Neu-Rastern.
- Variante B (M–L): `lyon`-Tessellierung (1.0.19) für animierte Pfade/Charts, als zusätzliche Pipeline mit Dreiecks-Meshes im selben Pass (Reihenfolge per Z beachten).
- Variante C (beobachten): `vello_hybrid`/`vello` als „Canvas-Element": rendert in eine Textur, die der Uber-Shader als Bild zeichnet. Vello ist 0.x mit häufigen Breaking Changes (wgpu-Versionen müssen exakt passen), zieht `peniko`, `kurbo`, `skrifa`, `fearless_simd`. Heute ein zusätzlicher Compile-Brocken; **nicht für v0.2**.

**Urteil: BEHALTEN; Pfad-Ebene via resvg→Atlas (A) für v0.2/v0.3.** Ein kompletter Wechsel auf Vello würde den Hauptvorteil (Latenz, Einfachheit, Binärgröße, Glas-Look) opfern und Compute-Abhängigkeit einführen. Ein Wechsel auf Skia wäre die „sichere" Wahl für Vollständigkeit, kostet aber den Reiz „reines Rust, 8 MB, eigener Look".

## 5. Shader

WGSL, 522 Zeilen, `naga` nur als Dev-Dependency (Test, MSL-Dump). Das ist exakt der Weg, den wgpu empfiehlt, und portiert nach WebGPU ohne Änderung. Risiko: Vorab-Validierung der Shader auf allen Backends in CI (naga ist bereits da; DX12/Vulkan-Treiberunterschiede bei `Rgba16Float`-Blendbarkeit auf GLES prüfen).

**Urteil: BEHALTEN.**

## 6. Text

### 6.1 Shaping, Layout, Fallback – cosmic-text vs. Parley vs. Plattform

**Heute.** cosmic-text 0.19.0 (22.4.2026; letzter Repo-Push 27.10.2026; ≈2,2k Sterne; System76/COSMIC-Desktop) mit `Shaping::Advanced` (harfrust 0.5.2 = HarfBuzz-Port), `unicode-bidi`, `unicode-linebreak`, `unicode-script`, `fontdb` 0.23. Layout-Cache für Treffer (≈0,1 µs, laut README). Systemschrift SF Pro (Pfad hartkodiert, `new_fast`), Rounded, New York, SF Mono, Apple Color Emoji.

**Parley 0.14.0 + Fontique 0.14.0 (beide 2.12.2026)**: Linebender; HarfRust-Shaping, BiDi über ICU4X, Zeilenumbruch, Fontique für Systemfont-Erkennung/Fallback (mmap), Editier-Utilities (`PlainEditor`). Nutzer: Masonry/Xilem, Blitz/Dioxus Native, Bevy (Text), Floem? (Einschätzung), Slint nutzt eigenes + Parley-Option (Einschätzung). Linebender selbst schreibt: Parley sei „a good solution… used by most new Rust UI toolkits", cosmic-text „a viable alternative" (Next-100-GUIs). egui hat in 0.34 den Font-Renderer auf **Skrifa** umgestellt (Release-Notes), nicht auf Parley.

**Plattformtext** (CoreText auf macOS, DirectWrite auf Windows; GPUI nutzt beides, Linux cosmic-text): exakt das Rendering des Systems (Stem-Darkening/Font-Smoothing, optische Größen von SF), beste CJK/Indic-Abdeckung, Fallback-Ketten des OS, korrektes `NSTextInputClient`-Verhalten. Nachteil: pro OS ein Pfad, nicht deterministisch zwischen Plattformen, nicht wasm-tauglich.

**Qualität (Einschätzung, nicht gemessen):**
- BiDi, komplexe Schriften (Arabisch, Devanagari, Thai): cosmic-text und Parley nutzen dieselbe Shaping-Engine (harfrust); Unterschiede liegen in Line-Breaking-Regeln (ICU4X in Parley ist genauer bei Thai/Khmer-Wortgrenzen), BiDi-Selektion/Cursor (cosmic-text-Roadmap listet „Bidirectional selection" noch als offen).
- Emoji: bei uns über `SwashContent::Color` (COLR/CBDT/sbix) → Farbatlas. Funktioniert; Apple Color Emoji über sbix.
- Variable Fonts: Wght 100–900 laut README über cosmic-text/swash; Variation-Achsen jenseits von Gewicht ungeprüft.
- Hinting: **keines** (swash/cosmic-text: Roadmap „Font hinting" offen). Auf macOS Standard (Apple hintet nicht), auf Windows/Linux-1x-Displays wirkt ungehinteter Text weicher. Für Retina/HiDPI egal.
- LCD-Subpixel: wir reduzieren `SubpixelMask` auf Graumaske (`lib.rs:479`). Bewusst, passt zu macOS.

**Speed.** Layout-Cache ist die entscheidende Größe; unser Frame hat Text-Layout nur bei Cache-Miss. Kein Hinweis, dass cosmic-text der Engpass ist. Parley ist in Vergleichen (Einschätzung) ähnlich schnell; kein Ersatzgrund.

**Wartungsrisiko.** cosmic-text hängt mit harfrust 0.5.2 und skrifa 0.40 **deutlich hinter** harfrust 0.16.2 und skrifa 0.50 zurück (crates.io) – das erzeugt unsere doppelten skrifa/read-fonts-Versionen. Release-Rhythmus: 0.19 im April, seither kein Release trotz Pushes bis Oktober. Bus-Faktor: im Wesentlichen System76 + ein Hauptautor.

**Urteil: BEHALTEN (v0.2), PARLEY BEOBACHTEN.** Wechsel kostet L (Layout-API, Editor, Cache, Cursor/Selektion neu), Nutzen für v0.2 gering. Auslöser für den Wechsel: cosmic-text-Stagnation >6 Monate oder ein echter BiDi-/Thai-Fehler. Maßnahme jetzt: Text-Schicht hinter `velt-text` isoliert lassen (ist schon so: `TextLayout`, `ShapedGlyph`, `RasterGlyph`) – das macht den Tausch später lokal.

### 6.2 Rasterung – swash vs. Skrifa vs. Plattform

swash 0.2.10 (Push 13.11.2026, 889 Sterne, Hauptautor dfrg/Chad Brokaw; Linebender-nah) rastert Outlines und Color-Glyphen in Masken. Skrifa 0.50 (fontations, Google Fonts) ist die gepflegtere Basis (Chromium/Android nutzen fontations). Skrifa liefert Outlines und Hinting-Instruktionen; Rasterung dann selbst (Vello-Glyphen, oder `zeno`). egui ist 0.34 auf Skrifa gegangen.

**Urteil: BEHALTEN.** `[profile.dev.package.swash] opt-level = 1` ist eine sinnvolle Dev-Optimierung (ARCHITECTURE.md beschreibt noch „opt-level 3 für wgpu/cosmic-text" – **Doku-Drift**, Cargo.toml sagt etwas anderes). Beobachten: wenn cosmic-text auf Skrifa umstellt, fällt swash von selbst weg.

### 6.3 Schriften laden / Fallback

**Heute:** `new_fast` verlangt, dass alle sechs macOS-Systemdateien existieren (`/System/Library/Fonts/SFNS.ttf` usw.), sonst `FontSystem::new()` (fontdb-Vollscan, langsam – laut Code der Grund für den Schnellstart). Auf Windows/Linux gibt es keinen Schnellpfad; welche Standardfamilie dort gewählt wird, ist im Code nicht ersichtlich (ungetestet auf echter Hardware, Roadmap bestätigt das).

**Risiko für v0.2:** Wer unter Windows startet, bekommt mutmaßlich langsamen Start (Vollscan, auf Windows mit hunderten Fonts typisch 100–500 ms, Einschätzung) und keine Segoe UI Variable als Standard. **Aktion (S–M):** Schnellpfad je OS (Windows: Segoe UI Variable, Segoe UI Emoji, Segoe UI Symbol, Yu Gothic UI/Microsoft YaHei UI; Linux: über fontconfig-Default `sans-serif`; Fontique macht genau das und ist ein Argument für Parley später). Eine **mitgelieferte** Basisschrift (Inter, OFL) als `include_bytes!` sichert identische Optik auf allen Plattformen und für Web/wasm – kostet ca. 300–800 KB.

## 7. Layout – eigen vs. Taffy

**Heute.** Zwei-Pass `measure → arrange`, Flex (Spalte/Zeile/Wrap), Grid, Stack, Prozent, Min/Max, Aspect-Ratio, absolute Kinder, Margin-auto, Messcache (4 Einträge pro Element), virtuelle Listen mit f64-Offset. Gemessen: 25–250 µs Layout pro Frame.

**Taffy 0.16.1** (30.11.2026; 3,9k Sterne; Dioxus-Labs): **Block, Flexbox, CSS Grid** (Float noch nicht), minimale Abhängigkeiten (optional slotmap/smallvec/rustc-hash/cssparser), Quellgröße 1,4 MB; Nutzer: Bevy, Slint, Servo, Blitz, Floem/Lapce, **Zed (GPUI)**, Takumi. Spec-getreu, getestet gegen WPT/Browser-Fixtures. Masonry 0.5 hat sein Layout auf „CSS-näher, bessere Flex/Grid-Spec-Konformität" umgebaut.

**Trade-off.** Taffy gäbe uns spezifikationsgetreues Grid (benannte Linien, `minmax`, `fr`, `auto-fit`, Spanning), Alignment-Matrix, Block-Layout und bekannte Semantik für Leute mit CSS-Hintergrund. Preis: Umbau der Measure-/Text-Anbindung (Taffy fragt „measure function" mit `Size<Option<f32>>` + `AvailableSpace`), Verlust unserer Sonderfälle (`flex_sizes` misst `grow`-Kinder mit finaler Breite nach – das ist genau der Punkt, an dem Taffy sich an CSS hält und Browser-Verhalten reproduziert), virtuelle Listen und Portale bleiben Eigenbau. Die Kosten liegen bei ~1–2 Wochen plus Regressionen in Screenshots. Der Nutzen für v0.2 ist gering, weil unser Layout schon Tailwind-Semantik trifft.

**Urteil: BEHALTEN.** Aber **Differenztest** (S): Taffy als `dev-dependency`, zufällig generierte Flex/Grid-Bäume (proptest) durch beide Engines, Abweichungen als Bugliste. Das deckt Unterschiede ohne Umbau auf. Wenn die Abweichungsquote hoch bleibt oder Mitwirkende „CSS Grid wie im Browser" erwarten → ersetzen (L).

## 8. Reaktivität und State

**Heute.** `Signal<T>` ist `Copy` (Index in thread-lokale Arena), `use_state`-Hooks, `StateStore` (ID→Zustand, GC nach 240 Frames), Memo, View-Funktion wird bei `dirty` **komplett** neu gebaut; Layout/Paint danach immer; Federn laufen ohne Rebuild (Hover/Press/Fokus sind keine Signals).

**Andere.** Xilem (Rust-View-Baum mit typisiertem Diff), Floem/Leptos/Dioxus (feingranulare Signale bzw. VDOM-Diff), Iced (Elm, kompletter View + Diff), egui (Immediate Mode), GPUI (Entities + `cx.notify()` pro View), Slint (deklarative Property-Bindings).

**Bewertung.** Unser Modell ist dem GPUI/Iced-Modell ähnlich und für Fenster-Apps völlig ausreichend; der Stresstest mit 2.188 Elementen komplett neu gebaut kostet 1,39 ms. Grenze: sehr große Bäume (>20k Knoten) bei häufigen Updates; Roadmap nennt „Teilbaum-Rebuild". Thread-lokale Arena schließt Hintergrund-Threads aus (Signal-Updates nur im UI-Thread; Muster `EventLoopProxy` ist da). 

**Urteil: BEHALTEN.** Teilbaum-Rebuild (M) erst, wenn echte Apps >5 ms Build zeigen.

## 9. Styling – `.tw("…")`

Eigener Tailwind-Parser (`tw.rs` 826 Zeilen + Palette). Das ist **Alleinstellung**: kein anderes Rust-Framework hat Tailwind-Klassen nativ. Dioxus hat Tailwind nur über CSS (WebView/Blitz). Risiko: Stringparsing zur Laufzeit; Hot-Patch kann Klassen live ändern (Vorteil). Empfehlung: Compile-Time-Validierung per Proc-Macro nur optional; Laufzeitparsing mit Cache genügt.

**Urteil: BEHALTEN.**

## 10. Animation

Federn (`spring`) im StateStore, `reduce_motion`-Erkennung (macOS). Flutter/Compose haben vergleichbare Federn; GPUI/Iced weniger. **BEHALTEN.** Lücke: keine Keyframes/Timeline-Komposition, keine Layout-Animationen (FLIP) – dokumentieren.

## 11. Barrierefreiheit

AccessKit 0.25.2 (Push 9.12.2026; BSD-3 laut GitHub-API; 1,6k Sterne), `accesskit_macos` 0.27.3 + `accesskit_winit` 0.34.3 (nicht-macOS), Tests mit `accesskit_consumer`. Das ist derselbe Unterbau wie Masonry, egui, Slint, Bevy, Iced (teilweise). Linebender nennt AccessKit „now solid infrastructure"; Warnung: Baum pro Frame neu diffen kostet (egui-Beispiel).

**Urteil: BEHALTEN.** Echte VoiceOver-/Narrator-/Orca-Läufe fehlen (Roadmap) – das ist die wichtigste Qualitätsarbeit hier, nicht ein Crate-Wechsel. Aufwand M, Nutzen hoch (Vertrauen, Ausschreibungen).

## 12. IME, Zwischenablage, Drag & Drop

- **IME:** winit-Events `Commit`/`Preedit`/`Disabled` + `set_ime_cursor_area` vorhanden und aktiviert nur bei fokussiertem Textfeld. Gut. Offen: Android/iOS-Softkeyboard-Verhalten und macOS-Gesten (Linebender: „Matching platform IME and gesture behavior in cross-platform toolkits is not yet fully solved"). **BEHALTEN**, manuelle Tests mit Japanisch/Pinyin/Koreanisch/Dead Keys.
- **Zwischenablage:** `clipboard.rs` startet **Subprozesse**: `pbcopy`/`pbpaste`, auf Linux `xclip`/`xsel`/`wl-copy` (je nach Vorhandensein), auf Windows Aufruf (vermutlich PowerShell/clip). Nachteile: Prozessstart 5–30 ms pro Zugriff, nur Text, keine Bilder/Dateien/RTF, kein Change-Listener, Linux-Nutzer ohne `xclip`/`wl-clipboard` haben nichts, Wayland-Fokusregeln. **ERSETZEN** durch `arboard` (aktiv, Text+Bild, alle Desktop-OS) oder direkt NSPasteboard über objc2 (macOS) – S, Nutzen hoch, trivial.
- **Drag & Drop:** nur Datei-Drop **in** das Fenster (winit `DroppedFile`). Kein Drag **aus** dem Fenster (Dateien/Text ziehen), keine internen Drag-Sessions mit Drag-Bild. winit liefert Drag-out nicht; GPUI/Tauri (`drag-rs`) tun es mit Plattformcode. **LÜCKE**, M pro OS.

## 13. Bilder und SVG

png 0.18 + zune-jpeg 0.4 (optional), Atlas 1024², Kante ≤1000 px. Kein WebP/AVIF/GIF-Animation, kein SVG, keine ICC-Behandlung (Einschätzung). Der Rest der Welt: `image` (zu schwer), `resvg` 0.51.0 (aktiv, 7.12.2026), Skia/Impeller-eigene Decoder. 

**Empfehlung:** `resvg`+`usvg` hinter Feature `svg` (zieht u. a. `tiny-skia` 0.12, `kurbo`, `rctree`-Nachfolger, `roxmltree`, `fontdb` – Achtung doppelte fontdb-Versionen prüfen), Raster in den Atlas pro (Größe × Scale). Für Fotos > 1000 px: Kachelung oder eigener Texturpfad statt Atlas. WebP über `image-webp` (rein Rust, klein). **Aufwand M, Nutzen hoch.**

## 14. Hot Reload – Eigenbau vs. Dioxus subsecond

**Heute (ehrlich).** `velt-core/src/hot.rs`: Der Watcher diffed **Quelltext-Literale** (Float/String an `file:line:col`, Funktion, Argumentindex) und injiziert sie ins laufende Fenster. Heißt: Abstände, Größen, Texte, Tailwind-Klassen, Labels lassen sich live ändern, **neuer Code / geänderte Logik / neue Elemente erfordern Neubau**. Zustand bleibt erhalten, weil es gar kein Neuladen gibt. Overhead im Release 1 Atomic-Load. In der Marketing-Sprache („Zero-Compile State-Preserving Hot-Patching") klingt das größer, als es ist.

**Dioxus subsecond** (`subsecond` 0.7.10 auf crates.io, Teil von Dioxus 0.7, in 0.8 alpha per Default an): echtes Code-Patching über Funktionszeiger-Sprungtabelle; ein externer Linker-Schritt baut nur geänderten Code (inkrementell, typisch Sekundenbruchteile bis wenige Sekunden); unterstützt macOS, Linux, Windows, Android, iOS-Simulator, wasm. Grenzen laut docs.rs: nur die **Tip-Crate** (Crate mit `main.rs`) wird gepatcht, Thread-Locals werden zurückgesetzt, Struct-Layoutänderungen können abstürzen, Statics-Initialisierer werden nicht neu beobachtet. Das trifft **unser** Design: Signal-Arena ist `thread_local` (→ Reset-Risiko), Apps sind oft in `main.rs`, daher wäre die Tip-Crate-Regel akzeptabel.

**Flutter/Compose:** Stateful Hot Reload per VM/Hot-Reload-Agent – bestes Entwicklererlebnis, aber an VM gebunden.

**Urteil:** Eigenbau **behalten** (er ist schneller und robuster für 80 % der Designänderungen), aber **ehrlich beschriften** („Live-Tuning von Werten", nicht „Hot Patching von Code"). Subsecond als **zusätzlichen** Modus für `velt dev --code` integrieren: Signal-Arena in einen Prozess-statischen Store verlagern (statt thread_local), `subsecond::call` um die View-Funktion legen. Aufwand M, Nutzen mittel-hoch (es schließt die Lücke zu Dioxus). Nicht für v0.2-Launch kritisch, aber starkes Argument.

## 15. Auto-Update, Packaging, Signing

**Heute.** `velt-update`: Ed25519-signiertes `manifest.json`, **Datei-Delta per bsdiff (qbsdiff)**, SHA-256-Prüfung, atomarer Tausch `Demo.app.velt-new` → Original, Backup `.velt-old`, `mark_healthy`, optional `codesign --verify --deep --strict`, TLS über rustls+platform-verifier. Fehlermeldung bei fehlendem `.app`: „Updates gehen nur für gebündelte Apps" – **de facto macOS-only**. Windows: kein Ersatz für laufende EXE (Datei gesperrt), Installer/MSI, Registry, UAC fehlen. Linux: AppImage/deb/rpm/Flatpak fehlen.

| Lösung | Plattformen | Delta | Signatur | Rust-SDK | Lizenz/Status |
|---|---|---|---|---|---|
| **Eigenbau** | macOS | ja (bsdiff, pro Datei) | Ed25519 | nativ | Eigenverantwortung |
| **Sparkle 2** | macOS | ja (BinaryDelta, Format 4 in 2.7) | EdDSA | über FFI/objc | etabliert, macOS-only |
| **Velopack 1.2.161** (17.10.2026) | Windows, macOS, Linux | ja | Plattform-Signing (Authenticode, Notarization je nach Plattform) | ja (`velopack` crate) | MIT, aktiv (Push 7.12.2026, 2,5k Sterne) |
| **Tauri-Updater** | Win, macOS, Linux, Android, iOS | **nein** (laut Doku nur volle Bundles) | minisign-artig, Pflicht | Tauri-Plugin | an Tauri gebunden |
| **cargo-packager 0.11.8** (27.11.2025) | Win, macOS, Linux (NSIS, MSI, dmg, AppImage, deb) | nein | ja | Rust | Tauri-Org; seit einem Jahr kein Release |
| **cargo-bundle 0.12.0** | Bundle-Erzeugung | – | – | – | Minimal |

**Urteil.** Unser macOS-Updater ist technisch **besser** als Tauri (Delta!) und sauber gebaut; für Windows/Linux ist er heute nicht vorhanden. **Behalten für macOS**; für Windows/Linux **Velopack evaluieren** (Rust-SDK, Delta, alle drei Plattformen, MIT) – Aufwand M (Adapter hinter dem vorhandenen `Updater`-Trait + `velt bundle --win/--linux` erzeugt `vpk`-Aufrufe). Alternative: eigenen Updater auf Windows/Linux ausbauen (L, wegen Installer-/Rechte-Zoo). Packaging: `cargo-packager` ist seit einem Jahr ohne Release → nicht als Pflichtabhängigkeit aufnehmen.

## 16. Netzwerk, TLS, Secrets

- **ureq 3.6 + rustls 0.23 (ring, platform-verifier)**: synchron, klein, keine async-Runtime im Baum. `platform-verifier` nutzt Systemzertifikate (macOS Security.framework, Windows CryptoAPI) – korrekt für Firmenproxys/CAs. Alternativen `reqwest` (hyper, tokio; schwer), `ureq` ist für Update/Preferences ideal. **BEHALTEN.** `ring` statt `aws-lc-rs` spart Compile-Zeit (kein C/CMake-Zwang), nachteilig nur bei FIPS.
- **keyring 3.6.3 → 4.2.0 (29.8.2026)**: Update-Pflicht prüfen (Breaking). Features `apple-native, windows-native, async-secret-service, async-io, crypto-rust` ziehen unter Linux `zbus`/`async-io` (viele Crates, nur wenn `secrets` aktiv). **AKTUALISIEREN (S)**, Linux-Pfad kritisch testen (Secret Service nicht überall vorhanden; Fallback-Fehlermeldung sauber).

## 17. Headless, Screenshots, Tests

**Heute:** eigener Runner (`headless.rs`, 907 Zeilen): `--script`, `--screenshot`, `--dump-tree`; nutzt echten wgpu-Adapter (`request_adapter(default)`, **kein `force_fallback_adapter`**). CI auf macOS, Windows, Ubuntu; „Headless-Screenshots" laufen nur auf macOS-latest (`ci.yml`: `Headless-Screenshots (macOS)`). Auf Linux-CI ohne GPU (lavapipe/llvmpipe nötig) wird das heute nicht getestet.

**Andere:** Masonry testet mit Vello CPU (deterministisch, ohne GPU); egui_kittest macht Snapshot-Tests mit eigenem Renderer; Flutter hat Golden-Tests (Software-Skia); Iced 0.14 bringt „headless testing" mit tiny-skia.

**Empfehlung (S–M):** `force_fallback_adapter`-Option (`VELT_HEADLESS=software`) + lavapipe in der Ubuntu-CI; Goldens pro Plattform trennen (Kantenglättung/Textrasterung weichen ab). Optional später `vello_cpu` als vollständig GPU-freier Referenzrenderer – bräuchte aber eine zweite Implementierung unserer SDF-Primitive; **nicht lohnenswert**. **BEHALTEN** + Software-Adapter.

## 18. i18n

Eigene Kataloge (`schlüssel = Text`), `t!`, Plural, Zahlenformat, Systemsprache (NSLocale, windows-sys). Alternativen: `fluent-rs` (Mozilla, ausdrucksstark, groß), ICU4X (korrekte CLDR-Plural/Datum/Zahlen; modular, Datenpakete). **BEHALTEN** für v0.2; Pluralregeln nur für wenige Sprachen vermutlich korrekt (Russisch, Polnisch, Arabisch brauchen CLDR) – wenn Katalog „Plural" nur 1/other kennt, ICU4X `icu_plurals` (klein) nachziehen (S).

## 19. CLI und Scaffolding

`velt` (Ein-Binary, Abhängigkeiten: png, serde_json, velt-update) mit Registry (`velt add`, copy-paste-Komponenten à la shadcn). Das ist Alleinstellung. `dx` (Dioxus) ist größer. **BEHALTEN.** Risiko: 1.760 Zeilen Registry als String-Templates (schwer zu testen) → Snapshot-Tests der generierten Dateien.

## 20. Web, iOS, Android – was wäre nötig?

| Ziel | Was schon passt | Was fehlt | Aufwand |
|---|---|---|---|
| **Web (wasm + WebGPU)** | wgpu (WebGPU/WebGL2), WGSL, winit (Web-Backend), AccessKit hat Web-Adapter, Layout/Reaktivität dependency-frei | cosmic-text auf wasm: ok, aber **Systemschriften gibt es nicht** → Schrift mitliefern (Inter, ggf. Noto-Subsets, CJK per HTTP nachladen); `std::time::Instant`, Threads (Hintergrund-Fontladen), `pbcopy` etc. → `web-sys`; Datei-Dialoge, Updater, Keyring entfallen; IME im Web braucht verstecktes `<input>` (winit-Web setzt das teilweise um); Ladegröße (wgpu+cosmic-text → ~3–6 MB wasm vor Kompression, Einschätzung); WebGPU-Abdeckung seit Nov 2025 in allen großen Browsern, Linux-Firefox/Intel-Mac noch lückenhaft → WebGL2-Fallback über wgpu `webgl`-Feature (kein Compute nötig, passt zu uns) | **L** (2–4 Wochen bis Demo, Monate bis robust) |
| **iOS** | wgpu Metal, winit iOS-Backend, objc2-Basis | Touch/Gesten (Scroll-Physik, Long-Press), Soft-Keyboard + IME, Safe-Area (haben wir für macOS), `UIKit`-Fenster statt AppKit, AccessKit hat iOS-Adapter (Einschätzung: jünger), App-Store-Signing/Packaging, Menü/Panels/Haptik neu, Schriften (San Francisco über CoreText-Pfad) | **L** |
| **Android** | wgpu Vulkan/GLES, winit mit android-activity | Touch, Soft-Keyboard (winit-IME-Lücken auf Android sind bekannt), Lifecycle (Surface verloren/neu), JNI (Zwischenablage, Dateien, Schlüsselbund), `cargo-apk`/`cargo-ndk`-Packaging, Schriften (Roboto/Noto per fontdb-Pfad), Accessibility-Adapter (AccessKit-Android ist jung) | **L** |

**Konkurrenz-Realität:** Flutter, Compose Multiplatform (iOS **stabil seit 1.8.0, Mai 2025**; Web/Wasm Beta seit 1.9.0), Slint (Embedded/Mobile) und Makepad (alle Plattformen) sind hier weit voraus. Dioxus erreicht Mobile/Web über WebView/Wasm-DOM, Dioxus Native (Blitz) noch nicht. Für den **Launch: Desktop-Fokus** klar kommunizieren; Web-Demo (WASM) wäre der günstigste Marketing-Gewinn (L, aber isoliert).

## 21. Abhängigkeitsgesundheit und Build-Zeit

**Was Kompilierzeit und Binärgröße dominiert** (Einschätzung aus dem Baum; nicht gemessen): 
1. **wgpu-Stack** (wgpu-core, wgpu-hal, naga, ash/metal/windows, gpu-allocator, objc2-metal, …) – der größte Block. `naga` mit `wgsl-in` plus Backend-Generatoren; Feature `gles` unter Linux zieht GLSL-Backend + `glow`/`khronos-egl`. 
2. **cosmic-text-Stack** (swash, skrifa, read-fonts, harfrust, unicode-*, fontdb, ttf-parser) – groß wegen Font-Tabellen; Dev-Profil swash `opt-level = 1`.
3. **winit + objc2-Welt** (zwei objc2-Generationen!).
4. Optional: `rustls`+`ring`, `ureq`, `keyring` (+ zbus/async-io unter Linux), `ed25519-dalek`+`curve25519-dalek`, `qbsdiff`.

`velt-core` ohne Dependencies, `velt-kit` nur Velt-Crates: gute Hygiene.

**Trimmen (priorisiert):**
1. `objc2` 0.5 → 0.6 und `objc2-foundation`/`app-kit` auf 0.3: entfernt 2–4 Duplikate, teilweise stabilere Bindings (S–M).
2. `wgpu` Linux-Feature `gles` entscheiden (Fallback aktivieren oder streichen).
3. `png` + `zune-jpeg` ok; `serde_json` dreimal im Baum identisch – ok (gleiche Version).
4. cosmic-text-Duplikate (skrifa/read-fonts/font-types) nur durch Upstream-Update lösbar → Issue/PR bei cosmic-text, oder `[patch]`.
5. `[profile.release]`: `lto = "thin"`, `codegen-units = 4`, `strip = true` – für kleinere Binärgröße `opt-level = "s"`-Test, `lto = "fat"` + `codegen-units = 1` für Release-Artefakte (CI-only, Einschätzung 5–15 % kleiner). `panic = "unwind"` ist eine bewusste Entscheidung (Handler-Panics abfangen), kostet etwas Größe.
6. Windows: `windows-sys` 0.52 (veraltet; aktuelle 0.61) – zieht Duplikate gegen wgpu/winit. 
7. `cargo-deny`/`cargo-udeps` in CI (Lizenzen, Duplikate, Advisories). `cargo bloat`/`cargo llvm-lines` für den Binärgrößen-Report.

**Wartungs-/Bus-Faktor** (crates.io, GitHub-API 9.12.2026):

| Projekt | Version | Letzte Aktivität | Bemerkung |
|---|---|---|---|
| wgpu | 31.0.1 | 5.12.2026 | Gfx-rs/Mozilla/Embark-Gemeinschaft, quartalsweise Majors (Breaking!) |
| winit | 0.30.13 / 0.31-beta.5 | 9.12.2026 | 73 Mio. Downloads, kleines Maintainer-Team |
| cosmic-text | 0.19.0 | Push 27.10.2026 | Release-Pause seit April |
| swash | 0.2.10 | 13.11.2026 | Ein-Autor-Projekt (Einschätzung) |
| Parley / Fontique | 0.14.0 | 2.12.2026 | Linebender, finanziert (Google Fonts/Canva u. a., Einschätzung) |
| Vello | 0.12.1 | 7.12.2026 | 0.x, Breaking häufig |
| Taffy | 0.16.1 | 30.11.2026 | breit genutzt |
| AccessKit | 0.25.2 | 9.12.2026 | breit genutzt |
| ureq / rustls | 3.6.0 / 0.23.48 | Dez 2026 | stabil |
| keyring | 4.2.0 vorhanden | 29.8.2026 | wir hinken hinterher |
| Velopack | 1.2.161 | 7.12.2026 | MIT, aktiv |

---

## 22. Mitbewerber im Überblick (Stand Dez 2026)

| Projekt | Version (crates.io) | Plattform | Renderer | Text | Layout | Bemerkung |
|---|---|---|---|---|---|---|
| **GPUI / Zed** | gpui 0.2.2 (30.10.2026 auf crates.io, offiziell seit Okt 2025; Zed zieht GPUI am 23.11.2026 in eigenes Repo, neues crates.io-Release angekündigt) | macOS, Windows, Linux (wgpu seit Feb 2026), iOS/Web-Backends erwähnt | Metal nativ, Linux wgpu, Windows nativ | CoreText / DirectWrite / cosmic-text | Taffy | Sehr schnell, sehr eigenwillig, API instabil |
| **Iced** | 0.14.0 (7.12.2025) – seit einem Jahr kein Release | Win/macOS/Linux/Web | wgpu / tiny-skia | cosmic-text | eigenes | Elm-Modell; „eine weitere experimentelle Version vor 1.0" |
| **egui** | 0.38.0 (1.12.2026) | alle + Web | epaint → wgpu/glow | ab 0.34 Skrifa | Immediate | größte Reichweite, Immediate-Mode-Grenzen |
| **Slint** | 1.19.1 (24.11.2026) | alle + Embedded | FemtoVG / Skia / Software | eigen/Parley (Einschätzung) | eigen, nutzt Taffy (Docs) | **Lizenz:** GPLv3, Royalty-Free (Desktop/Mobile, keine Embedded), kommerziell |
| **Xilem / Masonry** | 0.5.0 (3.12.2026) | Desktop, Android-Beispiel | Vello | Parley | eigen (CSS-näher) | „Übergangsrelease", API noch beweglich |
| **Dioxus** | 0.7.10 stabil, 0.8.0-alpha.4 | alle (WebView/wasm), Native (Blitz) | WebView / Vello | Blitz→Parley | Taffy (CSS) | subsecond, Fullstack, 40k Sterne |
| **Makepad** | 1.0.0 (Mai 2025), „2.0 Splash" laut Dritten (Feb 2026, nicht verifiziert) | alle inkl. Web/Mobile | eigene Shader-Engine | eigen | eigen | Eigene Plattformschicht, sehr eigenes Ökosystem |
| **Freya** | 0.5.4 (6.12.2026) | Desktop | Skia | Skia | Torin | seit 0.4 eigener Reaktivkern |
| **Floem / Lapce** | 0.2.0 (14.11.2024) | Desktop | Vello/Skia/tiny-skia | cosmic-text | Taffy | **Release seit 2 Jahren**, Repo-Push 24.9.2026 |
| **Bevy UI** | bevy 0.20.1 | alle | Bevy-Renderer (wgpu) | cosmic-text/Parley (Einschätzung) | Taffy | für Spiele |
| **Flutter** | 3.47 (12.8.2026), jetzt ≥3.50 | alle | Impeller (Desktop-Standard seit 3.47) | eigene Engine (HarfBuzz/ICU) | eigen | Industriestandard |
| **Compose Multiplatform** | 1.10 (Jan 2026) … | Android, iOS stabil (seit 1.8.0), Desktop, Web Beta | Skia (Skiko) | Skia | eigen | JetBrains |
| **Tauri 2** | 2.13.0 (28.11.2026) | Win/macOS/Linux/Android/iOS | System-WebView | Browser | Browser | 113k Sterne |
| **Electron** | – | Win/macOS/Linux | Chromium | Chromium | Chromium | 80–150 MB |

---

## 23. Direkte Antworten auf die Leitfragen

**SDF-Renderer vs. Vello vs. Skia vs. GPUI.** Richtig für Widget-UI; falsch wäre es, ihn als Allzweck-Vektorrenderer auszubauen. GPUI hat denselben Ansatz gewählt und wird dafür kritisiert (Gradienten/Filter/Blending); es funktioniert für einen Editor, weil UI-Chrome und Text dominieren. Das gleiche gilt für uns. Wo es bricht: Pfade, SVG, Charts mit Flächen, Zoom-Text, große Bilder. Lösung: Pfad-Ebene via resvg→Atlas (kurzfristig), lyon-Mesh (mittel), Vello nur als optionale Canvas-Textur (lang). Skia nur wählen, wenn „vollständiges 2D" wichtiger wird als Binärgröße/Eigenständigkeit.

**cosmic-text+swash vs. Parley+Skrifa vs. Plattformtext.** Funktional gleichauf (alle nutzen harfrust); Parley hat die bessere Pflege, ICU4X-BiDi/Line-Breaking und Fontique (plattformübergreifende Fontsuche); cosmic-text hat die kleinere API und läuft bei uns. Plattformtext gewinnt nur bei „genau wie macOS/Windows aussehen". Unser Pragma-Weg: cosmic-text behalten, Schnittstelle sauber halten, Parley-Wechsel bei Stagnation.

**winit vs. eigene Plattformschicht.** winit behalten. Eigene Schicht = GPUI/Makepad-Niveau Aufwand pro OS, spart kaum Startzeit. Gewinn läge nur bei nativen Menüs/Tabs/Mehrfenster-Verhalten – auf macOS holen wir das bereits per objc2.

**Eigenes Layout vs. Taffy.** Behalten, aber mit Differenztest absichern. Taffy ist die beste Alternative (Zed, Bevy, Slint, Servo nutzen es), nur lohnt der Umbau nicht für v0.2.

**Eigener Hot Patch vs. subsecond.** Anderes Produkt: wir patchen Werte, subsecond patcht Code. Beide sinnvoll; subsecond additiv integrieren (M).

**Eigener Updater vs. Velopack/Sparkle/cargo-packager/Tauri.** Für macOS ist unserer gleichwertig zu Sparkle (Delta, Signatur, Rollback) und besser als Tauri. Windows/Linux fehlen → Velopack (MIT, alle 3 OS, Delta, Rust-SDK) evaluieren.

---

## 24. Top-10-Empfehlungen (priorisiert)

1. **Zwischenablage ersetzen** (Subprozesse → `arboard` bzw. NSPasteboard). S. Behebt Linux-Abhängigkeit von `xclip`, ermöglicht Bilder, spart Latenz. *Vor v0.2.*
2. **Windows/Linux-Schriftpfad fertigstellen**: Schnellstart pro OS, Standardfamilien (Segoe UI Variable, fontconfig `sans-serif`), optional gebündelte Basisschrift (Inter, OFL). S–M. Ohne das ist „Windows/Linux" nur CI-grün, nicht nutzbar. *Vor v0.2.*
3. **SVG/Pfad-Ebene**: `resvg`/`usvg` → Atlas (Feature `svg`), danach lyon für animierte Pfade. M. Größte Funktionslücke gegenüber allen Mitbewerbern; löst Icons und Logos. *v0.2 oder v0.3.*
4. **Updater plattformübergreifend**: Velopack-Adapter (Windows/Linux) hinter derselben `Updater`-API; macOS-Updater bleibt. M–L. *Windows-Launch.*
5. **Echte Plattformtests**: Windows + Linux (X11 und Wayland) auf Hardware, VoiceOver/Narrator/Orca, IME (JP/CN/KR), HiDPI, plus Software-Adapter (`force_fallback_adapter`, lavapipe) in der Linux-CI. M. Behebt „baut in CI" ≠ „funktioniert".
6. **Hot-Patch ehrlich benennen und subsecond als Code-Modus integrieren** (Signal-Arena statt `thread_local` in Prozess-Store). Doku/Texte sofort (S), Integration M.
7. **Abhängigkeiten aufräumen**: objc2 0.5→0.6, keyring 3.6→4.2, windows-sys 0.52→aktuell, `gles`-Feature entscheiden, `cargo-deny` in CI, Binärgrößen-Report. S–M. Weniger Duplikate, kleinere Builds, weniger Sicherheitsrisiko.
8. **Taffy-Differenztest** (proptest, dev-only). S. Macht Layout-Abweichungen sichtbar, ohne Umbau; Entscheidung „Taffy ja/nein" datenbasiert.
9. **Text-Schicht abstrahieren und Parley beobachten** (Spike: ein Wochenende, `velt-text` mit Parley-Backend hinter Feature). Auslöser für Wechsel: cosmic-text ohne Release bis Q1 2027 oder Bidi/Thai-Fehler. S (Spike) / L (Wechsel).
10. **Web-Demo (wasm + WebGPU/WebGL2) als Prototyp** – nicht als Versprechen. L, isoliert: eingebettete Schrift, `web-sys`-Clipboard, Event-Mapping. Größter Marketing-Hebel, zeigt außerdem die Plattformgrenzen des Stacks.

(Ausdrücklich **nicht** empfohlen: Wechsel auf Skia, Vello als Hauptrenderer, eigene Plattformschicht, Wechsel von ureq/rustls, Umbau der Reaktivität.)

---

## 25. Was wir heute schon besser machen als andere

- **Ein Draw-Call, kein Tessellieren, kein Compute**: läuft auf schwacher Hardware (und WebGL2) ohne Compute-Zwang – anders als Vello.
- **Binärgröße 8,5 MB** mit Updater/TLS/Secrets, 0 % CPU im Leerlauf, 0,5–1,4 ms Frame – klar besser als WebView-Stacks und Flutter, auf Augenhöhe mit egui/GPUI.
- **Glas (Dual-Kawase), Squircles, analytische Schatten, OKLab-Farben**: Look, den kein anderes Rust-Framework fertig mitbringt.
- **Tailwind-Klassen nativ** (`.tw`) und **Copy-Paste-Registry** (`velt add`) – Entwicklererfahrung à la shadcn ohne Browser.
- **Updater mit Delta + Ed25519 + Rollback + `codesign --verify`** – besser als Tauri (kein Delta), vergleichbar mit Sparkle; in Rust, ohne FFI.
- **Headless-Modus** mit Skript, Screenshot, Baum-Dump – für KI-/Agent-Workflows und CI besser integriert als bei den meisten Rust-GUIs (egui_kittest, Masonry-Harness sind vergleichbar, aber nicht so ins CLI integriert).
- **AccessKit-Baum wird in Tests gegen `accesskit_consumer` validiert** – das macht kaum ein Framework.
- **Dependency-freier Kern** (`velt-core`, `velt-kit`) und Wohlverhalten (Signals `Copy`, ID-stabiler Zustand, virtuelle Listen mit f64).
- **Virtuelle Liste mit 1 Mio. Zeilen bei 0,48 ms.**

## 26. Wo wir ehrlich schlechter sind

- **Kein SVG, keine allgemeinen Pfade.** Icons sind Handarbeit; Charts nur über Linien/Flächenstreifen/Bögen.
- **Plattformreife.** Ein Fenster; Menüs, Panels, Haptik, Fenster-Metriken nur macOS; Windows/Linux „baut in der CI", nicht auf Hardware belegt. Updater macOS-only. Zwischenablage über Subprozesse.
- **Web, iOS, Android fehlen** – Flutter, Compose, Makepad, Slint, Dioxus sind hier voraus.
- **Text**: kein Hinting, kein Plattform-Text, Fallback-Schriften nur macOS-optimiert, cosmic-text-Rückstand bei harfrust/skrifa.
- **Ökosystem und Reife:** v0.1, 1 Autor-Team (Einschätzung), keine Community-Widgets, keine Produktionsreferenzen; Zed/Slint/Flutter/Compose haben Jahre Feldtest. Slint und Flutter haben dazu Designer-Tools, Doku und Kurse.
- **Hot Patch ist Literal-Tuning**, kein Code-Patching (Dioxus subsecond, Flutter, Compose Hot Reload sind hier überlegen).
- **Reaktivität:** ganzer View-Rebuild pro Dirty; kein Teilbaum-Update.
- **Drag-out, Mehrfenster, Tray, System-Benachrichtigungen** fehlen (Roadmap).
- **Layout:** kein Block/Float, Grid nicht durch Spec-Tests abgesichert.
- **Doku-Drift:** ARCHITECTURE.md (opt-level-Beschreibung) widerspricht der Cargo.toml.

---

## Quellen

- crates.io (Versionen/Release-Daten, abgerufen 9.12.2026 über die crates.io-API): [winit](https://crates.io/crates/winit), [wgpu](https://crates.io/crates/wgpu), [cosmic-text](https://crates.io/crates/cosmic-text), [swash](https://crates.io/crates/swash), [parley](https://crates.io/crates/parley), [skrifa](https://crates.io/crates/skrifa), [taffy](https://crates.io/crates/taffy), [vello](https://crates.io/crates/vello), [vello_hybrid](https://crates.io/crates/vello_hybrid), [xilem](https://crates.io/crates/xilem), [iced](https://crates.io/crates/iced), [egui](https://crates.io/crates/egui), [slint](https://crates.io/crates/slint), [dioxus](https://crates.io/crates/dioxus), [gpui](https://crates.io/crates/gpui), [makepad-widgets](https://crates.io/crates/makepad-widgets), [freya](https://crates.io/crates/freya), [floem](https://crates.io/crates/floem), [bevy](https://crates.io/crates/bevy), [tauri](https://crates.io/crates/tauri), [velopack](https://crates.io/crates/velopack), [cargo-packager](https://crates.io/crates/cargo-packager), [resvg](https://crates.io/crates/resvg), [lyon](https://crates.io/crates/lyon), [accesskit](https://crates.io/crates/accesskit), [keyring](https://crates.io/crates/keyring), [subsecond](https://crates.io/crates/subsecond)
- GitHub-API (Sterne, letzter Push): winit, zed, vello, xilem, parley, dioxus, blitz, iced, egui, slint, makepad, floem, bevy, tauri, velopack, taffy, cosmic-text, swash, resvg, accesskit
- Linebender: [Blog-Index](https://linebender.org/blog/), [Xilem 0.5 / Masonry 0.5](https://linebender.org/blog/xilem-masonry-050/), [Advice for the next 100 Rust GUIs](https://linebender.org/blog/next-100-guis/), [Linebender 2026 Q1](https://linebender.org/blog/tmil-25/)
- [Parley (GitHub)](https://github.com/linebender/parley), [cosmic-text (GitHub)](https://github.com/pop-os/cosmic-text)
- Dioxus: [Releases](https://github.com/DioxusLabs/dioxus/releases), [subsecond-Dokumentation](https://docs.rs/subsecond/latest/subsecond/)
- GPUI: [Zed zieht GPUI in ein eigenes Repo (alphasignal, 23.11.2026)](https://alphasignal.ai/news/zed-breaks-gpui-out-of-its-editor-monorepo-into-a-standalone-rust-package), [gpui: Blade entfernt, Linux-Renderer auf wgpu (PR #46758)](https://git.secluded.site/zed/commit/af8ea0d6c26192c45f44f473c0d4a7d6f72ed018)
- Iced: [Release 0.14.0](https://github.com/iced-rs/iced/releases/tag/0.14.0); egui: [0.34.0-Notes](https://newreleases.io/project/github/emilk/egui/release/0.34.0)
- Slint: [Preise/Lizenzen](https://slint.dev/pricing), [Release 1.14](https://slint.dev/blog/slint-1.14-released)
- Taffy: [docs.rs](https://docs.rs/crate/taffy/latest); Freya: [docs.rs](https://docs.rs/crate/freya/0.4.0)
- Flutter: [What's new in Flutter 3.47](https://flutter.dev/blog/whats-new-in-flutter-3-47), [Impeller](https://docs.flutter.dev/perf/impeller)
- Compose Multiplatform: [1.8.0 (iOS stabil)](https://blog.jetbrains.com/kotlin/2025/05/compose-multiplatform-1-8-0-released-compose-multiplatform-for-ios-is-stable-and-production-ready/embed/), [1.9.0 (Web Beta)](https://blog.jetbrains.com/kotlin/2025/09/compose-multiplatform-1-9-0-compose-for-web-beta/), [1.10.0](https://blog.jetbrains.com/kotlin/2026/01/compose-multiplatform-1-10-0/)
- WebGPU: [web.dev: WebGPU in allen großen Browsern](https://web.dev/blog/webgpu-supported-major-browsers)
- Updater: [Tauri Updater](https://v2.tauri.app/plugin/updater/), [Velopack](https://github.com/velopack/velopack), [Sparkle Delta-Updates](https://sparkle-project.org/documentation/delta-updates/)
- winit: [Releases](https://github.com/rust-windowing/winit/releases)

*Nicht verifiziert und im Text als „Einschätzung" markiert: Binärgrößen der Mitbewerber, wasm-Größen, Windows-Fontscan-Zeiten, Parley-Einsatz in einzelnen Frameworks, Reife der AccessKit-Adapter für iOS/Android, Makepad-2.0-Datum.*
