# 00 — Overview

## Vision

OpenPad turns the edges of the MacBook trackpad into physical-feeling control
surfaces. Sliding a finger along the **left or right edge** adjusts volume;
sliding along the **top or bottom edge** adjusts display brightness. With
headphones, the left edge drives the left channel and the right edge the right
channel, so balance corrections become a gesture instead of a settings hunt.

The interaction is continuous, invisible, and instant — no keyboard modifiers,
no menu bar clicking, no Control Center. It behaves like the volume and
brightness knobs laptops never had.

## Product principles

1. **Hardware feel, software implementation.** The gesture should feel like a
   physical dial: immediate response, fine-grained control, no visible UI
   required during use.
2. **Low overhead, always.** The listener runs permanently. It must use
   negligible CPU when idle and only wake on actual trackpad contact.
3. **Deliberate activation.** Gestures start only inside configurable edge
   margins, so normal cursor use is never hijacked. Palm rejection and
   multi-touch discipline are requirements, not extras.
4. **One honest config screen.** Everything the user can tune lives in a
   single Linear-style screen with a live visual of the trackpad and edges.
5. **Portable core, honest platform layer.** The gesture engine is pure,
   testable Rust. OS-specific capture and control APIs are isolated behind a
   small platform trait.
6. **No silent failure.** If permissions, capture, or output control fail, the
   user finds out in the config screen — not by gestures silently doing
   nothing.

## Target users

| Persona                | Need                                             | Pain today                                                     |
| ---------------------- | ------------------------------------------------ | -------------------------------------------------------------- |
| Media consumer         | Adjust volume/brightness without looking         | Fn keys are modal on modern macOS; Control Center takes clicks |
| Headphone listener     | Fix channel imbalance quickly                    | Balance slider buried in Accessibility settings                |
| Power user             | Replace utility-app sprawl with one focused tool | BetterTouchTool-class tools are heavy and general-purpose      |
| Ergonomics-minded user | Reduce keyboard reaching during long sessions    | Brightness keys require hand migration                         |

## Scope

### In scope for v1

- macOS trackpad edge gestures: left/right edges → volume, top/bottom →
  brightness, continuous drag adjustment.
- Per-channel volume when headphones are in use (left edge → left channel,
  right edge → right channel); manual override for speakers.
- Single-screen Rune config app: live trackpad visual, enable toggles per
  feature, edge margin and sensitivity sliders, direction inversion.
- Background listener embedded in the app; optional daemon mode.
- macOS packaging: signed-adhoc `.app`, zip download, install scripts.

### Out of scope for v1

- Windows/Linux gesture capture (see [13](13-research-appendix.md) — Windows
  precision touchpad raw input is architecturally constrained; the landing
  page exposes the Windows track as a roadmap item).
- Gesture customization beyond edges (corners, multi-finger chords).
- OSD overlay UI (the system HUD already shows volume/brightness).
- Menu bar / tray resident UI.

## Success metrics

- Gesture-to-system-response latency under 50 ms perceived.
- Zero false activations during 30 minutes of normal cursor use in testing.
- Idle CPU usage below 0.5% on Apple Silicon.
- Config covers every behavior: no hidden defaults.
