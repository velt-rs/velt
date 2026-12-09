# Vorlagen für `velt new`

## `project-extras/` – Dateien für jedes neue Projekt

Jede Datei unter `project-extras/` landet in **jedem** Projekt, das `velt new` anlegt (alle
Templates, auch `plugin`). Der Pfad relativ zu `project-extras/` ist der Pfad im Projekt – auch
Punkt-Ordner wie `.github/workflows/ci.yml` oder `.devcontainer/devcontainer.json`.

`build.rs` bettet den Ordner beim Bauen der CLI ein. Neue Datei anlegen genügt – kein Code nötig.
`cargo test -p velt-cli` prüft, dass alles eingebettet ist und sich in ein Projekt schreiben lässt.

Platzhalter (in Pfad und Inhalt; Binärdateien bleiben unverändert):

| Platzhalter        | `velt new meine-app` | `velt new kpi --template plugin` |
|--------------------|----------------------|----------------------------------|
| `{{name}}`         | `meine-app`          | `kpi`                            |
| `{{package_name}}` | `meine-app`          | `velt-kpi`                       |
| `{{crate_name}}`   | `meine_app`          | `velt_kpi`                       |
| `{{velt_version}}` | Version der CLI, z. B. `0.2.0` | dito                   |
| `{{template}}`     | `minimal`            | `plugin`                         |
| `{{run}}`          | `cargo run`          | `cargo run --example demo`       |

Andere `{{…}}` bleiben stehen – `${{ matrix.os }}` in GitHub-Workflows funktioniert also.

Die Extras sind englisch (sie landen in Projekten auf der ganzen Welt) und gelten für alle
Templates – Befehle zum Starten daher als `{{run}} -- --screenshot …`, nie fest `cargo run`.

Regeln:

- Extras ersetzen gleichnamige Standarddateien (`README.md`, `AGENTS.md`).
- `.gitignore` wird zusammengeführt, die Schutzzeilen (`/keys`, `*.key`) bleiben.
- `Cargo.toml`, `Cargo.lock` und `src/…` erzeugt das Template – solche Extras werden übersprungen.
  Ein `Cargo.toml` irgendwo im Ordner würde außerdem `cargo package` stören (der Unterordner gälte
  als eigenes Paket und fehlte in der veröffentlichten CLI) – der Test schlägt dann an.
- `.gitkeep`, `.DS_Store` u. Ä. werden nie kopiert.
- Wurzel-`.gitignore` beachten: `*.png` ist dort ausgeschlossen; Bilder hier also mit
  `git add -f` einchecken, sonst fehlen sie im crates.io-Paket (`scripts/release-rehearsal.sh`
  vergleicht das Paket mit diesem Ordner).
