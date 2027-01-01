# packages/apps/cross — OpenPad desktop app

`@open.pad/workspace` — trackpad edges as volume and brightness dials. Single-binary Rust
app: pure gesture engine + macOS platform FFI + worker thread + Rune/rune-kit
config UI. See `rune/AGENTS.md` and the repo-root `AGENTS.md` for details.

## Layout

- `rune/` (`@open.pad/workspace`):
  - `src/engine.rs` — pure gesture engine: contact frames in, adjustment
    events out; no FFI/threads/OS; fully unit-tested
  - `src/config.rs` — config model + atomic persistence in
    `~/Library/Application Support/@open.pad/workspace/config.json`
  - `src/platform/` — `Capture`/`Control` traits; `macos.rs` FFI,
    `stub.rs` non-macOS fallback
  - `src/worker/` + `src/theme.rs`/`src/view.rs` — worker thread, Linear
    theme UI
  - Standalone crate, own `Cargo.lock`, git-pinned Rune/rune-kit

## Commands

Run inside `rune/`:

```bash
cargo run                          # the app
cargo test                         # engine tests (pure, no hardware)
OPENPAD_SELF_CHECK=1 cargo run     # FFI validation — probes volume/brightness ±2%, restores
cargo clippy --all-targets -- -D warnings
```

## Conventions

- The gesture engine stays pure and platform-independent; platform specifics
  live behind the `Capture`/`Control` traits.
- UI/worker decoupling: worker owns capture+control and reports `UiEvent`s;
  config changes go back through `WorkerCommand::SetConfig`.
- Zone geometry: normalized pad coords, `y` grows upward; corner zones
  resolve to nearest edge, ties prefer volume.
