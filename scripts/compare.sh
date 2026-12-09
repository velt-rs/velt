#!/usr/bin/env bash
# Re-run the timing metrics of bench/compare (start time, RSS, idle CPU, optional scroll CPU) and
# regenerate bench/compare/results/RESULTS.md.  Run it on a QUIET machine (close other apps, no builds).
#
#   scripts/compare.sh                  # 20 interleaved launch rounds + 3 idle rounds (about 30 min)
#   scripts/compare.sh --launch-runs 20 --idle-runs 3
#   scripts/compare.sh --fresh          # discard earlier timing samples first (otherwise they are appended)
#   scripts/compare.sh --build velt     # rebuild+measure sizes/build times first (repeatable: --build egui --build tauri ...)
#                                       #   VELT_SNAPSHOT=<rev> pins the Velt revision (default: current HEAD)
#   scripts/compare.sh --skip-idle      # only start times
#   scripts/compare.sh --report         # only regenerate the table from existing results
#
# Deterministic metrics (sizes, dependency counts, build times) come from tools/build.sh and are only
# re-measured with --build.  Needs the release artifacts in bench/compare/.artifacts (created by --build).
set -euo pipefail
export PATH=/opt/homebrew/opt/rustup/bin:$PATH
ROOT="$(cd "$(dirname "$0")/.." && pwd)/bench/compare"
LAUNCH=20; IDLE=3; SKIP_IDLE=0; FRESH=0; REPORT_ONLY=0; BUILD=()
while [ $# -gt 0 ]; do
  case "$1" in
    --launch-runs) LAUNCH="$2"; shift 2 ;;
    --idle-runs) IDLE="$2"; shift 2 ;;
    --skip-idle) SKIP_IDLE=1; shift ;;
    --fresh) FRESH=1; shift ;;
    --report) REPORT_ONLY=1; shift ;;
    --build) BUILD+=("$2"); shift 2 ;;
    -h|--help) sed -n '2,16p' "$0"; exit 0 ;;
    *) echo "unknown option $1"; exit 2 ;;
  esac
done

export VELT_SNAPSHOT="${VELT_SNAPSHOT:-HEAD}"
cd "$ROOT"
[ "$REPORT_ONLY" = 1 ] || {
  for t in winwatch scrollsim; do
    [ -x tools/$t ] && [ tools/$t -nt tools/$t.swift ] || { echo "compiling $t ..."; swiftc -O tools/$t.swift -o tools/$t; }
  done
  for fw in ${BUILD[@]+"${BUILD[@]}"}; do
    tools/build.sh "$fw"; [ "$fw" != velt ] || tools/velt-bundle.sh
  done
  if [ "$FRESH" = 1 ]; then rm -f results/launch.jsonl results/idle.jsonl results/scroll.jsonl; fi
  echo "== load average before: $(sysctl -n vm.loadavg)"
  uptime
  python3 tools/measure.py launch --runs "$LAUNCH" --warmup 1
  if [ "$SKIP_IDLE" = 0 ]; then
    python3 tools/measure.py idle --runs "$IDLE"
    python3 tools/measure.py scroll --runs 1 || true
  fi
  echo "== load average after: $(sysctl -n vm.loadavg)"
}
python3 tools/report.py
