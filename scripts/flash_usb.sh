#!/usr/bin/env bash
# Flash a USB drive as a KinDrive portable unit (Linux/macOS).
# Usage: ./flash_usb.sh /dev/sdX   (ERASES the device)
set -euo pipefail
DEV="${1:?usage: flash_usb.sh /dev/sdX}"
if [ ! -b "$DEV" ]; then echo "Not a block device: $DEV"; exit 1; fi
read -r -p "This will ERASE $DEV. Type YES to continue: " CONFIRM
[ "$CONFIRM" = "YES" ] || { echo "Aborted."; exit 1; }
ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
# Format as exFAT (requires mkfs.exfat)
sudo mkfs.exfat -n KinDrive "${DEV}1" 2>/dev/null || sudo mkfs.exfat -n KinDrive "$DEV"
MNT="/mnt/kindrive_flash"
sudo mkdir -p "$MNT"
sudo mount "${DEV}1" "$MNT" 2>/dev/null || sudo mount "$DEV" "$MNT"
sudo mkdir -p "$MNT/KinDrive"
KROOT="$MNT/KinDrive"
for d in launchers runtime models engine memory projects tools cache config logs backups scripts docs; do
  sudo mkdir -p "$KROOT/$d"
done
if [ -x "$ROOT_DIR/target/release/kindrive" ]; then
  sudo cp "$ROOT_DIR/target/release/kindrive" "$KROOT/runtime/kindrive"
  sudo chmod +x "$KROOT/runtime/kindrive"
fi
sudo cp -r "$ROOT_DIR/launchers" "$KROOT/"
sudo cp -r "$ROOT_DIR/scripts" "$KROOT/"
[ -f "$ROOT_DIR/README.md" ] && sudo cp "$ROOT_DIR/README.md" "$KROOT/"
sudo "$KROOT/runtime/kindrive" init --root "$KROOT" || true
sudo umount "$MNT"
echo "KinDrive flashed to $DEV"