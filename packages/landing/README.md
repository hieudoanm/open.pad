# @open.pad/landing

The OpenPad landing page — Next.js static export, Tailwind CSS v4, DaisyUI 5.
Deployed to GitHub Pages at <https://hieudoanm.github.io/open.pad/>.

## Develop

```bash
pnpm install
pnpm dev          # local dev server
pnpm build        # static export → out/
pnpm format       # prettier
pnpm lint && pnpm typecheck
```

`pnpm e2e:screenshots` serves the built export locally and captures
`screenshots/` (home, download section, full page) with headless Chromium.

## Design

Single page, flat and monochrome: black/white neutrals with a single accent —
blue in the light theme, red in the dark theme (`open-pad-light`/`open-pad-dark`
in `src/app/globals.css`). Fully rounded buttons, no shadows, no outline
buttons. Theme toggle persists to `localStorage` and is applied before first
paint by an inline script.

Downloads are served from GitHub Releases (`@open.pad/workspace-macos-arm64.dmg`,
`@open.pad/workspace-macos-x86_64.dmg`); nothing binary lives in this package.
