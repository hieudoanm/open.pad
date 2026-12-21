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
| volume-zone | `#3B82F6` | volume touch areas — edges, HUD chiclets |
| brightness-zone | `#EB5757` | brightness touch areas — edges, HUD chiclets |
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

## On-screen HUD

- While a slide adjusts volume or brightness, a bezel capsule appears
  bottom-center of the display: parameter label plus a 16-chiclet meter.
- The chiclet fill and label use the zone color of the touch area in use —
  blue for volume (per-channel included), red for brightness — so the bezel
  reads as an extension of the zone under the finger.
- Click-through, never focused, floating above status items, excluded from
  screen capture; auto-hides about a second after the slide ends. macOS 26+
  draws the system bezel inside WindowServer where nothing external can
  reach it, so OpenPad draws its own overlay rather than imitating through
  private API.

## Interaction details

- Toggles and sliders apply instantly; config persists on every change
  (atomic write, debounced 200 ms).
- No save/cancel buttons — the screen is the truth.
- Error states replace the status section contents with the failure and a
  concrete next step.
