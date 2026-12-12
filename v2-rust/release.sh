#!/usr/bin/env bash
set -euo pipefail

# ---- Config ----
BIN_NAME="nyx"
RELEASE_DIR="${HOME}/Galaxy/DataHub/Binaries"

# ---- Resolve script dir (so it works from anywhere) ----
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

# ---- Build ----
echo "==> Building release binary..."
cargo build --release

SRC_BIN="${SCRIPT_DIR}/target/release/${BIN_NAME}"
if [[ ! -f "$SRC_BIN" ]]; then
    echo "error: expected binary not found at $SRC_BIN" >&2
    exit 1
fi

# ---- Ensure destination exists ----
mkdir -p "$RELEASE_DIR"

# ---- Install ----
DEST_BIN="${RELEASE_DIR}/${BIN_NAME}"
echo "==> Installing ${BIN_NAME} -> ${DEST_BIN}"
install -m 755 "$SRC_BIN" "$DEST_BIN"

echo "==> Done. ${BIN_NAME} is available at ${DEST_BIN}"
echo "    version: $("$DEST_BIN" --version 2>/dev/null || echo '(version check failed)')"
