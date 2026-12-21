# 10 — Implementation plan

## Milestones

### M1 — Scaffold and docs (done first)

Repo layout, workspace files, docs series, CI skeleton.

### M2 — Engine core

Pure Rust gesture state machine + config model + full unit test suite.
No platform dependencies; must compile for macOS/Linux/Windows.

### M3 — macOS platform layer

- capture: MultitouchSupport FFI, device enumeration, callback → channel
- control: CoreAudio master/per-channel volume, output info
- brightness: DisplayServices get/set
- runtime validation of struct offsets and value sanity

### M4 — Config app

Rune single screen per docs/07: trackpad visual, controls, status, atomic
config persistence. Engine worker thread wired end-to-end.

### M5 — Packaging and distribution

`.app` bundle, ad-hoc signature, zip, install scripts, landing page with
macOS + Windows download actions, release workflow.

### M6 — Windows track (roadmap)

Config app runs; capture/control stubs report honest "not yet supported".
Driver research tracked in docs/13 — no promises in v1 UI.

## Sequencing notes

- M2 before M3 strictly: the engine must not be shaped by FFI accidents.
- M3 capture is the risk; if MultitouchSupport ABI shifted on a future
  macOS, the runtime sanity checks must fail loudly in the status pane —
  build the validation before the polish.
