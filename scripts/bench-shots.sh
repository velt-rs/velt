#!/usr/bin/env bash
# Pixelvergleich: rendert alle Showcase-Seiten (hell + dunkel, dazu mit Rebuild in jedem Frame),
# Overlays, Hello und den Stresstest headless mit zwei Binary-Ordnern und vergleicht die PNGs Pixel
# für Pixel (Python + Pillow).
# Gehört zu scripts/bench.sh – eine Optimierung darf das Bild nicht verändern (docs/perf.md).
#
#   scripts/bench-shots.sh <ordnerA> <ordnerB> [ausgabeordner]
#
# Toleranz: ein Pixel gilt als abweichend, wenn ein Kanal um mehr als 2/255 abweicht.
# Exit-Code 1, wenn ein Bild sichtbar abweicht (mehr als 0,1 % der Pixel).

set -euo pipefail

if [ $# -lt 2 ]; then
    sed -n '2,/^$/p' "$0" | sed -e 's/^# \{0,1\}//'
    exit 2
fi
A="$1"
B="$2"
OUT="${3:-target/bench/shots}"
mkdir -p "$OUT/a" "$OUT/b"

render() {
    local dir="$1" out="$2" page
    for page in overview components motion lists typography glass kit; do
        "$dir/showcase" --screenshot "$out/$page.png" --page "$page" >/dev/null 2>&1
        "$dir/showcase" --screenshot "$out/$page-light.png" --page "$page" --light >/dev/null 2>&1
    done
    # Rebuild in jedem Frame: das Layout übernimmt unveränderte Teilbäume – das Bild muss gleich bleiben.
    # (Ohne die Übersicht: ihre Live-Messwerte ändern sich mit jedem Rebuild.)
    for page in components motion lists typography glass kit; do
        VELT_BENCH=1 VELT_BENCH_REBUILD=1 VELT_QUIET=1 "$dir/showcase" --screenshot "$out/$page-rebuild.png" \
            --page "$page" --script "wait 30" >/dev/null 2>&1
    done
    "$dir/showcase" --screenshot "$out/overview-cmd.png" --page overview --cmd >/dev/null 2>&1
    "$dir/showcase" --screenshot "$out/overview-modal.png" --page overview --modal >/dev/null 2>&1
    "$dir/showcase" --screenshot "$out/lists-scrolled.png" --page lists --script "wait 10; scroll 700 500 900; wait 60" >/dev/null 2>&1
    "$dir/hello" --screenshot "$out/hello.png" >/dev/null 2>&1
    "$dir/hello" --screenshot "$out/hello-dialog.png" --open-dialog >/dev/null 2>&1
    "$dir/velt-bench-app" --screenshot "$out/stress.png" --scene stress >/dev/null 2>&1
    "$dir/velt-bench-app" --screenshot "$out/stress-typed.png" --scene stress \
        --script "wait 10; click-id stress-search; type velt; scroll 256 450 700; scroll 900 450 500; wait 60" >/dev/null 2>&1
}

echo "Rendere A ($A) …" >&2
render "$A" "$OUT/a"
echo "Rendere B ($B) …" >&2
render "$B" "$OUT/b"

python3 -E - "$OUT/a" "$OUT/b" <<'PY'
import sys, os
from PIL import Image, ImageChops

a_dir, b_dir = sys.argv[1], sys.argv[2]
TOL = 2          # erlaubte Abweichung je Kanal (von 255)
MAX_SHARE = 0.001  # mehr als 0,1 % abweichende Pixel = sichtbar anders
bad = 0
print(f"{'Bild':<26} {'Pixel':>10} {'abweichend':>11} {'Anteil':>9} {'max Δ':>6}")
for name in sorted(os.listdir(a_dir)):
    if not name.endswith(".png"):
        continue
    pa, pb = os.path.join(a_dir, name), os.path.join(b_dir, name)
    if not os.path.exists(pb):
        print(f"{name:<26} fehlt in B")
        bad += 1
        continue
    ia, ib = Image.open(pa).convert("RGBA"), Image.open(pb).convert("RGBA")
    if ia.size != ib.size:
        print(f"{name:<26} Größe {ia.size} ≠ {ib.size}")
        bad += 1
        continue
    diff = ImageChops.difference(ia, ib)
    total = ia.size[0] * ia.size[1]
    # Pixel, bei denen irgendein Kanal mehr als TOL abweicht.
    over = 0
    max_d = 0
    for ch in diff.split():
        max_d = max(max_d, ch.getextrema()[1])
    mask = None
    for ch in diff.split():
        m = ch.point(lambda v: 255 if v > TOL else 0)
        mask = m if mask is None else ImageChops.lighter(mask, m)
    over = mask.histogram()[255]
    share = over / total
    flag = "" if share <= MAX_SHARE else "  ← ABWEICHUNG"
    if share > MAX_SHARE:
        bad += 1
    print(f"{name:<26} {total:>10} {over:>11} {share*100:>8.3f}% {max_d:>6}{flag}")
print()
print("Ergebnis:", "identisch (innerhalb der Toleranz)" if bad == 0 else f"{bad} Bild(er) weichen ab")
sys.exit(1 if bad else 0)
PY
