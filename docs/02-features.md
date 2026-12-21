# 02 — Features

## Edge gesture model

The trackpad surface is a normalized unit square `(x, y) ∈ [0,1]²`, origin at
the bottom-left hardware corner.

```
        ┌───────── brightness (top) ─────────┐
        │                                    │
  volume│                                    │volume
  (left)│          normal cursor zone        │(right)
        │                                    │
        └──────── brightness (bottom) ───────┘
```

- **Edge margin** (default 12% of width/height, configurable 5–30%): a touch
  that *begins* inside the margin is a candidate edge gesture.
- A touch beginning in the central zone is never a gesture, even if it later
  travels into an edge.
- **Activation**: dragging along the edge axis while the touch started in a
  margin. The dial axis follows the edge orientation — volume edges are
  vertical strips, brightness edges horizontal strips:
  - Volume (left/right edges): dragging up increases, down decreases.
  - Brightness (top/bottom edges): dragging right increases, left decreases.
  - Both directions are invertible in config.
  - Adjustment per full-edge-length drag defaults to the full parameter range
    (configurable sensitivity multiplier 0.25×–4×).
- **Exclusivity**: while an edge gesture is active, all other contacts are
  ignored for gesture purposes. The gesture ends when its contact lifts.
- **Cancellation**: if the contact leaves the margin by more than twice the
  margin width, the gesture still continues — the edge is a starting
  condition, not a cage.

## Volume edges (left/right)

- Default output: master volume of the current output device.
- Headphone output: the left edge adjusts the **left channel**, the right
  edge the **right channel**, enabling quick balance corrections.
- Headphone detection is best-effort (transport/name heuristics); a config
  override forces master or per-channel behavior.

## Brightness edges (top/bottom)

- Built-in display brightness through DisplayServices.
- Both horizontal edges adjust brightness identically — the left/right split
  exists only for volume, matching the stereo channel mental model.

## Menu bar readout

Two adjacent status items mirror macOS's own Control Center modules: the
native `speaker.wave.2.fill` icon with the live volume percentage and the
native `sun.max.fill` icon with the live brightness percentage — the exact
SF Symbols the system itself uses, rendered as template images so they tint
flat white/black with the menu bar theme. Titles update in the same
iteration the worker applies an adjustment, so a glance upward while
sliding shows exactly where both dials sit; either menu offers Open/Quit.

## Background operation

OpenPad is a menu-bar utility: it runs in accessory mode, so it never takes
a Dock slot or a Cmd-Tab position. Closing the config window does not quit
the app — capture keeps running and the tray stays live, the window's GPU
memory is released, and the window reopens from the tray menu (or by
launching the app again).

## Config screen (single screen)

Everything on one Linear-style dark screen:

1. **Trackpad visual** — scaled rounded rectangle with edge zones tinted by
   function (volume: accent left/right, brightness: accent top/bottom),
   live touch dots while gestures run, and margin lines that move as the
   margin slider changes.
2. **Master enable** — one switch for the listener.
3. **Per-feature toggles** — volume edges, brightness edges, per-channel
   mode (auto/on/off), invert direction.
4. **Sliders** — edge margin, sensitivity.
5. **Status** — capture state, output device name, headphone detection
   result, last gesture, error surfaces.
