#!/usr/bin/env bash
# Velt-Performance-Messung – Methode und Ergebnisse in docs/perf.md.
#
# Misst jedes Szenario N-mal, verschränkt (bei A/B abwechselnd A-B, B-A, …), und gibt
# Median und p95 aus. Frame-Zeiten sind Thread-CPU-Zeit des UI-Threads je Frame (Build,
# Layout, Paint, GPU-Submit) – robust gegen parallele Last, anders als die Wanduhr. Unter macOS
# kommen Instruktionen je Frame dazu (unabhängig von P-/E-Kern und Takt, die ruhigste Größe) und
# Takte je Frame (enthalten auch Speicher-Wartezeit, streuen aber mit dem Kerntyp).
#
#   startup-hello       Start bis zum ersten sichtbaren Frame (Fenster, seit Prozessstart)
#   startup-showcase    dito, Showcase-Übersicht
#   startup-stress      dito, Stresstest-Szene (≈16.000 Elemente)
#   overview-repaint    Showcase-Übersicht headless, Frames ohne Änderung (nur Paint)
#   overview-rebuild    dito, jeder Frame baut den ganzen View neu (VELT_BENCH_REBUILD)
#   stress-repaint      Stresstest: 2.000 Zeilen + 300 Karten + Textseite, nur Paint
#   stress-rebuild      dito, Rebuild jeden Frame
#   stress-typing       Tippen ins Suchfeld mitten im großen Baum (ein Frame je Taste)
#   stress-insert       dito, jedes Zeichen setzt eine Zeile oben in die Liste (ohne Schlüssel)
#   stress-filter       dito, jedes Zeichen blendet jede dritte Zeile aus bzw. wieder ein (mit Schlüssel)
#   stress-scroll       Dauer-Scrollen der 2.000-Zeilen-Liste (ein Frame je Schritt)
#   stress-hitch        längster Frame beim Tippen nach 700 reinen Paint-Frames (Text-Cache-Verfall)
#   rss                 Speicher nach dem Start und nach 60 s (Fenster, Showcase + Stresstest)
#   size                Größe der Release-Binaries
#
# Aufruf:
#   scripts/bench.sh                          # baut --release, misst target/release
#   scripts/bench.sh -n 9                     # 9 Durchläufe je Szenario (Vorgabe 5)
#   scripts/bench.sh --ab <ordnerA> <ordnerB> # zwei Binary-Ordner vergleichen (baut nichts)
#   scripts/bench.sh --only stress-typing,startup-hello
#   scripts/bench.sh --no-build --no-rss      # nichts bauen, ohne 60-s-Speichermessung
#
# Die Rohwerte landen in target/bench/<zeit>.tsv (eine Zeile je Lauf, key=value).

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
N=5
BUILD=1
RSS=1
RSS_SECS=60
ONLY=""
DIR_A="$ROOT/target/release"
DIR_B=""

usage() { sed -n '2,/^$/p' "$0" | sed -e 's/^# \{0,1\}//'; }

while [ $# -gt 0 ]; do
    case "$1" in
        -n) N="$2"; shift 2 ;;
        --ab) DIR_A="$2"; DIR_B="$3"; BUILD=0; shift 3 ;;
        --only) ONLY="$2"; shift 2 ;;
        --no-build) BUILD=0; shift ;;
        --no-rss) RSS=0; shift ;;
        --rss-secs) RSS_SECS="$2"; shift 2 ;;
        -h | --help) usage; exit 0 ;;
        *) echo "bench.sh: unbekanntes Argument '$1'" >&2; usage >&2; exit 2 ;;
    esac
done

FRAME_SCENARIOS="startup-hello startup-showcase startup-stress overview-repaint overview-rebuild stress-repaint stress-rebuild stress-typing stress-insert stress-filter stress-scroll stress-hitch"
wanted() { [ -z "$ONLY" ] || [[ ",$ONLY," == *",$1,"* ]]; }

if [ "$BUILD" = 1 ]; then
    (cd "$ROOT" && cargo build --release --locked -p hello -p showcase -p velt-bench-app)
fi

LABEL_A="A"
LABEL_B="B"
if [ -z "$DIR_B" ]; then LABEL_A="$(basename "$DIR_A")"; fi
for d in "$DIR_A" $DIR_B; do
    for b in hello showcase velt-bench-app; do
        [ -x "$d/$b" ] || { echo "bench.sh: $d/$b fehlt (erst bauen oder --ab-Ordner prüfen)" >&2; exit 2; }
    done
done

mkdir -p "$ROOT/target/bench"
RAW="$ROOT/target/bench/$(date +%Y%m%d-%H%M%S).tsv"
: >"$RAW"

# ---------------------------------------------------------------- Scripts der Headless-Szenarien
# Jeder Script-Schritt erzeugt genau einen Frame danach; `click-id` zwei weitere davor, `wait n` n weitere.
# VELT_BENCH_WARMUP zählt die Frames bis vor den ersten gemessenen Schritt: 1 (Start) + 11 (wait 10)
# + 3 (click-id) + 6 (wait 5) = 21 beim Tippen, 1 + 11 = 12 beim Scrollen.
TYPE_BASE="wait 10; click-id stress-search; wait 5"
TYPE_SCRIPT="$TYPE_BASE"
for c in v e l t r e n d e r t s c h n e l l g p u t e x t; do TYPE_SCRIPT="$TYPE_SCRIPT; type $c"; done
for _ in $(seq 1 24); do TYPE_SCRIPT="$TYPE_SCRIPT; key backspace"; done
TYPE_STEPS=49 # 25 Zeichen + 24 × Rücktaste, je ein Frame
TYPE_WARMUP=21
SCROLL_SCRIPT="wait 10"
for _ in $(seq 1 150); do SCROLL_SCRIPT="$SCROLL_SCRIPT; scroll 256 450 6"; done
SCROLL_WARMUP=12
INSTR_SCROLL_SCRIPT="wait 10"
for _ in $(seq 1 600); do INSTR_SCROLL_SCRIPT="$INSTR_SCROLL_SCRIPT; scroll 256 450 6"; done

# Fensterstart bis zum ersten Frame (`velt-startup:`-Zeile), App beendet sich danach selbst.
startup() {
    local bin="$1"
    shift
    { VELT_BENCH_STARTUP=1 VELT_QUIET=1 "$bin" "$@" 2>&1 >/dev/null | grep '^velt-startup:' | tail -1 | sed 's/^velt-startup: //'; } || true
}

# Headless-Frames (`velt-bench:`-Zeile). $2 = Aufwärm-Frames, $3 = 1 für Rebuild jeden Frame.
frames() {
    local bin="$1" warm="$2" rebuild="$3"
    shift 3
    {
        if [ "$rebuild" = 1 ]; then export VELT_BENCH_REBUILD=1; else unset VELT_BENCH_REBUILD; fi
        VELT_BENCH=1 VELT_BENCH_WARMUP="$warm" VELT_QUIET=1 "$bin" "$@" --frames 0 2>&1 >/dev/null |
            grep '^velt-bench:' | tail -1 | sed 's/^velt-bench: //'
    } || true
    unset VELT_BENCH_REBUILD
}

# Instruktionen und Takte des ganzen Prozesses (macOS: `/usr/bin/time -l` meldet "instructions retired"
# und "cycles elapsed"), Ausgabe "<Instruktionen> <Takte>".
instr_total() {
    local bin="$1" rebuild="$2"
    shift 2
    {
        if [ "$rebuild" = 1 ]; then export VELT_BENCH_REBUILD=1; else unset VELT_BENCH_REBUILD; fi
        VELT_BENCH=1 VELT_QUIET=1 /usr/bin/time -l "$bin" "$@" --frames 0 2>&1 >/dev/null |
            awk '$2 == "instructions" && $3 == "retired" { i = $1 } $2 == "cycles" && $3 == "elapsed" { c = $1 }
                END { if (i != "") print i, c }'
    } || true
    unset VELT_BENCH_REBUILD
}

# Instruktionen und Takte je Schritt: zwei Läufe – nur Aufwärmen ($4) und Aufwärmen + $3 Schritte
# ($5) – voneinander abgezogen; Start, Schriften und Aufwärmen fallen heraus. $2 = 1: Rebuild jeden
# Frame. Takte enthalten anders als Instruktionen auch das Warten auf den Speicher, hängen aber
# davon ab, ob der Lauf auf P- oder E-Kernen lief.
instr() {
    local bin="$1" rebuild="$2" steps="$3" base="$4" full="$5" a b
    shift 5
    [ -x /usr/bin/time ] || return 0
    a="$(instr_total "$bin" "$rebuild" "$@" --script "$base")"
    b="$(instr_total "$bin" "$rebuild" "$@" --script "$full")"
    [ -n "$a" ] && [ -n "$b" ] || return 0
    set -- $a $b
    if [ $# = 4 ]; then
        echo "instr_k=$((($3 - $1) / steps / 1000))"
        echo "cycles_k=$((($4 - $2) / steps / 1000))"
    elif [ $# = 2 ]; then
        echo "instr_k=$((($2 - $1) / steps / 1000))"
    fi
}

# Längster Frame: Wanduhr aus der Klartext-Zeile (gibt es auch in älteren Binaries) + `velt-bench:`-Zeile.
hitch() {
    local bin="$1"
    shift
    {
        VELT_BENCH=1 VELT_BENCH_WARMUP=10 VELT_QUIET=1 "$bin" "$@" --frames 0 2>&1 >/dev/null |
            awk '$1 == "CPU" && $3 == "Frame:" { for (i = 1; i < NF; i++) if ($i == "max") m = $(i + 1) }
                 /^velt-bench:/ { line = $0; sub(/^velt-bench: /, "", line) }
                 END { if (m != "") printf "frame_max_ms=%s %s\n", m, line }'
    } || true
}

run_one() {
    local sc="$1" dir="$2"
    case "$sc" in
        startup-hello) startup "$dir/hello" ;;
        startup-showcase) startup "$dir/showcase" --page overview ;;
        startup-stress) startup "$dir/velt-bench-app" --scene stress ;;
        overview-repaint)
            frames "$dir/showcase" 10 0 --page overview --script "wait 200"
            instr "$dir/showcase" 0 500 "wait 10" "wait 510" --page overview
            ;;
        overview-rebuild)
            frames "$dir/showcase" 10 1 --page overview --script "wait 100"
            instr "$dir/showcase" 1 500 "wait 10" "wait 510" --page overview
            ;;
        stress-repaint)
            frames "$dir/velt-bench-app" 10 0 --scene stress --script "wait 100"
            instr "$dir/velt-bench-app" 0 500 "wait 10" "wait 510" --scene stress
            ;;
        stress-rebuild)
            frames "$dir/velt-bench-app" 10 1 --scene stress --script "wait 40"
            instr "$dir/velt-bench-app" 1 100 "wait 10" "wait 110" --scene stress
            ;;
        stress-typing)
            frames "$dir/velt-bench-app" "$TYPE_WARMUP" 0 --scene stress --script "$TYPE_SCRIPT"
            instr "$dir/velt-bench-app" 0 "$TYPE_STEPS" "$TYPE_BASE" "$TYPE_SCRIPT" --scene stress
            ;;
        stress-insert | stress-filter)
            frames "$dir/velt-bench-app" "$TYPE_WARMUP" 0 --scene "$sc" --script "$TYPE_SCRIPT"
            instr "$dir/velt-bench-app" 0 "$TYPE_STEPS" "$TYPE_BASE" "$TYPE_SCRIPT" --scene "$sc"
            ;;
        stress-scroll)
            frames "$dir/velt-bench-app" "$SCROLL_WARMUP" 0 --scene stress --script "$SCROLL_SCRIPT"
            instr "$dir/velt-bench-app" 0 600 "wait 10" "$INSTR_SCROLL_SCRIPT" --scene stress
            ;;
        stress-hitch) hitch "$dir/velt-bench-app" --scene stress \
            --script "wait 10; wait 700; click-id stress-search; type x; wait 2" ;;
    esac
}

record() { printf '%s\t%s\t%s\t%s\n' "$1" "$2" "$3" "$4" >>"$RAW"; }

# Ein Aufwärmlauf je Binary: Plattencache, Shader-Cache, Font-Cache des Systems. Auch die
# Showcase: der erste Start eines neuen Binaries prüft macOS (Gatekeeper) – sonst landet das als
# Ausreißer von mehreren 100 ms vor main in der ersten Runde.
for d in "$DIR_A" $DIR_B; do
    startup "$d/hello" >/dev/null
    startup "$d/showcase" --page overview >/dev/null
    startup "$d/velt-bench-app" --scene stress >/dev/null
done

# ---------------------------------------------------------------- Verschränkte Läufe
for i in $(seq 1 "$N"); do
    for sc in $FRAME_SCENARIOS; do
        wanted "$sc" || continue
        if [ -z "$DIR_B" ]; then
            order="A"
        elif [ $((i % 2)) = 1 ]; then
            order="A B"
        else
            order="B A"
        fi
        for v in $order; do
            if [ "$v" = A ]; then dir="$DIR_A" lbl="$LABEL_A"; else dir="$DIR_B" lbl="$LABEL_B"; fi
            line="$(run_one "$sc" "$dir" | tr '\n' ' ')"
            line="${line% }"
            [ -n "$line" ] || line="fehler=1"
            record "$i" "$sc" "$lbl" "$line"
            printf '\r  Lauf %s/%s  %-18s %-8s' "$i" "$N" "$sc" "$lbl" >&2
        done
    done
done
printf '\r%60s\r' '' >&2

# ---------------------------------------------------------------- Speicher nach Start und nach 60 s
footprint_kb() {
    if [ -x /usr/bin/footprint ]; then
        /usr/bin/footprint -f bytes --noCategories -p "$1" 2>/dev/null |
            awk '/phys_footprint:/ { printf "%d", $2 / 1024; exit }'
    fi
}
rss_kb() { ps -o rss= -p "$1" 2>/dev/null | tr -d ' '; }

if [ "$RSS" = 1 ] && wanted rss; then
    echo "  Speicher: ${RSS_SECS} s Leerlauf im Fenster …" >&2
    pids=""
    for v in A B; do
        if [ "$v" = A ]; then dir="$DIR_A" lbl="$LABEL_A"; else [ -n "$DIR_B" ] || continue; dir="$DIR_B" lbl="$LABEL_B"; fi
        VELT_QUIET=1 "$dir/showcase" --page overview >/dev/null 2>&1 &
        pids="$pids $!:$lbl:showcase"
        VELT_QUIET=1 "$dir/velt-bench-app" --scene stress >/dev/null 2>&1 &
        pids="$pids $!:$lbl:stress"
    done
    sleep 3
    for p in $pids; do
        IFS=: read -r pid lbl app <<<"$p"
        record 1 "rss-$app" "$lbl" "rss_start_kb=$(rss_kb "$pid") footprint_start_kb=$(footprint_kb "$pid")"
    done
    sleep $((RSS_SECS - 3))
    for p in $pids; do
        IFS=: read -r pid lbl app <<<"$p"
        record 1 "rss-$app" "$lbl" "rss_60s_kb=$(rss_kb "$pid") footprint_60s_kb=$(footprint_kb "$pid")"
        kill "$pid" 2>/dev/null || true
    done
    wait 2>/dev/null || true
fi

# ---------------------------------------------------------------- Binary-Größen
filesize() { stat -f%z "$1" 2>/dev/null || stat -c%s "$1"; }
if wanted size; then
    for v in A B; do
        if [ "$v" = A ]; then dir="$DIR_A" lbl="$LABEL_A"; else [ -n "$DIR_B" ] || continue; dir="$DIR_B" lbl="$LABEL_B"; fi
        for b in hello showcase velt-bench-app; do
            record 1 "size-$b" "$lbl" "bytes=$(filesize "$dir/$b")"
        done
    done
fi

# ---------------------------------------------------------------- Auswertung
# Werte eines Schlüssels für Szenario + Variante, eine Zahl je Zeile.
values() {
    awk -F'\t' -v s="$1" -v l="$2" -v k="$3" '$2 == s && $3 == l {
        n = split($4, kv, " ")
        for (i = 1; i <= n; i++) { split(kv[i], p, "="); if (p[1] == k && p[2] != "" && p[2] != "-1.0") print p[2] }
    }' "$RAW"
}
# med | p95 (nächster Rang) über die Zahlen auf stdin.
stat_of() {
    sort -g | awk -v q="$1" '{ v[NR] = $1 } END {
        if (NR == 0) { print "-"; exit }
        if (q == "med") { if (NR % 2) print v[(NR + 1) / 2]; else print (v[NR / 2] + v[NR / 2 + 1]) / 2 }
        else { i = int(0.95 * NR); if (i < 0.95 * NR) i++; if (i < 1) i = 1; print v[i] }
    }'
}
fmt() { awk -v x="$1" -v d="$2" 'BEGIN { if (x == "-") print "-"; else printf "%.*f", d, x }'; }
delta() {
    awk -v a="$1" -v b="$2" 'BEGIN { if (a == "-" || b == "-" || a == 0) print ""; else printf "%+.1f %%", (b - a) / a * 100 }'
}

# Zeile: Szenario, Anzeige, Schlüssel, Statistik (med|p95), Divisor, Nachkommastellen.
row() {
    local sc="$1" what="$2" key="$3" q="$4" div="$5" dec="$6" a b
    a="$(values "$sc" "$LABEL_A" "$key" | awk -v d="$div" '{ print $1 / d }' | stat_of "$q")"
    if [ -n "$DIR_B" ]; then
        b="$(values "$sc" "$LABEL_B" "$key" | awk -v d="$div" '{ print $1 / d }' | stat_of "$q")"
        [ "$a" = "-" ] && [ "$b" = "-" ] && return 0
        printf '%-18s %-26s %12s %12s %10s\n' "$sc" "$what" "$(fmt "$a" "$dec")" "$(fmt "$b" "$dec")" "$(delta "$a" "$b")"
    else
        [ "$a" = "-" ] && return 0
        printf '%-18s %-26s %12s\n' "$sc" "$what" "$(fmt "$a" "$dec")"
    fi
}

echo
echo "Velt-Bench · $N Läufe je Szenario · $(uname -sm) · $(date '+%Y-%m-%d %H:%M')"
if [ -n "$DIR_B" ]; then
    echo "A = $DIR_A"
    echo "B = $DIR_B"
    printf '%-18s %-26s %12s %12s %10s\n' "Szenario" "Messwert" "A" "B" "Δ"
else
    printf '%-18s %-26s %12s\n' "Szenario" "Messwert" "$LABEL_A"
fi
for sc in startup-hello startup-showcase startup-stress; do
    row "$sc" "Start → Frame, Median ms" process_ms med 1 1
    row "$sc" "Start → Frame, p95 ms" process_ms p95 1 1
    row "$sc" "Footprint 1. Frame MB" footprint_kb med 1024 1
done
for sc in overview-repaint overview-rebuild stress-repaint stress-rebuild stress-typing stress-insert stress-filter stress-scroll; do
    row "$sc" "Instruktionen/Frame Mio." instr_k med 1000 2
    row "$sc" "Takte/Frame Mio." cycles_k med 1000 2
    row "$sc" "Frame-CPU p50 ms" cpu_p50_us med 1000 3
    row "$sc" "Frame-CPU p95 ms" cpu_p95_us med 1000 3
    row "$sc" "  Layout p50 ms" layout_p50_us med 1000 3
    row "$sc" "  Paint p50 ms" paint_p50_us med 1000 3
done
row stress-hitch "Längster Frame (Wand) ms" frame_max_ms med 1 1
row stress-hitch "Längster Frame (CPU) ms" cpu_max_us med 1000 1
for app in showcase stress; do
    row "rss-$app" "RSS nach Start MB" rss_start_kb med 1024 1
    row "rss-$app" "RSS nach ${RSS_SECS} s MB" rss_60s_kb med 1024 1
    row "rss-$app" "Footprint nach Start MB" footprint_start_kb med 1024 1
    row "rss-$app" "Footprint nach ${RSS_SECS} s MB" footprint_60s_kb med 1024 1
done
for b in hello showcase velt-bench-app; do
    row "size-$b" "Binary MB" bytes med 1048576 2
done
echo
echo "Rohwerte: $RAW"
