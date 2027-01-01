# 12 — Operations

## Runtime model

v1 runs while the config app is open or minimized. A true background daemon
(LaunchAgent) is a v1.1 item:

- `~/Library/LaunchAgents/com.@open.pad/workspace.agent.plist` installed/removed by the
  app when "launch at login" is toggled.
- The agent runs the same binary with `--daemon` (no window).

## Logging

- Debug builds log gesture latency and control calls to stderr.
- Release builds keep a small ring buffer of the last 100 events, viewable
  in the status section — no log files by default.
- `OPENPAD_LOG=1` enables file logging at
  `~/Library/Logs/@open.pad/workspace.log` (macOS) for support scenarios.

## Upgrades

- Manual for v1: download the new zip, replace the app.
- `release.sh` publishes SHA256 alongside assets; `install.sh` verifies
  before installing.

## Failure handling in the field

- If MultitouchSupport ABI breaks in a future macOS: capture fails sanity
  validation → status pane shows "capture unavailable on this macOS build"
  and all control surfaces remain manually testable. No crashes, no stuck
  adjustments.
- Config corruption: automatic fallback to defaults; broken file preserved.
