#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$REPO_ROOT"

VERSION="${1:-v0.1.0}"
OUT_DIR="$REPO_ROOT/dist"
PKG_NAME="Vodka-Linux-Proton-${VERSION}-linux-x86_64"
STAGE_DIR="$OUT_DIR/$PKG_NAME"
ZIP_PATH="$OUT_DIR/${PKG_NAME}.zip"

echo "[1/4] Ejecutando pruebas y verificacion CI local..."
./scripts/linux/linux-test.sh

echo "[2/4] Preparando paquete portable en $STAGE_DIR..."
rm -rf "$STAGE_DIR" "$ZIP_PATH"
mkdir -p "$STAGE_DIR/locales" "$STAGE_DIR/larp-locales" "$STAGE_DIR/scripts/linux"

cp "$REPO_ROOT/linux-launcher/target/release/vodka-linux-launcher" "$STAGE_DIR/vodka-linux-launcher"
chmod +x "$STAGE_DIR/vodka-linux-launcher"

cp "$REPO_ROOT"/linux-launcher/locales/*.json "$STAGE_DIR/locales/"
cp "$REPO_ROOT"/larp/locales/*.json "$STAGE_DIR/larp-locales/"
cp "$REPO_ROOT/scripts/linux/linux-run.sh" "$STAGE_DIR/scripts/linux/"
cp "$REPO_ROOT/scripts/linux/linux-launcher.sh" "$STAGE_DIR/scripts/linux/"
chmod +x "$STAGE_DIR"/scripts/linux/*.sh

cat > "$STAGE_DIR/README-LINUX.txt" <<EOF
Vodka-Legacy-RDNA1 — Linux/Proton Launcher (${VERSION})
========================================

1. Extrae este archivo .zip en una carpeta con permisos de escritura.
2. Ejecuta directamente ./vodka-linux-launcher (doble clic o terminal).
3. Selecciona tu carpeta de Vodka (donde esta vodka.exe), la carpeta del juego
   (game_scarlett_master.exe) y tu binario de Proton, luego pulsa Play.
EOF

echo "[3/4] Empaquetando ${ZIP_PATH}..."
(cd "$OUT_DIR" && zip -qr "${PKG_NAME}.zip" "$PKG_NAME")

echo "[4/4] Generando SHA256SUMS.txt..."
(cd "$OUT_DIR" && sha256sum "${PKG_NAME}.zip" > SHA256SUMS.txt)

echo "OK: Release Linux generada:"
ls -lh "$ZIP_PATH" "$OUT_DIR/SHA256SUMS.txt"
cat "$OUT_DIR/SHA256SUMS.txt"
