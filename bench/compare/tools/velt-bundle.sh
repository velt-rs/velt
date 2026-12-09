#!/usr/bin/env bash
# Build the Velt app as a macOS .app with the official `velt bundle` (from a clean export of VELT_SNAPSHOT,
# default HEAD), keep the result in .artifacts/velt/Compare.app, record its sizes, clean up.
set -euo pipefail
export PATH=/opt/homebrew/opt/rustup/bin:$PATH
HERE="$(cd "$(dirname "$0")" && pwd)"; ROOT="$(dirname "$HERE")"; REPO="$ROOT/../.."
REV="${VELT_SNAPSHOT:-HEAD}"; S=/tmp/velt-snap-bundle
[ "$(df -g / | awk 'NR==2{print $4}')" -ge 8 ] || { echo "low disk"; exit 1; }
rm -rf "$S"; mkdir -p "$S/bench/compare"; git -C "$REPO" archive "$REV" | tar -x -C "$S"
rsync -a --exclude target "$ROOT/velt" "$S/bench/compare/"
(cd "$S" && CARGO_TARGET_DIR="$S/cli-target" cargo build --release -p velt-cli)
cd "$S/bench/compare/velt"
"$S/cli-target/release/velt" bundle --name Compare --id rs.velt.compare 2>&1 | tail -5
APP=$(find . -name '*.app' -maxdepth 4 | head -1); echo "app: $APP"
rm -rf "$ROOT/.artifacts/velt/Compare.app"; ditto "$APP" "$ROOT/.artifacts/velt/Compare.app"
cd "$ROOT/.artifacts/velt"
bytes() { find "$1" -type f -exec stat -f %z {} + | awk '{s+=$1} END{print s+0}'; }
ditto -c -k --keepParent Compare.app /tmp/cmp.zip
printf '{"fw":"velt","artifact":"Compare.app (velt bundle)","bundle_bytes":%s,"bundle_du_kb":%s,"zip_bytes":%s}\n' "$(bytes Compare.app)" "$(du -sk Compare.app | cut -f1)" "$(stat -f %z /tmp/cmp.zip)" | tee -a "$ROOT/results/sizes.jsonl"
rm -f /tmp/cmp.zip; rm -rf "$S"
