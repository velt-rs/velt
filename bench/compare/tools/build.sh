#!/usr/bin/env bash
# Build one framework's comparison app, measure build time / size / dependency count, keep only the
# release artifact in ../.artifacts/<fw>, then delete target/ and node_modules/.
# usage: tools/build.sh <velt|egui|iced|slint|tauri|electron|gpui> [--no-clean-build]
set -euo pipefail
export PATH=/opt/homebrew/opt/rustup/bin:$PATH
HERE="$(cd "$(dirname "$0")" && pwd)"; ROOT="$(dirname "$HERE")"
FW="${1:?framework}"; D="$ROOT/$FW"; ART="$ROOT/.artifacts/$FW"; RES="$ROOT/results"
mkdir -p "$RES"; rm -rf "$ART"; mkdir -p "$ART"

free_gb() { df -g / | awk 'NR==2{print $4}'; }
[ "$(free_gb)" -ge 8 ] || { echo "only $(free_gb) GB free, refusing to build (limit 6 GB + headroom)"; exit 1; }

# timed: run "$@" and append wall/user/sys + loadavg to $RES/build.jsonl (label = $LABEL)
timed() {
  local tmp; tmp=$(mktemp)
  local load; load=$(sysctl -n vm.loadavg | tr -d '{}' | awk '{print $1}')
  /usr/bin/time -l "$@" >"$tmp.out" 2>"$tmp" || { tail -30 "$tmp.out" "$tmp"; return 1; }
  local real user sys
  read -r real user sys < <(awk '/ real /{print $1,$3,$5}' "$tmp")
  printf '{"fw":"%s","step":"%s","wall_s":%s,"user_s":%s,"sys_s":%s,"load1":%s,"ts":"%s"}\n' \
    "$FW" "$LABEL" "$real" "$user" "$sys" "$load" "$(date +%FT%T)" | tee -a "$RES/build.jsonl"
  rm -f "$tmp" "$tmp.out"
}
bytes() { find "$1" -type f -exec stat -f %z {} + | awk '{s+=$1} END{print s+0}'; }
rec() { printf '{"fw":"%s",%s}\n' "$FW" "$1" | tee -a "$RES/sizes.jsonl"; }

# VELT_SNAPSHOT=<git rev>: build Velt from a clean export of that revision (the working tree of the
# repo may be mid-merge); the app is copied to the same relative path so ../../../crates/velt resolves.
SNAP=""
if [ "$FW" = velt ] && [ -n "${VELT_SNAPSHOT:-}" ]; then
  SNAP=/tmp/velt-snap; rm -rf "$SNAP"; mkdir -p "$SNAP/bench/compare"
  git -C "$ROOT/../.." archive "$VELT_SNAPSHOT" | tar -x -C "$SNAP"
  rm -rf "$SNAP/bench/compare/velt"; rsync -a --exclude target "$D" "$SNAP/bench/compare/"
  D="$SNAP/bench/compare/velt"
  echo "{\"fw\":\"velt\",\"velt_rev\":\"$(git -C "$ROOT/../.." rev-parse --short "$VELT_SNAPSHOT")\"}" >> "$RES/sizes.jsonl"
fi
cd "$D"
case "$FW" in
  velt|egui|iced|slint)
    BIN="compare-$FW"
    rm -rf target
    LABEL=clean_build; timed cargo build --release
    cp "target/release/$BIN" "$ART/"
    ndeps=$(cargo tree --prefix none -e normal,build --target aarch64-apple-darwin --locked 2>/dev/null | sed 's/ (\*)//; s/ (proc-macro)//' | sort -u | wc -l | tr -d ' '); ndeps=$((ndeps-1))
    rec "\"deps_crates\":$ndeps,\"rustc\":\"$(rustc -V)\""
    case "$FW" in slint) EDIT=ui/app.slint ;; *) EDIT=src/main.rs ;; esac
    cp "$EDIT" "$EDIT.orig"
    sed -i '' 's/First line of card text\./First line of card text!/' "$EDIT"
    LABEL=incremental; timed cargo build --release
    mv "$EDIT.orig" "$EDIT"
    ;;
  tauri)
    rm -rf node_modules src-tauri/target
    LABEL=npm_install; timed npm install --no-audit --no-fund
    LABEL=clean_build; timed npx tauri build --bundles app
    cp src-tauri/target/release/compare-tauri "$ART/"
    ditto src-tauri/target/release/bundle/macos/Compare.app "$ART/Compare.app"
    ndeps=$(cd src-tauri && cargo tree --prefix none -e normal,build --target aarch64-apple-darwin --locked 2>/dev/null | sed 's/ (\*)//; s/ (proc-macro)//' | sort -u | wc -l | tr -d ' '); ndeps=$((ndeps-1))
    rec "\"deps_crates\":$ndeps,\"deps_npm_dev\":$(grep -c '"node_modules/' package-lock.json),\"rustc\":\"$(rustc -V)\""
    cp dist/index.html dist/index.html.orig
    sed -i '' 's/First line of card text\./First line of card text!/' dist/index.html
    LABEL=incremental; timed npx tauri build --bundles app
    mv dist/index.html.orig dist/index.html
    ;;
  electron)
    rm -rf node_modules out
    LABEL=npm_install; timed npm install --no-audit --no-fund
    LABEL=clean_build; timed npx electron-packager . Compare --platform=darwin --arch=arm64 --out=out --asar --overwrite --prune=true
    ditto out/Compare-darwin-arm64/Compare.app "$ART/Compare.app"
    rec "\"deps_npm_total\":$(grep -c '"node_modules/' package-lock.json)"
    cp index.html index.html.orig
    sed -i '' 's/First line of card text\./First line of card text!/' index.html
    LABEL=incremental; timed npx electron-packager . Compare --platform=darwin --arch=arm64 --out=out --asar --overwrite --prune=true
    mv index.html.orig index.html
    ;;
esac

# sizes (deterministic)
cd "$ART"
for f in *; do
  case "$f" in
    *.app) rec "\"artifact\":\"$f\",\"bundle_bytes\":$(bytes "$f"),\"bundle_du_kb\":$(du -sk "$f" | cut -f1),\"zip_bytes\":$(ditto -c -k --keepParent "$f" /tmp/cmp.zip && stat -f %z /tmp/cmp.zip)"; rm -f /tmp/cmp.zip ;;
    *) rec "\"artifact\":\"$f\",\"exe_bytes\":$(stat -f %z "$f"),\"zip_bytes\":$(zip -9 -q /tmp/cmp.zip "$f" && stat -f %z /tmp/cmp.zip)"; rm -f /tmp/cmp.zip ;;
  esac
done
# the raw executable inside a bundle
for a in *.app; do [ -d "$a" ] || continue; for x in "$a"/Contents/MacOS/*; do rec "\"artifact\":\"$x\",\"exe_bytes\":$(stat -f %z "$x")"; done; done

cd "$D"; [ -z "$SNAP" ] || cp Cargo.lock "$ROOT/velt/Cargo.lock"
rm -rf target src-tauri/target node_modules out; [ -z "$SNAP" ] || rm -rf "$SNAP"
echo "free after: $(free_gb) GB"
