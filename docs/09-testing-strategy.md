# 09 — Testing strategy

## Layers

| Layer | Method | Automation |
| --- | --- | --- |
| Gesture engine | unit tests with synthetic contact streams | cargo test, CI |
| Config persistence | round-trip tests, corruption recovery | cargo test |
| FFI struct layout | debug assertions on offsets; runtime sanity checks (normalized positions within sane ranges) | cargo test + runtime guards |
| Control calls (volume/brightness) | manual verification matrix; self-check mode validates calls succeed without asserting specific values | `RUNE_SELF_CHECK=1` |
| Capture pipeline | manual matrix + live visual feedback in config screen | manual |
| Packaging | zip contents, signature, launch smoke test | scripts + CI |

## Engine test cases

1. Touch down in left margin + upward drag → volume increases monotonically;
   downward drag decreases. Horizontal-only travel on volume edges adjusts
   nothing.
1b. Touch down in top margin + rightward drag → brightness increases;
    leftward decreases. Vertical-only travel on brightness edges adjusts
    nothing.
2. Touch down in center, drag into margin → no events at all.
3. Second contact during active gesture → ignored; single continuous gesture.
4. Contact lift → GestureEnded; re-touch → new gesture baseline (no jump).
5. Direction inversion flips polarity.
6. Sensitivity 2× doubles adjustment for the same displacement.
7. Disabled volume/brightness edges emit nothing.
8. Margin boundary exactness: 0.119 vs 0.121 with margin 0.12.
9. Simultaneous left-edge + right-edge contacts: first wins, second ignored.
10. NaN / out-of-range positions are discarded before hit-testing.

## Manual verification matrix (macOS)

| Scenario | Expectation |
| --- | --- |
| Speaker output, right edge up | master volume rises; system HUD confirms |
| Headphones, left edge up/down | left channel only; verifiable with panning test audio |
| Top edge drag | brightness changes; verified in Display preferences |
| 30 min normal cursor use | zero unintended adjustments |
| Sleep/wake cycle | capture resumes; no stuck state |
| lid close/open, device hotplug | output re-enumerated; no crash |

## Performance budget validation

- Idle CPU measured with `top` over 60 s: target < 0.5%.
- Gesture latency: timestamped frame → AudioObjectSet call, logged in debug
  builds; target < 16 ms typical.
