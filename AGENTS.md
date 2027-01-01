# AGENTS.md — open.pad

OpenPad: trackpad edges as volume and brightness dials. Rust workspace + pnpm
workspace, MIT.

## Layout

| Path | What it is |
| --- | --- |
| `packages/apps/cross/rune` | `@open.pad/workspace` crate — gesture engine (pure, tested), macOS platform FFI (`multitouch` crate + hand-rolled CoreAudio/DisplayServices externs), worker thread, Rune/rune-kit UI |
| `packages/landing` | Next.js 16 static export → GitHub Pages (`basePath` env-driven) |
| `docs/` | numbered design series, indexed by `docs/README.md` |
| `assets/` | branding: `branding/svg/` canonical sources (phosphor glyph, light bg + dark mark), generated `branding/png/`, `OpenPad.icns` |
| `scripts/` | `package-app.sh` (release build + `.app` + zip + checksum + copy into landing downloads), `install-local.sh`, `install.sh` (curl-install), `release.sh` (gh release) |

## Commands

```sh
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
OPENPAD_SELF_CHECK=1 cargo run -p @open.pad/workspace   # FFI validation: probes volume/brightness ±2%, restores
./scripts/package-app.sh                    # full release packaging
pnpm install                                # also installs husky hooks
pnpm --filter @open.pad/landing build         # landing static export
cd packages/landing && pnpm e2e:screenshots  # headless-chromium captures → screenshots/ (build first)
```

## Conventions

- **UI is Rune + rune-kit** (git-pinned rev, features `shell-layout` + `table`),
  Linear-inspired theme in `src/theme.rs` — accent `#5e6ad2`, dark bg `#08090a`.
  Never reintroduce egui/eframe.
- The gesture engine (`engine.rs`) is pure and platform-independent: contact
  frames in, adjustment events out. No FFI, threads, or OS calls in the engine.
- Platform specifics live in `platform/` behind the `Capture`/`Control` traits;
  `stub.rs` is the non-macOS fallback so the crate stays cross-compileable.
- UI/worker decoupling: the worker thread owns capture+control and reports
  through `UiEvent` channels; the UI drains them in `poll`. Config changes go
  back through `WorkerCommand::SetConfig`; persistence is atomic (temp+rename).
- Zone geometry: normalized pad coords, `y` grows upward — pad top is `y > 1 -
  margin`, bottom is `y < margin`. Corners resolve to nearest edge, ties prefer
  volume edges.
- Pin dependency versions (`=` in the crate manifest); prefer versions
  published >7 days ago.
- Update `README.md` and `docs/` when behaviour changes.
- No Devin attribution in commits. Conventional Commits enforced by commitlint.

## Validation

`cargo test --workspace` + clippy `-D warnings` + `cargo fmt --check` green;
`OPENPAD_SELF_CHECK=1` passes 0 failed; `./scripts/package-app.sh` produces a
signed (adhoc) `.app` and zip; landing `pnpm build` passes.
