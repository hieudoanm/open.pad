# OpenPad

[![CI / Desktop](https://github.com/hieudoanm/open.pad/actions/workflows/ci-desktop-rune.yaml/badge.svg?branch=master)](https://github.com/hieudoanm/open.pad/actions/workflows/ci-desktop-rune.yaml?branch=master) [![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

**Your trackpad edges are volume and brightness dials.**

OpenPad turns the unused margins of your MacBook trackpad into four precision
controls — no keys, no menus, no looking away from what you're doing. Rest a
finger inside an edge and slide: the volume or brightness follows your finger
continuously, with live levels in the menu bar showing exactly where you are.
Normal cursor movement, clicks, and scrolls are never intercepted, because a
gesture can only ever *begin* inside the edge margins.

<p align="center">
  <img src="packages/apps/desktop/rune/screenshots/00-config.png" alt="OpenPad config — live trackpad visual, edge zones, controls" width="720" />
</p>

## Features

- **Four edge dials** — slide **up/down** along the left or right edge for
  **volume** (up = louder); slide **left/right** along the top or bottom edge
  for **brightness** (right = brighter). Direction is invertible.
- **Per-channel volume** — with headphones, the left edge drives the left
  channel and the right edge the right channel (Auto / Always / Never modes).
- **Menu bar readout** — two status items mirror macOS's own Control
  Center modules: the native speaker and sun SF Symbols with live volume
  and brightness percentages, updating in the same millisecond the system
  responds. OpenPad runs as a true background utility: no Dock icon,
  no Cmd-Tab entry, and closing the window never quits it — reopen the
  config from the tray menu whenever you need it.
- **Real-trackpad visual** — the config window draws the edge zones at your
  hardware's exact physical aspect ratio, queried live from the sensor, with
  live touch dots so you can watch capture working.
- **Gesture purity** — a touch only counts as a dial gesture if it *starts*
  inside the configurable edge margin (5–30%). Touches that begin in the
  middle — typing, cursor work, scrolling — are never interpreted.
- **Tunable** — edge margin width, sensitivity (0.25×–4×), per-edge enable
  toggles, invert direction, master pause switch. Settings persist instantly.
- **Native and private** — a single small binary written in Rust; capture via
  the multitouch framework, volume via CoreAudio, brightness via display
  services. No network, no telemetry, no accounts, no background daemon
  beyond the app itself.
- **Linear-styled config UI** — one honest screen built with
  [Rune](https://github.com/anomalyco/rune): every setting, live capture
  status, the current output device, and the last action taken.

## Install

Download the dmg for your Mac from the
[**latest release**](https://github.com/hieudoanm/open.pad/releases/latest) —
`openpad-macos-arm64.dmg` (Apple Silicon) or `openpad-macos-x86_64.dmg`
(Intel) — open it, and drag **OpenPad** onto **Applications**.

**OpenPad is not signed with an Apple Developer certificate** (it's a free,
open-source project), so macOS Gatekeeper will warn on first launch. Either:

- **Right-click** the app → **Open** → **Open** in the dialog (once — macOS
  remembers), or
- remove the quarantine flag from the command line:

  ```sh
  xattr -d com.apple.quarantine /Applications/OpenPad.app
  ```

Or install entirely from the command line:

```sh
curl -fsSL https://raw.githubusercontent.com/hieudoanm/open.pad/master/scripts/install.sh | bash
```

Windows support is on the roadmap — the raw input layer needs driver-level
work, tracked in `docs/13-research-appendix.md`.

## Build from source

```sh
git clone https://github.com/hieudoanm/open.pad.git
cd open.pad
cargo test -p openpad
./scripts/install-local.sh    # builds, packages, installs to /Applications
```

## How it works

Raw trackpad contact frames stream into a pure-Rust gesture engine. A touch
is only a gesture if it *begins* inside the configurable edge margin; travel
along the edge then maps to continuous adjustment — vertical drags on the
left/right edges turn volume, horizontal drags on the top/bottom edges turn
brightness — with tunable sensitivity and invertible direction. Volume goes
through the CoreAudio hardware layer (master or per-channel), brightness
through the display services interface. Frames from multiple multitouch
devices are merged so an idle second device never interrupts a gesture, and
the worker drains to the newest frame each iteration so adjustments track
your finger at capture frame rate.

Design docs live in [`docs/`](docs/README.md).

## Layout

| Path | What it is |
| --- | --- |
| `packages/apps/desktop/rune` | the app: engine, macOS platform FFI, worker, Rune UI |
| `packages/landing` | Next.js static landing page → GitHub Pages |
| `docs/` | numbered design series (`00-overview` … `13-research-appendix`) |
| `assets/` | flat minimal branding, app icon sources |
| `scripts/` | `package-app.sh`, `install-local.sh`, `install.sh`, `release.sh` |

## Development

```sh
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
OPENPAD_SELF_CHECK=1 cargo run -p openpad    # platform validation (probes volume/brightness ±2% and restores)
pnpm install && pnpm build                    # landing page
```

Git hooks install via `pnpm install`: lint-staged on pre-commit, commitlint
(Conventional Commits) on commit-msg.
