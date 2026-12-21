# Contributing to OpenPad

Thanks for contributing to OpenPad — trackpad edges as volume and brightness
dials.

## Product boundary

OpenPad is local-only and passive: it reads raw trackpad contacts and writes
volume/brightness settings — nothing else. It must never intercept keystrokes,
observe screen contents, hijack normal cursor movement, or phone home. Do not
add telemetry, accounts, or network calls without an explicit design
discussion.

## Repository layout

- `packages/apps/desktop/rune/` — the Rust app: pure gesture engine
  (`engine.rs`), macOS platform FFI (`platform/`), worker thread, Rune/rune-kit
  config UI. See its `AGENTS.md`.
- `packages/landing/` — Next.js static landing page → GitHub Pages.
- `docs/` — numbered design series (`00-overview` … `13-research-appendix`).
- `assets/` — flat minimal branding and app icon sources.
- `scripts/` — packaging, install, and release scripts.

## Setup

```bash
git clone https://github.com/hieudoanm/open.pad.git
cd open.pad
pnpm install        # installs husky hooks (lint-staged + commitlint)
```

Prerequisites: Rust stable (edition 2024) and, for the landing page, Node per
`.nvmrc` with pnpm 12.

## Checks

Before opening a PR:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cd packages/landing && pnpm lint && pnpm typecheck && pnpm build
```

Commits follow Conventional Commits (commitlint enforced on commit-msg).

## Conventions

- The gesture engine stays pure: contact frames in, adjustment events out. No
  FFI, threads, or OS calls in `engine.rs`.
- Platform specifics live in `src/platform/` behind the `Capture`/`Control`
  traits; the non-macOS `stub.rs` keeps the crate cross-compileable.
- The UI is Rune + rune-kit with the Linear theme in `src/theme.rs`. Do not
  reintroduce egui/eframe.
- Pin dependency versions (`=` in the crate manifest); prefer versions
  published more than 7 days ago.
- Update `README.md` and `docs/` when behaviour changes.
