#!/usr/bin/env bash
# Package OpenPad and publish a GitHub release with checksums.
# Usage: scripts/release.sh v0.1.0
set -euo pipefail

VERSION="${1:?usage: scripts/release.sh vX.Y.Z}"
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

"$ROOT/scripts/package-app.sh"

cd "$ROOT/target/dist"
gh release create "$VERSION" \
  openpad-macos-arm64.dmg openpad-macos-arm64.dmg.sha256 \
  openpad-macos-x86_64.dmg openpad-macos-x86_64.dmg.sha256 \
  --repo hieudoanm/open.pad \
  --title "OpenPad $VERSION" \
  --notes "Trackpad edges as volume and brightness dials. macOS Apple Silicon build — early, unsigned: right-click → Open on first launch."
echo "Published $VERSION"
