# 08 — Tech stack

## Application

| Layer | Choice | Rationale |
| --- | --- | --- |
| Language | Rust 2024 | memory safety around raw FFI; single static binary |
| GUI | Rune + rune-kit (git-pinned) | cross-platform native Rust UI, Linear-styled through a custom theme in `theme.rs`, no webview |
| Engine | pure Rust std | testable without a GUI or a Mac |
| Config | JSON via hand-rolled minimal serializer or serde_json | schema documented in 05 |

## macOS platform layer

| Capability | API | Status |
| --- | --- | --- |
| Raw trackpad contacts | `MultitouchSupport.framework` (private) | reverse-engineered, stable ABI since 2009; risk documented in 13 |
| Volume (master + per-channel) | CoreAudio HAL `AudioObjectGet/SetPropertyData` | public API |
| Output device info | CoreAudio HAL device properties | public API |
| Brightness | `DisplayServices` (private) brightness get/set | stable across macOS 10.10–15 in practice |
| Framework linking | `build.rs` adds `-F /System/Library/PrivateFrameworks` | no SDK modification needed |

CF/CTM types are declared as minimal externs —
the FFI surface is small enough to own, and every dependency is audit cost.

## Windows platform layer

| Capability | API | Status |
| --- | --- | --- |
| Volume (master + per-channel) | Core Audio `IAudioEndpointVolume` scalars | implemented, needs on-hardware validation |
| Output device info | `IMMDevice` friendly name + channel count | implemented; headphone detection is the honest friendly-name heuristic |
| Brightness | `IOCTL_VIDEO_QUERY/SET_DISPLAY_BRIGHTNESS` on `\\.\LCD` | implemented, needs on-hardware validation |
| Raw trackpad contacts | — | **unavailable**: a driver project, see docs/13 |

The crate compiles for `x86_64-pc-windows-msvc`; capture reports honest
unavailability and the config UI shows it.

## Landing

Next.js static export + Tailwind/DaisyUI, pnpm workspace, GitHub Pages
deployment — mirroring the scaffold used across this organization's repos.

## Rejected alternatives

- **Tauri/Electron**: a webview runtime for one settings screen is 50–100 MB
  of overhead for no benefit; Rune renders without a webview.
- **BetterTouchTool-style event taps**: macOS event taps cannot see raw
  multitouch contacts, only gesture-recognizer output — insufficient for
  edge hit-testing.
- **Kernel extension / driver on macOS**: unnecessary; userland capture
  exists and is what established apps use.
