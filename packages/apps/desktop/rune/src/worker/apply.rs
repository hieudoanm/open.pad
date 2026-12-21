//! Applying engine adjustments to the platform: the write itself, the
//! redundancy filter, and the status label. While a finger holds position
//! the engine emits the same absolute target every frame; re-writing that
//! target is a system-call round-trip that delays the next frame for
//! nothing, so repeats within 0.2% are skipped.

use crate::engine::Adjustment;
use crate::platform::{Control, PlatformControl, PlatformError};

pub(super) fn apply(
    control: &mut PlatformControl,
    adjustment: Adjustment,
) -> Result<(), PlatformError> {
    match adjustment {
        Adjustment::VolumeMaster(value) => control.set_volume_master(value),
        Adjustment::VolumeChannel { channel, value } => control.set_volume_channel(channel, value),
        Adjustment::Brightness(value) => control.set_brightness(value),
    }
}

/// Whether `adjustment` repeats the last applied target closely enough that
/// writing it again would change nothing audible or visible.
pub(super) fn redundant(last: Option<Adjustment>, adjustment: Adjustment) -> bool {
    match (last, adjustment) {
        (Some(Adjustment::VolumeMaster(a)), Adjustment::VolumeMaster(b))
        | (Some(Adjustment::Brightness(a)), Adjustment::Brightness(b)) => (a - b).abs() < 0.002,
        (
            Some(Adjustment::VolumeChannel {
                channel: ca,
                value: a,
            }),
            Adjustment::VolumeChannel {
                channel: cb,
                value: b,
            },
        ) => ca == cb && (a - b).abs() < 0.002,
        _ => false,
    }
}

pub(super) fn describe(adjustment: Adjustment) -> String {
    match adjustment {
        Adjustment::VolumeMaster(value) => format!("volume {:.0}%", value * 100.0),
        Adjustment::VolumeChannel { channel, value } => format!(
            "{} channel {:.0}%",
            if channel == 1 { "left" } else { "right" },
            value * 100.0
        ),
        Adjustment::Brightness(value) => format!("brightness {:.0}%", value * 100.0),
    }
}
