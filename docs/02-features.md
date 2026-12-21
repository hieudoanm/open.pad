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

## On-screen HUD

While an edge gesture adjusts volume or brightness, a click-through bezel
appears bottom-center of the display: dark capsule, parameter label and a
16-chiclet live meter, auto-hiding about a second after the slide ends. The
native macOS bezel cannot be triggered by third parties on macOS 26+ (it is
drawn inside WindowServer), so OpenPad draws its own as a transparent overlay
window — floating above status items, never stealing focus, passing all
clicks through, and excluded from screen capture like the native one.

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
