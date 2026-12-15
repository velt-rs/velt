#!/bin/sh
# Velt-Installer für macOS und Linux – installiert die `velt`-CLI.
#
#   curl -fsSL https://github.com/velt-rs/velt/releases/latest/download/install.sh | sh
#   curl -fsSL …/install.sh | sh -s -- -y      # ohne Rückfragen (installiert bei Bedarf auch Rust)
#   ./install.sh --from-source                 # aus diesem Checkout bauen (vor dem ersten Release)
#
# Aus einem Checkout gestartet (./install.sh) und noch kein Release da? Dann wird der Checkout
# gebaut – wie --from-source.
#
# Ablauf: fertiges Binary für diese Plattform aus den GitHub Releases laden und per SHA-256
# prüfen; gibt es keins, `cargo install velt-cli --locked`. Fehlt Rust, wird rustup angeboten.
# Mehrfach ausführen ist unbedenklich (ersetzt velt, trägt den PATH nur einmal ein).
#
# Optionen:
#   -y, --yes               nicht nachfragen (fehlendes Rust wird über rustup installiert)
#   --version <v>           bestimmte Version statt der neuesten        (VELT_VERSION)
#   --dir <ordner>          Zielordner für velt, Vorgabe ~/.cargo/bin   (VELT_INSTALL_DIR)
#   --from-source [<ordner>]  aus einem Velt-Checkout bauen statt herunterladen
#   --no-modify-path        Shell-Profile nicht anfassen                (VELT_NO_MODIFY_PATH=1)
#   --no-rustup             Rust nie installieren
#   -h, --help
#
# Weitere Umgebung – z. B. zum Proben mit lokalem Spiegel (scripts/release-rehearsal.sh):
#   VELT_REPO=owner/name      GitHub-Repo der Releases (Vorgabe: DEFAULT_REPO unten)
#   VELT_INSTALL_BASE=<url>   Release-Dateien von hier statt von GitHub
#                             (flach: velt-<ziel>.tar.gz, SHA256SUMS, VERSION)
#   VELT_YES=1  VELT_NO_DOCTOR=1

set -eu

# ↓ Muss zu `repository` in Cargo.toml passen – scripts/release.sh prüft das vor jedem Release.
DEFAULT_REPO="velt-rs/velt"
# ↓ rust-version aus Cargo.toml
MSRV="1.89"
# ↓ Release-Vertrauensanker (Ed25519, öffentlich). Der geheime Schlüssel liegt nur in GitHub
# Actions (`VELT_RELEASE_KEY`); `velt sign` schreibt SHA256SUMS.sig(.ssh) und install.sh.sig.
RELEASE_PUBKEY="o9OuXPCLNtr91dxvqEibTPUYPqH7ob7S8bTyOfJ/WN0="
RELEASE_PUBKEY_SSH="ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIKPTrlzwizba/dXcb6hIm0z1GD6h+6G+0vG08jnyf1jd velt-release"
RELEASE_PUBKEY_DER="MCowBQYDK2VwAyEAo9OuXPCLNtr91dxvqEibTPUYPqH7ob7S8bTyOfJ/WN0="

say() { printf '%s\n' "$*"; }
info() { printf '→ %s\n' "$*"; }
ok() { printf '✓ %s\n' "$*"; }
warn() { printf '! %s\n' "$*" >&2; }
die() {
    printf 'velt-installer: %s\n' "$*" >&2
    exit 1
}

usage() {
    cat <<'EOF'
Velt-Installer für macOS und Linux

  curl -fsSL https://github.com/velt-rs/velt/releases/latest/download/install.sh | sh
  curl -fsSL …/install.sh | sh -s -- -y      ohne Rückfragen (installiert bei Bedarf auch Rust)
  ./install.sh --from-source                 aus einem Checkout bauen

Optionen:
  -y, --yes                 nicht nachfragen (fehlendes Rust wird über rustup installiert)
  --version <v>             bestimmte Version statt der neuesten        (VELT_VERSION)
  --dir <ordner>            Zielordner für velt, Vorgabe ~/.cargo/bin   (VELT_INSTALL_DIR)
  --from-source [<ordner>]  aus einem Velt-Checkout bauen statt herunterladen
  --no-modify-path          Shell-Profile nicht anfassen                (VELT_NO_MODIFY_PATH=1)
  --no-rustup               Rust nie installieren

Umgebung: VELT_REPO=owner/name, VELT_INSTALL_BASE=<url> (Spiegel/Probe statt GitHub Releases),
          VELT_YES=1, VELT_NO_DOCTOR=1
EOF
}

has() { command -v "$1" >/dev/null 2>&1; }

# ------------------------------------------------------------------ Argumente

parse_args() {
    YES=${VELT_YES:-}
    VERSION=${VELT_VERSION:-latest}
    REPO=${VELT_REPO:-$DEFAULT_REPO}
    BASE=${VELT_INSTALL_BASE:-}
    INSTALL_DIR=${VELT_INSTALL_DIR:-}
    MODIFY_PATH=1
    [ -n "${VELT_NO_MODIFY_PATH:-}" ] && MODIFY_PATH=0
    NO_RUSTUP=""
    FROM_SOURCE=""
    SOURCE_DIR=""
    while [ $# -gt 0 ]; do
        case "$1" in
            -y | --yes) YES=1 ;;
            --version)
                [ $# -gt 1 ] || die "--version braucht einen Wert, z. B. 0.2.0"
                VERSION=$2
                shift
                ;;
            --version=*) VERSION=${1#*=} ;;
            --dir)
                [ $# -gt 1 ] || die "--dir braucht einen Ordner"
                INSTALL_DIR=$2
                shift
                ;;
            --dir=*) INSTALL_DIR=${1#*=} ;;
            --from-source)
                FROM_SOURCE=1
                if [ $# -gt 1 ]; then
                    case "$2" in
                        -*) ;;
                        *)
                            SOURCE_DIR=$2
                            shift
                            ;;
                    esac
                fi
                ;;
            --no-modify-path) MODIFY_PATH=0 ;;
            --no-rustup) NO_RUSTUP=1 ;;
            -h | --help)
                usage
                exit 0
                ;;
            *) die "Unbekannte Option: $1 (Hilfe: --help)" ;;
        esac
        shift
    done
    VERSION=${VERSION#v}
    [ -n "$VERSION" ] || VERSION=latest
}

# ------------------------------------------------------------------ Plattform

detect_target() {
    os=$(uname -s)
    arch=$(uname -m)
    case "$arch" in
        x86_64 | amd64) arch=x86_64 ;;
        arm64 | aarch64) arch=aarch64 ;;
        *) arch="" ;;
    esac
    TARGET=""
    case "$os" in
        Darwin)
            # Shell unter Rosetta auf Apple Silicon → trotzdem das native arm64-Binary.
            if [ "$arch" = x86_64 ] && [ "$(sysctl -n sysctl.proc_translated 2>/dev/null || echo 0)" = 1 ]; then
                arch=aarch64
            fi
            [ -n "$arch" ] && TARGET="$arch-apple-darwin"
            ;;
        Linux)
            # Statisch gelinkt (musl): läuft auf jeder Distribution, unabhängig von der glibc.
            [ -n "$arch" ] && TARGET="$arch-unknown-linux-musl"
            ;;
        MINGW* | MSYS* | CYGWIN* | Windows_NT)
            die "Unter Windows bitte in PowerShell: irm $(asset_base)/install.ps1 | iex"
            ;;
    esac
    PLATFORM="$os/$(uname -m)"
}

check_base() {
    [ -n "$BASE" ] || return 0
    case "$BASE" in
        https://?*) return 0 ;;
        file:///?*) return 0 ;;
        http://*) ;;
        *) die "VELT_INSTALL_BASE muss https:// sein (nur lokale Tests dürfen http://127.0.0.1 oder file://)" ;;
    esac
    rest=${BASE#http://}
    auth=${rest%%/*}
    case "$auth" in '' | *@*) die "VELT_INSTALL_BASE ist unsicher (Zugangsdaten oder leerer Host)" ;; esac
    case "$auth" in
        \[::1\] | \[::1\]:*) host=ok; port=${auth#\[::1\]} ;;
        127.0.0.1 | localhost) host=ok; port= ;;
        127.0.0.1:* | localhost:*) host=ok; port=:${auth##*:} ;;
        *) host=bad; port= ;;
    esac
    [ "$host" = ok ] || die "VELT_INSTALL_BASE muss https:// sein (nur lokale Tests dürfen http://127.0.0.1 oder file://)"
    if [ -n "$port" ]; then
        digits=${port#:}
        case "$digits" in '' | *[!0-9]*) die "VELT_INSTALL_BASE: ungültiger Port" ;; esac
        [ "$digits" -ge 1 ] && [ "$digits" -le 65535 ] || die "VELT_INSTALL_BASE: ungültiger Port"
    fi
}

asset_base() {
    check_base
    if [ -n "$BASE" ]; then
        printf '%s' "${BASE%/}"
    elif [ "$VERSION" = latest ]; then
        printf 'https://github.com/%s/releases/latest/download' "$REPO"
    else
        printf 'https://github.com/%s/releases/download/v%s' "$REPO" "$VERSION"
    fi
}

# ------------------------------------------------------------------ Werkzeuge

download() { # <url> <datei>
    if has curl; then
        curl -fsSL --retry 2 -A velt-installer -o "$2" "$1"
    elif has wget; then
        wget -q -U velt-installer -O "$2" "$1"
    else
        die "Weder curl noch wget gefunden"
    fi
}

sha256_of() {
    if has sha256sum; then
        sha256sum "$1" | cut -d' ' -f1
    elif has shasum; then
        shasum -a 256 "$1" | cut -d' ' -f1
    elif has openssl; then
        openssl dgst -sha256 "$1" | sed 's/^.*= //'
    else
        return 1
    fi
}

b64_decode() {
    if printf '' | base64 -d >/dev/null 2>&1; then
        base64 -d
    elif printf '' | base64 -D >/dev/null 2>&1; then
        base64 -D
    elif has openssl; then
        openssl base64 -d -A
    else
        return 1
    fi
}

# Prüft SHA256SUMS gegen den fest verankerten Ed25519-Schlüssel: bevorzugt die OpenSSH-Signatur
# mit `ssh-keygen` (auf macOS/Linux vorhanden), sonst die Base64-Signatur mit OpenSSL 3.
verify_sums() { # <SHA256SUMS-Datei>
    sums=$1
    ssh_sig="$TMP/SHA256SUMS.sig.ssh"
    if has ssh-keygen && download "$base/SHA256SUMS.sig.ssh" "$ssh_sig" 2>/dev/null && [ -s "$ssh_sig" ]; then
        printf 'velt-release %s\n' "${VELT_INSTALL_PUBKEY_SSH:-$RELEASE_PUBKEY_SSH}" >"$TMP/allowed_signers"
        if ssh-keygen -Y verify -f "$TMP/allowed_signers" -I velt-release -n velt -s "$ssh_sig" <"$sums" >/dev/null 2>&1; then
            ok "SHA256SUMS signiert (Ed25519)"
            return 0
        fi
        die "Signatur von SHA256SUMS ist ungültig – Abbruch"
    fi
    raw_sig="$TMP/SHA256SUMS.sig"
    if has openssl && download "$base/SHA256SUMS.sig" "$raw_sig" 2>/dev/null && [ -s "$raw_sig" ]; then
        if ! printf '%s' "${VELT_INSTALL_PUBKEY_DER:-$RELEASE_PUBKEY_DER}" | b64_decode >"$TMP/release-pub.der" ||
            ! b64_decode <"$raw_sig" >"$raw_sig.bin"; then
            die "Signatur von SHA256SUMS nicht lesbar – Abbruch"
        fi
        if openssl pkeyutl -verify -pubin -inkey "$TMP/release-pub.der" -keyform DER -rawin \
            -in "$sums" -sigfile "$raw_sig.bin" >/dev/null 2>&1; then
            ok "SHA256SUMS signiert (Ed25519)"
            return 0
        fi
        die "Signatur von SHA256SUMS ist ungültig (oder OpenSSL ohne Ed25519) – Abbruch"
    fi
    die "SHA256SUMS ist nicht signiert prüfbar (SHA256SUMS.sig.ssh/.sig fehlt oder ssh-keygen/OpenSSL fehlt) – Abbruch"
}

# Ja/Nein über das Terminal – auch bei `curl … | sh`, wo stdin das Skript ist.
ask() {
    [ -n "$YES" ] && return 0
    (exec </dev/tty) 2>/dev/null || return 1
    printf '%s [J/n] ' "$1" >/dev/tty
    read -r answer </dev/tty || return 1
    case "$answer" in
        "" | [JjYy]*) return 0 ;;
        *) return 1 ;;
    esac
}

# ------------------------------------------------------------------ Rust

find_cargo() {
    has cargo && return 0
    # rustup installiert, aber diese Shell kennt ~/.cargo/bin noch nicht
    if [ -f "$CARGO_HOME_DIR/env" ]; then
        # shellcheck disable=SC1091
        . "$CARGO_HOME_DIR/env"
    fi
    has cargo
}

rust_version_ok() {
    v=$(rustc --version 2>/dev/null | awk '{print $2}')
    [ -n "$v" ] || return 1
    major=${v%%.*}
    rest=${v#*.}
    minor=${rest%%.*}
    need_major=${MSRV%%.*}
    need_minor=${MSRV#*.}
    [ "$major" -gt "$need_major" ] || { [ "$major" -eq "$need_major" ] && [ "$minor" -ge "$need_minor" ]; }
}

install_rust() {
    info "Installiere Rust über rustup (https://rustup.rs) …"
    download "${VELT_RUSTUP_URL:-https://sh.rustup.rs}" "$TMP/rustup-init.sh" || die "rustup konnte nicht geladen werden"
    sh "$TMP/rustup-init.sh" -y --default-toolchain stable --profile minimal -c rustfmt -c clippy ||
        die "rustup-Installation fehlgeschlagen"
    # shellcheck disable=SC1091
    [ -f "$CARGO_HOME_DIR/env" ] && . "$CARGO_HOME_DIR/env"
    has cargo || die "Rust installiert, aber cargo nicht gefunden"
    RUSTUP_INSTALLED=1
    ok "Rust $(rustc --version | awk '{print $2}') installiert"
}

# 0 = Rust da (oder jetzt installiert), 1 = kein Rust
ensure_rust() {
    if find_cargo; then
        if ! rust_version_ok; then
            warn "Rust $(rustc --version 2>/dev/null | awk '{print $2}') ist zu alt – Velt braucht mindestens $MSRV."
            if has rustup && ask "Jetzt 'rustup update stable' ausführen?"; then
                rustup update stable || warn "rustup update fehlgeschlagen – später: rustup update stable"
            else
                warn "Bitte später: rustup update stable"
            fi
        fi
        return 0
    fi
    if [ -n "$NO_RUSTUP" ]; then
        warn "Rust fehlt (--no-rustup). Velt-Apps bauen geht erst mit Rust: https://rustup.rs"
        return 1
    fi
    if ask "Velt-Apps brauchen Rust. Jetzt über rustup installieren (rund 250 MB)?"; then
        install_rust
        return 0
    fi
    warn "Rust wird nicht installiert. Später: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
    warn "(oder diesen Installer mit -y starten)"
    return 1
}

# ------------------------------------------------------------------ velt installieren

place_binary() { # <quelle>
    mkdir -p "$INSTALL_DIR" || die "Kann $INSTALL_DIR nicht anlegen"
    PREVIOUS=""
    if [ -x "$INSTALL_DIR/velt" ]; then
        PREVIOUS=$("$INSTALL_DIR/velt" --version 2>/dev/null || true)
    fi
    # Neue Datei + mv statt Überschreiben: macOS hält die Code-Signatur je Inode fest.
    tmp_bin="$INSTALL_DIR/.velt.new.$$"
    if ! { cp "$1" "$tmp_bin" && chmod 755 "$tmp_bin" && mv -f "$tmp_bin" "$INSTALL_DIR/velt"; }; then
        rm -f "$tmp_bin"
        die "Kann $INSTALL_DIR/velt nicht schreiben (--dir <ordner> wählen?)"
    fi
    INSTALLED=$("$INSTALL_DIR/velt" --version 2>/dev/null || echo "velt ?")
}

check_version() { # <ausgabe von velt --version>
    [ "$VERSION" = latest ] && return 0
    case "$1" in
        "velt $VERSION") return 0 ;;
        *) die "Erwartet velt $VERSION, das Binary meldet '$1' – Abbruch" ;;
    esac
}

install_prebuilt() {
    if [ -z "$TARGET" ]; then
        warn "Kein fertiges Binary für $PLATFORM – baue aus den Quellen."
        return 1
    fi
    base=$(asset_base)
    archive="velt-$TARGET.tar.gz"
    info "Lade $base/$archive"
    if ! download "$base/$archive" "$TMP/$archive" 2>/dev/null; then
        warn "Kein fertiges Binary unter $base/$archive (noch kein Release?) – baue aus den Quellen."
        return 1
    fi
    download "$base/SHA256SUMS" "$TMP/SHA256SUMS" || die "SHA256SUMS fehlt unter $base – Binary nicht prüfbar, Abbruch"
    verify_sums "$TMP/SHA256SUMS"
    expected=$(awk -v f="$archive" '$2 == f || $2 == "*" f { print $1; exit }' "$TMP/SHA256SUMS")
    [ -n "$expected" ] || die "$archive fehlt in SHA256SUMS – Abbruch"
    actual=$(sha256_of "$TMP/$archive") || die "Kein SHA-256-Werkzeug (sha256sum, shasum oder openssl) – Abbruch"
    [ "$expected" = "$actual" ] || die "SHA-256 stimmt nicht für $archive (erwartet $expected, erhalten $actual) – Abbruch"
    ok "SHA-256 geprüft ($archive)"
    mkdir -p "$TMP/unpacked"
    tar -xzf "$TMP/$archive" -C "$TMP/unpacked" || die "Archiv $archive ist defekt"
    [ -f "$TMP/unpacked/velt" ] || die "Im Archiv fehlt velt"
    chmod +x "$TMP/unpacked/velt"
    if ! got=$("$TMP/unpacked/velt" --version 2>/dev/null); then
        warn "Das fertige Binary startet auf diesem System nicht – baue aus den Quellen."
        return 1
    fi
    check_version "$got"
    place_binary "$TMP/unpacked/velt"
}

install_with_cargo() {
    if [ "$VERSION" = latest ]; then
        info "Baue velt aus den Quellen: cargo install velt-cli --locked (1–3 Minuten) …"
        cargo install velt-cli --locked --force --root "$TMP/cargo-root" ||
            die "cargo install velt-cli fehlgeschlagen (siehe oben). Vor dem ersten Release: Repo klonen und ./install.sh --from-source"
    else
        info "Baue velt $VERSION aus den Quellen: cargo install velt-cli --version $VERSION --locked …"
        cargo install velt-cli --version "$VERSION" --locked --force --root "$TMP/cargo-root" ||
            die "cargo install velt-cli --version $VERSION fehlgeschlagen (siehe oben)"
    fi
    place_binary "$TMP/cargo-root/bin/velt"
}

# Läuft das Skript als Datei aus einem Velt-Checkout (./install.sh)? Bei `curl … | sh` nie.
script_checkout() {
    case "$0" in
        install.sh | */install.sh) ;;
        *) return 1 ;;
    esac
    [ -f "$0" ] || return 1
    d=$(cd "$(dirname "$0")" 2>/dev/null && pwd -P) || return 1
    [ -f "$d/crates/velt-cli/Cargo.toml" ] || return 1
    printf '%s' "$d"
}

from_source() {
    dir=$SOURCE_DIR
    if [ -z "$dir" ]; then
        dir=${CHECKOUT:-$(pwd)}
    fi
    [ -f "$dir/crates/velt-cli/Cargo.toml" ] ||
        die "Kein Velt-Checkout unter $dir (crates/velt-cli fehlt) – ./install.sh --from-source <ordner>"
    dir=$(cd "$dir" && pwd -P)
    info "Baue velt aus $dir (Release, 1–2 Minuten) …"
    # VELT_BUILD_CHECKOUT: `velt new` nimmt dann diesen Checkout als velt-Quelle (bis es velt auf
    # crates.io gibt), `velt self-update` nennt den passenden Befehl.
    (cd "$dir" && VELT_BUILD_CHECKOUT="$dir" cargo build --release -p velt-cli) || die "Build fehlgeschlagen"
    target_dir=${CARGO_TARGET_DIR:-$dir/target}
    case "$target_dir" in
        /*) ;;
        *) target_dir="$dir/$target_dir" ;;
    esac
    place_binary "$target_dir/release/velt"
}

# ------------------------------------------------------------------ PATH

path_contains() {
    case ":$PATH:" in
        *":$1:"*) return 0 ;;
        *) return 1 ;;
    esac
}

# $HOME/… statt /Users/name/… – die Zeile bleibt lesbar und portabel.
# shellcheck disable=SC2016 # $HOME soll wörtlich in der Profilzeile stehen
pretty_path() {
    case "$1" in
        "$HOME"/*) printf '$HOME/%s' "${1#"$HOME"/}" ;;
        *) printf '%s' "$1" ;;
    esac
}

add_line() { # <datei> <zeile>
    if [ -f "$1" ] && grep -qxF "$2" "$1" 2>/dev/null; then
        return 0
    fi
    mkdir -p "$(dirname "$1")" 2>/dev/null || return 0
    printf '\n# velt (Installer)\n%s\n' "$2" >>"$1" 2>/dev/null || return 0
    # shellcheck disable=SC2016 # sed-Muster, keine Shell-Variable
    CHANGED="$CHANGED $(pretty_path "$1" | sed 's/^\$HOME/~/')"
}

setup_path() {
    PATH_NOTE=""
    path_contains "$INSTALL_DIR" && return 0
    shown=$(pretty_path "$INSTALL_DIR")
    PATH_NOTE="export PATH=\"$shown:\$PATH\""
    [ "$MODIFY_PATH" = 1 ] || return 0
    if [ -n "${RUSTUP_INSTALLED:-}" ] && [ "$INSTALL_DIR" = "$CARGO_HOME_DIR/bin" ]; then
        # rustup hat die Profile schon angepasst (lädt ~/.cargo/env).
        PATH_NOTE=". \"$(pretty_path "$CARGO_HOME_DIR")/env\""
        return 0
    fi
    CHANGED=""
    line="export PATH=\"$shown:\$PATH\""
    add_line "$HOME/.profile" "$line"
    [ -f "$HOME/.bash_profile" ] && add_line "$HOME/.bash_profile" "$line"
    case "${SHELL:-}" in
        */bash) add_line "$HOME/.bashrc" "$line" ;;
        */zsh) add_line "${ZDOTDIR:-$HOME}/.zshrc" "$line" ;;
        */fish) add_line "$HOME/.config/fish/conf.d/velt.fish" "fish_add_path -g \"$INSTALL_DIR\"" ;;
    esac
    [ -f "$HOME/.bashrc" ] && add_line "$HOME/.bashrc" "$line"
    [ -f "${ZDOTDIR:-$HOME}/.zshrc" ] && add_line "${ZDOTDIR:-$HOME}/.zshrc" "$line"
    if [ -n "$CHANGED" ]; then
        ok "PATH eingetragen in:$CHANGED"
    fi
}

# Liegt eine andere velt früher im PATH (z. B. ~/.local/bin/velt vom alten Installer)?
check_shadowing() {
    old_ifs=$IFS
    IFS=:
    for d in $PATH; do
        [ -n "$d" ] || continue
        if [ -x "$d/velt" ]; then
            IFS=$old_ifs
            [ "$(cd "$d" && pwd -P)" = "$(cd "$INSTALL_DIR" && pwd -P)" ] && return 0
            other=$("$d/velt" --version 2>/dev/null || echo "unbekannt")
            warn "Achtung: $d/velt ($other) steht im PATH vor $INSTALL_DIR und würde gestartet."
            # Nur auf ausdrückliche Rückfrage löschen – nie unbeaufsichtigt (-y).
            if [ -z "$YES" ] && ask "Diese andere velt löschen ($d/velt)?"; then
                if rm -f "$d/velt" 2>/dev/null; then
                    ok "$d/velt gelöscht"
                else
                    warn "Löschen ging nicht (Rechte?) – bitte selbst: sudo rm \"$d/velt\""
                fi
            else
                warn "Bitte selbst entfernen: rm \"$d/velt\""
            fi
            return 0
        fi
    done
    IFS=$old_ifs
}

check_linker() {
    [ "$(uname -s)" = Linux ] || return 0
    has cc || has gcc || has clang || warn "Kein C-Linker (cc) – Rust kann so nichts linken. Ubuntu/Debian: sudo apt install build-essential · Fedora: sudo dnf install gcc · Arch: sudo pacman -S base-devel"
}

# ------------------------------------------------------------------ Ablauf

main() {
    parse_args "$@"
    CARGO_HOME_DIR=${CARGO_HOME:-$HOME/.cargo}
    INSTALL_DIR=${INSTALL_DIR:-$CARGO_HOME_DIR/bin}
    case "$INSTALL_DIR" in
        /*) ;;
        *) INSTALL_DIR="$(pwd)/$INSTALL_DIR" ;;
    esac
    detect_target
    CHECKOUT=$(script_checkout || true)
    TMP=$(mktemp -d 2>/dev/null || mktemp -d -t velt-installer)
    trap 'rm -rf "$TMP"' EXIT
    trap 'rm -rf "$TMP"; exit 130' INT TERM

    if [ "$VERSION" = latest ]; then say "Velt-Installer – velt (neueste Version) für $PLATFORM"; else say "Velt-Installer – velt $VERSION für $PLATFORM"; fi

    if [ -n "$FROM_SOURCE" ]; then
        ensure_rust || die "Zum Bauen aus den Quellen braucht es Rust"
        from_source
    else
        HAVE_RUST=0
        if ensure_rust; then HAVE_RUST=1; fi
        if ! install_prebuilt; then
            [ "$HAVE_RUST" = 1 ] || die "Kein fertiges Binary und kein Rust – erst Rust installieren (https://rustup.rs) oder mit -y starten"
            if [ -n "$CHECKOUT" ] && [ "$VERSION" = latest ]; then
                # ./install.sh aus einem Checkout, aber (noch) kein Release: den Checkout bauen.
                info "Nehme stattdessen diesen Checkout – wie ./install.sh --from-source"
                from_source
            else
                install_with_cargo
            fi
        fi
    fi

    if [ -n "$PREVIOUS" ] && [ "$PREVIOUS" != "$INSTALLED" ]; then
        ok "$INSTALLED installiert (vorher $PREVIOUS): $INSTALL_DIR/velt"
    else
        ok "$INSTALLED installiert: $INSTALL_DIR/velt"
    fi
    check_linker
    setup_path
    check_shadowing

    if [ -z "${VELT_NO_DOCTOR:-}" ] && has cargo; then
        say ""
        PATH="$INSTALL_DIR:$PATH" "$INSTALL_DIR/velt" doctor || true
    fi
    say ""
    if [ -n "$PATH_NOTE" ]; then
        say "Neue Shell öffnen oder in dieser zuerst:  $PATH_NOTE"
    fi
    say "Los geht's:"
    say "  velt new meine-app"
    say "  cd meine-app"
    say "  cargo run      # der erste Build lädt und kompiliert 150–250 Crates (ein paar Minuten)"
}

main "$@"
