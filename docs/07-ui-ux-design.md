# 07 — UI/UX design

## Design language

Linear-inspired: dark-first, near-black backgrounds, hairline borders, one
indigo accent, compact type, generous negative space. No gradients, no
shadows beyond subtle window depth, no skeuomorphism. The app has exactly one
screen — depth comes from the live visualization, not navigation.

## Palette (dark default)

| Token | Value | Use |
| --- | --- | --- |
| bg | `#08090A` | window |
| panel | `#101112` | cards, sidebar-equivalent zones |
| raised | `#17181B` | interactive surfaces |
| border | `#26282C` | hairlines |
| text | `#F7F8F8` | primary |
| text-dim | `#8A8F98` | secondary |
| text-faint | `#62666D` | hints |
| accent | `#5E6AD2` | controls, interactive chrome |
| accent-soft | `#828FFF` | highlights |
| volume-zone | `#3B82F6` | volume touch areas — edges, zone labels |
| brightness-zone | `#EB5757` | brightness touch areas — edges, zone labels |
| danger | `#EB5757` | errors (shares the warm red of brightness) |

A light theme mirrors the same structure (white bg, gray-100 panels) behind
a toggle.

## Layout (single screen)

```text
┌──────────────────────────────────────────────────────┐
│ ◆ OpenPad                              ● Listening   │
│ Trackpad edges as volume & brightness dials          │
│                                                      │
│ ┌─────────────────────────────┐  ┌─────────────────┐ │
│ │                             │  │ Master enable ○ │ │
│ │        TRACKPAD VISUAL      │  │ Volume edges  ● │ │
│ │   edge zones tinted, live   │  │ Brightness    ● │ │
│ │   touch dots, margin lines  │  │                 │ │
│ │                             │  │ Edge margin ─○─ │ │
│ │                             │  │ Sensitivity ─○─ │ │
│ │                             │  │ Invert      ○   │ │
│ │                             │  │ Channels: Auto▾ │ │
│ └─────────────────────────────┘  │                 │ │
│                                  │ Status          │ │
│                                  │ output: …       │ │
│                                  │ last gesture: … │ │
│                                  └─────────────────┘ │
└──────────────────────────────────────────────────────┘
```

## Trackpad visual

- Aspect ratio matches Apple Magic Trackpad proportions (~1.45:1).
- Volume edges tinted in cool blue, brightness edges in warm red, alpha
  ~30% at rest, brightening while a gesture is active on that edge. The live
  touch dot takes the zone color of the edge driving the gesture.
- Margin boundary lines redraw live as the margin slider moves — cause and
  effect are visible before the user ever touches the pad.
- Live contacts render as soft dots at normalized positions whenever frames
  arrive, giving immediate "is capture working" feedback.

## Menu bar readout

- Two adjacent menu-bar status items carry live percentages: a native
  `speaker.wave.2.fill` icon with `<volume>%` and a native `sun.max.fill`
  icon with `<brightness>%` — template bitmaps of the same SF Symbols macOS
  itself uses, flat monochrome with the menu bar theme.
- The title updates in the same worker iteration that applies an
  adjustment, so the readout never lags the system response.
- The app runs as an accessory — no Dock icon, no Cmd-Tab entry — and
  closing the window keeps capture alive; the tray menu offers Open/Quit.
- The macOS system bezel is drawn inside WindowServer where nothing
  external can reach it, so feedback lives in the menu bar rather than in a
  custom overlay.

## Interaction details

- Toggles and sliders apply instantly; config persists on every change
  (atomic write, debounced 200 ms).
- No save/cancel buttons — the screen is the truth.
- Error states replace the status section contents with the failure and a
  concrete next step.
