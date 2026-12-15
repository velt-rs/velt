#!/bin/sh
# Release-Probe: das komplette Release lokal nachstellen – ohne GitHub, ohne Upload zu crates.io.
#
#   scripts/release-rehearsal.sh start [--port 8765] [--verify]
#       Baut velt (Release), packt alle Crates wie `cargo package` (--verify: inklusive Testbau
#       jedes Pakets), legt Archiv, SHA256SUMS, install.sh, install.ps1 und VERSION in einen Ordner
#       und startet dort einen Webserver – nur lokal: http://127.0.0.1:<port>/
#   scripts/release-rehearsal.sh run [--no-rust] [--install-only] [--keep] [--no-bundle] [--no-dev]
#       Frischer Nutzer (neues HOME und CARGO_HOME, kein Zugriff aufs Repo), alles automatisch mit
#       Zeiten: Einzeiler-Installation, velt doctor, velt new demo, cargo build, Screenshot per
#       cargo run, velt dev (Start + Hot-Patch + Aufräumen nach Strg+C), velt add, velt bundle,
#       velt self-update --check.
#       --no-rust: Nutzer ohne Rust – der Installer installiert „rustup“ (eine Attrappe, die die
#       vorhandene Toolchain verlinkt, statt 250 MB zu laden). --install-only: nach velt new aufhören.
#   scripts/release-rehearsal.sh shell [--no-rust]
#       Dasselbe von Hand: öffnet eine Shell als frischer Nutzer und zeigt den Einzeiler.
#   scripts/release-rehearsal.sh status | stop
#   scripts/release-rehearsal.sh clean     Server stoppen, alles der Probe löschen
#
# velt kommt aus dem lokalen Webserver, `velt = "<version>"` aus den gepackten Crates
# ([patch.crates-io] in der config.toml des frischen CARGO_HOME), alles andere von crates.io.
# RUSTUP_HOME wird mitbenutzt (die Toolchain nicht neu laden) – sonst ist nichts geteilt.
#
# Ordner: $VELT_REHEARSAL_DIR (Vorgabe: ${TMPDIR:-/tmp}/velt-rehearsal)

set -eu

ROOT=$(cd "$(dirname "$0")/.." && pwd)
TMPBASE=${TMPDIR:-/tmp}
TMPBASE=${TMPBASE%/}
REH=${VELT_REHEARSAL_DIR:-$TMPBASE/velt-rehearsal}
BASE_PATH=/usr/bin:/bin:/usr/sbin:/sbin

say() { printf '%s\n' "$*"; }
ok() { printf '✓ %s\n' "$*"; }
warn() { printf '! %s\n' "$*" >&2; }
die() {
    printf 'release-rehearsal: %s\n' "$*" >&2
    exit 1
}
now() { perl -MTime::HiRes=time -e 'printf "%.1f", time'; }

workspace_version() {
    sed -n '/^\[workspace\.package\]/,/^\[/s/^version *= *"\([^"]*\)".*/\1/p' "$ROOT/Cargo.toml" | head -n 1
}

port() {
    if [ -f "$REH/port" ]; then cat "$REH/port"; else printf '8765'; fi
}

server_running() {
    [ -f "$REH/server.pid" ] && kill -0 "$(cat "$REH/server.pid")" 2>/dev/null
}

# Ziel-Triple, das install.sh auf diesem Rechner anfragt
installer_target() {
    host=$(rustc -vV | sed -n 's/^host: //p')
    case "$host" in
        *-unknown-linux-gnu) printf '%s' "${host%-gnu}-musl" ;;
        *) printf '%s' "$host" ;;
    esac
}

rustup_bin_dir() {
    r=$(command -v rustup 2>/dev/null) || die "rustup nicht gefunden – die Probe nutzt die vorhandene Toolchain"
    # Wie rustup selbst: Proxys liegen neben rustup (z. B. ~/.cargo/bin oder Homebrews rustup/bin)
    dirname "$r"
}

# ------------------------------------------------------------------ start

port_free() {
    python3 -c 'import socket, sys
s = socket.socket()
try:
    s.bind(("127.0.0.1", int(sys.argv[1])))
except OSError:
    sys.exit(1)' "$1"
}

any_free_port() {
    python3 -c 'import socket
s = socket.socket()
s.bind(("127.0.0.1", 0))
print(s.getsockname()[1])'
}

start() {
    port=""
    verify=""
    while [ $# -gt 0 ]; do
        case "$1" in
            --port)
                [ $# -gt 1 ] || die "--port braucht eine Zahl"
                port=$2
                shift
                ;;
            --port=*) port=${1#*=} ;;
            --verify) verify=1 ;;
            *) die "start: unbekannte Option $1" ;;
        esac
        shift
    done
    command -v python3 >/dev/null || die "python3 fehlt (für den lokalen Webserver)"
    command -v cargo >/dev/null || die "cargo fehlt"
    stop_server quiet
    if [ -z "$port" ]; then
        # Vorgabe 8765 – ist der Port belegt, einen freien nehmen.
        if port_free 8765; then port=8765; else port=$(any_free_port); fi
    else
        port_free "$port" || die "Port $port ist belegt (--port <anderer>)"
    fi
    mkdir -p "$REH"
    : >"$REH/.velt-rehearsal"
    printf '%s' "$port" >"$REH/port"
    version=$(workspace_version)
    target=$(installer_target)
    target_dir=${CARGO_TARGET_DIR:-$ROOT/target}
    case "$target_dir" in /*) ;; *) target_dir="$ROOT/$target_dir" ;; esac
    t0=$(now)

    say "→ velt $version bauen (Release, wie im Release-Workflow) …"
    # Ohne eingebrannten Checkout – genau wie die Binaries aus den GitHub Releases.
    (cd "$ROOT" && env -u VELT_BUILD_CHECKOUT -u VELT_SOURCE cargo build --release --locked -p velt-cli) ||
        die "cargo build fehlgeschlagen"
    bin="$target_dir/release/velt"
    case "$target" in
        *-linux-musl) warn "Linux: das Host-Binary wird unter dem Namen $target bereitgestellt (läuft nur hier)" ;;
    esac

    crates=$("$ROOT/scripts/release.sh" crates) || die "scripts/release.sh crates fehlgeschlagen"
    pkgs=$(printf '%s\n' "$crates" | awk '{ printf " -p %s", $1 }')
    if [ -n "$verify" ]; then
        say "→ cargo package$pkgs (mit Testbau jedes Pakets – dauert) …"
        # shellcheck disable=SC2086
        (cd "$ROOT" && cargo package --locked --allow-dirty $pkgs) || die "cargo package fehlgeschlagen"
    else
        say "→ cargo package --no-verify$pkgs …"
        # shellcheck disable=SC2086
        (cd "$ROOT" && cargo package --locked --allow-dirty --no-verify $pkgs) || die "cargo package fehlgeschlagen"
    fi
    rm -rf "$REH/crates"
    mkdir -p "$REH/crates"
    printf '%s\n' "$crates" | while read -r name ver _dir; do
        tar -xzf "$target_dir/package/$name-$ver.crate" -C "$REH/crates"
    done
    ok "$(printf '%s\n' "$crates" | wc -l | tr -d ' ') Crates gepackt und entpackt: $REH/crates"

    # Landet alles aus templates/ im velt-cli-Paket? (Wurzel-.gitignore ignoriert z. B. *.png)
    missing=""
    while IFS= read -r f; do
        [ -n "$f" ] || continue
        [ -f "$REH/crates/velt-cli-$version/$f" ] || missing="$missing $f"
    done <<EOF
$(cd "$ROOT/crates/velt-cli" && find templates -type f ! -name .DS_Store ! -name .gitkeep ! -name .keep)
EOF
    if [ -n "$missing" ]; then
        warn "Fehlen im velt-cli-Paket (git add -f?):$missing"
    else
        ok "velt-cli-Paket enthält alle Vorlagen aus crates/velt-cli/templates"
    fi

    rm -rf "$REH/www"
    mkdir -p "$REH/www"
    "$ROOT/scripts/release-package.sh" archive "$target" "$bin" "$REH/www" >/dev/null
    "$ROOT/scripts/release-package.sh" sums "$REH/www" >/dev/null
    cp "$ROOT/install.sh" "$ROOT/install.ps1" "$REH/www/"
    # Lokale Probe: SHA256SUMS mit einem Testschlüssel im OpenSSH-Format signieren; install.sh
    # prüft die Signatur und bekommt den Test-Public-Key per VELT_INSTALL_PUBKEY_SSH.
    rm -f "$REH/test-signing" "$REH/test-signing.pub"
    ssh-keygen -t ed25519 -N '' -q -f "$REH/test-signing"
    ssh-keygen -Y sign -f "$REH/test-signing" -n velt "$REH/www/SHA256SUMS" >/dev/null 2>&1
    mv "$REH/www/SHA256SUMS.sig" "$REH/www/SHA256SUMS.sig.ssh"
    awk '{print $1 " " $2}' "$REH/test-signing.pub" >"$REH/www/test-pub"
    printf '%s\n' "$version" >"$REH/www/VERSION"
    write_rustup_stub "$(rustup_bin_dir)" >"$REH/www/rustup-init.sh"

    # Eigene Ein-/Ausgaben für den Server, damit er weder an diesem Terminal noch an einer Pipe hängt;
    # $! ist dann direkt der Python-Prozess.
    (
        cd "$REH/www" || exit 1
        nohup python3 -m http.server "$port" --bind 127.0.0.1 >"$REH/server.log" 2>&1 </dev/null &
        echo $! >"$REH/server.pid"
    ) >/dev/null 2>&1
    i=0
    until server_running && [ "$(curl -fsS "http://127.0.0.1:$port/VERSION" 2>/dev/null)" = "$version" ]; do
        i=$((i + 1))
        [ "$i" -lt 50 ] || die "Webserver startet nicht (Port $port belegt?) – siehe $REH/server.log"
        sleep 0.1
    done
    ok "Install-Basis läuft: http://127.0.0.1:$port/ ($(cd "$REH/www" && printf '%s ' *))"
    say "  fertig in $(perl -e "printf '%.0f', $(now) - $t0") s"
    say ""
    say "Weiter:"
    say "  scripts/release-rehearsal.sh run          # alles automatisch, mit Zeiten"
    say "  scripts/release-rehearsal.sh shell        # von Hand als frischer Nutzer"
    say "  scripts/release-rehearsal.sh stop | clean"
}

# Attrappe für rustup-init: verlinkt die vorhandene Toolchain statt sie zu laden, schreibt
# $CARGO_HOME/env und trägt sie wie rustup in die Profile ein.
write_rustup_stub() {
    cat <<EOF
#!/bin/sh
# rustup-init (Attrappe der Release-Probe) – lädt nichts, verlinkt die Toolchain aus $1
set -eu
CARGO_HOME=\${CARGO_HOME:-\$HOME/.cargo}
mkdir -p "\$CARGO_HOME/bin"
for tool in cargo rustc rustup rustdoc rustfmt cargo-fmt cargo-clippy clippy-driver rust-analyzer; do
    if [ -e "$1/\$tool" ]; then ln -sf "$1/\$tool" "\$CARGO_HOME/bin/\$tool"; fi
done
cat >"\$CARGO_HOME/env" <<'ENV'
#!/bin/sh
case ":\${PATH}:" in
    *:"\$HOME/.cargo/bin":*) ;;
    *) export PATH="\$HOME/.cargo/bin:\$PATH" ;;
esac
ENV
for rc in "\$HOME/.profile" "\$HOME/.bashrc" "\$HOME/.zshenv"; do
    printf '. "\$HOME/.cargo/env"\n' >>"\$rc"
done
echo "rustup-init (Attrappe): Toolchain verlinkt, \$CARGO_HOME/env geschrieben"
EOF
}

# ------------------------------------------------------------------ frischer Nutzer

# Legt $FRESH an (HOME, CARGO_HOME mit [patch.crates-io], Arbeitsordner) und setzt FRESH_PATH.
make_fresh() { # <no_rust>
    no_rust=$1
    if [ ! -d "$REH/crates" ] || ! server_running; then
        die "Erst: scripts/release-rehearsal.sh start"
    fi
    FRESH=$(mktemp -d "$REH/fresh-XXXXXX")
    mkdir -p "$FRESH/home/.cargo" "$FRESH/work"
    RUSTUP_HOME_USED=${RUSTUP_HOME:-$HOME/.rustup}
    {
        say "# Release-Probe: Velt-Crates aus den gepackten .crate-Dateien statt von crates.io"
        say "[patch.crates-io]"
        for d in "$REH/crates"/*; do
            [ -f "$d/src/lib.rs" ] || continue # nur Bibliotheken (velt-cli ist ein Programm)
            name=$(sed -n 's/^name = "\([^"]*\)".*/\1/p' "$d/Cargo.toml" | head -n 1)
            printf '%s = { path = "%s" }\n' "$name" "$d"
        done
    } >"$FRESH/home/.cargo/config.toml"
    if [ "$no_rust" = 1 ]; then
        FRESH_PATH=$BASE_PATH
    else
        # Typischer Rust-Nutzer: rustup-Proxys in ~/.cargo/bin, das im PATH steht.
        mkdir -p "$FRESH/home/.cargo/bin"
        rb=$(rustup_bin_dir)
        for tool in cargo rustc rustup rustdoc rustfmt cargo-fmt cargo-clippy clippy-driver; do
            if [ -e "$rb/$tool" ]; then ln -sf "$rb/$tool" "$FRESH/home/.cargo/bin/$tool"; fi
        done
        FRESH_PATH="$FRESH/home/.cargo/bin:$BASE_PATH"
    fi
}

# Befehl als frischer Nutzer: leere Umgebung, nur HOME/CARGO_HOME/RUSTUP_HOME/PATH & Co.;
# ~/.profile wird geladen wie in einer neuen Login-Shell.
as_user() { # <ordner> <befehl …>
    dir=$1
    shift
    # Absicht: $HOME und $1 wertet erst die innere Shell aus.
    # shellcheck disable=SC2016
    env -i HOME="$FRESH/home" CARGO_HOME="$FRESH/home/.cargo" RUSTUP_HOME="$RUSTUP_HOME_USED" \
        PATH="$FRESH_PATH" SHELL="${SHELL:-/bin/sh}" TERM="${TERM:-xterm-256color}" LANG="${LANG:-en_US.UTF-8}" \
        USER="${USER:-probe}" LOGNAME="${LOGNAME:-probe}" TMPDIR="$TMPBASE" \
        ${CARGO_BUILD_JOBS:+CARGO_BUILD_JOBS="$CARGO_BUILD_JOBS"} \
        sh -c '[ -f "$HOME/.profile" ] && . "$HOME/.profile"; cd "$1" && shift && exec "$@"' sh "$dir" "$@"
}

TIMES=""
step() { # <name> <befehl …> – führt aus, misst, merkt sich das Ergebnis
    name=$1
    shift
    say ""
    say "━━ $name"
    t0=$(now)
    if "$@"; then status=ok; else status="FEHLER"; fi
    secs=$(perl -e "printf '%.1f', $(now) - $t0")
    TIMES="$TIMES$(printf '%-44s %8s s  %s' "$name" "$secs" "$status")
"
    [ "$status" = ok ] || FAILED=1
}

one_liner() {
    base="http://127.0.0.1:$(port)"
    test_pub=$(cat "$REH/www/test-pub")
    if [ "$NO_RUST" = 1 ]; then
        say "\$ curl -fsSL $base/install.sh | VELT_INSTALL_BASE=$base sh -s -- -y"
        # shellcheck disable=SC2016
        as_user "$FRESH/work" env VELT_RUSTUP_URL="$base/rustup-init.sh" VELT_INSTALL_BASE="$base" \
            VELT_INSTALL_PUBKEY_SSH="$test_pub" sh -c 'curl -fsSL "$VELT_INSTALL_BASE/install.sh" | sh -s -- -y'
    else
        say "\$ curl -fsSL $base/install.sh | VELT_INSTALL_BASE=$base sh"
        # shellcheck disable=SC2016
        as_user "$FRESH/work" env VELT_INSTALL_BASE="$base" VELT_INSTALL_PUBKEY_SSH="$test_pub" \
            sh -c 'curl -fsSL "$VELT_INSTALL_BASE/install.sh" | sh'
    fi
}

check_cargo_toml() {
    toml="$FRESH/work/demo/Cargo.toml"
    sed -n '/^\[dependencies\]/,/^\[/p' "$toml" | sed 's/^/    /'
    if grep -q 'path *=' "$toml"; then
        warn "Cargo.toml enthält einen Pfad – erwartet war nur crates.io"
        return 1
    fi
    grep -q '^velt = "' "$toml"
}

screenshot() {
    as_user "$FRESH/work/demo" cargo run --quiet -- --screenshot "$FRESH/demo.png" --size 900x600 &&
        [ -s "$FRESH/demo.png" ] && say "    Screenshot: $FRESH/demo.png"
}

check_version() {
    got=$(as_user "$FRESH/work" velt --version) || return 1
    say "    $got"
    [ "$got" = "velt $version" ]
}

dev_session() {
    log="$FRESH/dev.log"
    pidf="$FRESH/dev.pid"
    rm -f "$pidf"
    # PID per exec festhalten: $! wäre nur die Hülle um env/sh.
    # shellcheck disable=SC2016
    as_user "$FRESH/work/demo" sh -c 'echo $$ >"$0"; exec velt dev' "$pidf" >"$log" 2>&1 &
    i=0
    until [ -s "$pidf" ]; do
        i=$((i + 1))
        [ "$i" -lt 100 ] || return 1
        sleep 0.1
    done
    dev_pid=$(cat "$pidf")
    i=0
    while ! grep -q "Erstbuild bereit" "$log" 2>/dev/null; do
        i=$((i + 1))
        if [ "$i" -gt 6000 ] || ! kill -0 "$dev_pid" 2>/dev/null; then
            cat "$log"
            return 1
        fi
        sleep 0.1
    done
    sed -n 's/^velt dev: Erstbuild/    Erstbuild/p' "$log"
    sleep 4 # Fenster öffnen lassen
    grep -q "Gebaut mit Velt" "$FRESH/work/demo/src/main.rs" || {
        warn "Vorlage geändert? Der Text 'Gebaut mit Velt' fehlt in src/main.rs – Hot-Patch nicht prüfbar"
        kill "$dev_pid" 2>/dev/null || true
        return 1
    }
    # Text ändern → Hot-Patch ohne Neustart erwartet. Gesucht wird die Meldung „⚡ Hot-Patch in … ms“,
    # nicht das Wort allein: das steht schon im Startbanner von velt dev.
    perl -pi -e 's/Gebaut mit Velt/Gebaut mit Velt (Probe)/' "$FRESH/work/demo/src/main.rs"
    i=0
    result=""
    while [ "$i" -lt 300 ]; do
        if grep -q "Hot-Patch in [0-9]" "$log"; then
            result=patched
            break
        fi
        if grep -q -e "im Hintergrund neu" -e "Build fehlgeschlagen" "$log"; then
            result=rebuilt
            break
        fi
        sleep 0.1
        i=$((i + 1))
    done
    # Beenden wie mit Strg+C: velt dev muss die App mitnehmen und seine Patch-Datei löschen.
    kill -INT "$dev_pid" 2>/dev/null || true
    i=0
    while kill -0 "$dev_pid" 2>/dev/null && [ "$i" -lt 100 ]; do
        sleep 0.1
        i=$((i + 1))
    done
    left=""
    if kill -0 "$dev_pid" 2>/dev/null; then
        left="velt dev läuft noch"
        kill "$dev_pid" 2>/dev/null || true
    fi
    if pgrep -f "$FRESH/work/demo/target/debug/demo" >/dev/null 2>&1; then
        left="${left:+$left, }App läuft noch"
        pkill -f "$FRESH/work/demo/target/debug/demo" 2>/dev/null || true
    fi
    [ ! -e "$TMPBASE/velt-hot-$dev_pid.patch" ] || left="${left:+$left, }$TMPBASE/velt-hot-$dev_pid.patch liegt noch"
    if [ -n "$left" ]; then
        warn "Nach Strg+C nicht aufgeräumt: $left – Log: $log"
        return 1
    fi
    # Ausgabe in zeitlicher Reihenfolge: erst der Hot-Patch, dann das Aufräumen.
    case "$result" in
        patched) grep -m1 "Hot-Patch in [0-9]" "$log" | sed 's/^/    /' ;;
        rebuilt)
            warn "Textänderung wurde neu gebaut statt live gepatcht – Log: $log"
            return 1
            ;;
        *)
            warn "Keine Reaktion auf die Textänderung binnen 30 s – Log: $log"
            return 1
            ;;
    esac
    say "    Strg+C: App beendet, Patch-Datei gelöscht"
}

run() {
    NO_RUST=0
    keep=""
    bundle=1
    dev=1
    install_only=""
    while [ $# -gt 0 ]; do
        case "$1" in
            --no-rust) NO_RUST=1 ;;
            --install-only) install_only=1 ;;
            --keep) keep=1 ;;
            --no-bundle) bundle="" ;;
            --no-dev) dev="" ;;
            *) die "run: unbekannte Option $1" ;;
        esac
        shift
    done
    server_running || start
    version=$(cat "$REH/www/VERSION")
    make_fresh "$NO_RUST"
    FAILED=0
    say "Frischer Nutzer: HOME=$FRESH/home (CARGO_HOME darin), RUSTUP_HOME=$RUSTUP_HOME_USED (mitbenutzt)"
    if [ "$NO_RUST" = 1 ]; then say "Ohne Rust: der Installer installiert die rustup-Attrappe"; fi
    [ -z "${CARGO_BUILD_JOBS:-}" ] || say "CARGO_BUILD_JOBS=$CARGO_BUILD_JOBS"

    step "Installer (Einzeiler)" one_liner
    step "velt --version (neue Shell)" check_version
    step "velt doctor" as_user "$FRESH/work" velt doctor
    step "velt new demo" as_user "$FRESH/work" velt new demo
    step "Cargo.toml: velt von crates.io" check_cargo_toml
    if [ -z "$install_only" ]; then
        step "cargo build (erster Build, kalt)" as_user "$FRESH/work/demo" cargo build
        step "cargo run -- --screenshot (headless)" screenshot
        if [ -n "$dev" ]; then step "velt dev (Start bis Fenster + Hot-Patch)" dev_session; fi
        step "velt add command-palette" as_user "$FRESH/work/demo" velt add command-palette
        step "cargo build (nach velt add)" as_user "$FRESH/work/demo" cargo build
    else
        bundle=""
    fi
    if [ -n "$bundle" ] && [ "$(uname -s)" = Darwin ]; then
        step "velt bundle (Release-Build + .app)" as_user "$FRESH/work/demo" velt bundle
    fi
    step "velt self-update --check" as_user "$FRESH/work" env VELT_INSTALL_BASE="http://127.0.0.1:$(port)" velt self-update --check
    step "velt self-update --dry-run" as_user "$FRESH/work" env VELT_INSTALL_BASE="http://127.0.0.1:$(port)" velt self-update --dry-run

    say ""
    say "━━ Zeiten ($( [ "$NO_RUST" = 1 ] && printf 'ohne Rust' || printf 'mit Rust'))"
    printf '%s' "$TIMES" | tee "$FRESH/timings.txt"
    say ""
    if [ -z "$keep" ]; then
        # Große Teile gleich löschen, Protokolle und Screenshot behalten
        rm -rf "$FRESH/work/demo/target" "$FRESH/home/.cargo/registry" "$FRESH/home/.cargo/git"
        say "Build-Ordner gelöscht (--keep behält sie). Rest: $FRESH – alles weg mit: scripts/release-rehearsal.sh clean"
    else
        say "Behalten: $FRESH"
    fi
    [ "$FAILED" = 0 ] || die "Mindestens ein Schritt ist fehlgeschlagen"
    ok "Probe bestanden"
}

shell() {
    NO_RUST=0
    [ "${1:-}" = "--no-rust" ] && NO_RUST=1
    server_running || die "Erst: scripts/release-rehearsal.sh start"
    make_fresh "$NO_RUST"
    base="http://127.0.0.1:$(port)"
    say "Frischer Nutzer in $FRESH/home – Ende mit exit."
    say ""
    say "  curl -fsSL $base/install.sh | VELT_INSTALL_BASE=$base sh"
    if [ "$NO_RUST" = 1 ]; then
        say "  (ohne Rust: zusätzlich VELT_RUSTUP_URL=$base/rustup-init.sh vor sh, sonst lädt rustup wirklich)"
    fi
    say "  velt new demo && cd demo && cargo run"
    say ""
    as_user "$FRESH/work" env PS1='probe$ ' sh -i
}

# ------------------------------------------------------------------ status / stop / clean

stop_server() {
    if server_running; then
        kill "$(cat "$REH/server.pid")" 2>/dev/null || true
        [ "${1:-}" = quiet ] || ok "Webserver gestoppt"
    elif [ "${1:-}" != quiet ]; then
        say "Webserver läuft nicht"
    fi
    rm -f "$REH/server.pid"
}

status() {
    if server_running; then
        ok "Webserver läuft: http://127.0.0.1:$(port)/ (PID $(cat "$REH/server.pid"))"
        ls -l "$REH/www"
    else
        say "Webserver läuft nicht (scripts/release-rehearsal.sh start)"
    fi
    for f in "$REH"/fresh-*; do
        [ -d "$f" ] && say "Probe-Nutzer: $f ($(du -sh "$f" 2>/dev/null | cut -f1))"
    done
    return 0
}

clean() {
    stop_server quiet
    if [ -d "$REH" ]; then
        [ -f "$REH/.velt-rehearsal" ] || die "$REH sieht nicht nach einer Release-Probe aus – lösche nichts"
        chmod -R u+w "$REH" 2>/dev/null || true
        rm -rf "$REH"
    fi
    ok "Release-Probe aufgeräumt ($REH)"
}

cmd=${1:-}
[ $# -gt 0 ] && shift
case "$cmd" in
    start) start "$@" ;;
    run) run "$@" ;;
    shell) shell "$@" ;;
    status) status ;;
    stop) stop_server ;;
    clean) clean ;;
    *) sed -n '2,24p' "$0" | sed 's/^# \{0,1\}//' ;;
esac
