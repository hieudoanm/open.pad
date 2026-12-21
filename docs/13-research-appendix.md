# 13 — Research appendix

## Trackpad internals on macOS

### MultitouchSupport.framework

Private framework at `/System/Library/PrivateFrameworks`. In use since 2009
by open-source projects (Touché, BetterTouchTool-class apps, multitouch
demos) with a stable ABI:

```
MTDeviceCreateList() -> CFArray of MTDeviceRef
MTRegisterContactFrameCallback(device, callback)
MTUnregisterContactFrameCallback(device, callback)
MTDeviceStart(device, 0) / MTDeviceStop(device)
```

Callback receives, per frame: pointer to an array of contact structs,
count, timestamp, frame number. Reverse-engineered contact layout (leading
fields, verified by multiple independent projects):

| Offset | Type | Field |
| --- | --- | --- |
| 0 | i32 | frame |
| 8 | f64 | timestamp |
| 16 | i32 | identifier |
| 20 | i32 | state |
| 24–28 | i32 × 2 | unknown |
| 32 | f32 | normalized x (0..1) |
| 36 | f32 | normalized y (0..1) |
| 40–44 | f32 × 2 | velocity |

Only the leading fields are read; trailing layout differences across OS
versions cannot affect the parser. Positions are validated into `[0, 1]`
with epsilon — out-of-range values indicate ABI drift and disable capture
with an explicit error.

### Why not event taps / gesture recognizers

`CGEventTap` sees mouse-move events, not contacts. `NSEvent` touch events
are only delivered to the focused application. System-wide edge hit-testing
requires the raw contact stream, which only MultitouchSupport exposes in
userland.

## Volume control details

CoreAudio HAL: `AudioObjectGetPropertyData`/`AudioObjectSetPropertyData` on
the default output device:

- `kAudioHardwareServiceDeviceProperty_VirtualMasterVolume` ('vmvc'),
  element 0 — master scalar 0..1.
- elements 1/2 — left/right channels for per-channel control.
- `kAudioDevicePropertyTransportType` + device name heuristics drive the
  headphone detection best effort; the config exposes a manual override
  because detection is inherently imperfect across Bluetooth devices.

## Brightness details

`DisplayServicesGetBrightness`/`SetBrightness` (private framework) affect
the built-in panel. External displays would need DDC/CI — out of scope.

## Prior art

- **BetterTouchTool / BetterSnapTool** — commercial proof that userland
  capture is viable long-term on macOS.
- **Touché (red-sweater)** — open-source MultitouchSupport usage.
- **folks at… open multitouch gists** — original 2009 reverse engineering.
- **Linear-style volume utilities (e.g. eqMac, BackgroundMusic)** —
  CoreAudio HAL usage patterns for per-channel scalars.

## Windows research track

Precision touchpads on Windows expose contacts only through HID reports
consumed by the OS gesture stack; userland receives pointer events
(`WM_POINTER`), not raw contacts. Feasible paths:

1. **KMDF filter driver** beneath `hidcir`/`mtbtn` — production-grade but
   requires EV signing and extensive testing.
2. **Upper/lower filter + userland service** — same class of work.
3. **Interception-class signed drivers** — supply-chain and security
   concerns; rejected.

Conclusion: real Windows capture is a driver project measured in weeks of
specialist work. The control side is already implemented — volume through
`IAudioEndpointVolume` (master and per-channel scalars, a cleaner fit than
the macOS property layer), brightness through the documented
`IOCTL_VIDEO_*_DISPLAY_BRIGHTNESS` ioctls on the internal panel — and the
crate compiles for `x86_64-pc-windows-msvc`. What remains for Windows is
capture (the driver project) and on-hardware validation of the control
backend; the config UI reports capture as honestly unavailable.
