#!/bin/bash
# KinDrive launcher for macOS (double-click).
set -e
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
DATA="$ROOT/KinDriveData"
BIN="$ROOT/Code/target/release/kindrive"

mkdir -p "$DATA"

if [ ! -x "$BIN" ]; then
  echo "KinDrive binary for this platform was not found."
  echo "Building from source (first run can take a few minutes)..."
  if ! command -v cargo >/dev/null 2>&1; then
    echo ""
    echo "Rust is not installed."
    echo "Install it from https://rustup.rs and run MAC_START.command again."
    echo ""
    read -r -p "Press Enter to open rustup.rs..." _
    open "https://rustup.rs" 2>/dev/null || true
    exit 1
  fi
  (cd "$ROOT/Code" && cargo build --release -p kindrive)
fi

if [ ! -x "$BIN" ]; then
  echo "Build failed or binary missing. Check the messages above."
  read -r -p "Press Enter to close..." _
  exit 1
fi

export KINDRIVE_ROOT="$DATA"
chmod +x "$BIN" 2>/dev/null || true
echo "Starting KinDrive..."
exec "$BIN"
