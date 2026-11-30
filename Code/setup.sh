#!/usr/bin/env bash
# KinDrive first-run setup (Linux/macOS).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")" && pwd)"
cd "$ROOT"

if ! command -v cargo >/dev/null 2>&1; then
    echo "Rust not found. Installing rustup..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source "$HOME/.cargo/env"
fi

read -r -p "USB root path (e.g. /mnt/usb/KinDrive) [default: $ROOT]: " USBROOT
USBROOT="${USBROOT:-$ROOT}"
USBROOT="${USBROOT%/}"
mkdir -p "$USBROOT"
for d in launchers runtime models engine memory projects tools cache config logs backups scripts; do
    mkdir -p "$USBROOT/$d"
done

echo "Building KinDrive (release)..."
cargo build --release
cp "$ROOT/target/release/kindrive" "$USBROOT/runtime/kindrive"
chmod +x "$USBROOT/runtime/kindrive"

MODEL_URL="https://huggingface.co/bartowski/Qwen2.5-Coder-7B-Instruct-GGUF/resolve/main/Qwen2.5-Coder-7B-Instruct-Q4_K_M.gguf"
MODEL_FILE="Qwen2.5-Coder-7B-Instruct-Q4_K_M.gguf"
MODEL_PATH="$USBROOT/models/$MODEL_FILE"
if [ ! -f "$MODEL_PATH" ]; then
    echo "Downloading model (~4.7 GB)..."
    bash "$ROOT/scripts/download_model.sh" "$MODEL_URL" "$MODEL_FILE"
fi

"$USBROOT/runtime/kindrive" init --root "$USBROOT"
# update config
CFG="$USBROOT/config/kindrive.toml"
if ! grep -q 'model_file' "$CFG"; then
    sed -i 's/^profile = "minimal"/profile = "medium"\nmodel_file = "'"$MODEL_FILE"'"/' "$CFG"
fi
sed -i 's/^profile = "minimal"/profile = "medium"/' "$CFG"

cp -r "$ROOT/launchers" "$USBROOT/"
cp -r "$ROOT/scripts" "$USBROOT/"

echo "Setup complete. Launching KinDrive..."
"$USBROOT/runtime/kindrive"