#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
CONFIG_FILE="$SCRIPT_DIR/linux-config.env"

if [[ ! -f "$CONFIG_FILE" ]]; then
    echo "Error: falta $CONFIG_FILE"
    exit 1
fi

# shellcheck source=/dev/null
source "$CONFIG_FILE"

GAME_EXE="$GAME_DIR/game_scarlett_master.exe"
if [[ ! -f "$GAME_EXE" ]]; then
    echo "Error: no se encontro game_scarlett_master.exe en: $GAME_DIR"
    exit 1
fi

mkdir -p "$STEAM_COMPAT_DATA_PATH" "$VODKA_DIR/data" "$VODKA_DIR/cache" "$VODKA_DIR/logs"

to_win_path() {
    python3 -c "import sys; print('Z:' + sys.argv[1].replace('/', chr(92)))" "$1"
}

export STEAM_COMPAT_DATA_PATH
export STEAM_COMPAT_CLIENT_INSTALL_PATH
export PROTON_ENABLE_WAYLAND="${PROTON_ENABLE_WAYLAND:-0}"
export VKD3D_FEATURE_LEVEL="${VKD3D_FEATURE_LEVEL:-12_1}"

export LARP_HOME="$(to_win_path "$VODKA_DIR")"
export LARP_DATA_DIR="$(to_win_path "$VODKA_DIR/data")"
export LARP_CACHE_DIR="$(to_win_path "$VODKA_DIR/cache")"
export LARP_GAME_DIR="$(to_win_path "$GAME_DIR")"
export LARP_ALLOW_NO_RT="${LARP_ALLOW_NO_RT:-1}"
export LARP_SKIP_SHADOW_MESH="${LARP_SKIP_SHADOW_MESH:-0}"
export LARP_PROMPTS="${LARP_PROMPTS:-auto}"
export LARP_DSP_REVERB="${LARP_DSP_REVERB:-1}"

if [[ -d "$VODKA_DIR/shader-replace" ]]; then
    export LARP_SHADER_REPLACE="$(to_win_path "$VODKA_DIR/shader-replace")"
fi
if [[ -d "$VODKA_DIR/fsr" ]]; then
    export LARP_FSR_PATH="$(to_win_path "$VODKA_DIR/fsr")"
fi

CONSOLE_PROFILE="${LARP_CONSOLE_PROFILE:-series-s}"
LOG_FILE="$VODKA_DIR/logs/larp-linux-$(date +%Y%m%d-%H%M%S).log"

cd "$VODKA_DIR"
exec "$PROTON_BIN" run "$VODKA_DIR/vodka.exe" run --execute --console "$CONSOLE_PROFILE" "$(to_win_path "$GAME_EXE")" "$@" 2>&1 | tee "$LOG_FILE"
