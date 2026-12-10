#!/usr/bin/env bash
# Velt – Einrichtung für Cloud- und CI-Umgebungen ohne eigenes Image
# (Claude Code im Web, Codex Cloud, GitHub Actions, frische Ubuntu/Debian-Maschinen).
#
# Installiert, was Velt unter Linux ohne GPU und ohne Bildschirm braucht:
#   1. Systempakete: Build-Abhängigkeiten, Mesa-Software-Rendering (lavapipe/Vulkan,
#      llvmpipe/EGL) und Schriften (Inter, Noto inkl. Emoji & CJK, DejaVu)
#   2. Rust stable mit rustfmt + clippy (nur falls nötig – vorhandenes rustup wird genutzt)
#   3. die `velt`-CLI (aus diesem Repo, sonst von crates.io bzw. Git)
#   4. `cargo fetch` im Projekt – danach klappen Builds auch ohne Netz (Codex: Agent-Phase offline)
#
# Idempotent und schnell: Vorhandenes wird erkannt und übersprungen; ein zweiter Lauf dauert Sekunden.
#
#   bash scripts/cloud-setup.sh                   # alles
#   bash scripts/cloud-setup.sh --prebuild        # zusätzlich den Workspace vorab bauen
#   bash scripts/cloud-setup.sh --only packages   # nur Systempakete (so nutzt es docker/dev/Dockerfile)
#   bash scripts/cloud-setup.sh --skip cli,fetch  # Schritte auslassen
#   bash scripts/cloud-setup.sh --check           # nichts installieren, nur den Stand zeigen
#
# Schritte: packages, rust, cli, fetch (dazu optional prebuild). Exit-Code ≠ 0 nur mit --strict,
# wenn ein Schritt scheitert – sonst läuft das Setup weiter und meldet das Problem am Ende.
# Doku: docs/ai/cloud-agents.md
set -uo pipefail

# Quelle der velt-CLI, wenn kein Repo-Checkout da ist (Platzhalter bis zur Veröffentlichung –
# derselbe Wert wie `repository` in der Workspace-Cargo.toml).
VELT_GIT_URL="${VELT_GIT_URL:-https://github.com/velt-rs/velt}"
# ↓ rust-version aus Cargo.toml – scripts/release.sh check prüft, dass beide gleich sind.
MSRV="1.89"

# Systempakete (Ubuntu 22.04+/Debian 12+). Eine Liste für Cloud-Setup, CI und docker/dev/Dockerfile.
PKGS_BUILD=(ca-certificates curl git jq build-essential pkg-config)
# Fenster, Tastatur, Screenreader – wie in .github/workflows/ci.yml.
PKGS_LINUX=(libxkbcommon-dev libxkbcommon-x11-0 libwayland-dev libx11-dev libxcursor-dev libxrandr-dev libxi-dev libdbus-1-dev)
# Software-Rendering ohne GPU: lavapipe (Vulkan) und llvmpipe (EGL/GLES, ohne X11 über „surfaceless“).
PKGS_MESA=(mesa-vulkan-drivers libvulkan1 vulkan-tools libegl1 libegl-mesa0 libgl1-mesa-dri)
# Schriften, die velt-text unter Linux sucht (Inter → Noto Sans → DejaVu) plus Fallback für Symbole,
# Emoji und CJK – sonst zeigen Screenshots Kästchen statt Zeichen.
PKGS_FONTS=(fonts-inter fonts-noto-core fonts-noto-color-emoji fonts-noto-cjk fonts-dejavu-core)

ONLY=""
SKIP=""
PREBUILD=0
CHECK=0
STRICT=0
NO_MODIFY_PATH=0
CLEAN_APT=0

usage() {
    sed -n '2,24p' "$0" | sed 's/^# \{0,1\}//'
    cat <<'EOF'

Optionen:
  --only <schritte>    nur diese Schritte (Komma-Liste: packages,rust,cli,fetch,prebuild)
  --skip <schritte>    diese Schritte auslassen
  --prebuild           Workspace nach dem Fetch vorab bauen (cargo build --workspace --all-targets)
  --check              nichts installieren, nur prüfen und den Stand ausgeben
  --strict             Exit-Code 1, wenn ein Schritt scheitert
  --no-modify-path     rustup ändert ~/.profile nicht (z. B. in Dockerfiles)
  --clean-apt          apt-Listen nach der Installation löschen (kleinere Images)
EOF
}

while [ $# -gt 0 ]; do
    case "$1" in
        --only) ONLY="${2:-}"; shift 2 ;;
        --only=*) ONLY="${1#*=}"; shift ;;
        --skip) SKIP="${2:-}"; shift 2 ;;
        --skip=*) SKIP="${1#*=}"; shift ;;
        --prebuild) PREBUILD=1; shift ;;
        --check) CHECK=1; shift ;;
        --strict) STRICT=1; shift ;;
        --no-modify-path) NO_MODIFY_PATH=1; shift ;;
        --clean-apt) CLEAN_APT=1; shift ;;
        -h | --help) usage; exit 0 ;;
        *) echo "cloud-setup: unbekannte Option '$1' (Hilfe: --help)" >&2; exit 2 ;;
    esac
done

T0=$(date +%s)
SUMMARY=()
FAILED=0

say() { printf '\033[1mcloud-setup:\033[0m %s\n' "$*"; }
done_() { SUMMARY+=("  ✓ $*"); }
warn() { SUMMARY+=("  ! $*"); printf 'cloud-setup: WARNUNG – %s\n' "$*" >&2; }
fail() { SUMMARY+=("  ✗ $*"); printf 'cloud-setup: FEHLER – %s\n' "$*" >&2; FAILED=1; }

# Schritt ausführen? `--only` gewinnt; `prebuild` läuft nur auf Wunsch.
want() {
    local step="$1"
    if [ -n "$ONLY" ]; then
        [[ ",$ONLY," == *",$step,"* ]]
        return
    fi
    if [ "$step" = prebuild ] && [ "$PREBUILD" -ne 1 ]; then
        return 1
    fi
    [[ ",$SKIP," != *",$step,"* ]]
}

# root direkt, sonst sudo ohne Passwort – oder gar nicht.
if [ "$(id -u)" -eq 0 ]; then
    SUDO=()
elif command -v sudo >/dev/null 2>&1 && sudo -n true 2>/dev/null; then
    SUDO=(sudo)
else
    SUDO=(false)
fi

# Projekt-Wurzel: Git-Checkout oder das aktuelle Verzeichnis.
ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"

# Cargo aus einer frischen rustup-Installation finden, auch wenn PATH noch nicht neu geladen ist.
export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH"

# ---------------------------------------------------------------------------------- 1. packages
step_packages() {
    local all=("${PKGS_BUILD[@]}" "${PKGS_LINUX[@]}" "${PKGS_MESA[@]}" "${PKGS_FONTS[@]}")
    if ! command -v apt-get >/dev/null 2>&1 || ! command -v dpkg-query >/dev/null 2>&1; then
        warn "kein apt/dpkg – Pakete bitte selbst installieren: ${all[*]}"
        return
    fi
    local missing=()
    for p in "${all[@]}"; do
        case "$(dpkg-query -W -f='${Status}' "$p" 2>/dev/null)" in
            *"install ok installed"*) ;;
            *) missing+=("$p") ;;
        esac
    done
    if [ ${#missing[@]} -eq 0 ]; then
        done_ "Systempakete: alle ${#all[@]} schon installiert"
        return
    fi
    if [ "$CHECK" -eq 1 ]; then
        warn "Systempakete fehlen: ${missing[*]}"
        return
    fi
    if [ "${SUDO[0]:-}" = false ]; then
        fail "Systempakete fehlen (${missing[*]}) – weder root noch sudo ohne Passwort"
        return
    fi
    say "installiere ${#missing[@]} Systempakete: ${missing[*]}"
    local apt_env=(env DEBIAN_FRONTEND=noninteractive)
    if ! "${SUDO[@]}" "${apt_env[@]}" apt-get update -qq; then
        fail "apt-get update fehlgeschlagen (Netz/Proxy? Paketquellen erlaubt?)"
        return
    fi
    if "${SUDO[@]}" "${apt_env[@]}" apt-get install -y -qq --no-install-recommends "${missing[@]}" >/dev/null; then
        done_ "Systempakete: ${#missing[@]} installiert (${missing[*]})"
    else
        fail "apt-get install fehlgeschlagen für: ${missing[*]}"
    fi
    if [ "$CLEAN_APT" -eq 1 ]; then
        "${SUDO[@]}" apt-get clean
        "${SUDO[@]}" rm -rf /var/lib/apt/lists/*
    fi
}

# --------------------------------------------------------------------------------------- 2. rust
# Kleinere Version als die MSRV des Workspaces ($MSRV) zählt als „zu alt“.
rust_minor() { rustc --version 2>/dev/null | sed -n 's/^rustc 1\.\([0-9]*\).*/\1/p'; }
MSRV_MINOR="${MSRV#1.}"
MSRV_MINOR="${MSRV_MINOR%%.*}"

step_rust() {
    local minor
    minor="$(rust_minor)"
    if command -v rustup >/dev/null 2>&1; then
        if [ -z "$minor" ] || [ "$minor" -lt "$MSRV_MINOR" ]; then
            if [ "$CHECK" -eq 1 ]; then
                warn "Rust fehlt oder ist älter als $MSRV ($(rustc --version 2>/dev/null || echo 'kein rustc'))"
                return
            fi
            say "Rust-Toolchain zu alt oder fehlt – installiere stable über rustup"
            if ! { rustup toolchain install stable --profile minimal >/dev/null && rustup default stable >/dev/null; }; then
                fail "rustup toolchain install stable fehlgeschlagen"
                return
            fi
        fi
        if [ "$CHECK" -eq 0 ]; then
            rustup component add rustfmt clippy >/dev/null 2>&1 || warn "rustfmt/clippy nicht installierbar"
        fi
        done_ "Rust: $(rustc --version) · $(cargo --version | cut -d' ' -f1-2) (rustup, rustfmt + clippy)"
        return
    fi
    if [ -n "$minor" ] && [ "$minor" -ge "$MSRV_MINOR" ]; then
        local absent=()
        cargo clippy --version >/dev/null 2>&1 || absent+=(clippy)
        rustfmt --version >/dev/null 2>&1 || absent+=(rustfmt)
        if [ ${#absent[@]} -eq 0 ]; then
            done_ "Rust: $(rustc --version) (ohne rustup, rustfmt + clippy vorhanden)"
        else
            warn "Rust: $(rustc --version) ohne rustup – es fehlen ${absent[*]} (Paketverwaltung des Systems)"
        fi
        return
    fi
    if [ "$CHECK" -eq 1 ]; then
        warn "Rust fehlt (oder < $MSRV ohne rustup)"
        return
    fi
    # rustup-init direkt von static.rust-lang.org (wie docker/dev/Dockerfile): diese Domain steht
    # auch auf knappen Allowlists von Cloud-Agents, sh.rustup.rs nicht immer.
    local triple init
    case "$(uname -m)" in
        x86_64 | amd64) triple=x86_64-unknown-linux-gnu ;;
        aarch64 | arm64) triple=aarch64-unknown-linux-gnu ;;
        *)
            fail "Rust: Architektur $(uname -m) nicht vorgesehen – bitte selbst installieren (https://rustup.rs)"
            return
            ;;
    esac
    say "installiere Rust stable über rustup (Profil minimal + rustfmt + clippy)"
    local flags=(-y --profile minimal --default-toolchain stable --component rustfmt --component clippy)
    [ "$NO_MODIFY_PATH" -eq 1 ] && flags+=(--no-modify-path)
    # Der Dateiname muss mit rustup-init beginnen – daran erkennt das Programm seine Rolle.
    init="$(mktemp -d)/rustup-init"
    if curl --proto '=https' --tlsv1.2 -fsSL "https://static.rust-lang.org/rustup/dist/$triple/rustup-init" -o "$init" \
        && chmod +x "$init" && "$init" "${flags[@]}" >/dev/null; then
        export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH"
        done_ "Rust: $(rustc --version) neu installiert (rustup, rustfmt + clippy)"
    else
        fail "rustup-Installation fehlgeschlagen (Netz? static.rust-lang.org erreichbar?)"
    fi
    rm -rf "$(dirname "$init")"
}

# ---------------------------------------------------------------------------------------- 3. cli
step_cli() {
    if ! command -v cargo >/dev/null 2>&1; then
        fail "velt-CLI: kein cargo – erst den Schritt rust ausführen"
        return
    fi
    if [ -f "$ROOT/crates/velt-cli/Cargo.toml" ]; then
        if [ "$CHECK" -eq 1 ]; then
            if command -v velt >/dev/null 2>&1; then
                done_ "velt-CLI: $(velt --version 2>/dev/null)"
            else
                warn "velt-CLI fehlt"
            fi
            return
        fi
        # `cargo install --path` baut nur neu, wenn sich der Quelltext geändert hat.
        say "installiere velt-CLI aus $ROOT/crates/velt-cli"
        if cargo install --quiet --locked --path "$ROOT/crates/velt-cli" && command -v velt >/dev/null 2>&1; then
            done_ "velt-CLI: $(velt --version 2>/dev/null) aus diesem Repo ($(command -v velt))"
        else
            fail "velt-CLI: cargo install --path crates/velt-cli fehlgeschlagen"
        fi
        return
    fi
    if command -v velt >/dev/null 2>&1; then
        done_ "velt-CLI: $(velt --version 2>/dev/null) schon installiert ($(command -v velt))"
        return
    fi
    if [ "$CHECK" -eq 1 ]; then
        warn "velt-CLI fehlt"
        return
    fi
    say "installiere velt-CLI von crates.io (Rückfall: $VELT_GIT_URL)"
    if cargo install --quiet --locked velt-cli >/dev/null 2>&1; then
        done_ "velt-CLI: $(velt --version 2>/dev/null) von crates.io"
    elif cargo install --quiet --locked --git "$VELT_GIT_URL" velt-cli >/dev/null 2>&1; then
        done_ "velt-CLI: $(velt --version 2>/dev/null) aus $VELT_GIT_URL"
    else
        warn "velt-CLI nicht installierbar (weder crates.io noch $VELT_GIT_URL) – Apps bauen geht trotzdem"
    fi
}

# -------------------------------------------------------------------------------------- 4. fetch
host_target() { rustc -vV 2>/dev/null | sed -n 's/^host: //p'; }

step_fetch() {
    if [ ! -f "$ROOT/Cargo.toml" ]; then
        done_ "cargo fetch: kein Cargo.toml in $ROOT – übersprungen"
        return
    fi
    if ! command -v cargo >/dev/null 2>&1; then
        fail "cargo fetch: kein cargo"
        return
    fi
    if [ "$CHECK" -eq 1 ]; then
        if (cd "$ROOT" && cargo fetch --offline --locked --target "$(host_target)" >/dev/null 2>&1); then
            done_ "Abhängigkeiten liegen offline bereit"
        else
            warn "Abhängigkeiten noch nicht geladen (cargo fetch)"
        fi
        return
    fi
    say "lade Abhängigkeiten (cargo fetch, Ziel $(host_target)) – danach baut cargo auch offline"
    if (cd "$ROOT" && { cargo fetch --locked --target "$(host_target)" 2>/dev/null || cargo fetch --target "$(host_target)"; }); then
        done_ "cargo fetch: Abhängigkeiten von $ROOT geladen"
    else
        fail "cargo fetch fehlgeschlagen (Netz? crates.io erlaubt?)"
    fi
}

step_prebuild() {
    [ -f "$ROOT/Cargo.toml" ] || return
    [ "$CHECK" -eq 1 ] && return
    say "baue den Workspace vorab (cargo build --workspace --all-targets)"
    if (cd "$ROOT" && cargo build --workspace --all-targets --quiet); then
        done_ "Vorab-Build fertig – erster cargo build/test des Agents ist schnell"
    else
        fail "Vorab-Build fehlgeschlagen"
    fi
}

# ------------------------------------------------------------------------------------ Diagnose
diagnose() {
    local icd="" f
    for f in /usr/share/vulkan/icd.d/lvp_icd*.json; do
        if [ -e "$f" ]; then
            icd="$f"
            break
        fi
    done
    if [ -n "$icd" ]; then
        local dev=""
        if command -v vulkaninfo >/dev/null 2>&1; then
            dev="$(vulkaninfo --summary 2>/dev/null | sed -n 's/^[[:space:]]*deviceName[[:space:]]*= //p' | paste -sd, -)"
        fi
        done_ "Software-Vulkan (lavapipe): $icd${dev:+ · Geräte: $dev}"
    else
        warn "kein lavapipe-ICD gefunden – headless rendert nur mit echter GPU (Paket mesa-vulkan-drivers)"
    fi
    if ls /usr/share/glvnd/egl_vendor.d/*mesa*.json >/dev/null 2>&1; then
        done_ "Software-EGL (llvmpipe) als Rückfall vorhanden"
    fi
    local fonts=()
    for f in Inter NotoSans-Regular NotoColorEmoji NotoSansCJK DejaVuSansMono; do
        if [ -n "$(find /usr/share/fonts /usr/local/share/fonts -iname "${f}*" -print -quit 2>/dev/null)" ]; then
            fonts+=("$f")
        fi
    done
    if [ ${#fonts[@]} -gt 0 ]; then
        done_ "Schriften: ${fonts[*]}"
    else
        warn "keine der erwarteten Schriften gefunden (Inter, Noto, DejaVu)"
    fi
}

# ------------------------------------------------------------------------------------- Ablauf
[ "$CHECK" -eq 1 ] && say "Prüfmodus – es wird nichts installiert"
want packages && step_packages
want rust && step_rust
want cli && step_cli
want fetch && step_fetch
want prebuild && step_prebuild
diagnose

echo
say "fertig in $(($(date +%s) - T0)) s"
printf '%s\n' "${SUMMARY[@]}"
if [ -f "$ROOT/examples/hello/Cargo.toml" ]; then
    echo "  → Probe: cargo run -p hello -- --screenshot /tmp/hello.png   (PNG danach ansehen)"
else
    echo "  → Probe: cargo run -- --screenshot /tmp/app.png   (PNG danach ansehen)"
fi
if [ "$FAILED" -ne 0 ] && [ "$STRICT" -eq 1 ]; then
    exit 1
fi
exit 0
