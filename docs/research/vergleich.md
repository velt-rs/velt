# Velt im Messvergleich – Stand 9. Dezember 2026

Zusammenfassung für den Owner: Welche Aussagen dürfen auf Website und README, welche nicht.
Methode, Rohdaten und Einschränkungen: `bench/compare/README.md`. Neu messen: `scripts/compare.sh`.

**Aufbau.** Dieselbe App (960×640, Sidebar mit 50 Einträgen, Header mit Zähler, Texteingabe, Button,
24 Karten) in Velt, egui 0.38, Iced 0.14, Slint 1.19, Tauri 2.13 und Electron 45; Tauri und Electron
mit derselben HTML-Datei (ohne React). MacBook Air M1, macOS 27.3, rustc 1.95, Release-Builds.
Startzeit überall gleich gemessen (Fenster per `CGWindowListCopyWindowInfo` sichtbar), 20
verschachtelte Läufe, Median; RAM/CPU über den ganzen Prozessbaum. GPUI wurde **nicht** gemessen
(braucht rustc ≥ 1.96, hier 1.95; Kern-GPUI hat kein Texteingabefeld).

**Wichtigster Vorbehalt:** Die Zeitmessung lief auf einer stark ausgelasteten Maschine (Load 15–100,
andere Agenten haben kompiliert). Größen und Abhängigkeiten sind endgültig, Zeiten und Speicher sind
Richtwerte. Der Orchestrator wiederholt sie am Ende auf ruhiger Maschine (`scripts/compare.sh --fresh`);
die Zahlen unten dann ersetzen.

## Ergebnisse

| | Velt | egui | Iced | Slint | Tauri 2 | Electron |
|---|---:|---:|---:|---:|---:|---:|
| Executable (MB) | 8,5 | 11,3 | 8,1 | 13,3 | 3,2 | .app 263,5 |
| .app / gezippt (MB) | 8,5 / 3,7 | – | – | – | 3,2 / 1,4 | 263,5 / 119,2 |
| Fenster sichtbar, Median (ms)* | 291 | 316 | 316 | 633 | 400 | 463 |
| RSS nach 5 s / 60 s (MB) | 94 / 86 | 107 / 91 | 91 / 82 | 98 / 81 | 161 / 68 | 328 / 317 |
| Footprint nach 60 s (MB) | 53 | 58 | 46 | 81 | 83 | 104 |
| Prozesse | 1 | 1 | 1 | 1 | 4 | 4 |
| Idle-CPU (30 s) | 0,03 % | 0,00 % | 0,00 % | 0,03 % | 0,10 % | 0,03 % |
| Crates (npm) | 136 | 179 | 152 | 262 | 215 | (0 Laufzeit, 52 Build) |
| Clean-Build, CPU-Sekunden | 454 | 627 | 477 | 774 | 370 | 4 (Packen) |
| Inkrementell, CPU-Sekunden | 180 | 201 | 208 | 200 | 49 | 3 |

\* unter Last (Median-Load 33) – Unterschiede unter ~100 ms zwischen Velt, egui und Iced sind Rauschen.

## Was wir sagen dürfen (mit Zahlen)

1. **„Ein Velt-Fenster mit Inhalt ist ~8,5 MB groß (3,7 MB gezippt) – das ist ein Bruchteil von Electron
   (263 MB / 119 MB gezippt), rund 30× kleiner.“** Gemessen, endgültig. Gleiche App.
2. **„Velt belegt etwa die Hälfte des Speichers von Tauri und ein Drittel von Electron.“** RSS inkl.
   aller Kindprozesse nach 5 s: Velt 94 MB, Tauri 161 MB, Electron 328 MB (Faktor 1,7 bzw. 3,5);
   Footprint (Activity-Monitor-Wert): Velt 53 MB, Tauri 83 MB, Electron 104 MB. Formulierung vorsichtig:
   „deutlich weniger als“ und die Methode verlinken. Nach 60 s fällt Tauri im RSS auf 68 MB (macOS
   komprimiert WebKit-Speicher) – deshalb nicht allein den 5-s-Wert zitieren und Footprint danebenstellen.
3. **„Ein Prozess, keine Helfer.“** Velt/egui/Iced/Slint: 1 Prozess; Tauri 4, Electron 4 (Main, GPU,
   Renderer, Netzwerk).
4. **„Im Leerlauf (nahezu) 0 % CPU.“** Gemessen 0,03 % (Median, 30 s). Nicht „exakt 0 %“ schreiben: ein
   Lauf maß 0,47 % bei hoher Last; alle Frameworks liegen zwischen 0 und 0,1 %, das ist **kein**
   Alleinstellungsmerkmal (egui/Iced messen ebenso 0).
5. **„Fenster in ~0,3 s sichtbar, auf Augenhöhe mit egui und Iced, schneller als Slint, Tauri und
   Electron im Median.“** Nur mit dem Zusatz „gleiche App, M1, gemessene Mediane, Last-Bedingungen
   siehe Bericht“; vor Veröffentlichung auf ruhiger Maschine wiederholen. Velt zeigt sein Fenster erst
   nach dem ersten Frame, die Web-Stacks zeigen zuerst ein leeres Fenster – der Vergleich ist also eher
   zu Velts Nachteil, aber es ist kein Time-to-first-paint.
6. **Weniger Abhängigkeiten als die anderen Rust-Frameworks:** 136 Crates gegenüber 152 (Iced), 179
   (egui), 215 (Tauri), 262 (Slint). Richtig, aber Randargument (Velt zählt eigene 6 Crates mit).
7. Erlaubt als Rohdaten: Velt-Start „erster Frame nach ~180 ms“ (eigener Trace, Warmstart) bleibt eine
   Velt-eigene Zahl und gehört nicht in die Vergleichstabelle.

## Was wir nicht sagen dürfen

- **„Kleiner als Tauri.“** Falsch: Tauri 3,2 MB gegen Velt 8,5 MB (Tauri nutzt die System-WebView, die
  nicht mitgezählt wird, und das Größenprofil `opt-level = "s"`). Ehrlich: „Velt: ~8,5 MB, Tauri: ~3 MB
  plus System-WebView, Electron: ~260 MB“.
- **„Kleinste/sparsamste Rust-GUI.“** Iced ist bei Größe (8,1 MB) und Footprint (46 MB) gleichauf oder
  besser; egui hat gleiche Leerlauf-CPU. Velt gewinnt bei diesen Messgrößen nur gegen die Web-Stacks
  (und Slint beim Footprint/Größe).
- **„Schneller starten als egui/Iced.“** Median 291 vs. 316 ms bei Load 33 und Streuung bis 650 ms:
  statistisch nicht belegbar.
- **„Schneller als Tauri/Electron“ als pauschale Aussage** (Rendering, Scrollen, Tippen, Frame-Zeiten):
  nicht gemessen. Scroll-/Tipp-CPU und Frame-Zeiten fehlen (synthetische Eingaben brauchen
  Bedienungshilfen-Rechte; `tools/scrollsim` ist vorbereitet).
- **Kaltstart-Zahlen** (erster Start nach Installation, Gatekeeper-Prüfung): nicht gemessen.
- **Aussagen zu GPUI**, Windows, Linux, große Listen, Text-lastige oder animierte UIs: nicht gemessen.
- **Build-Zeit als Vorteil oder Nachteil.** Alle Rust-Frameworks brauchen 2–3 Minuten (CPU 370–774 s)
  für den sauberen Release-Build und ~40–50 s inkrementell; Electron „baut“ in Sekunden. Velt ist
  nicht schneller als egui/Iced, nur etwas günstiger als Slint/egui in CPU-Zeit; Messung unter Last.
- **Speicher in der alten README-Lücke:** die Zahl „kein RAM gemessen“ ist jetzt geschlossen; die
  Aussage „weniger RAM als egui/Iced“ ist falsch (egui 107 MB / Iced 91 MB RSS gegen Velt 94 MB).

## Hinweise für die nächste Messung

- Auf ruhiger Maschine: `scripts/compare.sh --fresh` (≈ 30 min), danach `results/RESULTS.md` und die
  Tabellen in `bench/compare/README.md` aktualisieren.
- Velt-Stand: gemessen wurde Revision `046f409` (nach dem Performance-Merge). Mit `VELT_SNAPSHOT=<rev>`
  festlegen.
- Offen: GPUI (rustc ≥ 1.96 nötig), Scroll-/Tipp-CPU (Bedienungshilfen-Recht fürs Terminal),
  echte Kaltstart-Messung, zweites Velt-Profil mit Tauris Größen-Einstellungen
  (`opt-level = "s"`, `panic = "abort"`), Windows/Linux.
