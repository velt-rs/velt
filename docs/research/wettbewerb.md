# Velt im Wettbewerb – Stand 9. Dezember 2026

Fragen des Owners: *Was machen die anderen unterschiedlich – jeden Punkt? Was machen wir? Was sollten wir noch machen?*

**Methodik und Ehrlichkeit.** Velt-Aussagen sind im Code geprüft (Dateien genannt), nicht aus der README übernommen. Zahlen zu den Wettbewerbern stammen aus den verlinkten Quellen. Wo die Web-Recherche nichts Belastbares lieferte, steht **(Wissensstand, nicht neu geprüft)**. Zu Qt, Electron, SwiftUI und React Native gab die Recherche wenig Neues; dort ist vieles Allgemeinwissen. Blog-Benchmarks zu Tauri/Electron sind uneinheitlich (siehe Abschnitt 13). Keine eigenen Messungen an Fremd-Frameworks.

---

## 1. Velt, wie es wirklich ist (Code-Inventur)

Status: **fertig** / **teilweise** / **fehlt**.

| Bereich | Status | Befund im Code |
|---|---|---|
| Renderer | fertig | `velt-render`: wgpu, SDF, Squircles, analytische Schatten, Kawase-Glas, OKLab. Ein Draw-Call. |
| Layout | fertig | `layout.rs` (970 Z.): Flex + Grid, wrap, abs. Positionierung, Aspect, virtuelle Listen, FLIP-Animation. Kein Subgrid, kein `position: sticky`. |
| Styling | fertig | `tw.rs` + `tw_palette.rs`: Tailwind-Klassen als `.tw("…")`; `theme.rs` (1115 Z.) shadcn-Tokens (OKLCH), `Theme::from_css`, Live-Reload der Theme-Datei, Dark/Light mit OKLab-Überblendung. |
| Animation | fertig | Analytische Federn, `.transition()`, Layout-Animationen, Erscheinen. Keine Timeline/Keyframe-Sequenzen, keine Shared-Element-Transitions, kein Lottie. |
| Text | fertig/teilweise | cosmic-text: Shaping, Bidi, Emoji, Fallback, variable Gewichte. `markdown()` rendert Markdown. **Kein** Rich-Text-Editor, keine Textauswahl über mehrere Elemente (nur in Inputs, unverifiziert für statischen Text). |
| Texteingabe | fertig | `input.rs`, `widgets.rs`: einzeilig, `textarea`, Undo/Redo, IME (CJK, Vorschautext), Passwortmaskierung. Kein Code-Editor, kein Autocomplete-Text, kein Spellcheck. |
| Bilder | teilweise | `image.rs`: PNG, JPEG, Cache, `ImageFit`. **Kein SVG**, kein WebP/GIF/AVIF, kein Video, Kantenlänge bis ca. 1000 px (Atlas). Icons: 30+ eigene Vektor-Icons (`icons.rs`). |
| WebView | fehlt | bewusst (Produktversprechen). |
| Barrierefreiheit | teilweise | `a11y.rs` + `velt-shell/src/a11y.rs`: AccessKit (VoiceOver/Narrator/Orca), Rollen/Zustände, modale Dialoge. Nie mit echten Nutzern geprüft (README-Roadmap). |
| i18n | fertig | `i18n.rs` (419 Z.) + `locale.rs`: Kataloge, `t!`, Plural, Zahlenformat, Systemsprache, Laufzeitwechsel. Neue untracked `locales/`-Ordner. RTL-Layout-Spiegelung: **nicht gefunden**, nur Bidi-Text. |
| Router | fertig | `router.rs`: typisierter Verlauf push/replace/back/forward, Tastenkürzel. Kein URL-/Deep-Link-Mapping, keine Transition-Animationen, keine verschachtelten Routen. |
| Formulare | fertig | `form.rs`: `use_form`, Regeln Required/MinLen/Email/Number/Range/custom. Kein Schema-/Struct-Derive. |
| State | fertig | `Signal<T>` (Copy), `use_state`, Memo. Kein globaler Store/Selector-Ableitung (`Computed`), keine async-Resource (`use_future`) – nur `cloud::spawn_bg`. |
| Widgets (`widgets.rs`, 1326 Z.) | fertig | Typo-Set, 8 Button-Varianten, Icon-Buttons, Toggle/Switch/Checkbox/Slider, Segmented/Tabs, Input/Textarea/Search, Progress/Skeleton/Spinner, Badges, Alert, Kbd, Avatar, Card/Stat-Card, Dialog, Popover, Select, Accordion, Split-Panes (h/v), Theme-Switcher, Markdown, Sparkline. |
| Charts (`charts.rs`) | fertig | Line, Area, Bar, Donut, Ring-Gauge, Sparkline. Keine Achsen-Interaktion/Zoom, keine Scatter/Heatmap. |
| Kit (`velt-kit`) | fertig | Toast, Context-/Dropdown-Menü, Combobox, Calendar/DatePicker, Sheet/Drawer, HoverCard, TreeView, Pagination, Steps, Radio/RadioCards, ToggleGroup (einfach/multi), NumberInput/Stepper, Rating, Chip/TagInput, EmptyState. |
| Registry (`velt add`) | fertig | 9 Vorlagen: analytics, command_palette, updater_ui, data_table, kanban, ai_chat, settings_panel, auth_modal, cloud_sync. Quelltext-Kopie + Lockfile (shadcn-Prinzip). |
| CLI | fertig | `new` (minimal/dashboard/ai-chat/plugin), `add`, `list`, `search`, `docs`, `dev`, `bundle`, `install`, `keygen`, `release`, `doctor`. Erzeugt `AGENTS.md`. **macOS-only** bundling (.app/.dmg). |
| Hot-Patch | fertig/teilweise | `velt dev` + `velt-core/hot.rs`: Zustand bleibt erhalten, aber nur für Konstanten (Abstände, Farben, Texte, Styles); sonstige Rust-Änderungen = Neubau. Kein echtes Funktions-Patching wie Subsecond. |
| Headless | fertig | `--screenshot`, `--script` (≈25 Schritte inkl. assert-id/-text, theme, resize), `--dump-tree`, Exit-Codes, `--locale`. Kein Pixel-Diff/Golden-Vergleich im Framework. |
| Inspector | teilweise | `inspector.rs`: FPS, Frames, Instanzen, Layout-Rahmen. Kein Elementbaum-Browser mit Live-Edit, keine State-Ansicht. |
| Updater | fertig | `velt-update`: Ed25519, bsdiff-Delta, Rollback, kein Downgrade (962+505+362 Z.). Alle 3 OS laut README; praktisch nur macOS getestet. |
| Signieren/Notarisieren | teilweise | macOS vollständig (codesign, notarytool, stapler, DMG). **Windows (Authenticode, MSI/NSIS/MSIX) und Linux (AppImage/deb/rpm/Flatpak) fehlen.** |
| Desktop-Integration | teilweise | macOS: Menüleiste (`macos.rs`), Open/Save/Folder-Panel, Haptik, `open_path`. Datei-Drop (`take_dropped_files`). Clipboard (nur Text; macOS/Windows/Linux-Pfade). Secrets (Keychain). **Datei-Dialoge liefern auf Windows/Linux `None`.** **Fehlen:** Mehrfenster (`App` = ein Fenster), Tray, Benachrichtigungen, Deep Links, Single-Instance, globale Shortcuts, Autostart, Drag-out, Bild-/Datei-Clipboard. |
| Plattformen | teilweise | macOS im Einsatz; Windows/Linux nur CI-Build (`ci.yml`: 3 OS, clippy+test); Web/iOS/Android: fehlt. |
| Release-Größe | gemessen | `target/release/hello` 6,3 MB, `showcase` 8,8 MB (lokale Dateigröße beim Schreiben dieses Berichts; Strip-Einstellung nicht geprüft). |
| KI-Bereitschaft | teilweise | `AGENTS.md` pro Projekt (`registry::agents_md`), `velt docs`, `--dump-tree`, `--script`. **Kein `llms.txt`, kein MCP-Server, kein Repo-`AGENTS.md`, keine Devcontainer.** Website (`website/`) neu, untracked. |
| Veröffentlichung | fehlt | v0.1.0, nicht auf crates.io; `velt` wird per `cargo install --path` installiert. |

---

## 2. Wettbewerber im Kurzprofil (belegt, Stand Dez. 2026)

| Framework | Kern | Belegte Eckdaten |
|---|---|---|
| **Electron** | Chromium + Node | Bundle ca. 85–244 MB je nach Messung, Idle-RAM 150–400 MB ([Hopp-Vergleich](https://dev.to/gethopp/tauri-vs-electron-performance-bundle-size-and-the-real-trade-offs-1el4), [BetterStack](https://betterstack.com/community/guides/scaling-nodejs/tauri-vs-electron-vs-deno-vs-electrobun/)). Vollständigstes Desktop-API, Playwright-E2E, riesiges Ökosystem. |
| **Tauri 2** | System-WebView + Rust | Hello-World 3–9 MB, 6-Fenster-Demo 172 MB RAM vs. 409 MB Electron ([Hopp](https://dev.to/gethopp/tauri-vs-electron-performance-bundle-size-and-the-real-trade-offs-1el4)). Offizielle Plugins: Autostart, Clipboard, Deep Linking, Dialog, Global Shortcut, Notifications, Single Instance, Updater, Window State u. v. m. ([Plugin-Liste](https://v2.tauri.app/plugin/)). Tray als Kernfunktion. Mobile (iOS/Android). WebDriver-Tests nur Windows/Linux offiziell, macOS über Community-Plugins ([Tauri-Doku](https://v2.tauri.app/develop/tests/webdriver/), [WebdriverIO](https://webdriver.io/docs/desktop-testing/tauri/platform-support)). Plattform-Inkonsistenz durch 3 Browser-Engines ([Eltexsoft](https://eltexsoft.com/blog/cross-platform-desktop-app-development-you-re-arguing-about-the-wrong-number/)). |
| **Flutter** | Eigener Renderer (Impeller/Skia), Dart | Ausgereifteste Cross-Plattform-Toolchain mit DevTools, Hot Reload, Golden-Tests, `integration_test`. Offizieller [Dart-&-Flutter-MCP-Server](https://dart.googlesource.com/ai.git/+/6a71aeb/pkgs/dart_mcp_server/README.md) (Hot Reload, Widget-Baum; laut README noch experimentell). Mehrfenster: API existiert im Framework, aber bis 3.44.8 `@internal`, nicht stabil ([Flutter-Blog](https://flutter.dev/blog/desktop-windowing-apis), [Bericht](https://startdebugging.net/2026/08/how-to-enable-multi-window-support-in-a-flutter-desktop-app/)). Canonical als strategischer Desktop-Partner. |
| **Compose Multiplatform** | Skia, Kotlin | iOS stabil (1.8), Web-Target seit 1.9 Beta ([JetBrains](https://blog.jetbrains.com/kotlin/2025/09/compose-multiplatform-1-9-0-compose-for-web-beta/)); Desktop (JVM) mit Hot Reload (Wissensstand). JVM-Footprint. |
| **React Native macOS/Windows** | Native Widgets, JS | Microsoft-gepflegt; nativer Look, JS-Bridge; Expo hat offiziellen MCP-Server ([Expo MCP](https://docs.expo.dev/mcp/)). Desktop-Reife geringer als Mobile (Wissensstand). |
| **Qt/QML** | C++/QML, Scene Graph | Dual-Lizenz: LGPLv3 (Relink-Pflichten, einige Module nur GPL) oder kommerziell ([Qt Lizenzen](https://doc.qt.io/qt-6/licensing.html)). Reifste Desktop-Toolkit (Mehrfenster, Tray, Accessibility, i18n inkl. RTL, Tooling). Preise 2026 nicht geprüft. |
| **SwiftUI** | Apple | UX-Messlatte: Materialien, Federn, Navigation, Menüs, VoiceOver, Previews. Nur Apple. |
| **GPUI / gpui-component** | Zed, Rust, GPU | GitHub-Seite (Longbridge) nennt ca. 22k Sterne, 75+ Komponenten, virtuelle Tabelle, Dock-Layout, Editor mit Tree-sitter/LSP, Markdown/HTML, Charts, AccessKit-Rollen und Tests im Headless-Fenster, Web via WASM ([GitHub](https://github.com/longbridge/gpui-component)). Hinweis: Die abgerufene Seite hieß `gpui-kit`; Zahlen mit Vorsicht. Weitere Kits: [adabraka-ui](https://docs.rs/adabraka-ui) (80+), [guise-ui](https://docs.rs/crate/guise-ui/1.5.0) (120+). IME laut [2025-Survey](https://redlib.hackliberty.org/r/rust/comments/1jyy8u2/2025_survey_of_rust_gui_libraries) korrekt. |
| **Iced** | Elm-Architektur, wgpu/tiny-skia | 32,2k Sterne, MIT, „experimental“, Debug-Tooling mit Time-Travel ([GitHub](https://github.com/iced-rs/iced)). Laut Survey ohne Narrator-Support und wenig a11y ([Survey](https://redlib.hackliberty.org/r/rust/comments/1jyy8u2/2025_survey_of_rust_gui_libraries)). Hot Reload via Subsecond-Adoption ([Quelle](https://alternativeto.net/news/2025/11/dioxus-0-7-brings-hot-patching-wgpu-rendering-and-axum-integration)). |
| **egui** | Immediate Mode | 32,7k Sterne; Web, Linux, Mac, Windows, Android; AccessKit in eframe standardmäßig an; Standard-Widgets, `egui_kittest` für Tests ([GitHub](https://github.com/emilk/egui)). |
| **Slint** | Eigene DSL | 1.15 (4. Feb 2026): dynamisches Grid, Android/iOS Safe-Area/Keyboard-Properties, Live-Preview-Fixes, OKLCH-Farben, WGPU 28 ([Blog](https://slint.dev/blog/slint-1.15-released)); inzwischen 1.16. Tri-Lizenz (GPL/Royalty-free/kommerziell, Wissensstand). Embedded-Fokus, LSP/VS-Code. |
| **Dioxus 0.7** | React-artig, RSX | 40,1k Sterne, MIT/Apache; Desktop per WebView, experimentell per WGPU („Dioxus Native“/Blitz) oder Freya; Android/iOS; **Subsecond-Hot-Patching** (`dx serve --hotpatch`, experimentell) auch für Nicht-Dioxus-Projekte ([GitHub](https://github.com/DioxusLabs/dioxus), [Neuigkeit](https://alternativeto.net/news/2025/11/dioxus-0-7-brings-hot-patching-wgpu-rendering-and-axum-integration)). `dx`-CLI mit Templates, Bundling. Native APIs erst für 0.8 geplant. |
| **Xilem** | Linebender, Masonry | 5,6k Sterne, „experimental“, Parley/AccessKit-Stack, Rust 1.96 MSRV ([GitHub](https://github.com/linebender/xilem)). |
| **Makepad** | Eigene Shader-/DSL, Metal/DX11/GL | 7,6k Sterne, MIT; Live-Design-DSL, `makepad run --ahead` mit JIT-Hot-Patch, **Shift+F10 schickt annotierte Bildschirmanfragen an einen Coding-Agent**, Widget-Storybook, Plattformen inkl. iOS/Android/Quest/WASM ([GitHub](https://github.com/makepad/makepad)). |
| **Freya** | Skia, Dioxus-Verwandtschaft | 3,5k Sterne, 0.5 stabil / 0.6-alpha; Button, Switch, Slider, VirtualScrollView, Calendar, ColorPicker, Code-Editor, Rich-Text, Terminal, Plotting, Routing, Fluent-i18n; `freya-testing` (Headless-Runner mit Klick-Simulation und Render-Datei) ([GitHub](https://github.com/marc2332/freya)). |
| **Floem** | Lapce, wgpu/Vello | 4,4k Sterne, „maturing“; Klassen-Theming, Transitions, Keyframes, Springs, Light/Dark, Fluent-i18n, Taffy (Flex+Grid), Element-Inspector ([GitHub](https://github.com/lapce/floem)). IME/a11y nicht dokumentiert. |

Wichtig: **Velt hat sehr viel Überschneidung mit Floem/GPUI/Freya** – der Raum „Rust-native GPU-UI“ ist 2026 voll. Das Alleinstellungsmerkmal muss aus der Kombination kommen (Abschnitt 6).

---

## 3. Große Matrix

Legende: ✓ vorhanden, ~ teilweise/experimentell, ✗ fehlt, ? nicht geprüft. Bei Velt aus dem Code (Abschnitt 1).

| Dimension | Velt | Electron | Tauri 2 | Flutter | Compose MP | RN desktop | Qt/QML | SwiftUI | GPUI(+comp.) | Iced | egui | Slint | Dioxus 0.7 | Xilem | Makepad | Freya | Floem |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Null-bis-App-Befehl | ~ `cargo install --path`, `velt new` (nicht publiziert) | ✓ `npm create` | ✓ `create-tauri-app` | ✓ `flutter create` | ✓ Wizard | ~ | ~ Installer | ✓ Xcode | ✗ kein CLI | ✗ | ✗ (eframe-Template) | ~ Template | ✓ `dx new` | ✗ | ~ | ✗ | ✗ |
| Komponenten (Breite) | ~ ca. 50 + 9 Vorlagen | ✓ (Web) | ✓ (Web) | ✓ Material/Cupertino | ✓ | ✓ | ✓ | ✓ | ✓ 75+ | ~ | ~ | ✓ | ✓ (Web) | ~ | ✓ Storybook | ✓ | ~ |
| Design-System | ✓ shadcn/OKLCH | ✓ (CSS) | ✓ (CSS) | ~ Material | ~ | ✗ | ~ Styles | ✓ HIG | ~ | ✗ | ✗ | ~ Material/Fluent | ✓ (CSS) | ✗ | ~ | ~ Material | ~ |
| Dark Mode/Theme live | ✓ (animiert) | ✓ | ✓ | ✓ | ✓ | ~ | ✓ | ✓ | ✓ | ~ | ✓ | ✓ | ✓ | ~ | ✓ | ✓ | ✓ |
| Layout | ✓ Flex+Grid | ✓ CSS | ✓ CSS | ✓ | ✓ | ✓ Flex | ✓ | ✓ | ✓ Flex | ~ | ~ | ✓ | ✓ CSS | ✓ | ~ | ✓ | ✓ Taffy |
| Animation | ✓ Federn+FLIP | ✓ CSS/JS | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ~ | ~ | ✗ | ✓ | ✓ CSS | ~ | ✓ Shader | ~ | ✓ |
| Rich Text/BiDi/Emoji | ~ Bidi+Emoji, kein RTE | ✓ | ✓ | ~ | ~ | ✓ | ✓ | ✓ | ~ | ~ | ~ | ✓ | ✓ | ~ | ✗ | ✓ | ~ |
| SVG/Video/WebView | ✗ SVG, ✗ Video, ✗ WebView | ✓✓✓ | ✓✓✓ | ✓ SVG-pkg, Video-pkg, WebView-pkg | ~ | ~ | ✓ | ✓ | ~ | ~ SVG | ~ | ✓ SVG | ✓ | ~ | ~ | ✓ | ~ |
| Screenreader | ~ AccessKit | ✓ Chromium | ✓ WebView | ✓ | ✓ | ✓ nativ | ✓ | ✓ | ~ AccessKit | ✗ | ~ AccessKit | ✓ | ✓ | ~ | ✗ | ~ | ✗ |
| IME | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ~ | ~ | ✓ | ✓ | ? | ? | ? | ✗/~ |
| i18n/RTL | ~ i18n ja, RTL-Spiegelung nein | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ~ | ✗ | ✗ | ✓ gettext | ✓ | ✗ | ✗ | ✓ Fluent | ✓ Fluent |
| Router/Forms/State | ✓ / ✓ / ✓ | Web-Libs | Web-Libs | ✓ Pakete | ✓ | ✓ | ✓ | ✓ | ~ | ✓ Elm | ✗ | ✓ | ✓ | ~ | ~ | ✓ Routing | ~ |
| Mehrfenster | ✗ | ✓ | ✓ | ~ nicht stabil | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ~ | ~ | ✓ | ✓ |
| Native Menüs / Tray | ~ Mac-Menü / ✗ | ✓/✓ | ✓/✓ | ~ | ✓ | ✓ | ✓ | ✓ | ✓ | ✗ | ✗ | ~ | ✓ | ✗ | ✗ | ~ | ~ |
| Notifications, Deep Links, Single-Instance, Global-Shortcut, Autostart | ✗ alle | ✓ | ✓ (Plugins) | ~ Pakete | ~ | ~ | ✓ | ✓ | ~ | ✗ | ✗ | ✗ | ✓ (via Tauri/WebView) | ✗ | ✗ | ✗ | ✗ |
| Datei-Dialog / DnD / Clipboard | ~ nur macOS / ✓ drop / ~ nur Text | ✓ | ✓ | ✓ Pakete | ✓ | ✓ | ✓ | ✓ | ✓ | ~ | ~ rfd | ✓ | ✓ | ~ | ~ | ✓ | ~ |
| Hot Reload | ~ nur Werte/Style, Zustand bleibt | ✓ Vite HMR | ✓ HMR | ✓ stateful | ✓ | ✓ Fast Refresh | ~ QML-Reload | ✓ Previews | ✗ | ~ Subsecond | ✗ | ✓ Live-Preview | ✓ Subsecond | ✗ | ✓ JIT | ✗ | ✗ |
| Devtools | ~ Inspector | ✓ Chrome | ✓ WebView-Inspector | ✓ DevTools | ✓ | ✓ | ✓ | ✓ | ✓ Inspector | ✓ Time-Travel | ✓ Inspektion | ✓ | ✓ | ✗ | ~ | ✗ | ✓ Inspector |
| Headless-Test / Golden | ✓ Script+PNG+Tree; ✗ Diff | ✓ Playwright | ~ WebDriver (Mac extern) | ✓ Widget+Golden+integration_test | ✓ | ✓ | ✓ Squish/QtTest | ✓ XCUITest | ✓ headless | ✗ | ✓ kittest | ✓ | ~ | ✓ Masonry-Tests | ✗ | ✓ freya-testing | ✗ |
| KI: llms.txt / MCP | ✗ / ✗ (AGENTS.md ✓) | ~ Playwright-MCP | ~ Community-MCP | ✓ offizieller MCP | ? | ✓ Expo-MCP | ✗ | ✓ Xcode-Agent (Wissensstand) | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ~ Agent-Hook | ✗ | ✗ |
| Installer/Signieren | ~ nur macOS | ✓ Forge/Builder | ✓ NSIS/MSI/DMG/AppImage | ✓ Toolchain | ✓ | ✓ | ✓ IFW | ✓ | ✗ | ✗ | ✗ | ~ | ✓ `dx bundle` | ✗ | ✗ | ✗ | ✗ |
| Auto-Update | ✓ Delta+Ed25519 | ✓ Squirrel/electron-updater (kein Delta, Wissensstand) | ✓ Plugin (signiert) | ~ Pakete | ~ | ~ | ✓ Maintenance Tool | ✓ Store/Sparkle | ✗ | ✗ | ✗ | ✗ | ✓ | ✗ | ✗ | ✗ | ✗ |
| Plattformen | macOS ✓, Win/Linux ~ CI | Win/Mac/Lin | Win/Mac/Lin + iOS/Android | alle 6 | Desktop+iOS+Android+Web (beta) | Mac/Win + Mobile | alle + Embedded | Apple | Mac/Win/Lin + Web | + Web | + Web, Android | + Embedded, Android/iOS | alle | Mac/Win/Lin | + Web, iOS, Android | Mac/Win/Lin, Web, Android | Mac/Win/Lin |
| Reife/Community | v0.1, keine | sehr hoch | hoch | sehr hoch | hoch | mittel | sehr hoch | – | 22k★ | 32k★ | 33k★ | mittel | 40k★ | 5,6k★ | 7,6k★ | 3,5k★ | 4,4k★ |

---

## 4. Was die anderen anders machen – je Dimension

**1. Installation / Null-bis-App.** Tauri (`create-tauri-app`), Flutter (`flutter create`) und Dioxus (`dx new`) liefern in einem Befehl ein laufendes Fenster. Dioxus bringt die ganze Toolchain (`dx serve/bundle`) in einer CLI. Rust-Konkurrenten GPUI/Iced/egui/Xilem/Floem haben **gar kein Scaffolding**. *Velt:* `velt new` mit vier Templates ist besser als jedes Rust-GUI-Pendant – aber nur nach `cargo install --path`. **Lernen:** `cargo install velt-cli` plus Einzeiler-Installer (`install.sh` existiert), `velt new` vor dem ersten Build `doctor` prüfen lassen, und den ersten Kompilierlauf (wgpu: Minuten) ehrlich kommunizieren oder per Prebuilt-Cache mildern.

**2. Komponenten.** gpui-component (75+), Freya (Calendar, ColorPicker, Code-Editor, Terminal, Plotting), Makepad (Storybook). **Es fehlen Velt:** Daten-Tabelle (nur als Registry-Vorlage), Code-Editor, Rich-Text-Editor, Color-Picker, Dock-/Panel-Layout, Menüleiste, Navigation-Menu, Carousel, Collapsible, OTP-Input, Date-Range/Time-Picker, Range-Slider, Scatter-/Heatmap-Charts, Dateibaum mit Drag, Terminal. **Lernen:** Makepads/Floems Widget-Galerie als Doku, die zugleich Test ist.

**3. Styling/Theming.** Velt ist hier mit shadcn-Tokens + Tailwind + CSS-Theme-Import **bereits führend unter den Rust-Frameworks** (Floem: Klassen-Theming, Slint: Material/Fluent-Stile). SwiftUI bleibt Messlatte für Plattform-Look (Vibrancy, System-Akzentfarbe, Dynamic Type). **Lernen:** Akzentfarbe/Systemschriftgröße vom OS übernehmen (SwiftUI), `prefers-reduced-motion` respektieren.

**4. Layout/Animation/Text.** Floem nutzt Taffy (Flex+Grid) wie Velt, Slint hat dynamische Grids. Flutter und SwiftUI haben Shared-Element-/Hero-Transitions, Makepad Shader-Animation. **Lernen:** Hero-/Shared-Element-Übergänge für Router, `reduce-motion`, Rich Text mit Auswahl über Absätze (Freya, Flutter `SelectionArea`).

**5. Bilder/SVG/Video/WebView.** Slint, Flutter, Freya und alle Web-Stacks können SVG; Tauri/Electron betten WebView ein; Dioxus Native/Blitz rendert HTML/CSS nativ. Velt: nur PNG/JPEG. **Lernen:** `resvg`-SVG ist der billigste große Gewinn; WebView-Einbettung als optionales Feature (`wry`) würde das Tauri-Argument „aber ich brauche Markdown/Stripe/OAuth“ entkräften.

**6. Barrierefreiheit/i18n.** Flutter, Qt, Compose, SwiftUI und Chromium sind seit Jahren in Screenreadern erprobt. Unter den Rust-Frameworks gelten Dioxus, Slint und egui als vollständig bei Narrator ([2025-Survey](https://redlib.hackliberty.org/r/rust/comments/1jyy8u2/2025_survey_of_rust_gui_libraries)); Iced und Floem hinken. Velt nutzt AccessKit wie Xilem/egui. **Lernen:** Qt/Flutter spiegeln das Layout für RTL; Floem/Freya haben Fluent (ICU-Plural, Geschlecht) statt `schlüssel = Text`.

**7. Routing/Forms/State.** Flutter/Compose haben ausgereifte Navigatoren mit Transitions und typisierten Routen; Dioxus hat verschachtelte Routen mit URL-Mapping; Iced erzwingt Elm-Architektur (Time-Travel debuggbar). Velt: einfach und gut, aber ohne Resource/Async-Primitive (`use_resource`) und ohne Store. **Lernen:** Dioxus-`use_resource`, Flutter-Riverpod-ähnliche abgeleitete Signale (`Computed`).

**8. Desktop-Integration.** **Hier ist die größte Lücke.** Tauri liefert Tray, Notifications, Deep Links, Single-Instance, Global Shortcut, Autostart, Window-State als **gepflegte Plugins** ([Liste](https://v2.tauri.app/plugin/)); Electron hat alles eingebaut. GPUI/Qt/Compose haben Mehrfenster. Flutter hat es noch nicht stabil. **Lernen:** Tauri-Plugin-Schnitt kopieren: jedes Feature ein kleines Crate/Feature-Flag (`velt-tray`, `velt-notify`, …), plus Window-State-Persistenz.

**9. Hot Reload/Devtools.** Flutter: zustandserhaltender Hot Reload + DevTools-Elementbaum. Dioxus: **Subsecond** patcht beliebige Rust-Funktionen zur Laufzeit. Makepad: JIT-Live-Design. Slint: Live-Preview. Floem/GPUI: Element-Inspector. Velt patcht nur Konstanten; das ist ehrlich, aber enger als Subsecond. **Lernen:** Subsecond direkt integrieren (Dioxus bietet es für Nicht-Dioxus-Projekte, [Quelle](https://alternativeto.net/news/2025/11/dioxus-0-7-brings-hot-patching-wgpu-rendering-and-axum-integration)) – das wäre ein günstiger Gewinn. Inspector um Elementbaum mit Klick-zum-Quelltext erweitern.

**10. Testing.** Flutter: Widget-Tests, Golden-Tests, `integration_test`. Playwright für Electron. egui: `kittest`. Freya: `freya-testing`. GPUI: Headless-Fenster mit A11y-Assertions. Tauri: WebDriver, auf macOS nur über Dritte. **Velt hat mit `--script`/`--dump-tree` ein sehr kompaktes E2E-Modell**, aber keinen Pixel-Vergleich gegen Referenzbilder und kein Test-Crate für `cargo test` (Komponenten in-process ohne Binary starten). **Lernen:** `velt::test::Harness` + `assert_snapshot!` (Flutter-Golden, egui `kittest`).

**11. KI-Bereitschaft.** Flutter: offizieller [MCP-Server](https://dart.googlesource.com/ai.git/+/6a71aeb/pkgs/dart_mcp_server/README.md) mit Hot Reload und Widget-Baum. Expo: [MCP](https://docs.expo.dev/mcp/) mit Simulator-Interaktion. Tauri: nur Community-MCP ([hypothesi](https://github.com/hypothesi/mcp-server-tauri), [moinsen](https://github.com/moinsen-dev/tauri-plugin-mcp)) – **ein Feld, das offiziell frei ist**. Makepad: Shift+F10 sendet annotierte Screenshots an einen Agent. llms.txt: Anthropic, Cloudflare, Stripe, Vercel liefern es; Agenten lesen `llms-full.txt` laut Mintlify mehr als zweimal so oft wie `llms.txt` ([Übersicht](https://index.mintlify.com/blog/what-is-llms-txt)); Messungen zur Wirkung sind widersprüchlich ([Ahrefs](https://www.ahrefs.com/blog/llmstxt-study/)). Ich fand keine Belege, dass Flutter oder Tauri llms.txt führen. **Velt-Vorsprung:** `--dump-tree` + `--screenshot` + `--script` sind genau das, was ein MCP-Server braucht, und `velt new` schreibt eine `AGENTS.md`.

**12. Packaging/Update.** Tauri: NSIS/MSI/DMG/AppImage/deb + signierter Updater-Plugin. Electron: Forge/builder + Squirrel. [Velopack](https://docs.rs/crate/velopack/latest) hat Rust-Crate, Installer und Delta-Pakete für Win/Mac/Linux. Sparkle ist macOS-Standard (Wissensstand). Velt: Updater mit bsdiff-Delta und Rollback sind stark; Installer/Signatur nur macOS. **Lernen:** Windows-Pfad (NSIS/MSI + Authenticode/Azure Trusted Signing) und AppImage; oder Velopack für den Installer-Teil nutzen und den eigenen Delta-Updater dort einhängen.

**13. Performance.** Siehe Abschnitt 5.

**14. Plattformen.** Flutter und Compose: alle sechs; Makepad, egui, Slint, Dioxus, Freya: Web und/oder Mobile; Iced: Web. Velt: macOS-first, wie Zed. Das ist legitim, aber Windows und Linux müssen für ein „Desktop-Framework“ vor dem Launch real laufen.

**15. Ökosystem/Doku/Lizenz.** Dioxus (40k★) und egui/Iced (32k★) haben Community; Flutter/Electron/Qt Millionen Nutzer. Lizenzen: Velt MIT/Apache wie Dioxus, GPUI, Makepad (MIT), Iced (MIT) – kein Qt-Lizenzproblem. Geschäftsmodell: Qt, Slint kommerziell/dual; Zed finanziert GPUI; Velt: keines definiert.

---

## 5. Performance-Zahlen im Vergleich (mit Vorsicht)

| Metrik | Velt (README + `target/release`) | Tauri | Electron |
|---|---|---|---|
| Binary/Bundle | hello 6,3 MB, showcase 8,8 MB (Release-Datei, lokal) | 3–9 MB „Hello World“, 57 MB in Beispiel mit viel Inhalt | 85–244 MB (Blogs), 323 MB (BetterStack, Juli 2026) |
| RAM | **nicht gemessen** – Lücke | 172 MB bei 6 Fenstern (Hopp) | 409 MB bei 6 Fenstern |
| Kaltstart | 180–300 ms (warm) bis erstes Pixel, Ziel <100 ms | 311 ms bis 380 ms (uneinheitlich) | 1.420 ms in einem Test |
| Idle-CPU | 0 % (kein Event → kein Frame) | WebView-abhängig | Chromium-Prozesse |
| Frame-Zeit | 0,48–1,39 ms CPU/Frame (M1) | – | – |

Quellen: [Hopp](https://dev.to/gethopp/tauri-vs-electron-performance-bundle-size-and-the-real-trade-offs-1el4), [BetterStack](https://betterstack.com/community/guides/scaling-nodejs/tauri-vs-electron-vs-deno-vs-electrobun/), [Tauri-vs-Electron-Zusammenfassung](https://tech-insider.org/tauri-vs-electron-2026/). Alle Fremdzahlen sind Blog-Messungen ohne einheitliche Methodik. Vor dem Launch **selbst messen** (gleiche App, gleiche Maschine, `/usr/bin/time -l`, `vmmap`), sonst nicht als Vergleich verwenden. Der Kaltstart von Velt liegt **nicht** besser als Tauri – der README-Satz „schneller als Tauri“ ist nicht belegt.

---

## 6. Was wir haben, das andere nicht haben (ehrlich)

1. **shadcn/ui-Design-System nativ in Rust** mit OKLCH-Tokens, `Theme::from_css` (CSS aus shadcn kopieren) und Tailwind-`.tw()`; keiner der Rust-Konkurrenten hat das. Floem/Slint haben Themes, aber keinen Web-Designer-Workflow.
2. **Copy-Paste-Registry (`velt add`)** nach shadcn-Prinzip mit Lockfile, das lokale Änderungen schützt. GPUI-Kits sind Crates; ein Quelltext-Besitz-Modell ist neu in Rust.
3. **Rendering-Qualität**: Squircles, analytische Schatten, Milchglas mit Kawase, OKLab-Verläufe in einem Draw-Call – Linear/Apple-Optik. Unter den Rust-Frameworks sehe ich das so nicht (Wissensstand, nicht verglichen).
4. **Headless-Script-Sprache mit Exit-Codes + `--dump-tree` + `AGENTS.md`**: agentenfähige UI-Tests ohne zusätzlichen Treiber, auch auf macOS (wo Tauri WebDriver nur über Dritte läuft).
5. **Signierter Delta-Updater mit Rollback und Downgrade-Schutz im Framework**, plus `velt release`. Tauri hat Updater, aber ohne Delta (Wissensstand).
6. **0 % Idle-CPU und Panic-Fänger**: Fehler in Handlern beenden die App nicht, `set_error_hook` für Crash-Reporting.
7. **Eingebauter System-Schlüsselbund** (`secrets`) für API-Keys – passend für KI-Apps.
8. **Hot-Patch mit erhaltenem Zustand** (Dialog, Eingaben, Fokus) – eng, aber ohne Rust-Toolchain-Hacks.
9. **Starke Einsteiger-Ergonomie**: `Signal<T>` ist `Copy`, ein Zustandsmodell ohne `Rc<RefCell>`/Lifetimes.

Nicht als USP verkaufen: „keine WebView“ (alle Rust-GUI-Frameworks), „GPU-nativ“ (GPUI, Makepad, Iced, Freya, Floem), „Accessibility“ (AccessKit haben egui, Xilem, GPUI).

---

## 7. Was uns fehlt – Top 25 (Nutzen/Aufwand)

Tag: **0.2** = Launch-Blocker, **0.3**, **später**. Aufwand: S/M/L.

| # | Lücke | Wer macht es besser | Aufwand | Tag |
|---|---|---|---|---|
| 1 | **Veröffentlichen auf crates.io** + `cargo install velt-cli` + Release-Binaries (Install-Skript existiert) | alle | S | **0.2** |
| 2 | **Windows und Linux real getestet**: Datei-Dialoge (liefern `None`), Fenster-Look, Schriften, Clipboard, a11y | Tauri, Flutter, egui | L | **0.2** |
| 3 | **Windows-Bundling**: NSIS/MSI + Authenticode; Linux: AppImage/deb | Tauri, Electron, Velopack | M | **0.2** |
| 4 | **Doku-Seite + llms.txt/llms-full.txt + Markdown-Variante je Seite + Repo-`AGENTS.md`** (Website liegt bereits, untracked) | Anthropic, Vercel, Cloudflare | S | **0.2** |
| 5 | **Eigene Performance-Messung gegen Tauri/Electron/egui/GPUI** (RAM, Start, Idle, Größe) mit reproduzierbarem Skript; README-Satz „schneller als Tauri“ nur mit Beleg | – | M | **0.2** |
| 6 | **SVG** (resvg), plus WebP/GIF, größere Bilder | Slint, Flutter, Freya | M | **0.2** |
| 7 | **Native Dialoge/Benachrichtigungen plattformübergreifend** (`rfd`-artig, `notify-rust`): Open/Save/Message, Benachrichtigung | Tauri-Plugins | M | **0.2** |
| 8 | **Test-Harness für `cargo test`** (`velt::test`, `assert_snapshot!` mit Toleranz, Golden-Dateien) | Flutter, egui kittest, Freya | M | **0.2** |
| 9 | **MCP-Server `velt mcp`** (Baum, Screenshot, Klick, Skript) – offiziell frei im Rust/Tauri-Raum, Flutter hat einen | Flutter, Expo | M | **0.2** (leichte Variante) / 0.3 |
| 10 | **Mehrfenster** (zweites Fenster, Dialogfenster, Palette) | GPUI, Qt, Iced, Electron | L | 0.3 |
| 11 | **Tray-Icon, Single-Instance, Deep Links, globale Shortcuts, Autostart, Window-State** (als Feature-Crates) | Tauri-Plugins | L | 0.3 |
| 12 | **Daten-Tabelle als Kern-Widget** (sortieren, Spaltenbreite, Auswahl, virtuell) statt Vorlage | gpui-component | M | 0.3 |
| 13 | **Subsecond-Hot-Patching** für beliebige Funktionen | Dioxus | M–L | 0.3 |
| 14 | **Inspector-Elementbaum** mit Auswahl, Stilanzeige, „Quelltext öffnen“ | Flutter, Floem, GPUI | M | 0.3 |
| 15 | **RTL-Layoutspiegelung + `reduce-motion` + Dynamic Type** | Qt, Flutter, SwiftUI | M | 0.3 |
| 16 | **Screenreader-Test mit echten Nutzern** (VoiceOver, NVDA), a11y-Bericht veröffentlichen | Flutter, Qt | M | 0.3 |
| 17 | **Code-Editor/Rich-Text-Editor-Widget** (Textauswahl über mehrere Absätze) | gpui-component, Freya | L | später |
| 18 | **WebView-Einbettung** (optional, `wry`) | Tauri, Electron | L | später |
| 19 | **Async-/Resource-Primitive** (`use_resource`, Abbruch, Laden/Fehler), `Computed`-Signale | Dioxus, Riverpod | M | 0.3 |
| 20 | **Color-Picker, Date-Range, Time-Picker, OTP, Range-Slider, Carousel, Menüleiste (Widget)** | Freya, shadcn | M | 0.3 |
| 21 | **Router-Transitions, verschachtelte Routen, typisierte URL-Muster** | Dioxus, Flutter | M | später |
| 22 | **Windows/Linux-Updater praktisch erproben** (Rollback, Dateisperren, Admin-Rechte) | Velopack, Squirrel | M | 0.3 |
| 23 | **Bundle-Signierung ohne Apple-Konto-Hürde**: `velt doctor` prüft Zertifikate, `velt release` CI-Vorlage (GitHub Actions) | Tauri, Electron-Builder | S | 0.3 |
| 24 | **Web-Target (WASM/WebGPU)** für Doku-Playground | egui, Makepad, Slint | L | später |
| 25 | **Mobile (iOS/Android)** | Flutter, Slint, Makepad, Dioxus, Tauri | L | später |

Zusätzlich für 0.2 sinnvoll, aber klein: Video-Tutorials/„Zero to app in 5 minutes“-Seite (Dioxus gibt zu, das sei bei ihnen ein Defizit), Roadmap-Datei mit ehrlichen „fehlt“-Punkten (steht in der README), Issues-Vorlagen, CONTRIBUTING.

---

## 8. Positionierung für den Launch

**Positionierungstext (Vorschlag).** *Velt ist das Framework für Desktop-Apps, die aussehen wie Linear und sich anfühlen wie Zed – ohne Browser, ohne JavaScript, in reinem Rust. Es bringt das, was Web-Teams lieben (shadcn-Design-System, Tailwind-Klassen, Hot-Patching, fertige Komponenten zum Kopieren) und den GPU-Renderer, den Web-Stacks nicht haben (Squircles, echtes Milchglas, Federn, 0 % CPU im Leerlauf). Apps lassen sich ohne Fenster testen und von KI-Agenten bedienen (`--script`, `--dump-tree`, `AGENTS.md`). Heute ist Velt macOS-first und noch nicht für jede Plattform-Funktion gerüstet (Mehrfenster, Tray, Windows-Installer); wer diese braucht, nimmt weiter Tauri oder Qt – wer eine schöne, schnelle, testbare App auf dem Mac bauen will, findet hier den kürzesten Weg.*

**Fünf Aussagen, die wir mit Zahlen belegen können (nach eigener Messung vor dem Launch).**

1. **Klein:** Release-Binary 6,3 MB (`hello`) / 8,8 MB (`showcase`), ein Prozess, kein Runtime-Download – im Vergleich zu 85–323 MB bei Electron laut Blogs. *Aktion:* Strip/LTO-Einstellung dokumentieren, `hello` gegen `create-tauri-app` und `eframe`-Hello auf demselben Rechner messen.
2. **Schnell im Frame:** 0,48–1,39 ms CPU pro Frame bei 216–2.188 Elementen (M1, Retina, README); Budget bei 120 Hz = 8,33 ms. *Aktion:* Skript im Repo, das die Zahl reproduziert.
3. **Still im Leerlauf:** 0 % CPU ohne Eingabe, weil kein Event zu keinem Frame führt. *Aktion:* `top`/`powermetrics`-Messung als Beleg beilegen, RAM dazu messen (fehlt bisher).
4. **Testbar ohne Fenster:** ein Befehl rendert Screenshot + UI-Baum + Prüfung mit Exit-Code (`--script`, 25 Schritte). *Beleg:* CI-Beispiel in der README; Vergleich: Tauri WebDriver auf macOS nur über Drittanbieter-Plugins ([Tauri-Doku](https://v2.tauri.app/develop/tests/webdriver/)).
5. **Sicher aktualisierbar:** Ed25519-Signatur vor jedem Schreibzugriff, bsdiff-Delta, automatischer Rollback, Downgrade-Schutz – 3 Krypto-/Pfad-Angriffsklassen mit Tests abgedeckt. *Aktion:* Update-Größe einer realen Delta-Veröffentlichung (z. B. showcase 0.1.0→0.1.1) als MB-Zahl angeben.

Nicht behaupten: „schneller als Tauri“, „Windows/Linux fertig“, „vollständig barrierefrei“, „Kaltstart <100 ms“ – bis Messung oder Test vorliegen.

---

## 9. Quellenverzeichnis

- Tauri-Plugins: https://v2.tauri.app/plugin/ · WebDriver: https://v2.tauri.app/develop/tests/webdriver/ · https://webdriver.io/docs/desktop-testing/tauri/platform-support
- Tauri-MCP (Community): https://github.com/hypothesi/mcp-server-tauri · https://github.com/moinsen-dev/tauri-plugin-mcp
- Tauri vs. Electron Zahlen: https://dev.to/gethopp/tauri-vs-electron-performance-bundle-size-and-the-real-trade-offs-1el4 · https://betterstack.com/community/guides/scaling-nodejs/tauri-vs-electron-vs-deno-vs-electrobun/ · https://tech-insider.org/tauri-vs-electron-2026/ · https://eltexsoft.com/blog/cross-platform-desktop-app-development-you-re-arguing-about-the-wrong-number/
- Flutter MCP: https://dart.googlesource.com/ai.git/+/6a71aeb/pkgs/dart_mcp_server/README.md · Windowing: https://flutter.dev/blog/desktop-windowing-apis · https://startdebugging.net/2026/08/how-to-enable-multi-window-support-in-a-flutter-desktop-app/
- Compose Multiplatform 1.9: https://blog.jetbrains.com/kotlin/2025/09/compose-multiplatform-1-9-0-compose-for-web-beta/
- Expo MCP: https://docs.expo.dev/mcp/
- Qt-Lizenzen: https://doc.qt.io/qt-6/licensing.html
- gpui-component: https://github.com/longbridge/gpui-component · https://docs.rs/adabraka-ui · https://docs.rs/crate/guise-ui/1.5.0
- Iced: https://github.com/iced-rs/iced · egui: https://github.com/emilk/egui · Xilem: https://github.com/linebender/xilem · Makepad: https://github.com/makepad/makepad · Freya: https://github.com/marc2332/freya · Floem: https://github.com/lapce/floem
- Slint 1.15: https://slint.dev/blog/slint-1.15-released
- Dioxus: https://github.com/DioxusLabs/dioxus · 0.7-Hot-Patching: https://alternativeto.net/news/2025/11/dioxus-0-7-brings-hot-patching-wgpu-rendering-and-axum-integration
- Rust-GUI-Survey 2025 (a11y/IME): https://redlib.hackliberty.org/r/rust/comments/1jyy8u2/2025_survey_of_rust_gui_libraries
- llms.txt: https://llmstxt.org/ · https://index.mintlify.com/blog/what-is-llms-txt · https://www.ahrefs.com/blog/llmstxt-study/
- Velopack: https://docs.rs/crate/velopack/latest

**Lücken dieser Recherche:** Sterne/Zahlen stammen von der GitHub-Startseite zum Abrufzeitpunkt, nicht aus der API; für Electron-, SwiftUI-, Qt- und React-Native-Details lieferte die Suche wenig, dort Wissensstand. Preise (Qt, Slint) und RAM-/Startwerte für Flutter/Compose/Qt nicht geprüft.
