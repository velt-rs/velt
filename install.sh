#!/usr/bin/env bash
set -euo pipefail

# Velt Installer für macOS – installiert die `velt` CLI global in ~/.local/bin/velt.
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BIN_DIR="${VELT_INSTALL_DIR:-$HOME/.local/bin}"

echo "→ Baue Velt CLI (Release) …"
(cd "$SCRIPT_DIR" && cargo build --release -p velt-cli)

mkdir -p "$BIN_DIR"
cp "$SCRIPT_DIR/target/release/velt" "$BIN_DIR/velt"
chmod +x "$BIN_DIR/velt"

echo "✓ Velt CLI installiert: $BIN_DIR/velt"
if [[ ":$PATH:" != *":$BIN_DIR:"* ]]; then
  echo "  Hinweis: Füge '$BIN_DIR' zu deinem PATH hinzu:"
  echo "  export PATH=\"$BIN_DIR:\$PATH\""
fi
echo ""
echo "Loslegen:"
echo "  velt doctor"
echo "  velt new meine-app"
echo "  velt install --bin good-harness --name \"Good Harness\""
