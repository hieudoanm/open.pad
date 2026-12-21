//! The on-screen HUD: a transparent overlay bezel shown while an edge gesture
//! adjusts volume or brightness, in the spirit of the macOS bezel (which is no
//! longer reachable by third parties on macOS 26+ — the system draws it inside
//! `WindowServer`). Fully click-through, above status level, excluded from
//! capture, auto-hiding shortly after the last adjustment.

use std::time::{Duration, Instant};

use rune::{
    Align, Color, Cx, El, OverlayHandle, OverlayInput, OverlayLevel, OverlayOptions, OverlaySpec,
    ScreenEdge, Tx, col, el, row, text,
};

use crate::engine::Adjustment;

/// How long the bezel lingers after the last adjustment, matching the feel of
/// the native bezel's roughly-one-second fade.
const LINGER: Duration = Duration::from_millis(1100);

#[derive(Clone, Copy, PartialEq)]
pub enum HudKind {
    Volume,
    VolumeLeft,
    VolumeRight,
    Brightness,
}

impl HudKind {
    fn label(self) -> &'static str {
        match self {
            HudKind::Volume => "Volume",
            HudKind::VolumeLeft => "Volume L",
            HudKind::VolumeRight => "Volume R",
            HudKind::Brightness => "Brightness",
        }
    }

    /// The zone color of the touch area driving this adjustment — the same
    /// blue/red the config visual paints those edges with, so the bezel
    /// reads as an extension of the zone under the finger.
    fn color(self) -> Color {
        match self {
            HudKind::Volume | HudKind::VolumeLeft | HudKind::VolumeRight => {
                crate::theme::volume_zone()
            }
            HudKind::Brightness => crate::theme::brightness_zone(),
        }
    }
}

impl From<Adjustment> for HudKind {
    fn from(adjustment: Adjustment) -> Self {
        match adjustment {
            Adjustment::VolumeMaster(_) => HudKind::Volume,
            Adjustment::VolumeChannel { channel, .. } => {
                if channel == 1 {
                    HudKind::VolumeLeft
                } else {
                    HudKind::VolumeRight
                }
            }
            Adjustment::Brightness(_) => HudKind::Brightness,
        }
    }
}

pub struct Hud {
    pub kind: HudKind,
    pub value: f32,
    pub visible: bool,
    pub last_change: Instant,
    pub handle: Option<OverlayHandle<Hud>>,
}

impl Hud {
    pub fn new() -> Self {
        Self {
            kind: HudKind::Volume,
            value: 0.0,
            visible: false,
            last_change: Instant::now(),
            handle: None,
        }
    }

    /// Record an adjustment; called through `OverlayHandle::update`.
    pub fn adjust(&mut self, adjustment: Adjustment) {
        self.kind = HudKind::from(adjustment);
        self.value = match adjustment {
            Adjustment::VolumeMaster(value)
            | Adjustment::VolumeChannel { value, .. }
            | Adjustment::Brightness(value) => value,
        };
        self.last_change = Instant::now();
        self.visible = true;
    }
}

const CHICLETS: usize = 16;

fn hud_view(h: &Hud, _cx: &mut Cx<Hud>) -> El {
    let dim = Color {
        r: 1.0,
        g: 1.0,
        b: 1.0,
        a: 0.16,
    };
    let capsule = Color {
        r: 0.05,
        g: 0.05,
        b: 0.06,
        a: 0.92,
    };
    let edge = Color {
        r: 1.0,
        g: 1.0,
        b: 1.0,
        a: 0.14,
    };
    #[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation)]
    let filled = (h.value.clamp(0.0, 1.0) * CHICLETS as f32).round() as usize;
    let zone = h.kind.color();
    let mut segments = row().key("chiclets").gap(3.0).center();
    for index in 0..CHICLETS {
        let color = if index < filled { zone } else { dim };
        segments = segments.child(
            el().key(format!("chiclet-{index}"))
                .size(9.0, 12.0)
                .radius(2.0)
                .fill(color),
        );
    }
    col().key("hud").w_full().h_full().center().child(
        row()
            .key("bezel")
            .h(48.0)
            .px(16.0)
            .gap(12.0)
            .center()
            .radius(14.0)
            .fill(capsule)
            .border(1.0, edge)
            .child(
                text(h.kind.label())
                    .key("kind")
                    .font(crate::theme::linear_kit(true).ty.caption())
                    .color(crate::theme::with_alpha(zone, 0.85)),
            )
            .child(segments),
    )
}

/// Auto-hide deadline handling: while visible, re-arm the clock until the
/// bezel has lingered long enough after the final adjustment of a slide.
pub fn hud_poll(h: &mut Hud, _t: f64, tx: &mut Tx) -> bool {
    if !h.visible {
        return false;
    }
    let elapsed = h.last_change.elapsed();
    if elapsed >= LINGER {
        h.visible = false;
        if let Some(handle) = h.handle.clone() {
            handle.hide();
        }
    } else {
        tx.wake_after(LINGER.saturating_sub(elapsed));
    }
    false
}

/// The overlay specification: bottom-centered like the modern macOS bezel,
/// click-through, floating above status items, prewarmed so the first frame of
/// a gesture shows instantly. Excluded from capture like the native bezel —
/// unless `OPENPAD_HUD_DEMO` is set, so the demo ramp can be screenshot-verified.
pub fn spec() -> OverlaySpec<Hud> {
    let demo = std::env::var_os("OPENPAD_HUD_DEMO").is_some();
    OverlaySpec::new("openpad-hud", (288.0, 64.0), hud_view)
        .edge(ScreenEdge::Bottom)
        .align(Align::Center)
        .margin(132.0)
        .poll(hud_poll)
        .options(OverlayOptions {
            level: OverlayLevel::AboveStatus,
            input: OverlayInput::None,
            exclude_from_capture: !demo,
            prewarm: true,
            ..OverlayOptions::default()
        })
}
