# packages/apps/cross/rune — the OpenPad app

Single-binary Rust app: pure gesture engine + macOS platform FFI + worker +
Rune/rune-kit config UI. See the repo-root `AGENTS.md` for workspace
conventions.

## Commands

```sh
cargo run                          # the app
cargo test                         # engine tests (pure, no hardware)
cargo clippy --all-targets -- -D warnings
OPENPAD_SELF_CHECK=1 cargo run     # FFI validation — probes volume/brightness ±2% and restores
```

## Structure

- `src/engine.rs` — pure gesture engine: contact frames in, adjustment events
  out. No FFI/threads/OS. Fully unit-tested.
- `src/config.rs` — config model + atomic persistence (temp+rename) in
  `~/Library/Application Support/@open.pad/workspace/config.json`.
- `src/platform/` — `Capture`/`Control` traits; `macos.rs` uses the
  `multitouch` crate for raw contacts plus hand-rolled CoreAudio /
  DisplayServices externs; `stub.rs` keeps other platforms compileable.
- `src/worker.rs` — worker thread: capture → engine → control; reports
  `UiEvent`s over a channel, accepts `WorkerCommand::SetConfig`.
- `src/state.rs` — UI state; drains worker events in `poll`.
- `src/theme.rs` — Linear palette through rune-kit (`#5e6ad2` accent,
  `#08090a` dark bg). Do not reintroduce egui.
- `src/view.rs` — the one config screen: live trackpad canvas (edge zones,
  touch dots), controls, status. Rune `Shape`/`canvas` for the visual.

## Conventions

- The dock icon only appears when running from the `.app` bundle — a bare
  `cargo run` binary has no bundle, so macOS shows a generic icon. Use
  `./scripts/install-local.sh` + launch `/Applications/OpenPad.app` when the
  real icon matters.

- Zone geometry: normalized pad coords, `y` grows upward — pad top is
  `y > 1 - margin`. Corners resolve to nearest edge, ties prefer volume.
- The UI never blocks on FFI: control writes happen on the worker thread.
- Config edits apply live (worker channel) and persist atomically — sliders
  persist on release (`done`), toggles/segments immediately.
- Rune views are synchronous and single-threaded — never capture `State`
  into the worker; communicate through the channels only.
