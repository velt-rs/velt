#!/usr/bin/env bash
# Erzeugt aus dem Guide (crates/velt/src/guide/NN-*.md, Quelle der Wahrheit, doc-getestet):
#
#   crates/velt-cli/guide/NN-*.md          bereinigte Kopien, in `velt docs` eingebettet
#   crates/velt-cli/guide/llms-header.txt  Kopf von llms-full.txt (`velt docs --llms`)
#   website/llms-full.txt                  der ganze Guide in einer Markdown-Datei
#   website/llms.txt                       Index im llmstxt.org-Format
#
# Bereinigung: versteckte Doctest-Zeilen (`# …` in Rust-Blöcken) fallen weg, ```rust,no_run
# wird zu ```rust, Intra-Doc-Links (crate::guide::…) werden zu docs.rs-URLs.
# `velt docs --llms` = llms-header.txt + je Kapitel "\n---\n\n" + Kapitel = llms-full.txt.
#
# Zusätzliche Prüfungen: Kapitelaufbau (Titel, Leerzeile, "> Zusammenfassung"), jedes Kapitel
# in guide/mod.rs und velt-cli/src/docs.rs eingetragen, jede Tailwind-Klasse aus dem Parser
# (crates/velt-ui/src/tw.rs) in der Klassentabelle von Kapitel 03 dokumentiert.
#
# Aufruf:  scripts/build-llms.sh           Dateien neu schreiben
#          scripts/build-llms.sh --check   nur prüfen (CI); Exit 1, wenn etwas veraltet ist
#
# Läuft mit bash 3.2 (macOS) und GNU/BSD-Werkzeugen.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
SRC="$ROOT/crates/velt/src/guide"
CLI_GUIDE="$ROOT/crates/velt-cli/guide"
CLI_DOCS_RS="$ROOT/crates/velt-cli/src/docs.rs"
WEB="$ROOT/website"
TW_RS="$ROOT/crates/velt-ui/src/tw.rs"

DOCS_RS="https://docs.rs/velt/latest/velt"
SITE="https://velt.edgarkessler.de"
REPO="https://github.com/velt-rs/velt"

mode=write
case "${1:-}" in
  "") ;;
  --check) mode=check ;;
  -h | --help)
    sed -n '2,20p' "$0" | sed 's/^# \{0,1\}//'
    exit 0
    ;;
  *)
    echo "build-llms: unbekannte Option '$1' (erlaubt: --check)" >&2
    exit 2
    ;;
esac

OUT="$(mktemp -d)"
trap 'rm -rf "$OUT"' EXIT
mkdir -p "$OUT/cli" "$OUT/web"

problems=""
problem() { problems="${problems}  - $1"$'\n'; }

# ---------------------------------------------------------------- Kapitel einsammeln

chapters=()
for f in "$SRC"/[0-9][0-9]-*.md; do
  [ -e "$f" ] && chapters+=("$f")
done
if [ "${#chapters[@]}" -eq 0 ]; then
  echo "build-llms: keine Kapitel in $SRC gefunden" >&2
  exit 1
fi

# 03-layout-and-styling.md → layout_and_styling (Modulname unter velt::guide)
module_of() {
  local b
  b="$(basename "$1" .md)"
  b="${b#[0-9][0-9]-}"
  printf '%s' "${b//-/_}"
}
title_of() { sed -n '1s/^# //p' "$1"; }
summary_of() { sed -n '3s/^> //p' "$1"; }

# Kapitel bereinigen (stdout).
clean() {
  awk '
    /^```/ {
      if (!code) {
        code = 1
        info = substr($0, 4)
        rust = (info == "" || info ~ /^rust/)
        blank = 0
        if (rust) { print "```rust"; next }
        print
        next
      }
      # Leerzeilen vor dem schließenden Zaun (übrig von versteckten Zeilen) fallen weg.
      code = 0
      rust = 0
      blank = 0
      print
      next
    }
    # Versteckte Doctest-Zeilen: "# …" oder "#" allein (auch eingerückt).
    code && rust && /^[ \t]*#([ \t]|$)/ { next }
    code && rust && /^[ \t]*$/ { blank++; next }
    code && rust {
      while (blank > 0) { print ""; blank-- }
      print
      next
    }
    { print }
  ' "$1" | sed -E \
    -e "s#\]\(crate::guide::([a-z0-9_]+)\)#](${DOCS_RS}/guide/\1/index.html)#g" \
    -e "s#\]\(crate::guide\)#](${DOCS_RS}/guide/index.html)#g"
}

# ---------------------------------------------------------------- Prüfungen

for f in "${chapters[@]}"; do
  name="$(basename "$f")"
  [ -n "$(title_of "$f")" ] || problem "$name: Zeile 1 muss '# Titel' sein"
  [ -z "$(sed -n '2p' "$f")" ] || problem "$name: Zeile 2 muss leer sein"
  [ -n "$(summary_of "$f")" ] || problem "$name: Zeile 3 muss '> Zusammenfassung' sein"
  [ -z "$(tail -c 1 "$f")" ] || problem "$name: muss mit einem Zeilenumbruch enden"
  grep -qF "\"$name\"" "$SRC/mod.rs" || problem "$name fehlt in crates/velt/src/guide/mod.rs"
  if [ -f "$CLI_DOCS_RS" ]; then
    grep -qF "$name" "$CLI_DOCS_RS" || problem "$name fehlt in crates/velt-cli/src/docs.rs"
  fi
  # (ohne -q: grep liest alles, sonst bricht `clean` mit SIGPIPE ab und pipefail schlägt zu)
  if clean "$f" | grep 'crate::' >/dev/null; then
    problem "$name: Intra-Doc-Link außerhalb von crate::guide (nicht in docs.rs-URL übersetzbar)"
  fi
done

# Jede Tailwind-Klasse des Parsers muss in der Klassentabelle (Kapitel 03) stehen.
ch03=""
for f in "$SRC"/03-*.md; do
  [ -e "$f" ] && ch03="$f"
done
if [ -f "$TW_RS" ] && [ -n "$ch03" ]; then
  parser="$(awk '/^fn parse_token/ { p = 1 } p { print } p && /^}/ { exit }' "$TW_RS")"
  if [ -z "$parser" ]; then
    problem "tw.rs: fn parse_token nicht gefunden – Prüfung in scripts/build-llms.sh anpassen"
  else
    # Exakte Klassen stehen in der Tabelle `EXACT` (`("name", Op::…)`), ältere Stände als
    # `"name" => return Some(…)` direkt im Parser – beides lesen, leere Treffer sind kein Fehler.
    table="$(awk '/^(pub\(crate\) )?(static|const) EXACT/ { p = 1 } p { print } p && /^\];/ { exit }' "$TW_RS")"
    exact="$({ printf '%s\n' "$table" | grep -oE '^[[:space:]]*\("[^"]+"' | sed -E 's/^[[:space:]]*\("//; s/"$//'; \
      printf '%s\n' "$parser" | grep '=> return Some(' | sed 's/=>.*//' | grep -o '"[^"]*"' | tr -d '"'; } || true)"
    prefixes="$(printf '%s\n' "$parser" | grep -o 'strip_prefix("[^"]*")' | sed 's/strip_prefix("//; s/")$//' || true)"
    [ -n "$exact" ] || problem "tw.rs: keine exakten Tailwind-Klassen gefunden – Prüfung in scripts/build-llms.sh anpassen"
    for tok in $exact; do
      grep -qF -e "\`$tok\`" "$ch03" || problem "Kapitel 03: Tailwind-Klasse \`$tok\` fehlt in der Klassentabelle"
    done
    for pre in $prefixes; do
      grep -qF -e "\`$pre" "$ch03" || problem "Kapitel 03: Tailwind-Präfix \`$pre…\` fehlt in der Klassentabelle"
    done
  fi
fi

if [ -n "$problems" ]; then
  printf 'build-llms: Guide fehlerhaft:\n%s' "$problems" >&2
  exit 1
fi

# ---------------------------------------------------------------- Erzeugen

for f in "${chapters[@]}"; do
  clean "$f" >"$OUT/cli/$(basename "$f")"
done

{
  echo "# Velt: the complete guide"
  echo
  echo "> Velt is a GPU-native desktop UI framework in pure Rust: declarative views built from signals, shadcn/ui components and Tailwind classes, spring animations, a headless test runner with screenshots and UI-tree dumps, and signed delta updates."
  echo
  echo "This is the whole Velt guide as one Markdown file, written for AI coding agents and humans."
  echo "Every Rust sample is compiled as a doctest against the release it ships with."
  echo
  echo "- Rendered guide and API reference: ${DOCS_RS}/guide/index.html"
  echo "- Offline, matching the installed CLI: \`velt docs\` (chapters), \`velt docs --search \"<terms>\"\` (best sections), \`velt docs --llms\` (this file)"
  echo "- Index for LLMs: ${SITE}/llms.txt"
  echo "- Source: ${REPO}"
  echo
  echo "Chapters:"
  echo
  n=0
  for f in "${chapters[@]}"; do
    n=$((n + 1))
    echo "${n}. $(title_of "$f") — $(summary_of "$f")"
  done
} >"$OUT/cli/llms-header.txt"

{
  cat "$OUT/cli/llms-header.txt"
  for f in "${chapters[@]}"; do
    printf '\n---\n\n'
    cat "$OUT/cli/$(basename "$f")"
  done
} >"$OUT/web/llms-full.txt"

{
  echo "# Velt"
  echo
  echo "> Velt is a GPU-native desktop UI framework in pure Rust for macOS, Windows and Linux: declarative views built from signals, shadcn/ui components and Tailwind classes, spring animations, a headless test runner (screenshots, scripted clicks, UI-tree dumps) and signed delta updates."
  echo
  echo "- Start a project with \`cargo install velt-cli && velt new my-app && cd my-app && velt dev\`, or add the library with \`cargo add velt\`."
  echo "- Everything an app needs is in \`use velt::prelude::*;\`. The UI is a function of signals: handlers change a \`Signal\`, Velt rebuilds the view."
  echo "- Every app binary can test itself without a window: \`--screenshot shot.png\`, \`--script \"click-id save; assert-text Saved\"\`, \`--dump-tree\`."
  echo "- Offline docs that match the installed CLI: \`velt docs\`, \`velt docs --search \"<terms>\"\`, \`velt docs --llms\`."
  echo
  echo "## Guide"
  echo
  for f in "${chapters[@]}"; do
    echo "- [$(title_of "$f")](${DOCS_RS}/guide/$(module_of "$f")/index.html): $(summary_of "$f")"
  done
  echo
  echo "## Reference"
  echo
  echo "- [API reference](${DOCS_RS}/index.html): crate documentation on docs.rs"
  echo "- [Prelude](${DOCS_RS}/prelude/index.html): every item available through \`use velt::prelude::*;\`"
  echo
  echo "## Optional"
  echo
  echo "- [Complete guide in one file](${SITE}/llms-full.txt): all chapters above as one Markdown document"
  echo "- [Source code](${REPO}): repository with examples and the guide sources (\`crates/velt/src/guide/\`)"
} >"$OUT/web/llms.txt"

# ---------------------------------------------------------------- Schreiben oder vergleichen

if [ "$mode" = check ]; then
  stale=0
  if ! diff -r -q "$OUT/cli" "$CLI_GUIDE" >/dev/null 2>&1; then
    echo "build-llms: crates/velt-cli/guide/ ist veraltet:" >&2
    diff -r -q "$OUT/cli" "$CLI_GUIDE" 2>&1 | sed "s#$OUT/cli#(neu)#g; s#$ROOT/##g" >&2 || true
    stale=1
  fi
  for f in llms.txt llms-full.txt; do
    if ! cmp -s "$OUT/web/$f" "$WEB/$f"; then
      echo "build-llms: website/$f ist veraltet" >&2
      stale=1
    fi
  done
  if [ "$stale" -ne 0 ]; then
    echo "build-llms: bitte scripts/build-llms.sh ausführen und das Ergebnis einchecken" >&2
    exit 1
  fi
  echo "build-llms: alles aktuell (${#chapters[@]} Kapitel)"
  exit 0
fi

mkdir -p "$CLI_GUIDE" "$WEB"
# Kapitel, die es in der Quelle nicht mehr gibt, entfernen.
for f in "$CLI_GUIDE"/[0-9][0-9]-*.md; do
  [ -e "$f" ] || continue
  [ -e "$SRC/$(basename "$f")" ] || rm -f "$f"
done
cp "$OUT"/cli/* "$CLI_GUIDE"/
cp "$OUT/web/llms.txt" "$OUT/web/llms-full.txt" "$WEB"/
echo "build-llms: ${#chapters[@]} Kapitel → crates/velt-cli/guide/, website/llms.txt, website/llms-full.txt"
