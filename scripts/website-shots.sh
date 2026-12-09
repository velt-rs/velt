#!/usr/bin/env bash
# Erzeugt alle Screenshots der Website neu: Headless-Modus von Velt, englische Texte (--locale en),
# dunkel und hell, Retina (Skalierung 2), als WebP nach website/assets/img/.
#
#   scripts/website-shots.sh                bauen (Release), alles rendern, Übersicht ausgeben
#   scripts/website-shots.sh --no-build     vorhandene Binaries aus target/release nehmen
#   scripts/website-shots.sh --only 'k-*'   nur Bilder, deren Name passt (Glob, mehrfach möglich)
#   scripts/website-shots.sh --dry-run      nur die Befehle zeigen, nichts ausführen
#   scripts/website-shots.sh --keep-png     PNGs und UI-Bäume nach target/website-shots/ kopieren
#   scripts/website-shots.sh --loops        zusätzlich motion-loop.mp4/.webm + Poster (ffmpeg)
#   scripts/website-shots.sh --fix-html     danach width/height der <img>/<source> in website/**/*.html
#                                           an die neuen Bildmaße anpassen
#
# Bilder, auf die die Website verweist:
#   2560×1640  overview-dark overview-light components-dark components-light kit-dark kit-light
#              glass-dark lists-dark typography-dark cmd-dark motion-mid           1120×800  hello
#   Handy      overview-dark-phone overview-light-phone lists-dark-phone (900×840), kit-phone (840×840),
#              motion-phone (1000×579)
#   Karten     k-calendar k-combo k-context k-date k-dropdown k-empty k-form k-nav k-overlays k-radio
#              k-sheet k-stepper k-tags k-toasts k-toggle k-tree (Maße folgen den Karten → --fix-html)
# NEU, noch nirgends eingebunden: glass-light lists-light typography-light cmd-light motion-mid-light,
#   k-*-light (alle 16 Karten hell); mit --loops motion-loop.mp4 motion-loop.webm motion-loop-poster.webp
#
# Für die Website auf macOS rendern (SF Pro wie in der echten App). Linux ohne GPU: VELT_GPU=software
# und Mesa (scripts/cloud-setup.sh --only packages) – die Schrift weicht dort ab.
# Exit-Code 1, wenn ein Bild fehlschlägt (die übrigen entstehen trotzdem). Ungeprüfte Annahmen sind
# mit TODO(v0.2-final) markiert. Läuft mit bash 3.2.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
IMG="$ROOT/website/assets/img"
TARGET="${CARGO_TARGET_DIR:-$ROOT/target}"
SHOWCASE="$TARGET/release/showcase"
HELLO="$TARGET/release/hello"
SCALE=2 # Retina: 1280 × 820 pt → 2560 × 1640 px
QUALITY=82

BUILD=1 DRY=0 KEEP=0 LOOPS=0 FIXHTML=0
ONLY=() WROTE=() FAILED=()

say() { printf '%s\n' "$*"; }
warn() { printf 'Hinweis: %s\n' "$*" >&2; }
die() { printf 'website-shots: %s\n' "$*" >&2; exit 2; }

while [ $# -gt 0 ]; do
  case "$1" in
    --no-build) BUILD=0 ;;
    --only) [ $# -ge 2 ] || die "--only braucht einen Namen oder ein Muster"; ONLY+=("$2"); shift ;;
    --only=*) ONLY+=("${1#--only=}") ;;
    --dry-run) DRY=1 ;;
    --keep-png) KEEP=1 ;;
    --loops) LOOPS=1 ;;
    --fix-html) FIXHTML=1 ;;
    -h | --help) awk 'NR == 1 { next } /^#/ { sub(/^# ?/, ""); print; next } { exit }' "$0"; exit 0 ;;
    *) die "unbekannte Option: $1 (siehe --help)" ;;
  esac
  shift
done

TMP="$(mktemp -d /tmp/velt-website-shots.XXXXXX)"
trap 'rm -rf "$TMP"' EXIT
PY="$TMP/shots.py"

# ------------------------------------------------------------------------------------------- Hilfen
# selected NAME…: wahr ohne --only oder wenn einer der Namen auf ein --only-Muster passt.
selected() {
  [ ${#ONLY[@]} -eq 0 ] && return 0
  local n p
  for n in "$@"; do
    for p in "${ONLY[@]}"; do
      # shellcheck disable=SC2053 # $p ist absichtlich ein Glob-Muster
      [[ $n == $p ]] && return 0
    done
  done
  return 1
}

# run BEFEHL…: ausführen – mit --dry-run nur anzeigen.
run() {
  if [ "$DRY" = 1 ]; then printf '  $'; printf ' %q' "$@"; printf '\n'; return 0; fi
  "$@"
}

# py BEFEHL…: der Python-Teil unten (Ausschnitte, Übersicht, Textprüfung, --fix-html).
py() { VELT_ROOT="$ROOT" VELT_SCALE="$SCALE" python3 -I "$PY" "$@"; }

# rep WERT N: WERT N-mal, je Zeile einmal.
rep() { local i; for i in $(seq "$2"); do echo "$1"; done; }

# shot NAME BINARY ARGS…: ein Headless-Lauf → $TMP/NAME.png + $TMP/NAME.json (UI-Baum).
# Ein Fehler wird gemerkt und mit dem Ende des Logs gezeigt; das Skript macht weiter.
shot() {
  local name=$1 bin=$2 rc=0
  shift 2
  local args=(--locale en --scale "$SCALE" --screenshot "$TMP/$name.png" --dump-tree "$TMP/$name.json" "$@")
  say "· $name"
  if [ "$DRY" = 1 ]; then run "$bin" "${args[@]}"; return 0; fi
  "$bin" "${args[@]}" >"$TMP/$name.log" 2>&1 || rc=$?
  [ "$rc" -eq 0 ] && return 0
  FAILED+=("$name (Exit $rc)")
  printf '  ✗ %s: Exit %s\n' "$name" "$rc" >&2
  tail -n 4 "$TMP/$name.log" | sed 's/^/    /' >&2
  return 1
}

# webp PNG NAME [x y b h [rb rh]]: → website/assets/img/NAME.webp, optional beschnitten und verkleinert.
webp() {
  local src=$1 name=$2
  shift 2
  local args=(-quiet -q "$QUALITY" -m 6 -sharp_yuv -mt -metadata none)
  if [ $# -ge 4 ]; then args+=(-crop "$1" "$2" "$3" "$4"); shift 4; fi
  if [ $# -ge 2 ]; then args+=(-resize "$1" "$2"); fi
  if run cwebp "${args[@]}" "$src" -o "$IMG/$name.webp"; then WROTE+=("$name"); else FAILED+=("$name (cwebp)"); fi
}

# crop NAME LAUF ART ARGS…: Ausschnitt aus dem Bild eines Laufs; ART und ARGS siehe Python-Teil.
crop() {
  local name=$1 src=$2 b
  shift 2
  selected "$name" || return 0
  if [ "$DRY" = 1 ]; then
    say "  # $name: $* aus $src.json"
    b="X Y B H"
  elif [ ! -f "$TMP/$src.png" ]; then
    return 0 # der Lauf ist schon als fehlgeschlagen gemeldet
  elif ! b="$(py "$1" "$TMP/$src.json" "${@:2}")"; then
    FAILED+=("$name (Ausschnitt)")
    return 0
  fi
  # shellcheck disable=SC2086 # $b: vier Zahlen, bei „strip“ sechs (+ Zielgröße)
  webp "$TMP/$src.png" "$name" $b
}

# page NAME [--also NAME2] ARGS…: ganzes Showcase-Fenster, 1280 × 820 pt. Der Lauf findet auch statt,
# wenn nur ein Ausschnitt daraus gebraucht wird (NAME-phone oder NAME2).
page() {
  local name=$1 also=""
  shift
  if [ "${1:-}" = "--also" ]; then also=$2; shift 2; fi
  selected "$name" "$name-phone" ${also:+"$also"} || return 0
  shot "$name" "$SHOWCASE" --size 1280x820 "$@" || return 0
  if selected "$name"; then webp "$TMP/$name.png" "$name"; fi
}

# pop NAME KARTE POPOVER SKRIPT ARGS…: Kit-Seite, SKRIPT öffnet ein Popover → Karte ∪ Popover.
pop() {
  local name=$1 card=$2 popover=$3 script=$4
  shift 4
  selected "$name" || return 0
  if shot "$name" "$SHOWCASE" --page kit --size 1280x820 --script "$script" "$@"; then
    crop "$name" "$name" open "$card" "$popover"
  fi
}

# --------------------------------------------------------------------- Python: Ausschnitte & Prüfungen
cat >"$PY" <<'PYEOF'
"""Ausschnitte aus dem UI-Baum von --dump-tree: rect = [x, y, b, h] in pt, so wie gemalt."""
import json, math, os, re, sys

ROOT, S = os.environ['VELT_ROOT'], float(os.environ['VELT_SCALE'])
EN = {}  # examples/showcase/locales/en.txt: Schlüssel → Text

def fail(msg):
    sys.stderr.write('website-shots: %s\n' % msg)
    sys.exit(3)

def tr(key):  # fehlt ein Schlüssel, zeigt die App ihn selbst an – dann passt der Schlüssel als Text
    if not EN:
        with open(os.path.join(ROOT, 'examples/showcase/locales/en.txt'), encoding='utf-8') as f:
            for line in f:
                k, eq, v = line.partition('=')
                if eq and not k.lstrip().startswith('#'): EN[k.strip()] = v.strip()
    return EN.get(key, key)

def load(path):
    with open(path, encoding='utf-8') as f: d = json.load(f)
    return d['root'], float(d['viewport'][0]), float(d['viewport'][1])

def R(n): return [float(v) for v in n.get('rect') or [0, 0, 0, 0]]
def kids(n): return n.get('children') or []
def label(n): return (n.get('text') or '').strip()  # bei Eingabefeldern: Wert, sonst Platzhalter

def nodes(n):
    todo = [n]
    while todo:
        n = todo.pop()
        yield n
        todo.extend(kids(n))

def hit(n, loc):  # id:<test_id> · name:<Element-Name aus velt-kit> · key:<Schlüssel aus en.txt>
    kind, _, val = loc.partition(':')
    if kind == 'id': return n.get('test_id') == val
    if kind == 'name': return n.get('name') == val
    if kind == 'key': return label(n) == tr(val)
    fail('unbekannter Locator: ' + loc)

def path_to(root, loc):  # Pfad Wurzel → erster Treffer in Malreihenfolge; ohne Treffer: Fehler
    todo = [[root]]
    while todo:
        p = todo.pop()
        if hit(p[-1], loc): return p
        todo.extend(p + [c] for c in reversed(kids(p[-1])))
    fail('nicht im UI-Baum: ' + loc)

def union(a, b):
    x, y = min(a[0], b[0]), min(a[1], b[1])
    return [x, y, max(a[0] + a[2], b[0] + b[2]) - x, max(a[1] + a[3], b[1] + b[3]) - y]

def card(root, loc):  # Kit-Karte = Kind von grid(3), das den Treffer enthält (showcase/src/kit_page.rs)
    a, b, path = path_to(root, 'id:kit-toast'), path_to(root, 'id:form-card'), path_to(root, loc)
    i = 0  # Raster = tiefster gemeinsamer Vorfahr zweier bekannter Karten
    while i < min(len(a), len(b)) and a[i] is b[i]: i += 1
    for j, n in enumerate(path[:-1]):
        if n is a[i - 1]: return R(path[j + 1])
    fail('%s liegt in keiner Kit-Karte' % loc)

def popped(root, loc, name):  # Karte ∪ offenes Popover (velt-kit: Menu, ComboboxList, DatePickerPopover)
    return union(card(root, loc), R(path_to(root, 'name:' + name)[-1]))

def content(root):  # linke Kante + Unterkante der Kopfzeile rechts der Seitenleiste
    for r in map(R, nodes(root)):
        if 150 < r[0] < 400 and r[1] < 1 and 40 <= r[3] <= 80 and r[2] >= 600: return r[0], r[1] + r[3] + 0.5
    return 244.5, 57.0  # Seitenleiste 244 pt + Linie, Kopfzeile 56 pt + Linie (showcase/src/main.rs)

def px(r, pad, vw, vh):  # pt (+ Rand) → ganze Pixel, auf das Bild begrenzt
    x0, y0 = max(0, math.floor((r[0] - pad) * S)), max(0, math.floor((r[1] - pad) * S))
    x1 = min(int(round(vw * S)), math.ceil((r[0] + r[2] + pad) * S))
    y1 = min(int(round(vh * S)), math.ceil((r[1] + r[3] + pad) * S))
    if x1 - x0 < 16 or y1 - y0 < 16: fail('Ausschnitt zu klein: %s' % r)
    return [x0, y0, x1 - x0, y1 - y0]

def crop(a):  # druckt "x y b h [Zielbreite Zielhöhe]" in Pixeln für cwebp -crop/-resize
    cmd, (root, vw, vh) = a[0], load(a[1])
    num = lambda i, d=None: float(a[i]) if len(a) > i else d
    size = []
    if cmd == 'card':  # card BAUM LOC [RAND]: eine Karte, 8 pt Rand = halbe Rasterlücke
        r, pad = card(root, a[2]), num(3, 8.0)
    elif cmd == 'open':  # open BAUM LOC POPOVER [RAND]: Karte + offenes Popover; fehlt es: Fehler
        r, pad = popped(root, a[2], a[3]), num(4, 14.0)
    elif cmd == 'square':  # square BAUM LOC POPOVER KANTE: Quadrat (pt) mittig um Karte + Popover
        u, k = popped(root, a[2], a[3]), num(4)
        r, pad = [min(max(0.0, u[0] + (u[2] - k) / 2), vw - k), min(max(0.0, u[1] + (u[3] - k) / 2), vh - k), k, k], 0
    elif cmd == 'sheet':  # sheet BAUM [STREIFEN]: Sheet-Panel bis zum rechten Rand + Streifen Abdunklung
        p = R(path_to(root, 'name:Sheet')[-1])
        r, pad = [p[0] - num(2, 140.0), 0.0, vw - p[0] + num(2, 140.0), vh], 0
    elif cmd == 'node':  # node BAUM LOC [RAND]: genau dieser Knoten, z. B. der Toast-Stapel (Toaster)
        r, pad = R(path_to(root, a[2])[-1]), num(3, 24.0)
        if r[2] * r[3] <= 0: fail('%s ist leer' % a[2])
    elif cmd == 'block':  # block BAUM LOC MIN_B MIN_H [RAND]: erster Vorfahr ab dieser Größe
        found = [R(n) for n in reversed(path_to(root, a[2])) if R(n)[2] >= num(3) and R(n)[3] >= num(4)]
        if not found: fail('kein Block um %s' % a[2])
        r, pad = found[0], num(5, 16.0)
    elif cmd == 'phone':  # phone BAUM B H: Inhalt ab linker Kante und ganz oben, B × H pt
        r, pad = [content(root)[0], 0.0, num(2), num(3)], 0
    elif cmd == 'strip':  # strip BAUM B H: ganze Inhaltsbreite unter der Kopfzeile, auf B × H px verkleinert
        x, y = content(root)
        r, pad, size = [x, y, vw - x, (vw - x) * num(3) / num(2)], 0, [int(num(2)), int(num(3))]
    else:
        fail('unbekannter Befehl: ' + cmd)
    print(' '.join(str(int(v)) for v in px(r, pad, vw, vh) + size))

def webp_size(p):  # Breite, Höhe aus dem RIFF-Kopf (VP8X, VP8, VP8L)
    with open(p, 'rb') as f: d = f.read(32)
    c = d[12:16]
    if c == b'VP8X': return 1 + int.from_bytes(d[24:27], 'little'), 1 + int.from_bytes(d[27:30], 'little')
    if c == b'VP8 ': return int.from_bytes(d[26:28], 'little') & 0x3fff, int.from_bytes(d[28:30], 'little') & 0x3fff
    if c == b'VP8L':
        v = int.from_bytes(d[21:25], 'little')
        return (v & 0x3fff) + 1, ((v >> 14) & 0x3fff) + 1
    return 0, 0

def summary(img, names):
    for name in names:
        p = os.path.join(img, name if '.' in name else name + '.webp')
        if not os.path.exists(p): continue
        dim = '%5d × %-5d' % webp_size(p) if p.endswith('.webp') else ' ' * 13
        print('  %-28s %s %8.1f KB' % (os.path.basename(p), dim, os.path.getsize(p) / 1024.0))

GERMAN = re.compile(r'[äöüÄÖÜß]|\b(und|oder|mit|seit|bitte|rechts|Dabei|firma)\b')

def lint(files):  # sichtbare Texte, die nach rohem i18n-Schlüssel oder nach Deutsch aussehen
    tr('')
    raw = re.compile(r'^(%s)\.[a-z0-9_.]+$' % '|'.join(sorted(set(re.escape(k.split('.')[0]) for k in EN))))
    for f in files:
        root, vw, vh = load(f)
        bad = set()
        for n in nodes(root):
            t, r = label(n), R(n)
            if t and r[2] * r[3] > 0 and r[0] < vw and r[1] < vh and r[0] + r[2] > 0 and r[1] + r[3] > 0 \
                    and (raw.match(t) or GERMAN.search(t)):
                bad.add(t)
        if bad: print('  %-20s %s' % (os.path.basename(f)[:-5], ' · '.join(sorted(bad))))

def fixhtml(site, img):  # width/height an <img>/<source>, die genau ein Bild aus assets/img/ nennen
    tag, ref = re.compile(r'<(?:img|source)\b[^>]*>', re.I), re.compile(r'assets/img/([a-z0-9-]+)\.webp')
    def fix(m):
        names = set(ref.findall(m.group(0)))
        p = os.path.join(img, names.pop() + '.webp') if len(names) == 1 else ''
        if not p or not os.path.exists(p): return m.group(0)
        w, h = webp_size(p)
        t = re.sub(r'(?<=\s)width="\d+"', 'width="%d"' % w, m.group(0))
        return re.sub(r'(?<=\s)height="\d+"', 'height="%d"' % h, t)
    for d, _, files in os.walk(site):
        for f in sorted(x for x in files if x.endswith('.html')):
            p = os.path.join(d, f)
            with open(p, encoding='utf-8') as fh: old = fh.read()
            new = tag.sub(fix, old)
            if new != old:
                with open(p, 'w', encoding='utf-8') as fh: fh.write(new)
                print('  angepasst: ' + os.path.relpath(p, site))

a = sys.argv[1:]
if a[0] == 'summary': summary(a[1], a[2:])
elif a[0] == 'lint': lint(a[1:])
elif a[0] == 'fixhtml': fixhtml(a[1], a[2])
else: crop(a)
PYEOF

# ------------------------------------------------------------------------------ Voraussetzungen
need() {
  command -v "$1" >/dev/null 2>&1 && return 0
  if [ "$DRY" = 1 ]; then warn "$1 fehlt – $2"; else die "$1 fehlt – $2"; fi
}
# cargo aus rustup, auch wenn die Shell es nicht im PATH hat (Homebrew-rustup ist keg-only).
if ! command -v cargo >/dev/null 2>&1; then
  for d in "${CARGO_HOME:-$HOME/.cargo}/bin" /opt/homebrew/opt/rustup/bin /usr/local/opt/rustup/bin; do
    if [ -x "$d/cargo" ]; then PATH="$d:$PATH"; break; fi
  done
fi
need python3 "für die Ausschnitte aus dem UI-Baum"
need cwebp "WebP-Encoder: brew install webp · apt install webp"
if [ "$BUILD" = 1 ]; then need cargo "Rust-Toolchain: https://rustup.rs"; fi
if [ "$LOOPS" = 1 ]; then need ffmpeg "für --loops: brew install ffmpeg · apt install ffmpeg"; fi
if [ "$(uname -s)" != Darwin ]; then
  warn "nicht macOS: die Schrift weicht von der Website ab (dort SF Pro)."
  [ -n "${VELT_GPU:-}" ] || warn "Headless braucht einen GPU-Adapter; ohne GPU: VELT_GPU=software + Mesa (scripts/cloud-setup.sh --only packages)."
fi

if [ "$BUILD" = 1 ]; then
  say "Baue showcase und hello (Release) …"
  run cargo build --release -p showcase -p hello
fi
if [ "$DRY" = 0 ]; then
  [ -x "$SHOWCASE" ] || die "$SHOWCASE fehlt – ohne --no-build laufen lassen"
  if selected hello && [ ! -x "$HELLO" ]; then die "$HELLO fehlt – ohne --no-build laufen lassen"; fi
  mkdir -p "$IMG"
fi

# ------------------------------------------------------------- Ganze Fenster (1280 × 820 pt → 2560 × 1640)
say "Ganze Fenster …"
# Handy: 450 × 420 pt ab der linken Inhaltskante, von ganz oben (Kopfzeile mit Titel) → 900 × 840 px.
# TODO(v0.2-final): Handy-Ausschnitte den alten Bildern nachgebaut (motion-phone = ganze Inhaltsbreite
# unter der Kopfzeile, auf 1000 × 579 px verkleinert; kit-phone = 420-pt-Quadrat) – am Ergebnis prüfen.
page overview-dark --page overview
crop overview-dark-phone overview-dark phone 450 420
page overview-light --page overview --light
crop overview-light-phone overview-light phone 450 420
page components-dark --page components
page components-light --page components --light
page kit-dark --page kit
page kit-light --page kit --light
page glass-dark --page glass
page glass-light --page glass --light
page lists-dark --page lists
crop lists-dark-phone lists-dark phone 450 420
page lists-light --page lists --light
page typography-dark --page typography
page typography-light --page typography --light
page cmd-dark --page overview --cmd
page cmd-light --page overview --cmd --light
# Federn mitten in der Bewegung: Seite ruhen lassen, „Play“ (motion.play) klicken, nach 22 Frames
# (0,18 s bei 120 Hz) ohne Nachlauf (--frames 0) fotografieren.
# TODO(v0.2-final): Zeitpunkt am Ergebnis prüfen – die vier Federn sollen sichtbar verschieden weit sein.
MOTION=(--page motion --frames 0 --script "wait 60; click-text Play; wait 22")
page motion-mid --also motion-phone "${MOTION[@]}"
crop motion-phone motion-mid strip 1000 579
page motion-mid-light "${MOTION[@]}" --light

if selected hello; then
  # TODO(v0.2-final): examples/hello hat feste deutsche Texte (kein i18n) – --locale en ändert daran nichts.
  warn "hello zeigt feste deutsche Texte (examples/hello/src/main.rs)."
  if shot hello "$HELLO" --size 560x400; then webp "$TMP/hello.png" hello; fi
fi

# ------------------------------------------------------------------- Kit-Karten (dunkel und hell)
# Eine Karte = ein Kind von grid(3) auf der Kit-Seite, aus dem UI-Baum geschnitten (8 pt Rand). Offene
# Popover findet das Skript über ihren Namen in velt-kit (Menu, ComboboxList, DatePickerPopover,
# Sheet, Toaster) und vereinigt sie mit ihrer Karte.
# TODO(v0.2-final): Die Ausschnitte haben andere Maße als die alten Bilder → --fix-html (width/height).
kit() {
  local s=$1 phone=kit-phone v=dunkel n closed=()
  shift # danach: --light oder nichts
  if [ -n "$s" ]; then phone="" v=hell; fi
  for n in k-calendar k-tree k-radio k-toggle k-stepper k-tags k-nav k-overlays k-form k-empty; do closed+=("$n$s"); done
  selected "${closed[@]}" "k-combo$s" "k-date$s" "k-dropdown$s" "k-context$s" "k-sheet$s" "k-toasts$s" \
    ${phone:+"$phone"} || return 0
  say "Kit-Karten ($v) …"
  # Alle geschlossenen Karten aus einem hohen Fenster: die ganze Seite ohne Scrollen (5200 px hoch).
  # TODO(v0.2-final): 2600 pt Höhe reicht für die Kit-Seite bei 1280 pt Breite (CI nimmt 2300 bei 1320).
  if selected "${closed[@]}" && shot "kit-cards$s" "$SHOWCASE" --page kit --size 1280x2600 --script "wait 30" "$@"; then
    crop "k-calendar$s" "kit-cards$s" card key:kit.calendar
    crop "k-tree$s" "kit-cards$s" card key:kit.tree
    crop "k-radio$s" "kit-cards$s" card key:kit.radio
    crop "k-toggle$s" "kit-cards$s" card key:kit.toggle
    crop "k-stepper$s" "kit-cards$s" card key:kit.stepper
    crop "k-tags$s" "kit-cards$s" card key:kit.tags_title
    crop "k-nav$s" "kit-cards$s" card id:kit-step-next
    # TODO(v0.2-final): kit.overlays und kit.overlays_desc fehlen in examples/showcase/locales/*.txt (die
    # Karte zeigt die Schlüssel), dazu deutsche Festtexte „Sheet rechts/links“, „Dabei seit Dezember 2026“.
    crop "k-overlays$s" "kit-cards$s" card id:kit-sheet
    crop "k-form$s" "kit-cards$s" card id:form-card
    crop "k-empty$s" "kit-cards$s" card key:kit.empty_title
  fi
  # Offene Zustände im normalen Fenster. Der Klick legt den Fokus ins Suchfeld der Combobox (so tippt
  # auch der CI-Test „Ta“), „R“ filtert auf Flutter, Tauri und Electron.
  pop "k-combo$s" id:kit-combobox ComboboxList "wait 30; click-id kit-combobox; wait 30; type R; wait 40" "$@"
  pop "k-date$s" id:kit-datepicker DatePickerPopover "wait 30; click-id kit-datepicker; wait 40" "$@"
  pop "k-dropdown$s" id:kit-dropdown Menu "wait 30; click-id kit-dropdown; wait 40" "$@"
  # Kontextmenü per Rechtsklick mitten ins Feld; kit-phone ist ein 420-pt-Quadrat aus demselben Lauf.
  if selected "k-context$s" ${phone:+"$phone"} && shot "k-context$s" "$SHOWCASE" --page kit --size 1280x820 \
    --script "wait 30; right-click-id kit-context-area; wait 40" "$@"; then
    crop "k-context$s" "k-context$s" open id:kit-context-area Menu
    if [ -n "$phone" ]; then crop "$phone" "k-context$s" square id:kit-context-area Menu 420; fi
  fi
  # Sheet von rechts über --kit-open (wie im CI), mit einem Streifen der Abdunklung davor.
  if selected "k-sheet$s" && shot "k-sheet$s" "$SHOWCASE" --page kit --size 1280x820 --kit-open sheet "$@"; then
    crop "k-sheet$s" "k-sheet$s" sheet 140
  fi
  # Drei Toasts übereinander gestapelt, vorn „File deleted“ mit Aktionsknopf.
  if selected "k-toasts$s" && shot "k-toasts$s" "$SHOWCASE" --page kit --size 1280x820 "$@" --script \
    "wait 30; click-id kit-toast-success; wait 15; click-id kit-toast; wait 15; click-id kit-toast-action; wait 60"; then
    crop "k-toasts$s" "k-toasts$s" node name:Toaster 24
  fi
}
kit ""
kit -light --light

# ----------------------------------------------------------- Optional: Motion-Schleife (--loops, ffmpeg)
# Ein Lauf je Bild, jeder 2. Frame bei 120 Hz → 60 fps: „Play“, Federn laufen aus, „Reset“ (motion.back),
# zurück in die Ruhe. Ruhe, hin, Pause, zurück, Ruhe – das Ende ist wieder der Anfang.
# TODO(v0.2-final): 132 Frames je Richtung sollen auch die weichste Feder auslaufen lassen; Ausschnitt
# (Karte „Springs compared“) und Codecs (libx264, libvpx-vp9 im lokalen ffmpeg) prüfen.
encode() { # encode CODEC ENDUNG OPTIONEN…: die Bildfolge als motion-loop.ENDUNG
  local codec=$1 ext=$2
  shift 2
  case "$ENCODERS" in *" $codec "*) ;; *) warn "ffmpeg ohne $codec – motion-loop.$ext übersprungen"; return 0 ;; esac
  if run ffmpeg -v error -y -framerate 60 -i "$TMP/seq/f-%04d.png" -vf "$VF" -c:v "$codec" "$@" -an "$IMG/motion-loop.$ext"; then
    WROTE+=("motion-loop.$ext")
  else
    FAILED+=("motion-loop.$ext (ffmpeg)")
  fi
}
if [ "$LOOPS" = 1 ] && selected motion-loop motion-loop-poster; then
  LEG=132 # Frames je Richtung (1,1 s)
  say "Motion-Schleife ($LEG Läufe) …"
  n=0
  for i in $(seq 0 2 $((2 * LEG - 2))); do
    if [ "$DRY" = 1 ] && [ $n -ge 2 ]; then say "  … usw. bis „click-text Reset; wait $((LEG - 2))“"; n=$LEG; break; fi
    if [ "$i" -lt "$LEG" ]; then s="wait $i"; else s="wait $LEG; click-text Reset; wait $((i - LEG))"; fi
    shot "loop-$(printf %03d $((n + 1)))" "$SHOWCASE" --page motion --size 1280x820 --frames 0 \
      --script "wait 60; click-text Play; $s" || break
    n=$((n + 1))
  done
  b=""
  if [ "$DRY" = 1 ]; then b="X Y B H"; elif [ "$n" -eq "$LEG" ]; then
    b="$(py block "$TMP/loop-001.json" key:motion.springs 600 150 12)" || b=""
  fi
  if [ -z "$b" ]; then
    FAILED+=("motion-loop ($n von $LEG Läufen)")
  else
    read -r x y w h <<<"$b"
    half=$((LEG / 2))
    if [ "$DRY" = 0 ]; then
      mkdir -p "$TMP/seq"
      k=0
      for i in $(rep 1 18) $(seq 1 $half) $(rep $half 18) $(seq $((half + 1)) $LEG) $(rep $LEG 18); do
        k=$((k + 1))
        ln -s "$TMP/loop-$(printf %03d "$i").png" "$TMP/seq/f-$(printf %04d $k).png"
      done
    fi
    VF="crop=$w:$h:$x:$y,scale=1280:-2:flags=lanczos,format=yuv420p"
    ENCODERS="$(ffmpeg -hide_banner -encoders 2>/dev/null || true)"
    encode libx264 mp4 -crf 20 -preset slow -movflags +faststart
    encode libvpx-vp9 webm -b:v 0 -crf 34 -row-mt 1
    # shellcheck disable=SC2086 # $b: vier Zahlen
    webp "$TMP/loop-001.png" motion-loop-poster $b 1280 0
  fi
fi

# ------------------------------------------------------------------------------------ Abschluss
if [ "$DRY" = 0 ]; then
  printf '\nGeschrieben nach website/assets/img/ (%d):\n' "${#WROTE[@]}"
  py summary "$IMG" ${WROTE[@]+"${WROTE[@]}"}
  # Die Website ist englisch: rohe i18n-Schlüssel und deutsche Texte in den Bildern melden.
  trees=()
  for f in "$TMP"/*.json; do
    case "$f" in */loop-*) ;; *) if [ -f "$f" ]; then trees+=("$f"); fi ;; esac
  done
  if [ ${#trees[@]} -gt 0 ]; then
    lint="$(py lint "${trees[@]}" || true)"
    if [ -n "$lint" ]; then printf '\nAchtung – Texte im Bild, die nicht englisch aussehen:\n%s\n' "$lint" >&2; fi
  fi
  if [ "$FIXHTML" = 1 ]; then
    say "Bildmaße in website/**/*.html …"
    py fixhtml "$ROOT/website" "$IMG"
  else
    say "Neue Bildmaße stehen noch nicht in den Seiten: mit --fix-html laufen lassen oder width/height anpassen."
  fi
  if [ "$KEEP" = 1 ]; then
    mkdir -p "$TARGET/website-shots"
    find "$TMP" -maxdepth 1 \( -name '*.png' -o -name '*.json' \) ! -name 'loop-*' -exec cp {} "$TARGET/website-shots/" \;
    say "PNGs und UI-Bäume: $TARGET/website-shots/"
  fi
fi
if [ ${#WROTE[@]} -eq 0 ] && [ ${#FAILED[@]} -eq 0 ]; then warn "nichts erzeugt – passt --only auf einen Namen (siehe --help)?"; fi
if [ ${#FAILED[@]} -gt 0 ]; then
  printf '\nFehlgeschlagen (%d):\n' "${#FAILED[@]}" >&2
  printf '  %s\n' "${FAILED[@]}" >&2
  exit 1
fi
say "Fertig."
