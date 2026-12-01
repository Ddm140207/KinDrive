#!/usr/bin/env bash
# Download OCR models for KinDrive (ocrs / pure Rust OCR).
set -euo pipefail
ROOT="${1:-$(cd "$(dirname "$0")/../.." && pwd)/KinDriveData}"
OCR_DIR="$ROOT/models/ocr"
mkdir -p "$OCR_DIR"
BASE="https://ocrs-models.s3-accelerate.amazonaws.com"
for f in text-detection.onnx text-recognition.onnx; do
  if [ -f "$OCR_DIR/$f" ]; then echo "exists: $OCR_DIR/$f"; continue; fi
  echo "downloading $f..."
  curl -fL -o "$OCR_DIR/$f" "$BASE/$f"
done
echo "OCR models ready in $OCR_DIR"
echo "Set KINDRIVE_OCR_MODELS=$OCR_DIR before launching KinDrive with the OCR build."