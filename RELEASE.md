## OpenPad

Trackpad edges as volume and brightness dials. Slide the left or right edge of
your MacBook trackpad for volume; slide the top or bottom edge for brightness.
With headphones, the left edge drives the left channel and the right edge the
right channel. Gestures only ever start inside the edge margins — normal
trackpad use is never intercepted.

### Assets

- `@open.pad/workspace-macos-arm64.dmg` — macOS Apple Silicon, macOS 14 or newer.
- `@open.pad/workspace-macos-x86_64.dmg` — macOS Intel, macOS 14 or newer.

  Open the dmg, move `OpenPad.app` to `/Applications`. Early builds are
  unsigned: right-click → Open on first launch.
- `@open.pad/workspace-windows-x86_64.exe` — Windows x86_64 **preview, control-only**.
  Volume/brightness control is implemented, but trackpad capture is not:
  precision touchpads never expose raw contacts to user-mode Windows apps,
  so gestures do not work yet — see `docs/13-research-appendix.md` for the
  driver project that would change that. Shipped so the build is verifiable,
  not because it is useful yet.
- `*.sha256` — checksums for verification.
