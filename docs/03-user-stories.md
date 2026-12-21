# 03 — User stories

## US-1: Volume during a video call

> As a user in a video call, I slide up the right trackpad edge so I can hear
> the other person better, without leaving full screen.

Acceptance: gesture starts within one frame of contact, the menu-bar level
or perceived loudness changes within 100 ms, cursor never moves during the
gesture.

## US-2: Brightness in a dim room

> As a user working late, I slide left along the top edge to dim the display below
> what I can reach quickly with keys.

Acceptance: brightness reaches minimum smoothly; gesture does not require
looking at the screen.

## US-3: Headphone channel imbalance

> As a headphone user whose left earcup is quieter, I raise the left channel
> with the left edge until balance feels centered.

Acceptance: left edge affects only the left channel when headphones are
detected or per-channel mode is forced on.

## US-4: No interference with normal use

> As a user, my normal cursor movements, clicks, and two-finger scrolls must
> behave exactly as if OpenPad were not installed.

Acceptance: touches beginning in the central zone produce zero system
adjustments; disabled features produce zero adjustments; quitting the app
removes all effects immediately.

## US-5: Configuration confidence

> As a user, I can see every behavior in one screen, tune it, and watch the
> visual respond as I test gestures.

Acceptance: no setting requires editing a file or plist; every tuning
control visibly affects the trackpad diagram or status readouts.

## US-6: Recovery from failure

> As a user, if capture fails after a macOS update, I learn it in the config
> screen with a concrete error, not silent dead gestures.

Acceptance: capture failure states are surfaced within one second of
occurrence.
