#!/bin/bash
# KinDrive launcher for Linux.
set -e
cd "$(dirname "$0")"
ROOT="$PWD"
DATA="$ROOT/KinDriveData"
BIN="$ROOT/Code/target/release/kindrive"

mkdir -p "$DATA"

if [ ! -x "$BIN" ]; then
  echo "KinDrive binary for this platform was not found."
  echo "Building from source (first run can take a few minutes)..."
  if ! command -v cargo >/dev/null 2>&1; then
    echo "Rust is not installed. Install it from https://rustup.rs and run START again."
    exit 1
  fi
  (cd "$ROOT/Code" && cargo build --release -p kindrive)
fi

if [ ! -x "$BIN" ]; then
  echo "Build failed or binary missing."
  exit 1
fi

export KINDRIVE_ROOT="$DATA"
chmod +x "$BIN" 2>/dev/null || true
echo "Starting KinDrive..."
exec "$BIN"
