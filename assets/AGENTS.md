# assets

Flat, minimal brand assets for OpenPad — family convention: light rounded
badge with a dark phosphor glyph.

- `branding/svg/` — canonical vector sources (`logo.svg`, `favicon.svg`,
  `og.svg`, `square.svg`); the mark is the real `PiHandSwipeLeft` phosphor
  path extracted from `react-icons/pi` in dark ink `#0A0A0A` on a white
  rounded badge.
- `branding/png/` — raster renders; regenerate with
  `branding/svg-to-png.sh` and sync with `branding/sync-assets.sh`.
- `OpenPad.icns` / `OpenPad.iconset` — macOS icon bundle regenerated from
  `logo.svg` via rsvg-convert + iconutil; after regenerating, rerun
  `scripts/package-app.sh` so the app bundle picks it up.

In-app zone colors (blue volume `#3B82F6`, red brightness `#EB5757`) live in
the app theme, not in the brand mark.
