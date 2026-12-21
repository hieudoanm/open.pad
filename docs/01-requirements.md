# 01 — Requirements

## Functional requirements

| ID  | Requirement                                                               | Priority                       |
| --- | ------------------------------------------------------------------------- | ------------------------------ |
| F1  | Capture raw trackpad contact frames system-wide on macOS                  | Must                           |
| F2  | Detect touch-down inside configurable edge margins                        | Must                           |
| F3  | Convert drag distance along the edge axis into continuous adjustment      | Must                           |
| F4  | Left/right edges adjust output volume; top/bottom edges adjust brightness | Must                           |
| F5  | Per-channel volume on headphone outputs (left edge → L, right edge → R)   | Must                           |
| F6  | Never intercept touches that begin outside edge margins                   | Must                           |
| F7  | Ignore additional contacts while an edge gesture is active                | Must                           |
| F8  | Config screen with live trackpad visualization and all settings           | Must                           |
| F9  | Persist configuration across restarts                                     | Must                           |
| F10 | Enable/disable per feature (volume edges, brightness edges)               | Should                         |
| F11 | Direction inversion toggle                                                | Should                         |
| F12 | Sensitivity scaling                                                       | Should                         |
| F13 | Auto-detect headphone output with manual override                         | Should                         |
| F14 | Launch-at-login option                                                    | Could                          |
| F15 | Windows support                                                           | Future — see research appendix |

## Non-functional requirements

| ID | Requirement                                    | Budget                                                |
| --- | ---------------------------------------------- | ----------------------------------------------------- |
| N1 | Gesture event → volume/brightness call latency | < 16 ms typical                                       |
| N2 | Idle CPU                                       | < 0.5% M-series                                       |
| N3 | Memory footprint                               | < 40 MB resident                                      |
| N4 | Config screen cold start                       | < 1 s                                                 |
| N5 | Crash recovery                                 | listener restarts cleanly; no stuck brightness/volume |
| N6 | False activation rate                          | zero in normal-use test protocol                      |
| N7 | No main-thread blocking on audio/display calls | all control on worker threads                         |

## Platform constraints

- macOS 14+ on Apple Silicon for v1 (Intel untested but not excluded).
- MultitouchSupport is a private framework: usage is documented in the
  research appendix with the stability risk accepted and mitigations noted.
- Raw capture requires no special entitlement in practice on macOS 14/15, but
  Input Monitoring permission prompts must be handled gracefully if the OS
  version demands them.
- Brightness control via DisplayServices applies to the built-in display;
  external monitors are out of scope (DDC/CI is a separate project).
