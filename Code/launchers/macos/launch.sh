#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"
mkdir -p config memory logs cache backups
ARCH="$(uname -m)"
BIN="runtime/kindrive-macos-$ARCH"
if [ ! -x "$BIN" ]; then
  BIN="runtime/kindrive"
fi
if [ -x "$BIN" ]; then
  "$BIN" &
else
  echo "kindrive binary not found in runtime/"
  exit 1
fi