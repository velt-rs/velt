#!/usr/bin/env bash
# Pixelvergleich: rendert alle Showcase-Seiten (hell + dunkel, dazu mit Rebuild in jedem Frame),
# Overlays, Hello und den Stresstest headless mit zwei Binary-Ordnern und vergleicht die PNGs Pixel
# für Pixel (Python + Pillow).
# Gehört zu scripts/bench.sh – eine Optimierung darf das Bild nicht verändern (docs/perf.md).
#
#   scripts/bench-shots.sh <ordnerA> <ordnerB> [ausgabeordner]
#
# Toleranz: ein Pixel gilt als abweichend, wenn ein Kanal um mehr als 2/255 abweicht.
#
# Manche Inhalte hängen an der Uhr, nicht am Frame: Live-Messwerte der Übersicht, Shimmer der
# Skeleton-Platzhalter, die animierte Glas-Seite. Deshalb rendert das Skript A zweimal; Bereiche,
# die schon zwischen den beiden A-Läufen schwanken (32-px-Blöcke, je Seite über alle Varianten,
# um zwei Blöcke erweitert), zählen nicht als Abweichung von B.
# Exit-Code 1, wenn ein Bild außerhalb dieser Bereiche sichtbar abweicht (mehr als 0,1 % der Pixel).

set -euo pipefail

if [ $# -lt 2 ]; then
    sed -n '2,/^$/p' "$0" | sed -e 's/^# \{0,1\}//'
    exit 2
fi
A="$1"
B="$2"
OUT="${3:-target/bench/shots}"
mkdir -p "$OUT/a" "$OUT/b" "$OUT/a2"

render() {
    local dir="$1" out="$2" page
    for page in overview components motion lists typography glass media data controls kit; do
        "$dir/showcase" --screenshot "$out/$page.png" --page "$page" >/dev/null 2>&1
        "$dir/showcase" --screenshot "$out/$page-light.png" --page "$page" --light >/dev/null 2>&1
    done
    # Rebuild in jedem Frame: das Layout übernimmt unveränderte Teilbäume – das Bild muss gleich bleiben.
    # (Ohne die Übersicht: ihre Live-Messwerte ändern sich mit jedem Rebuild.)
    for page in components motion lists typography glass media data controls kit; do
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
echo "Rendere A noch einmal (schwankende Bereiche) …" >&2
render "$A" "$OUT/a2"

python3 -E - "$OUT/a" "$OUT/b" "$OUT/a2" <<'PY'
import sys, os
from PIL import Image, ImageChops

a_dir, b_dir, a2_dir = sys.argv[1], sys.argv[2], sys.argv[3]
TOL = 2          # erlaubte Abweichung je Kanal (von 255)
MAX_SHARE = 0.001  # mehr als 0,1 % abweichende Pixel = sichtbar anders
BLK, DIL = 32, 2  # Blockgröße der schwankenden Bereiche, Erweiterung in Blöcken


def load(path):
    return Image.open(path).convert("RGBA") if os.path.exists(path) else None


def diff_mask(ia, ib):
    """Maske der Pixel, bei denen irgendein Kanal mehr als TOL abweicht, und die größte Abweichung."""
    diff = ImageChops.difference(ia, ib)
    mask, max_d = None, 0
    for ch in diff.split():
        max_d = max(max_d, ch.getextrema()[1])
        m = ch.point(lambda v: 255 if v > TOL else 0)
        mask = m if mask is None else ImageChops.lighter(mask, m)
    return mask, max_d


def set_pixels(mask):
    bbox = mask.getbbox()
    if not bbox:
        return
    px = mask.load()
    for y in range(bbox[1], bbox[3]):
        for x in range(bbox[0], bbox[2]):
            if px[x, y]:
                yield x, y


names = sorted(n for n in os.listdir(a_dir) if n.endswith(".png"))
page_of = lambda name: name[:-4].split("-")[0]
# Schwankende Blöcke je Seite: A gegen A, über alle Varianten der Seite vereinigt.
noise = {}
for name in names:
    ia, ia2 = load(os.path.join(a_dir, name)), load(os.path.join(a2_dir, name))
    blocks = noise.setdefault(page_of(name), set())
    if ia is not None and ia2 is not None and ia.size == ia2.size:
        for x, y in set_pixels(diff_mask(ia, ia2)[0]):
            bx, by = x // BLK, y // BLK
            for dx in range(-DIL, DIL + 1):
                for dy in range(-DIL, DIL + 1):
                    blocks.add((bx + dx, by + dy))

bad = 0
print(f"{'Bild':<26} {'Pixel':>10} {'abweichend':>11} {'Anteil':>9} {'max Δ':>6} {'davon fest':>11}")
for name in names:
    ia, ib = load(os.path.join(a_dir, name)), load(os.path.join(b_dir, name))
    if ib is None:
        print(f"{name:<26} fehlt in B")
        bad += 1
        continue
    if ia.size != ib.size:
        print(f"{name:<26} Größe {ia.size} ≠ {ib.size}")
        bad += 1
        continue
    mask, max_d = diff_mask(ia, ib)
    total = ia.size[0] * ia.size[1]
    over = mask.histogram()[255]
    # „fest“: abweichend außerhalb der Bereiche, die schon zwischen zwei A-Läufen schwanken.
    blocks = noise[page_of(name)]
    fixed = sum(1 for x, y in set_pixels(mask) if (x // BLK, y // BLK) not in blocks)
    flag = "" if fixed / total <= MAX_SHARE else "  ← ABWEICHUNG"
    if flag:
        bad += 1
    print(f"{name:<26} {total:>10} {over:>11} {over / total * 100:>8.3f}% {max_d:>6} {fixed:>11}{flag}")
print()
print("abweichend: Pixel mit mehr als 2/255 Unterschied; davon fest: außerhalb der Bereiche, die schon")
print("zwischen zwei Läufen von A schwanken (Uhr-abhängige Inhalte).")
print("Ergebnis:", "identisch (innerhalb der Toleranz)" if bad == 0 else f"{bad} Bild(er) weichen ab")
sys.exit(1 if bad else 0)
PY
