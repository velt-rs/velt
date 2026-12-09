#!/bin/sh
# Cross-Clippy für die velt-CLI und was mit ihr bzw. mit den Apps auf Windows und Linux läuft
# (velt-update mit Bundle-Tausch und Journal, velt-build): prüft den Code samt Tests für die anderen
# Release-Plattformen auf diesem Rechner – ohne deren C-Toolchain.
#
#   scripts/release-cross-clippy.sh [<ziel-triple> …]
#       Vorgabe: x86_64-pc-windows-msvc x86_64-unknown-linux-gnu
#       Fehlende Ziele installiert `rustup target add` (nur die Standardbibliothek, ~30 MB).
#
# velt-update zieht über qbsdiff die C-Bibliothek cdivsufsort; ihr Build-Skript (cc-rs) will einen
# C-Compiler und Archiver für das Ziel. clippy und check linken nicht – Attrappen für CC und AR,
# die nur leere Objekt- bzw. Archivdateien anlegen, genügen. Für echte Builds braucht es die
# Toolchain des Ziels (macht die CI: .github/workflows/release.yml).

set -eu

ROOT=$(cd "$(dirname "$0")/.." && pwd)
[ $# -gt 0 ] || set -- x86_64-pc-windows-msvc x86_64-unknown-linux-gnu

stub=$(mktemp -d)
trap 'rm -rf "$stub"' EXIT

# C-Compiler-Attrappe: `-o <datei>` bzw. `/Fo<datei>` (MSVC-Stil) leer anlegen.
cat >"$stub/cc" <<'EOF'
#!/bin/sh
out=""
prev=""
for a in "$@"; do
    case "$prev" in -o) out=$a ;; esac
    case "$a" in
        /Fo* | -Fo*) out=${a#?Fo} ;;
        -E) exit 0 ;;
    esac
    prev=$a
done
[ -z "$out" ] || : >"$out"
EOF

# Archiver-Attrappe: `ar cq <lib.a> …` bzw. `lib.exe /OUT:<lib.lib> …` – leeres Archiv anlegen.
cat >"$stub/ar" <<'EOF'
#!/bin/sh
for a in "$@"; do
    case "$a" in
        /OUT:* | -OUT:* | /out:* | -out:*)
            printf '!<arch>\n' >"${a#*:}"
            exit 0
            ;;
        *.a | *.lib)
            [ -f "$a" ] || printf '!<arch>\n' >"$a"
            exit 0
            ;;
    esac
done
EOF
chmod +x "$stub/cc" "$stub/ar"

installed=$(rustup target list --installed)
for target in "$@"; do
    printf '%s\n' "$installed" | grep -qx "$target" || rustup target add "$target"
    var=$(printf '%s' "$target" | tr '-' '_')
    printf '→ cargo clippy -p velt-cli -p velt-update -p velt-build --target %s\n' "$target"
    (cd "$ROOT" && env "CC_$var=$stub/cc" "AR_$var=$stub/ar" \
        cargo clippy -p velt-cli -p velt-update -p velt-build --all-targets --locked --target "$target" -- -D warnings)
done
printf '✓ velt-cli, velt-update und velt-build ohne Clippy-Warnungen für: %s\n' "$*"
