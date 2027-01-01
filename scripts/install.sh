#!/usr/bin/env bash
# Install the latest OpenPad release for macOS: download, verify, install.
set -euo pipefail

REPO="hieudoanm/open.pad"
case "$(uname -m)" in
  arm64) ARCH="arm64" ;;
  x86_64) ARCH="x86_64" ;;
  *) echo "unsupported architecture: $(uname -m)" >&2; exit 1 ;;
esac
ASSET="@open.pad/workspace-macos-$ARCH.dmg"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

echo "Downloading latest release…"
curl -fsSL "https://github.com/$REPO/releases/latest/download/$ASSET" -o "$TMP/$ASSET"
curl -fsSL "https://github.com/$REPO/releases/latest/download/$ASSET.sha256" -o "$TMP/$ASSET.sha256"

echo "Verifying checksum…"
expected="$(awk '{print $1}' "$TMP/$ASSET.sha256")"
actual="$(shasum -a 256 "$TMP/$ASSET" | awk '{print $1}')"
if [ "$expected" != "$actual" ]; then
  echo "checksum mismatch: expected $expected, got $actual" >&2
  exit 1
fi

echo "Mounting dmg…"
hdiutil attach "$TMP/$ASSET" -mountpoint "$TMP/mnt" -nobrowse -quiet
DEST="/Applications"
if [ ! -w "$DEST" ]; then
  DEST="$HOME/Applications"
  mkdir -p "$DEST"
fi
rm -rf "$DEST/OpenPad.app"
cp -R "$TMP/mnt/OpenPad.app" "$DEST/OpenPad.app"
hdiutil detach "$TMP/mnt" -quiet
xattr -dr com.apple.quarantine "$DEST/OpenPad.app" 2>/dev/null || true
echo "Installed $DEST/OpenPad.app"
echo "First launch: right-click → Open (early unsigned build)."
