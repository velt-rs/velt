#!/bin/sh
# Release-Archive für die velt-CLI – genutzt von .github/workflows/release.yml und
# scripts/release-rehearsal.sh, damit beide exakt dieselben Dateien erzeugen.
#
#   scripts/release-package.sh archive <ziel-triple> <pfad/zur/velt[.exe]> <ausgabe-ordner>
#       → <ausgabe-ordner>/velt-<ziel>.tar.gz   (Windows: velt-<ziel>.zip)
#         Inhalt: velt bzw. velt.exe ganz oben (so erwarten es install.sh, install.ps1 und
#         cargo-binstall), dazu README.txt und die Lizenztexte.
#   scripts/release-package.sh sums <ordner>
#       → <ordner>/SHA256SUMS über alle Archive (Format von sha256sum)
#
# Dateinamen ohne Versionsnummer: so funktioniert …/releases/latest/download/velt-<ziel>.tar.gz.

set -eu

ROOT=$(cd "$(dirname "$0")/.." && pwd)

die() {
    printf 'release-package: %s\n' "$*" >&2
    exit 1
}

sha256() {
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$1" | cut -d' ' -f1
    else
        shasum -a 256 "$1" | cut -d' ' -f1
    fi
}

archive() {
    [ $# -eq 3 ] || die "Aufruf: archive <ziel-triple> <binary> <ausgabe-ordner>"
    target=$1
    bin=$2
    out=$3
    [ -f "$bin" ] || die "Binary fehlt: $bin"
    mkdir -p "$out"
    out=$(cd "$out" && pwd)
    stage=$(mktemp -d)
    trap 'rm -rf "$stage"' EXIT
    case "$target" in
        *windows*) exe=velt.exe ;;
        *) exe=velt ;;
    esac
    cp "$bin" "$stage/$exe"
    chmod 755 "$stage/$exe"
    files="$exe README.txt"
    for f in LICENSE-MIT LICENSE-APACHE; do
        if [ -f "$ROOT/$f" ]; then
            cp "$ROOT/$f" "$stage/"
            files="$files $f"
        fi
    done
    cat >"$stage/README.txt" <<EOF
velt – die Kommandozeile von Velt ($target)

Installieren: $exe in einen Ordner im PATH legen, z. B. ~/.cargo/bin.
Bequemer: install.sh / install.ps1 aus demselben Release (prüft SHA-256, richtet den PATH ein).

Erste Schritte:
  velt doctor
  velt new meine-app
  cd meine-app
  cargo run
EOF
    case "$target" in
        *windows*)
            name="velt-$target.zip"
            rm -f "$out/$name"
            if command -v 7z >/dev/null 2>&1; then
                # shellcheck disable=SC2086
                (cd "$stage" && 7z a -tzip -bd "$out/$name" $files >/dev/null)
            elif command -v zip >/dev/null 2>&1; then
                # shellcheck disable=SC2086
                (cd "$stage" && zip -q -X "$out/$name" $files)
            else
                die "Weder 7z noch zip gefunden"
            fi
            ;;
        *)
            name="velt-$target.tar.gz"
            # shellcheck disable=SC2086
            (cd "$stage" && tar -czf "$out/$name" $files)
            ;;
    esac
    printf '%s\n' "$out/$name"
}

sums() {
    [ $# -eq 1 ] || die "Aufruf: sums <ordner>"
    dir=$1
    [ -d "$dir" ] || die "Ordner fehlt: $dir"
    list=""
    for f in "$dir"/velt-*.tar.gz "$dir"/velt-*.zip; do
        if [ -f "$f" ]; then
            list="$list$(sha256 "$f")  $(basename "$f")
"
        fi
    done
    [ -n "$list" ] || die "Keine Archive (velt-*.tar.gz / velt-*.zip) in $dir"
    printf '%s' "$list" | sort -k2 >"$dir/SHA256SUMS"
    cat "$dir/SHA256SUMS"
}

cmd=${1:-}
[ $# -gt 0 ] && shift
case "$cmd" in
    archive) archive "$@" ;;
    sums) sums "$@" ;;
    *) die "Aufruf: $0 archive <ziel-triple> <binary> <ausgabe-ordner> | sums <ordner>" ;;
esac
