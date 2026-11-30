#!/usr/bin/env bash
set -euo pipefail
URL="${1:?usage: download_model.sh <url> [filename]}"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
MODELS="$ROOT/models"
mkdir -p "$MODELS"
if [ -z "${2:-}" ]; then
  FILENAME="$(basename "$URL")"
else
  FILENAME="$2"
fi
DEST="$MODELS/$FILENAME"
echo "Downloading $URL -> $DEST"
curl -L -o "$DEST" "$URL"
echo "Done. Set model_file = \"$FILENAME\" in config/kindrive.toml"