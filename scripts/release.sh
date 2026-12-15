#!/bin/sh
# Release-Werkzeug für Velt – Anleitung: docs/release.md
#
#   scripts/release.sh check [<version>] [--tag] [--no-package]
#       Vorabprüfung: Repo-Slug (Cargo.toml ↔ install.sh/install.ps1), MSRV (Cargo.toml ↔
#       Installer, Cloud-Setup, Guide), Versionen der internen Abhängigkeiten,
#       CHANGELOG-Abschnitt, Guide-Kopien für `velt docs` und llms.txt (scripts/build-llms.sh
#       --check), Vorlagen im velt-cli-Paket und `cargo package` (baut jedes Crate so, wie
#       crates.io es bekäme).
#       --tag: es ist das Release selbst (CHANGELOG-Datum gesetzt, Version = <version>).
#   scripts/release.sh <version> [--no-tag] [--no-package] [--allow-dirty]
#       Version setzen (Workspace + alle internen Abhängigkeiten + Cargo.lock), CHANGELOG
#       datieren, prüfen, Commit „Velt <version>“ und Tag v<version> anlegen. Pusht NICHT.
#   scripts/release.sh notes [<version>]
#       CHANGELOG-Abschnitt der Version ausgeben (Text des GitHub-Releases).
#   scripts/release.sh crates
#       Veröffentlichbare Crates in Abhängigkeitsreihenfolge: <name> <version> <ordner>
#   scripts/release.sh publish [--dry-run]
#       Alle Crates auf crates.io (CI-Job publish-crates, braucht CARGO_REGISTRY_TOKEN).
#       Schon veröffentlichte Versionen werden übersprungen – ein abgebrochener Lauf lässt
#       sich einfach wiederholen.
#
# Braucht: git, cargo, python3, perl, curl.
# shellcheck disable=SC1111 # „…“ in Meldungen sind gewollte deutsche Anführungszeichen

set -eu

ROOT=$(cd "$(dirname "$0")/.." && pwd)
cd "$ROOT"

say() { printf '%s\n' "$*"; }
ok() { printf '✓ %s\n' "$*"; }
warn() { printf '! %s\n' "$*" >&2; }
die() {
    printf 'release: %s\n' "$*" >&2
    exit 1
}

FAILED=0
fail() {
    printf '✗ %s\n' "$*" >&2
    FAILED=1
}

# ------------------------------------------------------------------ Lesen

workspace_version() {
    sed -n '/^\[workspace\.package\]/,/^\[/s/^version *= *"\([^"]*\)".*/\1/p' Cargo.toml | head -n 1
}

workspace_field() { # <feld> → Wert aus [workspace.package]
    sed -n "/^\[workspace\.package\]/,/^\[/s/^$1 *= *\"\([^\"]*\)\".*/\1/p" Cargo.toml | head -n 1
}

repo_slug() {
    workspace_field repository | sed -e 's#^https://github.com/##' -e 's#\.git$##' -e 's#/$##'
}

valid_version() {
    printf '%s' "$1" | grep -Eq '^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$'
}

# Veröffentlichbare Workspace-Crates aus `cargo metadata`, in Abhängigkeitsreihenfolge.
# Ausgabe je Zeile: <name> <version> <ordner> – oder Fehlerzeilen „FEHLER …“.
crates_info() {
    meta=$(mktemp)
    if ! cargo metadata --format-version 1 --no-deps --locked >"$meta" 2>/dev/null; then
        rm -f "$meta"
        return 1
    fi
    python3 - "$meta" <<'PY' || {
import json, os, sys

m = json.load(open(sys.argv[1], encoding="utf-8"))
ws = set(m["workspace_members"])
pkgs = {p["name"]: p for p in m["packages"] if p["id"] in ws}


def publishable(p):
    return p.get("publish") is None or "crates-io" in p["publish"]


pub = {n: p for n, p in pkgs.items() if publishable(p)}
deps = {}
for n, p in pub.items():
    deps[n] = set()
    for d in p["dependencies"]:
        name, kind, req = d["name"], d["kind"], d["req"]
        if name not in pkgs or "path" not in d:
            continue
        if name not in pub:
            if kind != "dev":
                print(f"FEHLER {n} hängt von {name} ab, das nicht veröffentlicht wird")
            continue
        if req == "*":
            if kind != "dev":
                print(f'FEHLER {n}: Abhängigkeit {name} ohne version = "…" (crates.io braucht sie)')
            continue
        want = pub[name]["version"]
        if req.lstrip("^=~ ") != want:
            print(f'FEHLER {n}: {name} = "{req}", erwartet {want}')
        deps[n].add(name)
order, done = [], set()
while len(order) < len(pub):
    ready = sorted(n for n in pub if n not in done and deps[n] <= done)
    if not ready:
        print("FEHLER Zyklus zwischen " + ", ".join(sorted(set(pub) - done)))
        break
    for n in ready:
        order.append(n)
        done.add(n)
for n in order:
    print(n, pub[n]["version"], os.path.dirname(pub[n]["manifest_path"]))
PY
        rm -f "$meta"
        return 1
    }
    rm -f "$meta"
}

# Abschnitt „## [<version>] …“ bis zur nächsten „## [“-Überschrift (ohne Überschrift).
changelog_section() {
    awk -v v="$1" '
        /^## \[/ { if (inside) exit; if (index($0, "## [" v "]") == 1) { inside = 1; next } }
        inside { print }
    ' CHANGELOG.md
}

changelog_heading() {
    grep -m1 "^## \[$(printf '%s' "$1" | sed 's/\./\\./g')\]" CHANGELOG.md || true
}

# ------------------------------------------------------------------ check

# CHANGELOG-Abschnitt der Version (vor dem Datieren auch „## [Unreleased]“): Einträge da, keine
# TODO/ORCHESTRATOR-Markierung; <datum_pflicht> = 1 verlangt ein Datum in der Überschrift.
check_changelog() { # <version> <datum_pflicht>
    if [ ! -f CHANGELOG.md ]; then
        fail "CHANGELOG.md fehlt"
        return 0
    fi
    label=$1
    heading=$(changelog_heading "$1")
    if [ -z "$heading" ] && [ -z "$2" ] && grep -q '^## \[Unreleased\]' CHANGELOG.md; then
        label=Unreleased
        heading="## [Unreleased]"
    fi
    if [ -z "$heading" ]; then
        fail "CHANGELOG.md: kein Abschnitt „## [$1]“"
        return 0
    fi
    section=$(changelog_section "$label")
    if printf '%s\n' "$section" | grep -Eq 'TODO|ORCHESTRATOR'; then
        fail "CHANGELOG.md: Abschnitt $label enthält noch TODO/ORCHESTRATOR-Markierungen"
    elif ! printf '%s\n' "$section" | grep -q '^- '; then
        fail "CHANGELOG.md: Abschnitt $label hat keine Einträge"
    elif printf '%s' "$heading" | grep -Eq '[0-9]{4}-[0-9]{2}-[0-9]{2}'; then
        ok "CHANGELOG: $heading"
    elif [ -n "$2" ]; then
        fail "CHANGELOG.md: $heading – Datum fehlt (scripts/release.sh $1 setzt es)"
    else
        ok "CHANGELOG: $heading (Datum setzt scripts/release.sh $1)"
    fi
}

check() {
    version=""
    for_tag=""
    package=1
    while [ $# -gt 0 ]; do
        case "$1" in
            --tag) for_tag=1 ;;
            --no-package) package="" ;;
            -*) die "check: unbekannte Option $1" ;;
            *) version=$1 ;;
        esac
        shift
    done
    current=$(workspace_version)
    [ -n "$version" ] || version=$current
    valid_version "$version" || die "Keine gültige Version: $version"
    say "Prüfe Release $version (Workspace-Version $current) …"

    # Repo-Slug: Installer, Cargo.toml (repository → cargo-binstall, velt self-update) gleich?
    slug=$(repo_slug)
    sh_repo=$(sed -n 's/^DEFAULT_REPO="\([^"]*\)".*/\1/p' install.sh)
    ps_repo=$(sed -n "s/^ *\$defaultRepo = '\([^']*\)'.*/\1/p" install.ps1)
    if [ -n "$slug" ] && [ "$slug" = "$sh_repo" ] && [ "$slug" = "$ps_repo" ]; then
        ok "GitHub-Repo überall $slug"
    else
        fail "GitHub-Repo uneinheitlich: Cargo.toml '$slug', install.sh '$sh_repo', install.ps1 '$ps_repo'"
    fi

    # MSRV: Installer, Cloud-Setup und Guide (Schnellstart) nennen dieselbe Version wie Cargo.toml.
    msrv=$(workspace_field rust-version)
    sh_msrv=$(sed -n 's/^MSRV="\([^"]*\)".*/\1/p' install.sh)
    ps_msrv=$(sed -n "s/^ *\$msrv = '\([^']*\)'.*/\1/p" install.ps1)
    cs_msrv=$(sed -n 's/^MSRV="\([^"]*\)".*/\1/p' scripts/cloud-setup.sh)
    gd_msrv=$(sed -n 's/^- Rust \([0-9.]*\) or newer.*/\1/p' crates/velt/src/guide/01-quickstart.md)
    if [ -n "$msrv" ] && [ "$msrv" = "$sh_msrv" ] && [ "$msrv" = "$ps_msrv" ] &&
        [ "$msrv" = "$cs_msrv" ] && [ "$msrv" = "$gd_msrv" ]; then
        ok "MSRV überall $msrv"
    else
        fail "MSRV uneinheitlich: Cargo.toml '$msrv', install.sh '$sh_msrv', install.ps1 '$ps_msrv', scripts/cloud-setup.sh '$cs_msrv', Guide-Schnellstart '$gd_msrv'"
    fi

    # Release-Vertrauensanker: install.sh und `velt self-update` müssen denselben Public Key pinnen.
    sh_pub=$(sed -n 's/^RELEASE_PUBKEY="\([^"]*\)".*/\1/p' install.sh)
    rs_pub=$(sed -n 's/^pub const RELEASE_PUBLIC_KEY: &str = "\([^"]*\)".*/\1/p' crates/velt-cli/src/selfupdate.rs)
    if [ -n "$sh_pub" ] && [ "$sh_pub" = "$rs_pub" ]; then
        ok "Release-Signaturschlüssel überall ${sh_pub}"
    else
        fail "Release-Signaturschlüssel uneinheitlich: install.sh '$sh_pub', selfupdate.rs '$rs_pub'"
    fi

    # Versionen: alle veröffentlichten Crates = Workspace-Version, interne Abhängigkeiten passend.
    info=$(crates_info) || true
    if [ -z "$info" ]; then
        fail "cargo metadata fehlgeschlagen (Cargo.lock aktuell? cargo metadata --locked)"
    else
        errors=$(printf '%s\n' "$info" | grep '^FEHLER' || true)
        if [ -n "$errors" ]; then
            printf '%s\n' "$errors" | sed 's/^FEHLER /✗ /' >&2
            FAILED=1
        fi
        others=$(printf '%s\n' "$info" | grep -v '^FEHLER' | awk -v v="$current" '$2 != v { print $1 " " $2 }')
        if [ -n "$others" ]; then
            fail "Crates mit anderer Version als $current: $others"
        fi
        count=$(printf '%s\n' "$info" | grep -vc '^FEHLER' || true)
        [ -n "$errors$others" ] || ok "$count Crates, alle $current, interne Abhängigkeiten passen"
    fi
    if [ -n "$for_tag" ] && [ "$version" != "$current" ]; then
        fail "Tag v$version, aber Cargo.toml sagt $current"
    fi

    check_changelog "$version" "$for_tag"

    # Guide: `velt docs` bettet die Kopien in crates/velt-cli/guide ein, website/llms*.txt gehen
    # auf die Website – beides muss zum Guide (crates/velt/src/guide) passen.
    if llms=$(scripts/build-llms.sh --check 2>&1); then
        ok "Guide-Kopien (velt docs) und llms.txt aktuell"
    else
        printf '%s\n' "$llms" >&2
        fail "Guide-Kopien/llms.txt veraltet – scripts/build-llms.sh ausführen und einchecken"
    fi

    # Vorlagen: alles unter templates/ muss im velt-cli-Paket landen (Wurzel-.gitignore ignoriert *.png!)
    if [ -d crates/velt-cli/templates ]; then
        have=$(cargo package --list --locked --allow-dirty -p velt-cli 2>/dev/null | grep '^templates/' || true)
        missing=""
        while IFS= read -r f; do
            [ -n "$f" ] || continue
            printf '%s\n' "$have" | grep -qxF "$f" || missing="$missing $f"
        done <<EOF
$(cd crates/velt-cli && find templates -type f ! -name .DS_Store ! -name .gitkeep ! -name .keep)
EOF
        if [ -z "$have" ]; then
            fail "cargo package --list -p velt-cli fehlgeschlagen"
        elif [ -n "$missing" ]; then
            fail "Fehlen im velt-cli-Paket (gitignored? dann git add -f):$missing"
        else
            ok "Vorlagen vollständig im velt-cli-Paket"
        fi
    fi

    if [ -n "$package" ] && [ "$FAILED" = 0 ]; then
        pkgs=$(crates_info | grep -v '^FEHLER' | awk '{ printf " -p %s", $1 }')
        say "cargo package$pkgs (baut jedes Crate wie auf crates.io – dauert ein paar Minuten) …"
        # shellcheck disable=SC2086
        if cargo package --locked --allow-dirty $pkgs; then
            ok "cargo package: alle Crates bauen aus ihrem Paket"
        else
            fail "cargo package fehlgeschlagen"
        fi
    fi

    [ "$FAILED" = 0 ] || die "Prüfung fehlgeschlagen"
    ok "Release $version: alles bereit"
}

# ------------------------------------------------------------------ Version setzen

bump_manifests() { # <neu>
    new=$1
    # [workspace.package] version und jede interne Pfad-Abhängigkeit mit version = "…".
    # shellcheck disable=SC2016
    perl -pi -e '
        BEGIN { $new = shift @ARGV }
        $sec = $_ if /^\[/;
        s/^(version\s*=\s*")[^"]*(")/$1$new$2/ if $sec =~ /^\[workspace\.package\]/;
        s/(\bversion\s*=\s*")[^"]*(")/$1$new$2/ if /^velt[\w-]*\s*=\s*\{.*\bpath\s*=/;
    ' "$new" Cargo.toml crates/*/Cargo.toml
}

date_changelog() { # <version>
    v=$1
    today=$(date +%Y-%m-%d)
    slug=$(repo_slug)
    if [ -n "$(changelog_heading "$v")" ]; then
        # „## [0.2.0] - UNRELEASED“ (oder ohne Datum) → heutiges Datum
        V="$v" D="$today" perl -pi -e '
            if (/^## \[\Q$ENV{V}\E\]/ && !/\d{4}-\d{2}-\d{2}/) { $_ = "## [$ENV{V}] - $ENV{D}\n" }
        ' CHANGELOG.md
    elif grep -q '^## \[Unreleased\]' CHANGELOG.md; then
        # Einträge unter „## [Unreleased]“ werden zu „## [<version>] - <datum>“, darüber ein neues, leeres Unreleased.
        V="$v" D="$today" perl -pi -e '
            if (/^## \[Unreleased\]/ && !$done++) { $_ = "## [Unreleased]\n\n## [$ENV{V}] - $ENV{D}\n" }
        ' CHANGELOG.md
    else
        die "CHANGELOG.md: weder „## [$v]“ noch „## [Unreleased]“ – bitte erst Einträge schreiben"
    fi
    # Link-Referenz für die Überschrift ergänzen
    if ! grep -q "^\[$v\]: " CHANGELOG.md; then
        printf '[%s]: https://github.com/%s/releases/tag/v%s\n' "$v" "$slug" "$v" >>CHANGELOG.md
    fi
}

release() {
    version=$1
    shift
    tag=1
    package=1
    allow_dirty=""
    while [ $# -gt 0 ]; do
        case "$1" in
            --no-tag) tag="" ;;
            --no-package) package="" ;;
            --allow-dirty) allow_dirty=1 ;;
            *) die "Unbekannte Option $1" ;;
        esac
        shift
    done
    version=${version#v}
    valid_version "$version" || die "Keine gültige Version: $version (z. B. 0.2.0)"
    if [ -z "$allow_dirty" ] && [ -n "$(git status --porcelain)" ]; then
        die "Arbeitsverzeichnis nicht sauber – erst committen (oder --allow-dirty)"
    fi
    if git rev-parse -q --verify "refs/tags/v$version" >/dev/null; then
        die "Tag v$version gibt es schon"
    fi
    # Vorab, damit bei unfertigem CHANGELOG noch nichts verändert ist.
    check_changelog "$version" ""
    [ "$FAILED" = 0 ] || die "Erst CHANGELOG.md fertigstellen – noch nichts geändert"
    old=$(workspace_version)
    if [ "$old" = "$version" ]; then
        say "Version ist schon $version – setze nur CHANGELOG-Datum, prüfe und tagge."
    else
        say "Version $old → $version"
        bump_manifests "$version"
        cargo update --workspace --quiet || die "cargo update --workspace fehlgeschlagen"
        ok "Cargo.toml (Workspace + interne Abhängigkeiten) und Cargo.lock auf $version"
    fi
    date_changelog "$version"
    ok "CHANGELOG: $(changelog_heading "$version")"

    # Stellen, die eine alte Version nennen und die das Skript bewusst nicht anfasst.
    old_req=$(printf '%s' "$old" | cut -d. -f1-2)
    new_req=$(printf '%s' "$version" | cut -d. -f1-2)
    if [ "$old_req" != "$new_req" ]; then
        stale=$(git grep -n -I -E "velt[a-z-]* *= *(\{ *version *= *)?\"$(printf '%s' "$old_req" | sed 's/\./\\./g')\"" -- \
            ':!CHANGELOG.md' ':!Cargo.lock' 2>/dev/null || true)
        if [ -n "$stale" ]; then
            warn "Diese Stellen nennen noch \"$old_req\" (bitte von Hand prüfen):"
            printf '%s\n' "$stale" | sed 's/^/    /' >&2
        fi
    fi

    if [ -n "$package" ]; then check "$version" --tag; else check "$version" --tag --no-package; fi

    if [ -z "$tag" ]; then
        say ""
        say "Version gesetzt und geprüft – nichts committet (--no-tag)."
        return 0
    fi
    git add Cargo.toml Cargo.lock CHANGELOG.md crates/*/Cargo.toml
    if git diff --cached --quiet; then
        say "Nichts zu committen (Version und CHANGELOG standen schon) – tagge den aktuellen Commit."
    else
        git commit -q -m "Velt $version"
        ok "Commit „Velt $version“"
    fi
    git tag -a "v$version" -m "Velt $version"
    ok "Tag v$version angelegt (nichts gepusht)"
    say ""
    say "Nächste Schritte:"
    say "  git push origin HEAD            # Commit"
    say "  git push origin v$version       # Tag → .github/workflows/release.yml baut und veröffentlicht"
}

# ------------------------------------------------------------------ notes / publish

notes() {
    version=${1:-$(workspace_version)}
    version=${version#v}
    [ -n "$(changelog_heading "$version")" ] || die "CHANGELOG.md: kein Abschnitt „## [$version]“"
    # Ohne HTML-Kommentare, Link-Definitionen („[0.2.0]: https://…“) und Leerzeilen am Anfang/Ende
    changelog_section "$version" | perl -0pe 's/<!--.*?-->\n?//gs; s/^\[[^\]\n]+\]: \S+\n//mg; s/\A\s+//; s/\s+\z/\n/'
}

index_path() { # <crate> → Pfad im Sparse-Index von crates.io
    n=$(printf '%s' "$1" | tr '[:upper:]' '[:lower:]')
    case ${#n} in
        1) printf '1/%s' "$n" ;;
        2) printf '2/%s' "$n" ;;
        3) printf '3/%s/%s' "$(printf '%s' "$n" | cut -c1)" "$n" ;;
        *) printf '%s/%s/%s' "$(printf '%s' "$n" | cut -c1-2)" "$(printf '%s' "$n" | cut -c3-4)" "$n" ;;
    esac
}

on_crates_io() { # <crate> <version>
    curl -fsSL -A velt-release-check "https://index.crates.io/$(index_path "$1")" 2>/dev/null |
        grep -q "\"vers\":\"$2\""
}

publish() {
    dry=""
    [ "${1:-}" = "--dry-run" ] && dry=--dry-run
    info=$(crates_info)
    if printf '%s\n' "$info" | grep -q '^FEHLER'; then
        printf '%s\n' "$info" | grep '^FEHLER' >&2
        die "Versionen/Abhängigkeiten passen nicht – scripts/release.sh check"
    fi
    if [ -n "$dry" ]; then
        # Trockenlauf = cargo package über alle zusammen: baut jedes Crate aus seinem Paket und löst
        # die noch unveröffentlichten untereinander über eine lokale Registry auf.
        pkgs=$(printf '%s\n' "$info" | awk '{ printf " -p %s", $1 }')
        say "cargo package$pkgs"
        # shellcheck disable=SC2086
        cargo package --locked $pkgs
        ok "Trockenlauf: alle Crates ließen sich packen und bauen (nichts hochgeladen)"
        return 0
    fi
    [ -n "${CARGO_REGISTRY_TOKEN:-}" ] || warn "CARGO_REGISTRY_TOKEN ist leer – cargo nimmt dann ~/.cargo/credentials.toml"
    # Einzeln in Abhängigkeitsreihenfolge; cargo publish wartet jeweils, bis das Crate im Index
    # steht. crates.io begrenzt NEUE Crates (etwa 5 sofort, dann 1 je 10 Minuten) – beim
    # allerersten Release wird deshalb gewartet und wiederholt.
    wait_s=${VELT_PUBLISH_WAIT:-600}
    log=$(mktemp)
    while read -r name ver _dir; do
        [ -n "$name" ] || continue
        if on_crates_io "$name" "$ver"; then
            ok "$name $ver ist schon auf crates.io – übersprungen"
            continue
        fi
        try=1
        while :; do
            say "→ cargo publish -p $name ($ver), Versuch $try"
            if cargo publish --locked -p "$name" </dev/null 2>&1 | tee "$log"; then :; fi
            if on_crates_io "$name" "$ver" || grep -q "already exists" "$log"; then
                ok "$name $ver veröffentlicht"
                break
            fi
            if grep -Eqi '429|too many|rate limit|try again after' "$log" && [ "$try" -lt 8 ]; then
                warn "crates.io bremst (neue Crates) – warte $wait_s s und versuche es erneut"
                sleep "$wait_s"
                try=$((try + 1))
                continue
            fi
            rm -f "$log"
            die "cargo publish -p $name fehlgeschlagen (siehe oben). Nach dem Beheben einfach erneut starten – Veröffentlichtes wird übersprungen."
        done
    done <<EOF
$info
EOF
    rm -f "$log"
    ok "Alle Crates auf crates.io"
}

# ------------------------------------------------------------------ Aufruf

cmd=${1:-}
[ $# -gt 0 ] && shift
case "$cmd" in
    check) check "$@" ;;
    notes) notes "$@" ;;
    crates)
        info=$(crates_info)
        printf '%s\n' "$info"
        if printf '%s\n' "$info" | grep -q '^FEHLER'; then exit 1; fi
        ;;
    publish) publish "$@" ;;
    "" | -h | --help) sed -n '2,20p' "$0" | sed 's/^# \{0,1\}//' ;;
    -*) die "Unbekannte Option $cmd (Hilfe: scripts/release.sh --help)" ;;
    *) release "$cmd" "$@" ;;
esac
