# 04 — Architecture

## Shape

```text
┌────────────────────────────────────────────────────┐
│ OpenPad.app (single binary, Rune window)           │
│                                                    │
│  Config UI thread (main)                           │
│  ├─ Rune screen: visual, toggles, sliders, status  │
│  └─ persists config atomically on change           │
│                                                    │
│  Engine (pure Rust, platform-independent)          │
│  ├─ edge hit-testing and gesture state machine     │
│  ├─ displacement → adjustment curve                │
│  └─ unit-tested with synthetic touch streams       │
│                                                    │
│  Platform layer (trait, per-OS implementations)    │
│  ├─ macOS:                                         │
│  │   ├─ capture: MultitouchSupport private fw      │
│  │   ├─ volume: CoreAudio HAL (master + per-ch)    │
│  │   ├─ brightness: DisplayServices private fw     │
│  │   └─ output info: CoreAudio device enumeration  │
│  └─ windows: control implemented, capture a driver project  │
└────────────────────────────────────────────────────┘
```

## Threading

| Thread | Role |
| --- | --- |
| Main | Rune/rune-kit UI, config persistence |
| MT callback threads (system-owned) | receive contact frames; copy normalized contacts into a per-device slot and forward the cross-device union over mpsc — no allocation-heavy work, never call audio/display APIs |
| Engine worker | consumes contact frames, runs the state machine, dispatches volume/brightness adjustments, drives the HUD overlay directly, emits status events for the UI |

## Frame pipeline (smoothness rules)

- Devices stream independently; each frame replaces its device's entry in a
  shared slot map and the union is forwarded, so an idle second device never
  ends a gesture on the first. Contact ids are namespaced per device.
- The worker always acts on the newest frame: queued frames with the same
  contact-id signature collapse into the latest one (the engine computes
  absolute targets, so intermediate positions are redundant), while frames
  whose signature changed are never coalesced away — a lift or new touch is
  a gesture boundary.
- Writes dedupe: re-applying a target within 0.2% of the last applied value
  is skipped, so a held finger costs no system round-trips.
- Headphone detection is cached and refreshed on a slow timer; nothing
  queries CoreAudio per frame.
- The HUD bezel is driven straight from the worker through the overlay's
  cross-thread handle (`update_urgent` + `show`) in the same iteration as
  the adjustment itself — it does not depend on the main window's poll
  loop, which sleeps while idle. No palm filtering: the framework reports
  contacts as unclassified exactly at touch-down and during light edge
  slides, so filtering them discards genuine gestures.

## Why capture callbacks must stay trivial

MultitouchSupport delivers frames on its own runloop-backed threads. Blocking
or allocating heavily there drops frames system-wide. The callback copies the
small contact array into a channel send and returns; everything else happens
on the engine worker.

## Failure isolation

- Capture failure → engine reports `CaptureUnavailable(reason)`; UI shows
  it; volume/brightness control continues to work for manual testing.
- Control failure (audio/display) → per-adjustment errors are rate-limited
  into status events; the engine never panics on FFI errors.
- FFI boundaries validate every value (NaN, out-of-range) before use.

## Windows path (summary — details in research appendix)

Windows does not expose raw precision-touchpad contacts to userland. The
realistic paths are a KMDF filter driver or interceptions of HID reports —
both large, signable-driver projects. v1 ships the config app + engine
cross-platform-ready with capture/control stubs, and the roadmap tracks the
driver work separately.
