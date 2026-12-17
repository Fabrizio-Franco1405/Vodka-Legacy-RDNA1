#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT"

echo "[1/4] Verificando sintaxis de scripts Linux..."
bash -n scripts/linux/linux-launcher.sh scripts/linux/linux-run.sh scripts/linux/linux-test.sh

echo "[2/4] Ejecutando pruebas unitarias y de integracion (linux-launcher)..."
cargo test --manifest-path linux-launcher/Cargo.toml -- --nocapture

echo "[3/4] Verificando compilacion sin errores (cargo check)..."
cargo check --manifest-path linux-launcher/Cargo.toml --all-targets

echo "[4/4] Compilando binario release..."
cargo build --release --manifest-path linux-launcher/Cargo.toml

echo "OK: Todas las pruebas y verificaciones de CI local pasaron correctamente."
