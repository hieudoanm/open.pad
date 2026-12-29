//! Gesture geometry: edge hit-testing and per-frame adjustment math —
//! private methods of `Engine`, split out so `mod.rs` stays the state machine.

use super::{ActiveGesture, Adjustment, ChannelMode, Edge, Engine, OutputState, Touch, sane};

impl Engine {
    /// Hit-test a touch-down position. Corner contacts resolve to the nearest
    /// edge; ties prefer volume edges.
    pub(super) fn hit_test(&self, x: f32, y: f32) -> Option<Edge> {
        let margin = self.config.edge_margin;
        let mut candidates: Vec<(Edge, f32)> = Vec::new();
        if x < margin {
            candidates.push((Edge::Left, x));
        }
        if x > 1.0 - margin {
            candidates.push((Edge::Right, 1.0 - x));
        }
        if y > 1.0 - margin {
            candidates.push((Edge::Top, 1.0 - y));
        }
        if y < margin {
            candidates.push((Edge::Bottom, y));
        }
        candidates
            .into_iter()
            .filter(|(edge, _)| self.edge_enabled(*edge))
            .min_by(|left, right| {
                left.1
                    .partial_cmp(&right.1)
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then_with(|| {
                        // ties prefer volume edges
                        if left.0.is_volume() == right.0.is_volume() {
                            std::cmp::Ordering::Equal
                        } else if left.0.is_volume() {
                            std::cmp::Ordering::Less
                        } else {
                            std::cmp::Ordering::Greater
                        }
                    })
            })
            .map(|(edge, _)| edge)
    }

    pub(super) fn adjustment_for(
        &self,
        active: ActiveGesture,
        touch: &Touch,
        output: &mut dyn OutputState,
    ) -> Option<Adjustment> {
        if !sane(touch.x) || !sane(touch.y) {
            return None;
        }
        // The dial axis follows the edge orientation: volume edges are
        // vertical strips, so vertical travel turns them (sliding up =
        // louder); brightness edges are horizontal strips, so horizontal
        // travel turns them (sliding right = brighter). Multitouch
        // coordinates are y-up, so upward travel is positive y.
        let mut displacement = if active.edge.is_volume() {
            touch.y.clamp(0.0, 1.0) - active.start_y
        } else {
            touch.x.clamp(0.0, 1.0) - active.start_x
        };
        if self.config.invert_direction {
            displacement = -displacement;
        }
        let delta = displacement * self.config.sensitivity;
        if delta.abs() < 0.0005 {
            return None;
        }
        match active.edge {
            Edge::Top | Edge::Bottom => Some(Adjustment::Brightness(
                (active.baseline_brightness + delta).clamp(0.0, 1.0),
            )),
            Edge::Left | Edge::Right => {
                let per_channel = match self.config.channel_mode {
                    ChannelMode::Always => true,
                    ChannelMode::Never => false,
                    ChannelMode::Auto => active.per_channel,
                };
                if per_channel && active.edge == Edge::Left {
                    let value = (active.baseline_left + delta).clamp(0.0, 1.0);
                    Some(Adjustment::VolumeChannel { channel: 1, value })
                } else if per_channel && active.edge == Edge::Right {
                    let value = (active.baseline_right + delta).clamp(0.0, 1.0);
                    Some(Adjustment::VolumeChannel { channel: 2, value })
                } else {
                    let _ = output;
                    Some(Adjustment::VolumeMaster(
                        (active.baseline_master + delta).clamp(0.0, 1.0),
                    ))
                }
            }
        }
    }
}
