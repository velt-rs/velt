#!/bin/sh
# Velt installer for macOS and Linux – installs the `velt` CLI.
#
#   curl -fsSL https://github.com/velt-rs/velt/releases/latest/download/install.sh | sh
#   curl -fsSL …/install.sh | sh -s -- -y      # never ask (installs Rust if it is missing)
#   curl -fsSL …/install.sh | sh -s -- --uninstall
#   ./install.sh --from-source                 # build this checkout instead of downloading
#
# Started from a checkout (./install.sh) and there is no release yet? Then it builds the
# checkout – like --from-source.
#
# What it does: downloads the prebuilt binary for this platform from the GitHub release and
# checks its SHA-256; without one it runs `cargo install velt-cli --locked`. If Rust is missing it
# offers rustup. Running it again is safe (replaces velt, adds the PATH line only once).
#
# Options:
#   -y, --yes               never ask (installs Rust via rustup if it is missing)   (VELT_YES=1)
#   --version <v>           a specific version instead of the latest                (VELT_VERSION)
#   --dir <folder>          install folder, default ~/.cargo/bin                    (VELT_INSTALL_DIR)
#   --from-source [<dir>]   build from a Velt checkout instead of downloading
#   --no-modify-path        leave shell profiles alone                              (VELT_NO_MODIFY_PATH=1)
#   --no-rustup             never install Rust                                      (VELT_NO_RUSTUP=1)
#   --uninstall             remove velt (and the installer's PATH line, if the folder is then empty)
#   -h, --help
#
# More environment – e.g. for a rehearsal with a local mirror (scripts/release-rehearsal.sh):
#   VELT_REPO=owner/name      GitHub repository of the releases (default: DEFAULT_REPO below)
#   VELT_INSTALL_BASE=<url>   release files from here instead of GitHub
#                             (flat: velt-<target>.tar.gz, SHA256SUMS, VERSION)
#   VELT_RUSTUP_URL=<url>     rustup-init.sh from here
#   VELT_NO_DOCTOR=1  VELT_ASCII=1 (plain ASCII output)  NO_COLOR=1

set -eu

# ↓ Must match `repository` in Cargo.toml – scripts/release.sh checks this before every release.
DEFAULT_REPO="velt-rs/velt"
# ↓ rust-version from Cargo.toml
MSRV="1.89"
# ↓ Release trust anchor (Ed25519, public). The secret key lives only in GitHub Actions
# (`VELT_RELEASE_KEY`); `velt sign` writes SHA256SUMS.sig(.ssh) and install.sh.sig.
RELEASE_PUBKEY="o9OuXPCLNtr91dxvqEibTPUYPqH7ob7S8bTyOfJ/WN0="
RELEASE_PUBKEY_SSH="ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIKPTrlzwizba/dXcb6hIm0z1GD6h+6G+0vG08jnyf1jd velt-release"
RELEASE_PUBKEY_DER="MCowBQYDK2VwAyEAo9OuXPCLNtr91dxvqEibTPUYPqH7ob7S8bTyOfJ/WN0="
DOCS_URL="https://velt.edgarkessler.de"

# ------------------------------------------------------------------ output

setup_ui() {
    if [ -t 1 ] && [ -z "${NO_COLOR:-}" ] && [ "${TERM:-}" != dumb ]; then
        C_RESET=$(printf '\033[0m')
        C_DIM=$(printf '\033[2m')
        C_GREEN=$(printf '\033[32m')
        C_YELLOW=$(printf '\033[33m')
        C_RED=$(printf '\033[31m')
        C_CYAN=$(printf '\033[36m')
        C_BRAND=$(printf '\033[1;38;5;69m')
    else
        C_RESET="" C_DIM="" C_GREEN="" C_YELLOW="" C_RED="" C_CYAN="" C_BRAND=""
    fi
    # Unicode marks only for a UTF-8 locale (macOS terminals are always UTF-8).
    unicode=0
    if [ -z "${VELT_ASCII:-}" ]; then
        case "${LC_ALL:-${LC_CTYPE:-${LANG:-}}}" in
            *UTF-8* | *utf-8* | *UTF8* | *utf8*) unicode=1 ;;
        esac
        if [ "$(uname -s)" = Darwin ]; then unicode=1; fi
    fi
    if [ "$unicode" = 1 ]; then
        M_OK="✓" M_WARN="!" M_FAIL="✗" M_RUN="›" M_ASK="?" DOT="·" ARROW="→"
    else
        M_OK="+" M_WARN="!" M_FAIL="x" M_RUN=">" M_ASK="?" DOT="-" ARROW="->"
    fi
}

say() { printf '%s\n' "$*"; }
# step <ok|warn|fail|run> <text> [<detail>]
step() {
    case "$1" in
        ok) m="$C_GREEN$M_OK" ;;
        warn) m="$C_YELLOW$M_WARN" ;;
        fail) m="$C_RED$M_FAIL" ;;
        *) m="$C_CYAN$M_RUN" ;;
    esac
    if [ -n "${3:-}" ]; then
        printf '  %s%s %s  %s%s%s\n' "$m" "$C_RESET" "$2" "$C_DIM" "$3" "$C_RESET"
    else
        printf '  %s%s %s\n' "$m" "$C_RESET" "$2"
    fi
}
ok() { step ok "$@"; }
warn() { step warn "$@"; }
info() { step run "$@"; }
# A hint below a step: an explanation (gray) or a command to copy (cyan).
hint() { printf '      %s%s%s\n' "$C_DIM" "$*" "$C_RESET"; }
hint_cmd() { printf '      %s%s%s\n' "$C_CYAN" "$*" "$C_RESET"; }
# One clear line of what went wrong, one of what to do – then stop.
die() { # <message> [<what to do>]
    printf '\n  %s%s error:%s %s\n' "$C_RED" "$M_FAIL" "$C_RESET" "$1" >&2
    [ -n "${2:-}" ] && printf '    %s%s %s%s\n' "$C_DIM" "$ARROW" "$2" "$C_RESET" >&2
    printf '\n' >&2
    exit 1
}

usage() {
    cat <<'EOF'
Velt installer for macOS and Linux

  curl -fsSL https://github.com/velt-rs/velt/releases/latest/download/install.sh | sh
  curl -fsSL …/install.sh | sh -s -- -y      never ask (installs Rust if it is missing)
  ./install.sh --from-source                 build from a checkout

Options:
  -y, --yes                 never ask (installs Rust via rustup if it is missing)   (VELT_YES=1)
  --version <v>             a specific version instead of the latest                (VELT_VERSION)
  --dir <folder>            install folder, default ~/.cargo/bin                    (VELT_INSTALL_DIR)
  --from-source [<dir>]     build from a Velt checkout instead of downloading
  --no-modify-path          leave shell profiles alone                              (VELT_NO_MODIFY_PATH=1)
  --no-rustup               never install Rust                                      (VELT_NO_RUSTUP=1)
  --uninstall               remove velt again
  -h, --help

Environment: VELT_REPO=owner/name, VELT_INSTALL_BASE=<url> (mirror/rehearsal instead of GitHub),
             VELT_RUSTUP_URL=<url>, VELT_YES=1, VELT_NO_DOCTOR=1, VELT_ASCII=1, NO_COLOR=1
Docs: https://velt.edgarkessler.de/docs/start/installation/
EOF
}

has() { command -v "$1" >/dev/null 2>&1; }

# Seconds since the start (whole seconds; POSIX date has nothing finer).
elapsed() {
    s=$(($(date +%s) - START))
    if [ "$s" -lt 1 ]; then
        printf '<1s'
    elif [ "$s" -ge 60 ]; then
        printf '%dm %02ds' $((s / 60)) $((s % 60))
    else
        printf '%ds' "$s"
    fi
}

human_size() { # <bytes>
    awk -v b="$1" 'BEGIN { if (b >= 1048576) printf "%.1f MB", b / 1048576; else printf "%d KB", (b < 1024 ? 1 : b / 1024) }'
}

# ------------------------------------------------------------------ arguments

parse_args() {
    YES=${VELT_YES:-}
    VERSION=${VELT_VERSION:-latest}
    REPO=${VELT_REPO:-$DEFAULT_REPO}
    BASE=${VELT_INSTALL_BASE:-}
    INSTALL_DIR=${VELT_INSTALL_DIR:-}
    MODIFY_PATH=1
    [ -n "${VELT_NO_MODIFY_PATH:-}" ] && MODIFY_PATH=0
    NO_RUSTUP=${VELT_NO_RUSTUP:-}
    FROM_SOURCE=""
    SOURCE_DIR=""
    UNINSTALL=${VELT_UNINSTALL:-}
    while [ $# -gt 0 ]; do
        case "$1" in
            -y | --yes) YES=1 ;;
            --version)
                [ $# -gt 1 ] || die "--version needs a value" "for example: --version 0.2.0"
                VERSION=$2
                shift
                ;;
            --version=*) VERSION=${1#*=} ;;
            --dir)
                [ $# -gt 1 ] || die "--dir needs a folder" "for example: --dir ~/.local/bin"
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
            --uninstall) UNINSTALL=1 ;;
            -h | --help)
                usage
                exit 0
                ;;
            *) die "Unknown option: $1" "See the options with: sh install.sh --help" ;;
        esac
        shift
    done
    VERSION=${VERSION#v}
    [ -n "$VERSION" ] || VERSION=latest
}

# ------------------------------------------------------------------ platform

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
            # Shell under Rosetta on Apple Silicon → still the native arm64 binary.
            if [ "$arch" = x86_64 ] && [ "$(sysctl -n sysctl.proc_translated 2>/dev/null || echo 0)" = 1 ]; then
                arch=aarch64
            fi
            [ -n "$arch" ] && TARGET="$arch-apple-darwin"
            OS_LABEL="macOS"
            ;;
        Linux)
            # Statically linked (musl): runs on every distribution, whatever its glibc.
            [ -n "$arch" ] && TARGET="$arch-unknown-linux-musl"
            OS_LABEL="Linux"
            ;;
        MINGW* | MSYS* | CYGWIN* | Windows_NT)
            die "This is the installer for macOS and Linux" "On Windows, run in PowerShell: irm $(asset_base)/install.ps1 | iex"
            ;;
        *) OS_LABEL="$os" ;;
    esac
    case "$arch" in
        aarch64) ARCH_LABEL="arm64" ;;
        x86_64) ARCH_LABEL="x86_64" ;;
        *) ARCH_LABEL=$(uname -m) ;;
    esac
    PLATFORM="$os/$(uname -m)"
}

check_base() {
    [ -n "$BASE" ] || return 0
    case "$BASE" in
        https://?*) return 0 ;;
        file:///?*) return 0 ;;
        http://*) ;;
        *) die "VELT_INSTALL_BASE must be https:// (only local tests may use http://127.0.0.1 or file://)" ;;
    esac
    rest=${BASE#http://}
    auth=${rest%%/*}
    case "$auth" in '' | *@*) die "VELT_INSTALL_BASE is unsafe (credentials or empty host)" ;; esac
    case "$auth" in
        \[::1\] | \[::1\]:*) host=ok; port=${auth#\[::1\]} ;;
        127.0.0.1 | localhost) host=ok; port= ;;
        127.0.0.1:* | localhost:*) host=ok; port=:${auth##*:} ;;
        *) host=bad; port= ;;
    esac
    [ "$host" = ok ] || die "VELT_INSTALL_BASE must be https:// (only local tests may use http://127.0.0.1 or file://)"
    if [ -n "$port" ]; then
        digits=${port#:}
        case "$digits" in '' | *[!0-9]*) die "VELT_INSTALL_BASE: invalid port" ;; esac
        [ "$digits" -ge 1 ] && [ "$digits" -le 65535 ] || die "VELT_INSTALL_BASE: invalid port"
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

# ------------------------------------------------------------------ tools

# download <url> <file> – sets DL_SECONDS (curl only) for the summary line.
download() {
    DL_SECONDS=""
    if has curl; then
        DL_SECONDS=$(curl -fsSL --retry 2 -A velt-installer -o "$2" -w '%{time_total}' "$1") || return 1
    elif has wget; then
        wget -q -U velt-installer -O "$2" "$1"
    else
        die "Neither curl nor wget found" "Install curl (e.g. sudo apt install curl) and run the installer again."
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

# Verifies SHA256SUMS against the pinned Ed25519 key: prefers the OpenSSH signature with
# `ssh-keygen` (available on macOS/Linux), falls back to the Base64 signature with OpenSSL 3.
verify_sums() { # <SHA256SUMS file>
    sums=$1
    ssh_sig="$TMP/SHA256SUMS.sig.ssh"
    if has ssh-keygen && download "$base/SHA256SUMS.sig.ssh" "$ssh_sig" 2>/dev/null && [ -s "$ssh_sig" ]; then
        printf 'velt-release %s\n' "${VELT_INSTALL_PUBKEY_SSH:-$RELEASE_PUBKEY_SSH}" >"$TMP/allowed_signers"
        if ssh-keygen -Y verify -f "$TMP/allowed_signers" -I velt-release -n velt -s "$ssh_sig" <"$sums" >/dev/null 2>&1; then
            ok "SHA256SUMS signature verified" "(Ed25519)"
            return 0
        fi
        die "The SHA256SUMS signature is invalid" "The release files were altered – do not install; report it at https://github.com/$REPO/issues"
    fi
    raw_sig="$TMP/SHA256SUMS.sig"
    if has openssl && download "$base/SHA256SUMS.sig" "$raw_sig" 2>/dev/null && [ -s "$raw_sig" ]; then
        if ! printf '%s' "${VELT_INSTALL_PUBKEY_DER:-$RELEASE_PUBKEY_DER}" | b64_decode >"$TMP/release-pub.der" ||
            ! b64_decode <"$raw_sig" >"$raw_sig.bin"; then
            die "The SHA256SUMS signature cannot be read" "Try again later, or report it: https://github.com/$REPO/issues"
        fi
        if openssl pkeyutl -verify -pubin -inkey "$TMP/release-pub.der" -keyform DER -rawin \
            -in "$sums" -sigfile "$raw_sig.bin" >/dev/null 2>&1; then
            ok "SHA256SUMS signature verified" "(Ed25519)"
            return 0
        fi
        die "The SHA256SUMS signature is invalid (or OpenSSL has no Ed25519 support)" "Install OpenSSH (ssh-keygen) or OpenSSL 3, or build from source: cargo install velt-cli --locked"
    fi
    die "SHA256SUMS cannot be verified (SHA256SUMS.sig.ssh/.sig missing or ssh-keygen/OpenSSL missing)" "Install OpenSSH (ssh-keygen) or OpenSSL 3, or build from source: cargo install velt-cli --locked"
}

# Yes/no through the terminal – also with `curl … | sh`, where stdin is the script.
ask() {
    [ -n "$YES" ] && return 0
    (exec </dev/tty) 2>/dev/null || return 1
    printf '  %s%s%s %s %s[Y/n]%s ' "$C_CYAN" "$M_ASK" "$C_RESET" "$1" "$C_DIM" "$C_RESET" >/dev/tty
    read -r answer </dev/tty || return 1
    case "$answer" in
        "" | [JjYy]*) return 0 ;;
        *) return 1 ;;
    esac
}

# ------------------------------------------------------------------ Rust

find_cargo() {
    has cargo && return 0
    # rustup is installed, but this shell does not know ~/.cargo/bin yet
    if [ -f "$CARGO_HOME_DIR/env" ]; then
        # shellcheck disable=SC1091
        . "$CARGO_HOME_DIR/env"
    fi
    has cargo
}

rust_version() { rustc --version 2>/dev/null | awk '{print $2}'; }

rust_version_ok() {
    v=$(rust_version)
    [ -n "$v" ] || return 1
    major=${v%%.*}
    rest=${v#*.}
    minor=${rest%%.*}
    need_major=${MSRV%%.*}
    need_minor=${MSRV#*.}
    [ "$major" -gt "$need_major" ] || { [ "$major" -eq "$need_major" ] && [ "$minor" -ge "$need_minor" ]; }
}

install_rust() {
    download "${VELT_RUSTUP_URL:-https://sh.rustup.rs}" "$TMP/rustup-init.sh" ||
        die "Could not download rustup" "Install Rust yourself: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
    info "Installing Rust with rustup" "(stable, minimal profile – a few minutes)"
    say ""
    sh "$TMP/rustup-init.sh" -y --default-toolchain stable --profile minimal -c rustfmt -c clippy ||
        die "rustup failed (see the output above)" "Install Rust yourself: https://rustup.rs"
    say ""
    # shellcheck disable=SC1091
    [ -f "$CARGO_HOME_DIR/env" ] && . "$CARGO_HOME_DIR/env"
    has cargo || die "Rust was installed, but cargo is not on PATH" "Open a new terminal and run the installer again."
    RUSTUP_INSTALLED=1
    ok "Rust $(rust_version) installed"
}

# 0 = Rust is there (or now installed), 1 = no Rust
ensure_rust() {
    if find_cargo; then
        if rust_version_ok; then
            ok "Rust $(rust_version)"
        else
            v=$(rust_version)
            warn "Rust ${v:-?} is older than $MSRV" "(Velt needs Rust $MSRV or newer)"
            if has rustup && ask "Run 'rustup update stable' now?"; then
                if rustup update stable; then
                    ok "Rust $(rust_version)"
                else
                    hint "rustup update failed – later:"
                    hint_cmd "rustup update stable"
                fi
            else
                hint "Update later:"
                hint_cmd "rustup update stable"
            fi
        fi
        return 0
    fi
    if [ -n "$NO_RUSTUP" ]; then
        warn "Rust not found" "(not installing it: --no-rustup)"
        hint "Velt apps are Rust programs. Install Rust later:"
        hint_cmd "curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
        return 1
    fi
    warn "Rust not found" "(Velt apps are Rust programs)"
    if ask "Install Rust now with rustup? (about 250 MB)"; then
        install_rust
        return 0
    fi
    hint "Install Rust later (or run this installer with -y):"
    hint_cmd "curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
    return 1
}

check_linker() {
    case "$(uname -s)" in
        Linux)
            has cc || has gcc || has clang || {
                warn "No C linker (cc) found" "(Rust needs one to link)"
                hint "Debian/Ubuntu: sudo apt install build-essential  $DOT  Fedora: sudo dnf install gcc  $DOT  Arch: sudo pacman -S base-devel"
            }
            ;;
        Darwin)
            if xcode-select -p >/dev/null 2>&1; then
                ok "Xcode Command Line Tools"
            else
                warn "Xcode Command Line Tools not found" "(Rust needs their linker)"
                hint_cmd "xcode-select --install"
            fi
            ;;
    esac
}

# ------------------------------------------------------------------ install velt

place_binary() { # <source>
    mkdir -p "$INSTALL_DIR" 2>/dev/null || die "Cannot create $INSTALL_DIR" "Choose another folder: --dir <folder>"
    PREVIOUS=""
    if [ -x "$INSTALL_DIR/velt" ]; then
        PREVIOUS=$("$INSTALL_DIR/velt" --version 2>/dev/null | sed 's/^velt //' || true)
    fi
    # New file + mv instead of overwriting: macOS caches the code signature per inode.
    tmp_bin="$INSTALL_DIR/.velt.new.$$"
    if ! { cp "$1" "$tmp_bin" && chmod 755 "$tmp_bin" && mv -f "$tmp_bin" "$INSTALL_DIR/velt"; } 2>/dev/null; then
        rm -f "$tmp_bin"
        die "Cannot write $INSTALL_DIR/velt" "Choose a folder you can write to: --dir <folder>"
    fi
    INSTALLED=$("$INSTALL_DIR/velt" --version 2>/dev/null | sed 's/^velt //' || echo "?")
}

check_version() { # <output of velt --version>
    [ "$VERSION" = latest ] && return 0
    case "$1" in
        "velt $VERSION") return 0 ;;
        *) die "Expected velt $VERSION, but the binary says '$1'" "Check the version, or leave out --version for the latest." ;;
    esac
}

install_prebuilt() {
    if [ -z "$TARGET" ]; then
        warn "No prebuilt binary for $PLATFORM" "(building from source)"
        return 1
    fi
    base=$(asset_base)
    archive="velt-$TARGET.tar.gz"
    if ! download "$base/$archive" "$TMP/$archive" 2>/dev/null; then
        warn "No prebuilt binary found" "(not available: $base/$archive)"
        return 1
    fi
    size=$(wc -c <"$TMP/$archive" | tr -d ' ')
    if [ -n "$DL_SECONDS" ]; then
        ok "Downloaded $archive" "($(human_size "$size") in $(awk -v s="$DL_SECONDS" 'BEGIN { printf "%.1fs", s }'))"
    else
        ok "Downloaded $archive" "($(human_size "$size"))"
    fi
    download "$base/SHA256SUMS" "$TMP/SHA256SUMS" 2>/dev/null ||
        die "SHA256SUMS is missing at $base – cannot verify the download" "Try again later, or report it: https://github.com/$REPO/issues"
    verify_sums "$TMP/SHA256SUMS"
    expected=$(awk -v f="$archive" '$2 == f || $2 == "*" f { print $1; exit }' "$TMP/SHA256SUMS")
    [ -n "$expected" ] || die "$archive is not listed in SHA256SUMS – cannot verify the download" "Try again later, or report it: https://github.com/$REPO/issues"
    actual=$(sha256_of "$TMP/$archive") || die "No SHA-256 tool found (sha256sum, shasum or openssl)" "Install coreutils or openssl and run the installer again."
    [ "$expected" = "$actual" ] ||
        die "Checksum mismatch for $archive (expected $expected, got $actual)" "The download was damaged or altered on the way (proxy?). Try again on another network."
    ok "Verified SHA-256 checksum"
    mkdir -p "$TMP/unpacked"
    tar -xzf "$TMP/$archive" -C "$TMP/unpacked" 2>/dev/null || die "Cannot unpack $archive" "Try again; if it keeps failing, report it: https://github.com/$REPO/issues"
    [ -f "$TMP/unpacked/velt" ] || die "velt is missing in $archive" "Report it: https://github.com/$REPO/issues"
    chmod +x "$TMP/unpacked/velt"
    if ! got=$("$TMP/unpacked/velt" --version 2>/dev/null); then
        warn "The prebuilt binary does not start on this system" "(building from source)"
        return 1
    fi
    check_version "$got"
    place_binary "$TMP/unpacked/velt"
}

install_with_cargo() {
    if [ "$VERSION" = latest ]; then
        info "Building velt from source" "(cargo install velt-cli --locked, 1–3 minutes)"
        say ""
        cargo install velt-cli --locked --force --root "$TMP/cargo-root" ||
            die "cargo install velt-cli failed (see the output above)" "Fix the error cargo shows, or clone the repository and run ./install.sh --from-source"
    else
        info "Building velt $VERSION from source" "(cargo install velt-cli --version $VERSION --locked)"
        say ""
        cargo install velt-cli --version "$VERSION" --locked --force --root "$TMP/cargo-root" ||
            die "cargo install velt-cli --version $VERSION failed (see the output above)" "Fix the error cargo shows and run the installer again."
    fi
    say ""
    place_binary "$TMP/cargo-root/bin/velt"
}

# Is the script running as a file from a Velt checkout (./install.sh)? Never with `curl … | sh`.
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
        die "No Velt checkout at $dir (crates/velt-cli is missing)" "./install.sh --from-source <folder>"
    dir=$(cd "$dir" && pwd -P)
    info "Building velt from $dir" "(release build, 1–2 minutes)"
    say ""
    # VELT_BUILD_CHECKOUT: `velt new` then uses this checkout as the velt source (until velt is on
    # crates.io), `velt self-update` names the matching command.
    (cd "$dir" && VELT_BUILD_CHECKOUT="$dir" cargo build --release -p velt-cli) ||
        die "Building velt failed (see the output above)" "Fix the error cargo shows, then run the installer again."
    say ""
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

# $HOME/… instead of /Users/name/… – the line stays readable and portable.
# shellcheck disable=SC2016 # $HOME is meant literally in the profile line
pretty_path() {
    case "$1" in
        "$HOME"/*) printf '$HOME/%s' "${1#"$HOME"/}" ;;
        *) printf '%s' "$1" ;;
    esac
}

# The marker above every line the installer adds (also used by --uninstall).
MARKER="# velt (Installer)"

# ~/… for messages.
# shellcheck disable=SC2016 # sed pattern, not a shell variable
tilde_path() { pretty_path "$1" | sed 's/^\$HOME/~/'; }

add_line() { # <file> <line>
    if [ -f "$1" ] && grep -qxF "$2" "$1" 2>/dev/null; then
        return 0
    fi
    mkdir -p "$(dirname "$1")" 2>/dev/null || return 0
    printf '\n%s\n%s\n' "$MARKER" "$2" >>"$1" 2>/dev/null || return 0
    CHANGED="$CHANGED $(tilde_path "$1")"
}

setup_path() {
    PATH_NOTE=""
    if path_contains "$INSTALL_DIR"; then
        ok "$(tilde_path "$INSTALL_DIR") is on your PATH"
        return 0
    fi
    shown=$(pretty_path "$INSTALL_DIR")
    PATH_NOTE="export PATH=\"$shown:\$PATH\""
    if [ "$MODIFY_PATH" != 1 ]; then
        warn "$INSTALL_DIR is not on your PATH" "(--no-modify-path)"
        hint "Add it yourself, or call velt with its full path:"
        hint_cmd "$PATH_NOTE"
        return 0
    fi
    if [ -n "${RUSTUP_INSTALLED:-}" ] && [ "$INSTALL_DIR" = "$CARGO_HOME_DIR/bin" ]; then
        # rustup already set up the profiles (they load ~/.cargo/env).
        PATH_NOTE=". \"$(pretty_path "$CARGO_HOME_DIR")/env\""
        ok "PATH set up by rustup" "(~/.cargo/env)"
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
        ok "Added $shown to PATH in:$CHANGED"
    else
        ok "PATH line already in your shell profiles"
    fi
}

# Is another velt earlier on PATH (e.g. ~/.local/bin/velt from an old installer)?
check_shadowing() {
    old_ifs=$IFS
    IFS=:
    for d in $PATH; do
        [ -n "$d" ] || continue
        if [ -x "$d/velt" ]; then
            IFS=$old_ifs
            [ "$(cd "$d" && pwd -P)" = "$(cd "$INSTALL_DIR" && pwd -P)" ] && return 0
            other=$("$d/velt" --version 2>/dev/null || echo "unknown version")
            warn "Another velt comes first on PATH: $d/velt" "($other)"
            # Only delete after an explicit yes – never unattended (-y).
            if [ -z "$YES" ] && ask "Delete that other velt ($d/velt)?"; then
                if rm -f "$d/velt" 2>/dev/null; then
                    ok "Deleted $d/velt"
                else
                    hint "Could not delete it (permissions?) – yourself:"
                    hint_cmd "sudo rm \"$d/velt\""
                fi
            else
                hint "Remove it, otherwise \`velt\` starts the old one:"
                hint_cmd "rm \"$d/velt\""
            fi
            return 0
        fi
    done
    IFS=$old_ifs
}

# ------------------------------------------------------------------ velt doctor

# Runs `velt doctor --json` and prints a one-line summary plus every warning and problem.
run_doctor() {
    report=$(PATH="$INSTALL_DIR:$PATH" "$INSTALL_DIR/velt" doctor --json 2>/dev/null || true)
    # Flat list: one "<status>\t<title>\t<detail>\t<fix>" line per check (key order does not matter).
    checks=$(printf '%s\n' "$report" | awk '
        function val(s) {
            sub(/^[^:]*:[ \t]*/, "", s); sub(/,[ \t]*$/, "", s)
            if (s == "null") return ""
            sub(/^"/, "", s); sub(/"$/, "", s)
            gsub(/\\"/, "\"", s); gsub(/\\\\/, "\\", s)
            return s
        }
        /"checks"[ \t]*:/ { inside = 1; next }
        inside && /^[ \t]*\{/ { st = ""; ti = ""; de = ""; fx = ""; next }
        inside && /^[ \t]*"status"/ { st = val($0); next }
        inside && /^[ \t]*"title"/ { ti = val($0); next }
        inside && /^[ \t]*"detail"/ { de = val($0); next }
        inside && /^[ \t]*"fix"/ { fx = val($0); next }
        inside && /^[ \t]*\}/ { if (st != "") printf "%s\t%s\t%s\t%s\n", st, ti, de, fx; st = "" }
        inside && /^[ \t]*\]/ { inside = 0 }
    ')
    if [ -z "$checks" ]; then
        warn "velt doctor did not run" "(check your setup with: velt doctor)"
        DOCTOR=unknown
        return 0
    fi
    total=$(printf '%s\n' "$checks" | grep -c . || true)
    nbad=$(printf '%s\n' "$checks" | grep -c '^error' || true)
    nwarn=$(printf '%s\n' "$checks" | grep -c '^warn' || true)
    passed=$((total - nbad - nwarn))
    if [ "$nbad" -gt 0 ]; then
        if [ "$nbad" = 1 ]; then what="1 problem blocks"; else what="$nbad problems block"; fi
        step fail "velt doctor: $what building apps" "($passed of $total checks passed)"
        DOCTOR=blocked
    elif [ "$nwarn" -gt 0 ]; then
        if [ "$nwarn" = 1 ]; then what="1 warning"; else what="$nwarn warnings"; fi
        warn "velt doctor: ready, $what" "($passed of $total checks passed)"
        DOCTOR=warn
    else
        ok "velt doctor: ready to build apps" "(all $total checks passed)"
        DOCTOR=ok
    fi
    tab=$(printf '\t')
    printf '%s\n' "$checks" | grep -v '^ok' | sort | while IFS="$tab" read -r st ti de fx; do
        if [ "$st" = error ]; then m="$C_RED$M_FAIL"; else m="$C_YELLOW$M_WARN"; fi
        printf '      %s%s %s  %s%s%s\n' "$m" "$C_RESET" "$ti" "$C_DIM" "$de" "$C_RESET"
        if [ -n "$fx" ]; then printf '        %s%s%s %s%s%s\n' "$C_DIM" "$ARROW" "$C_RESET" "$C_CYAN" "$fx" "$C_RESET"; fi
    done
    return 0
}

# ------------------------------------------------------------------ uninstall

remove_profile_lines() { # <file> <line> – drops the installer's marker, that line and the blank before
    [ -f "$1" ] && grep -qxF "$MARKER" "$1" 2>/dev/null || return 1
    awk -v m="$MARKER" -v l="$2" '
        { a[NR] = $0 }
        END {
            for (i = 1; i <= NR; i++) {
                if (a[i] == m && i < NR && a[i + 1] == l) {
                    drop[i] = 1; drop[i + 1] = 1
                    if (i > 1 && a[i - 1] == "") drop[i - 1] = 1
                    i++
                }
            }
            for (i = 1; i <= NR; i++) if (!(i in drop)) print a[i]
        }
    ' "$1" >"$1.velt-tmp" 2>/dev/null || {
        rm -f "$1.velt-tmp"
        return 1
    }
    # Keep the file itself (permissions, symlinks): write the content back instead of moving.
    cat "$1.velt-tmp" >"$1" && rm -f "$1.velt-tmp"
}

uninstall() {
    say ""
    printf '  %sVelt%s uninstaller  %s%s  %s%s\n\n' "$C_BRAND" "$C_RESET" "$C_DIM" "$DOT" "$INSTALL_DIR" "$C_RESET"
    if [ ! -e "$INSTALL_DIR/velt" ]; then
        warn "velt is not installed in $INSTALL_DIR"
        other=$(command -v velt 2>/dev/null || true)
        if [ -n "$other" ]; then
            hint "There is one at $other. To remove that one:"
            hint_cmd "curl -fsSL $(asset_base)/install.sh | sh -s -- --uninstall --dir \"$(dirname "$other")\""
        fi
        say ""
        return 0
    fi
    was=$("$INSTALL_DIR/velt" --version 2>/dev/null || echo velt)
    rm -f "$INSTALL_DIR/velt" 2>/dev/null || die "Cannot remove $INSTALL_DIR/velt" "Remove it yourself: sudo rm \"$INSTALL_DIR/velt\""
    ok "Removed $was" "($INSTALL_DIR/velt)"
    # The PATH line only goes if the folder is now empty – ~/.cargo/bin also holds cargo itself.
    if [ -d "$INSTALL_DIR" ] && [ -z "$(ls -A "$INSTALL_DIR" 2>/dev/null)" ]; then
        rmdir "$INSTALL_DIR" 2>/dev/null || true
        shown=$(pretty_path "$INSTALL_DIR")
        CHANGED=""
        for f in "$HOME/.profile" "$HOME/.bash_profile" "$HOME/.bashrc" "${ZDOTDIR:-$HOME}/.zshrc"; do
            # Only our own line for this folder.
            line="export PATH=\"$shown:\$PATH\""
            if [ -f "$f" ] && grep -qxF "$line" "$f" 2>/dev/null && remove_profile_lines "$f" "$line"; then
                CHANGED="$CHANGED $(tilde_path "$f")"
            fi
        done
        fish="$HOME/.config/fish/conf.d/velt.fish"
        if [ -f "$fish" ] && grep -qF "\"$INSTALL_DIR\"" "$fish" 2>/dev/null; then
            rm -f "$fish" && CHANGED="$CHANGED ~/.config/fish/conf.d/velt.fish"
        fi
        if [ -n "$CHANGED" ]; then ok "Removed the PATH line from:$CHANGED"; fi
    elif [ "$INSTALL_DIR" = "$CARGO_HOME_DIR/bin" ]; then
        ok "Kept $(tilde_path "$INSTALL_DIR") on PATH" "(cargo and your other Rust tools live there)"
    fi
    say ""
    if has rustup || [ -x "$CARGO_HOME_DIR/bin/rustup" ]; then
        printf '  %sVelt is uninstalled.%s  %sRust stays installed; to remove it too:%s %srustup self uninstall%s\n\n' \
            "$C_GREEN" "$C_RESET" "$C_DIM" "$C_RESET" "$C_CYAN" "$C_RESET"
    else
        printf '  %sVelt is uninstalled.%s\n\n' "$C_GREEN" "$C_RESET"
    fi
}

# ------------------------------------------------------------------ main

main() {
    setup_ui
    parse_args "$@"
    START=$(date +%s)
    CARGO_HOME_DIR=${CARGO_HOME:-$HOME/.cargo}
    INSTALL_DIR=${INSTALL_DIR:-$CARGO_HOME_DIR/bin}
    case "$INSTALL_DIR" in
        /*) ;;
        *) INSTALL_DIR="$(pwd)/$INSTALL_DIR" ;;
    esac
    INSTALL_DIR=${INSTALL_DIR%/}
    if [ -n "$UNINSTALL" ]; then
        uninstall
        exit 0
    fi
    detect_target
    CHECKOUT=$(script_checkout || true)
    TMP=$(mktemp -d 2>/dev/null || mktemp -d -t velt-installer)
    trap 'rm -rf "$TMP"' EXIT
    trap 'rm -rf "$TMP"; exit 130' INT TERM

    # The version for the header: pinned, or what the release says it is (tiny file, best effort).
    shown=$VERSION
    if [ -n "$FROM_SOURCE" ]; then
        shown="(from source)"
    elif [ "$VERSION" = latest ]; then
        if download "$(asset_base)/VERSION" "$TMP/VERSION" 2>/dev/null; then
            shown=$(head -n 1 "$TMP/VERSION" | tr -d ' \r\n' | sed 's/^v//')
        fi
        case "$shown" in [0-9]*.[0-9]*) ;; *) shown="(latest)" ;; esac
    fi
    say ""
    printf '  %sVelt%s installer  %s%s  velt %s %s %s %s%s\n\n' "$C_BRAND" "$C_RESET" "$C_DIM" "$DOT" "$shown" "$DOT" "$OS_LABEL" "$ARCH_LABEL" "$C_RESET"

    HAVE_RUST=0
    if [ -n "$FROM_SOURCE" ]; then
        ensure_rust || die "Building from source needs Rust" "Install Rust (https://rustup.rs), then run the installer again."
        HAVE_RUST=1
        check_linker
        from_source
    else
        if ensure_rust; then
            HAVE_RUST=1
            check_linker
        fi
        if ! install_prebuilt; then
            [ "$HAVE_RUST" = 1 ] || die "No prebuilt binary and no Rust to build one" "Install Rust first (https://rustup.rs), or run the installer with -y."
            if [ -n "$CHECKOUT" ] && [ "$VERSION" = latest ]; then
                # ./install.sh from a checkout, but no release (yet): build the checkout.
                info "Using this checkout instead" "(like ./install.sh --from-source)"
                from_source
            else
                install_with_cargo
            fi
        fi
    fi

    if [ -n "$PREVIOUS" ] && [ "$PREVIOUS" != "$INSTALLED" ]; then
        ok "Installed velt $INSTALLED" "$INSTALL_DIR/velt  (updated from $PREVIOUS)"
    elif [ -n "$PREVIOUS" ]; then
        ok "Installed velt $INSTALLED" "$INSTALL_DIR/velt  (reinstalled)"
    else
        ok "Installed velt $INSTALLED" "$INSTALL_DIR/velt"
    fi
    setup_path
    check_shadowing

    DOCTOR=""
    if [ -z "${VELT_NO_DOCTOR:-}" ] && has cargo; then
        run_doctor
    fi

    # ---- finish
    say ""
    if [ "$DOCTOR" = blocked ]; then
        printf '  %svelt %s is installed%s %s%s fix the problems marked %s above, then run:%s %svelt doctor%s\n' \
            "$C_YELLOW" "$INSTALLED" "$C_RESET" "$C_DIM" "$DOT" "$M_FAIL" "$C_RESET" "$C_CYAN" "$C_RESET"
    elif [ "$HAVE_RUST" != 1 ]; then
        printf '  %svelt %s is installed%s %s%s install Rust to build apps (below)%s\n' "$C_YELLOW" "$INSTALLED" "$C_RESET" "$C_DIM" "$DOT" "$C_RESET"
    else
        printf '  %svelt %s is ready%s %s%s installed in %s%s\n' "$C_GREEN" "$INSTALLED" "$C_RESET" "$C_DIM" "$DOT" "$(elapsed)" "$C_RESET"
    fi
    say ""
    say "  Next steps"
    # One "<command><tab><comment>" per line, the comments aligned in one column.
    tab=$(printf '\t')
    steps=""
    if [ -n "$PATH_NOTE" ] && [ "$MODIFY_PATH" = 1 ]; then steps="$PATH_NOTE${tab}or open a new terminal
"; fi
    if [ "$HAVE_RUST" != 1 ]; then steps="${steps}curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh${tab}install Rust
"; fi
    steps="${steps}velt new my-app${tab}create a project
cd my-app${tab}
velt dev${tab}run it with live reload (first build: a few minutes)"
    printf '%s\n' "$steps" | while IFS="$tab" read -r cmd note; do
        # Short commands share one comment column; long ones just get two spaces.
        if [ ${#cmd} -le 16 ]; then w=18; else w=$((${#cmd} + 2)); fi
        printf "    %s%-${w}s%s%s%s%s\n" "$C_CYAN" "$cmd" "$C_RESET" "$C_DIM" "$note" "$C_RESET"
    done
    say ""
    printf '  Docs  %s%s%s  %s%s  offline:%s %svelt docs%s\n\n' "$C_CYAN" "$DOCS_URL" "$C_RESET" "$C_DIM" "$DOT" "$C_RESET" "$C_CYAN" "$C_RESET"
}

main "$@"
