#!/usr/bin/env bash
# Build OpenPad from source and install into /Applications (or ~/Applications).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
"$ROOT/scripts/package-app.sh"

DEST="/Applications"
if [ ! -w "$DEST" ]; then
  DEST="$HOME/Applications"
  mkdir -p "$DEST"
fi
rm -rf "$DEST/OpenPad.app"
cp -R "$ROOT/target/dist/OpenPad.app" "$DEST/OpenPad.app"
xattr -dr com.apple.quarantine "$DEST/OpenPad.app" 2>/dev/null || true
echo "Installed $DEST/OpenPad.app"
