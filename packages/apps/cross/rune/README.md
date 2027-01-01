# OpenPad (Rune)

Native Rust desktop app: trackpad edges as volume and brightness dials, built
with Rune and rune-kit — no browser/webview shell. Linear-inspired minimalist
visual style; the entire app is one config screen.

![the config screen](screenshots/00-config.png)

## Run

```bash
cd packages/apps/cross/rune
cargo run
```

Raw contact capture needs no special permissions on macOS, but the first
launch of an unsigned build requires right-click → Open.

Validate the platform layer (probes volume/brightness ±2% and restores):

```bash
OPENPAD_SELF_CHECK=1 cargo run
```

## Features

- Left/right trackpad edges adjust volume — continuously, like a dial.
- Top/bottom edges adjust display brightness.
- Headphone-aware per-channel volume: left edge drives the left channel,
  right edge the right channel (Auto/Always/Never).
- Gestures start only inside the configurable edge margin — center-born
  touches never activate, so normal trackpad use is untouched.
- Live trackpad visual: edge zones light up during gestures, contacts render
  as dots in real time.
- Tunable edge margin, sensitivity, invertible direction; config persists
  atomically to `~/Library/Application Support/@open.pad/workspace/config.json`.

## Layout

| File | What it is |
| --- | --- |
| `src/engine.rs` | pure gesture engine — contact frames in, adjustment events out; fully unit-tested |
| `src/config.rs` | config model + atomic persistence |
| `src/platform/` | `Capture`/`Control` traits; macOS FFI + cross-platform stub |
| `src/worker.rs` | worker thread wiring capture → engine → control |
| `src/state.rs` | UI state, worker event draining |
| `src/theme.rs` | Linear palette through rune-kit |
| `src/view.rs` | the single config screen |
| `screenshots/` | captured UI states |

See `AGENTS.md` for conventions and the repo-root `docs/` for the design
series.
