#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
LAUNCHER_DIR="$REPO_ROOT/linux-launcher"
BIN="$LAUNCHER_DIR/target/release/vodka-linux-launcher"

if [[ "$(uname -s)" != "Linux" ]]; then
    echo "Este script es solo para Linux. En Windows usa vodka-launcher.exe."
    exit 1
fi

if [[ ! -x "$BIN" ]] || find "$LAUNCHER_DIR/src" "$LAUNCHER_DIR/Cargo.toml" -newer "$BIN" -print -quit | grep -q .; then
    echo "Compilando VODKA Linux Launcher..."
    cargo build --release --manifest-path "$LAUNCHER_DIR/Cargo.toml"
fi

exec "$BIN" "$@"
