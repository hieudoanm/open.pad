#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DIST="$ROOT/target/dist"

cd "$ROOT"

# One DMG per architecture: Apple Silicon (arm64) and Intel (x86_64).
ARCHES=(arm64 x86_64)
triple_for() {
  case "$1" in
    arm64) echo "aarch64-apple-darwin" ;;
    x86_64) echo "x86_64-apple-darwin" ;;
  esac
}

for ARCH in "${ARCHES[@]}"; do
  TRIPLE="$(triple_for "$ARCH")"
  APP="$DIST/stage-$ARCH/OpenPad.app"
  DMG="$DIST/@open.pad/workspace-macos-$ARCH.dmg"

  rustup target add "$TRIPLE"
  cargo build --release -p @open.pad/workspace --target "$TRIPLE"

  rm -rf "$APP" "$DMG" "$DMG.sha256" "$DIST/dmg-staging-$ARCH"
  mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
  cp "$ROOT/target/$TRIPLE/release/@open.pad/workspace" "$APP/Contents/MacOS/OpenPad"
  cp "$ROOT/assets/OpenPad.icns" "$APP/Contents/Resources/OpenPad.icns"
  chmod +x "$APP/Contents/MacOS/OpenPad"

cat > "$APP/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleDevelopmentRegion</key><string>en</string>
  <key>CFBundleDisplayName</key><string>OpenPad</string>
  <key>CFBundleExecutable</key><string>OpenPad</string>
  <key>CFBundleIdentifier</key><string>com.@open.pad/workspace.app</string>
  <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
  <key>CFBundleIconFile</key><string>OpenPad</string>
  <key>CFBundleName</key><string>OpenPad</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>0.0.1</string>
  <key>CFBundleVersion</key><string>1</string>
  <key>LSMinimumSystemVersion</key><string>14.0</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSPrincipalClass</key><string>NSApplication</string>
</dict>
</plist>
PLIST
printf 'APPL????' > "$APP/Contents/PkgInfo"

codesign --force --sign - "$APP"

  # DMG: the app plus an /Applications symlink for drag-install, compressed UDZO.
  STAGING="$DIST/dmg-staging-$ARCH"
  mkdir -p "$STAGING"
  cp -R "$APP" "$STAGING/OpenPad.app"
  ln -sf /Applications "$STAGING/Applications"
  hdiutil create \
    -volname "OpenPad" \
    -srcfolder "$STAGING" \
    -ov -format UDZO \
    "$DMG"
  rm -rf "$STAGING"
  shasum -a 256 "$DMG" | sed "s|$DIST/||" > "$DMG.sha256"

  echo "Wrote $APP"
  echo "Wrote $DMG"
done

# Native-arch .app at the legacy path for install-local.sh
NATIVE_ARCH="$(uname -m)"
[ "$NATIVE_ARCH" = "arm64" ] || NATIVE_ARCH="x86_64"
rm -rf "$DIST/OpenPad.app"
cp -R "$DIST/stage-$NATIVE_ARCH/OpenPad.app" "$DIST/OpenPad.app"
echo "Wrote $DIST/OpenPad.app ($NATIVE_ARCH, for install-local)"
