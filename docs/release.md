# Release-Anleitung (für den Maintainer)

Ein Release ist ein Tag `v<version>`. Alles Weitere erledigt `.github/workflows/release.yml`:

| Job | Was passiert |
|---|---|
| **Prüfen** | Tag = `version` in `Cargo.toml`? `scripts/release.sh check --tag`: Repo-Slug in Cargo.toml, install.sh und install.ps1 gleich, MSRV dazu auch in Cloud-Setup und Guide, interne Versionen passen, CHANGELOG-Abschnitt fertig, Guide-Kopien für `velt docs` und `llms.txt` aktuell, alle Vorlagen im velt-cli-Paket |
| **velt (5×)** | `cargo build --release -p velt-cli` für `aarch64-apple-darwin` (cross-kompiliert auf `macos-15-intel`), `x86_64-apple-darwin` (auf `macos-15-intel`), `x86_64-unknown-linux-musl` (`ubuntu-latest`), `aarch64-unknown-linux-musl` (`ubuntu-24.04-arm`), `x86_64-pc-windows-msvc` (`windows-latest`, CRT statisch). Prüft `velt --version` und dass Linux statisch gelinkt ist, packt mit `scripts/release-package.sh`. **Installer-Probe:** der Einzeiler läuft auf dem Runner gegen das frische Archiv (lokaler Server, SHA-256 inklusive) – `curl … \| sh` auf macOS (arm64) und Linux, `irm … \| iex` mit Windows PowerShell 5.1 auf Windows; danach muss `velt self-update --check` gegen denselben Server „is up to date“ melden |
| **crates.io-Pakete prüfen** | `cargo package` aller Crates – jedes baut aus seinem Paket |
| **velt bundle (3×)** | Rauchtest auf `macos-15-intel`, `windows-latest`, `ubuntu-latest`: `velt new smoke` (Velt aus dem Checkout) + `velt add updater-ui`, dann `velt bundle --id rs.velt.smoke --url-scheme velt-smoke --update-url … --update-key …` (Profil `dist` aus `velt new`, im Rauchtest ohne LTO). Prüft je System die Dateien, das URL-Schema und die eingebettete Update-URL; macOS Info.plist + Signatur + Headless-Screenshot, Linux `.deb` (`desktop-file-validate`, installieren, Screenshot mit lavapipe), Windows Versionsinfo der `.exe` (velt-build) und einen stillen Installer-Durchlauf mit Registry-Prüfung und Deinstallation (Inno Setup per `choco`). Ein Headless-Start unter Windows läuft nur als Hinweis. Pakete, Log und Screenshots als Artefakt `bundle-smoke-<OS>` |
| **crates.io** | `scripts/release.sh publish` in der geschützten Umgebung `crates-io`: alle Crates in Abhängigkeitsreihenfolge, schon Veröffentlichtes wird übersprungen |
| **GitHub-Release** | Archive, `SHA256SUMS`, `install.sh`, `install.ps1`, `VERSION` und Ed25519-Signaturen (`*.sig`, `*.sig.ssh`); Text = CHANGELOG-Abschnitt + Installationsbefehle |

Die Reihenfolge ist Absicht: erst crates.io, dann das GitHub-Release. Erst das Release macht die
Version für den Einzeiler und `velt self-update` sichtbar – und neue Projekte brauchen dann sofort
`velt = "<version>"` von crates.io.

## Einmalig einrichten

### GitHub

1. **Organisation und Repo anlegen.** Eingetragen ist überall `velt-rs/velt` – das gibt es noch nicht
   (Stand 9.12.2026: `github.com/velt-rs` antwortet 404). Entweder die Organisation `velt-rs` mit dem
   Repo `velt` anlegen, oder einen anderen Ort nehmen und an diesen Stellen ändern:
   `repository`/`homepage` in `Cargo.toml`, `DEFAULT_REPO` in `install.sh`, `$defaultRepo` in
   `install.ps1` (dazu die Links in README, `docs/`, CHANGELOG und Website).
   `scripts/release.sh check` meldet, wenn die drei Stellen nicht zusammenpassen.
2. **Öffentlich.** Der Einzeiler lädt anonym von `github.com/<org>/<repo>/releases/latest/download/…`;
   bei einem privaten Repo geht das nicht. Die ARM-Linux-Runner (`ubuntu-24.04-arm`) sind für
   öffentliche Repos kostenlos.
3. **Actions-Rechte:** Settings → Actions → General → Workflow permissions: „Read repository contents“
   genügt – der Release-Job fordert `contents: write` selbst an.
4. **Umgebung `crates-io`:** Settings → Environments → New environment `crates-io`
   - Required reviewers: du selbst – dann wartet der Publish-Schritt, bis du ihn freigibst (letzte
     Chance nach dem Bauen aller Binaries).
   - Deployment branches and tags: „Selected“ → Tag-Regel `v*`.
   - Environment secret `CARGO_REGISTRY_TOKEN` (siehe unten).
5. Optional: Settings → Rules → Rulesets → Tags `v*` – nur Maintainer dürfen sie anlegen und löschen.

### crates.io

1. Auf crates.io mit GitHub anmelden und die E-Mail-Adresse bestätigen (ohne geht kein Publish).
2. **Namen:** `velt`, `velt-cli`, `velt-core`, `velt-update`, `velt-render`, `velt-text`, `velt-ui`,
   `velt-kit`, `velt-shell`, `velt-testing` sind frei (Stand 9.12.2026) – reserviert sind sie erst
   mit dem ersten Publish. Wer sie vorher belegt, blockiert das Release.
3. **Token:** Account Settings → API Tokens → New Token
   - Name: `velt-release (GitHub Actions)`, Ablauf z. B. 90 Tage
   - Scopes: `publish-new` und `publish-update`, Crates: Muster `velt*`
   - als `CARGO_REGISTRY_TOKEN` in die Umgebung `crates-io` (nicht als Repo-Secret).
4. **Tempolimit für neue Crates:** crates.io nimmt neue Crates nur gebremst an (etwa 5 sofort, dann
   eins je 10 Minuten). Beim ersten Release mit 10 neuen Crates wartet `scripts/release.sh publish`
   deshalb selbst und versucht es erneut – der Job „crates.io“ kann so bis zu ~50 Minuten laufen
   (Limit des Jobs: 120 Minuten). Alternative: vorab bei help@crates.io um ein höheres Limit bitten.
5. Später, wenn die Crates existieren: **Trusted Publishing** statt Token (crates.io → Crate →
   Settings → Trusted Publishing: Repo, Workflow `release.yml`, Umgebung `crates-io`; im Workflow
   `rust-lang/crates-io-auth-action@v1` und `id-token: write`). Dann das Token löschen.

### Lokal

`git`, Rust (rustup), `python3`, `perl`, `curl` – auf dem Mac kommen alle mit den Xcode Command
Line Tools.

## Vorher proben

### Lokal: frischer Nutzer, ohne GitHub und ohne Upload

```sh
scripts/release-rehearsal.sh start          # velt bauen, alle Crates packen, Server auf http://127.0.0.1:<port>/
scripts/release-rehearsal.sh run            # frischer Nutzer (neues HOME + CARGO_HOME), alles mit Zeiten
scripts/release-rehearsal.sh run --no-rust  # dasselbe für jemanden ohne Rust (rustup-Attrappe)
scripts/release-rehearsal.sh shell          # von Hand: Shell als frischer Nutzer
scripts/release-rehearsal.sh stop           # Server stoppen
scripts/release-rehearsal.sh clean          # alles der Probe löschen
```

`run` prüft der Reihe nach: Einzeiler (`curl … | sh` gegen den lokalen Server, SHA-256 inklusive),
`velt --version` in einer neuen Shell, `velt doctor`, `velt new demo` (muss `velt = "<version>"` von
crates.io eintragen, keinen Pfad), `cargo build` kalt, Screenshot per `cargo run -- --screenshot`,
`velt dev` bis zum Fenster plus ein Hot-Patch und Strg+C (App beendet, Patch-Datei gelöscht),
`velt add command-palette` mit erneutem Build,
`velt bundle` (macOS) und `velt self-update --check/--dry-run`. Die Velt-Crates kommen dabei aus den
gepackten `.crate`-Dateien (`[patch.crates-io]` in der config.toml des frischen `CARGO_HOME`), alles
andere wirklich von crates.io. Geteilt wird nur `RUSTUP_HOME` (die Toolchain), sonst nichts.
Der Webserver hört nur auf 127.0.0.1; ist Port 8765 belegt, nimmt `start` einen freien.
Die Warnung „patch `velt-update …` was not used in the crate graph“ ist dabei normal: das Template
nutzt das Feature `updater` nicht, der Patch steht nur für alle Fälle da.

Rechenzeit: der kalte `cargo build` des Demo-Projekts lädt und kompiliert auf dem Mac rund 140 Crates
(Linux ~230; im Cargo.lock stehen 357, viele nur für andere Plattformen); `velt bundle`
baut danach noch einmal alles im Release-Profil. Mit `--no-bundle` / `--no-dev` lassen sich Schritte
weglassen, `--install-only` hört nach `velt new` auf (gut für `--no-rust`).

### Lokal: die CLI für Windows und Linux prüfen

```sh
scripts/release-cross-clippy.sh     # cargo clippy -p velt-cli -p velt-update -p velt-build für x86_64-pc-windows-msvc und x86_64-unknown-linux-gnu
```

`velt-update` bringt über `qbsdiff` C-Code mit (`cdivsufsort`), dessen Build-Skript einen
C-Compiler für das Ziel verlangt – auf dem Mac fehlt der für Windows und Linux. Clippy linkt aber
nicht: Das Skript setzt `CC_<ziel>`/`AR_<ziel>` auf Attrappen, die nur leere Objekt- und
Archivdateien anlegen. Fehlende Rust-Ziele holt es mit `rustup target add`. Echte Binaries für die
Ziele baut nur die CI (Job „velt (5×)“). Dasselbe gilt für `velt bundle`: verpackt wird immer für
das laufende System, Windows-Installer und `.deb` entstehen also nur im Job „velt bundle (3×)“ (oder
auf einem Windows-PC bzw. im Dev-Container `docker/dev`).

### In GitHub Actions: Probelauf ohne Veröffentlichung

Actions → Release → „Run workflow“ (auf `main` oder einem Branch). Baut alle fünf Binaries, prüft die
Crates mit `cargo package`, setzt das Release zusammen und hängt es als Artefakt `release-dry-run` an
– veröffentlicht nichts (veröffentlicht wird nur bei einem gepushten Tag). Die Installer-Probe im
Build-Job führt dabei beide Einzeiler auf macOS, Linux und Windows aus; **vor dem ersten Release
einmal so laufen lassen** – sie ist bisher nur lokal (macOS, Linux-Container, PowerShell 7 im
Container) erprobt, nicht auf einem echten Windows. Von Hand auf einem eigenen Rechner: Artefakt laden,
Ordner mit `python3 -m http.server` bereitstellen und

```sh
curl -fsSL https://<rechner>/install.sh | VELT_INSTALL_BASE=https://<rechner> sh
```

```powershell
$env:VELT_INSTALL_BASE = 'https://<rechner>'; irm https://<rechner>/install.ps1 | iex
```

## Release machen

1. **CHANGELOG.md vervollständigen.** Der Abschnitt `## [0.3.0] - UNRELEASED` ist aus dem Git-Log
   vorformuliert; die Markierung `<!-- ORCHESTRATOR: … -->` muss raus, sonst verweigert
   `scripts/release.sh` den Tag.
2. **Prüfen** (mit `cargo package` aller Crates, ein paar Minuten):

   ```sh
   scripts/release.sh check 0.3.0
   ```

3. **Version setzen, committen, taggen** – pusht nicht:

   ```sh
   scripts/release.sh 0.3.0
   ```

   Setzt `version` im Workspace und bei allen internen Abhängigkeiten (`velt-core = { …, version = … }`),
   aktualisiert `Cargo.lock`, datiert den CHANGELOG-Abschnitt, prüft alles noch einmal und legt den
   Commit „Velt 0.3.0“ und den annotierten Tag `v0.3.0` an. Zeigt außerdem Stellen, die noch die
   alte Version nennen (z. B. `velt = { version = "0.1", … }` im README) – die bitte von Hand
   anpassen und mit in den Commit nehmen, bevor du pushst (`git commit --amend`, dann
   `git tag -f -a v0.3.0 -m "Velt 0.3.0"`).
   Ohne Commit/Tag, nur setzen und prüfen: `scripts/release.sh 0.3.0 --no-tag`.
4. **Pushen:**

   ```sh
   git push origin main
   git push origin v0.3.0
   ```

5. In Actions → Release zusehen. Nach den Builds wartet „crates.io“ auf deine Freigabe (Umgebung
   `crates-io`) – freigeben.
6. **Danach:** Einzeiler auf einem frischen Rechner oder in einer VM ausprobieren, `velt self-update
   --check` sollte die neue Version kennen, crates.io-Seiten ansehen (docs.rs baut von selbst),
   README-Schnellstart auf den Einzeiler umstellen, falls noch nicht geschehen.

## Release-Signatur (Vertrauensanker)

`install.sh` und `velt self-update` vertrauen einem fest eingebauten Ed25519-Schlüssel:

- `install.sh` prüft `SHA256SUMS` gegen `SHA256SUMS.sig.ssh` (OpenSSH-SSHSIG, Namespace `velt`,
  mit `ssh-keygen -Y verify`) oder `SHA256SUMS.sig` (Base64-Ed25519, mit OpenSSL 3), bevor
  Archive geladen/geprüft werden. Fehlt eine gültige Signatur, bricht der Installer ab.
- `velt self-update` lädt `install.sh` bzw. `install.ps1` samt `.sig`, prüft die Signatur mit dem
  verankerten Schlüssel und führt das Skript erst danach aus.

Der öffentliche Schlüssel steht in `install.sh` (`RELEASE_PUBKEY`, `RELEASE_PUBKEY_SSH`,
`RELEASE_PUBKEY_DER`) und in `crates/velt-cli/src/selfupdate.rs` (`RELEASE_PUBLIC_KEY`);
`scripts/release.sh check` prüft, dass die Base64-Keys übereinstimmen. Der geheime Schlüssel liegt
**nur** in GitHub Actions als Repository-Secret `VELT_RELEASE_KEY` (Base64-Seed, letzte Zeile der
Datei aus `velt keygen`; Format wie `keys/velt-release.key`). Der Release-Workflow bricht bei
`PUBLISH=true` ab, wenn das Secret fehlt. Ein Wechsel des Schlüssels erfordert ein Update der
Konstanten in `install.sh`/`selfupdate.rs` und macht alte, bereits heruntergeladene Installer
unbrauchbar – den Schlüssel sicher aufbewahren.

Lokal signieren (z. B. für eine Probe):

```sh
velt sign --key keys/velt-release.key dist/SHA256SUMS dist/install.sh dist/install.ps1
# schreibt jeweils .sig (Base64) und .sig.ssh (OpenSSH)
```

Proben (Release-Workflow, `scripts/release-rehearsal.sh`) verwenden einen ephemeren Testschlüssel
und setzen für den Installer `VELT_INSTALL_PUBKEY_SSH` (nur für lokale Tests; im Normalbetrieb
nicht setzen). Der Dry-Run signiert mit einem frischen Testschlüssel, nicht mit dem verankerten.

## Wenn etwas schiefgeht

- **Ein Build scheitert, nichts veröffentlicht:** Fehler beheben und committen, dann den Tag
  verschieben:

  ```sh
  git tag -d v0.3.0
  git push origin :refs/tags/v0.3.0
  scripts/release.sh 0.3.0        # Version steht schon → taggt nur neu
  git push origin main v0.3.0
  ```

- **Publish halb durch** (Tempolimit, Netz, Token abgelaufen): beheben, dann in Actions „Re-run
  failed jobs“ – schon veröffentlichte Crates werden übersprungen, danach läuft das GitHub-Release.
- **Fehler nach dem Publish:** Versionen auf crates.io lassen sich nicht löschen, nur zurückziehen
  (`cargo yank --version 0.3.0 velt` – bestehende Lockfiles bauen weiter). Also 0.3.1 machen.
- **GitHub-Release fehlt, Crates sind da:** „Re-run failed jobs“ – oder von Hand mit dem Artefakt:
  `gh release create v0.3.0 dist/* --title "Velt 0.3.0" --notes-file release-notes.md --verify-tag`.

## Was wo liegt

| Datei | Zweck |
|---|---|
| `install.sh`, `install.ps1` | Installer – werden unverändert als Release-Assets hochgeladen; `install.sh` prüft die signierte `SHA256SUMS` |
| `velt sign` | signiert Release-Dateien (`<datei>.sig` + `<datei>.sig.ssh`) mit `--key <secret>` |
| `scripts/release.sh` | `check` (inkl. Schlüssel-Konsistenz), Version setzen + Tag, `notes`, `crates`, `publish` |
| `scripts/release-package.sh` | Archive `velt-<ziel>.tar.gz`/`.zip` und `SHA256SUMS` (CI und Probe) |
| `scripts/release-rehearsal.sh` | lokale Generalprobe |
| `scripts/release-cross-clippy.sh` | Clippy der CLI, von velt-update und velt-build für Windows und Linux von einem Mac aus |
| `.github/workflows/release.yml` | der Release-Ablauf |
| `crates/velt-cli/Cargo.toml` | `[package.metadata.binstall]` – `cargo binstall velt-cli` nimmt dieselben Archive |
| `CHANGELOG.md` | Keep a Changelog; der Abschnitt der Version wird zum Release-Text |
| `docs/install.md` | Installationsanleitung für Nutzer (Englisch) |
