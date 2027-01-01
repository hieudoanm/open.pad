# AGENTS.md — packages/landing

Next.js (App Router) static-export landing page + Tailwind CSS v4 + DaisyUI 5,
deployed to GitHub Pages at `https://hieudoanm.github.io/open.pad/` (project
site — `basePath: "/open.pad"` in production).

## Commands

```bash
pnpm install
pnpm dev                 # dev server
pnpm build               # static export → out/ (uploaded to Pages by CI)
pnpm lint                # eslint
pnpm typecheck           # tsc --noEmit
pnpm format              # prettier --write .
pnpm e2e:screenshots     # capture screenshots/ from the built out/ export
```

## Structure

- `src/app/layout.tsx` — metadata, the anti-FOUC theme script, globals.
- `src/app/page.tsx` — the whole single-page site: navbar, hero, features,
  how-it-works, download. Section anchors: `#features`, `#how-it-works`,
  `#download`.
- `src/components/theme-toggle.tsx` — stateless theme toggle: both icons are
  always rendered and CSS keyed off `html[data-theme]` picks the visible one, so
  there is no client state, no effect, no hydration mismatch.
- `src/app/globals.css` — Tailwind v4 import + the custom DaisyUI
  `open-pad-light`/`open-pad-dark` themes + smooth-scroll rules.
- `e2e/screenshots.mjs` — playwright capture of `out/` into `screenshots/`
  (strips the `/open.pad` basePath when serving locally).
- `public/` — branding synced from `assets/branding` (`logo.svg`, `og.png`, …).

## Conventions

- Keep `output: "export"` in `next.config.ts` — static HTML in `out/`, no server
  features.
- **Palette discipline**: black/white neutrals only; color is reserved for
  highlight — blue `#2563EB`-family primary in the light theme, red
  `#EF4444`-family primary in the dark theme. No purple anywhere. The trackpad
  visual's zones use the theme accent, not hardcoded blue/red.
- **Flat design**: `--depth: 0` in both themes — no shadows, no gradients.
  Buttons and fields are fully rounded (`--radius-field: 100rem`). Never use
  `btn-outline` — `btn-primary` for the main action, `btn-neutral` or
  `btn-ghost` for secondary.
- Themes are `open-pad-light` (default) and `open-pad-dark`; the toggle persists
  the choice in `localStorage` under `theme`, and the inline script in
  `layout.tsx` applies it before first paint.
- Download links point at GitHub release assets
  (`releases/latest/download/@open.pad/workspace-macos-{arm64,x86_64}.dmg`) — never commit
  binaries into `public/`.
- Icons: `react-icons/pi` (Phosphor) only.
- Formatting: prettier + prettier-plugin-tailwindcss (`.prettierrc.json`); run
  `pnpm format` before committing.

## Validation

`pnpm lint` + `pnpm typecheck` + `pnpm build` (static export must produce
`out/`). Visual changes: rebuild and run `pnpm e2e:screenshots`, then inspect
`screenshots/`.

<!-- BEGIN:nextjs-agent-rules -->

## This is NOT the Next.js you know

This version has breaking changes — APIs, conventions, and file structure may all differ from your training data. Read the relevant guide in `node_modules/next/dist/docs/` (resolved from this file's directory; in monorepos the `next` package may not be visible from the repo root) before writing any code. Heed deprecation notices.

This block is written and re-added by `next dev` — verify at `node_modules/next/dist/server/lib/generate-agent-files.js`. Removing it from a diff only re-creates the uncommitted change; committing it with your work keeps the tree clean.

<!-- END:nextjs-agent-rules -->

<!-- BEGIN:nextjs-agent-upgrade -->

## Next.js upgrade reminders

Upgrade reminders emitted by this project's installed Next.js CLI during `next dev` or `next build` are part of the `experimental.agentUpgrade` workflow. Follow these reminders' instructions while respecting user instructions declining upgrades.

<!-- END:nextjs-agent-upgrade -->
