# 11 — Deployment

## macOS package

- `scripts/package-app.sh` builds `--release`, assembles `OpenPad.app`
  (binary + icon + Info.plist), ad-hoc signs, and zips as
  `@open.pad/workspace-macos-{arm64,x86_64}.dmg` plus SHA256s.
- Unsigned/ad-hoc during early development: first launch requires
  right-click → Open; the landing page states this plainly.
- Signed + notarized distribution is planned once an Apple Developer
  certificate is available; the script structure already isolates the
  signing step.

## Install scripts

- `scripts/install-local.sh` — build from source and copy into
  `/Applications` (or `~/Applications` without admin).
- `scripts/install.sh` — download the latest release zip, verify SHA256,
  unzip, install, remove quarantine attribute if present.
- `scripts/release.sh` — version bump, package, checksums, GitHub release
  asset upload via `gh`.

## Landing

Static Next.js export in `packages/landing`, deployed to GitHub Pages.
Download actions point at release assets:

- macOS: `@open.pad/workspace-macos-arm64.dmg` (Apple Silicon), `@open.pad/workspace-macos-x86_64.dmg` (Intel)
- Windows: `@open.pad/workspace-windows-x86_64.zip` (roadmap track — the button links to
  the releases page until the first Windows build exists)

## Windows packaging (roadmap)

MSIX or zip + portable executable; driver signing requirements for the
capture path documented in docs/13 before any download is offered as
functional.
