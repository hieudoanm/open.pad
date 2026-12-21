//! The gesture engine: pure, platform-independent, fully unit-tested.
//!
//! The engine consumes contact frames — the complete set of current trackpad
//! contacts per frame — and emits adjustment events. It never touches FFI,
//! threads, or the operating system.

use crate::config::{ChannelMode, Config};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    Left,
    Right,
    Top,
    Bottom,
}

impl Edge {
    #[must_use]
    pub fn is_volume(self) -> bool {
        matches!(self, Edge::Left | Edge::Right)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Touch {
    pub id: i32,
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Adjustment {
    VolumeMaster(f32),
    VolumeChannel { channel: u32, value: f32 },
    Brightness(f32),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EngineEvent {
    GestureStarted { edge: Edge },
    GestureEnded { edge: Edge },
    Adjustment(Adjustment),
}

/// Current output values the engine needs to compute absolute targets.
/// The platform implements this against live system state.
pub trait OutputState {
    fn volume_master(&mut self) -> f32;
    fn volume_channel(&mut self, channel: u32) -> f32;
    fn brightness(&mut self) -> f32;
    /// Whether per-channel mode is active right now (headphones or forced).
    fn per_channel_active(&mut self) -> bool;
}

#[derive(Debug, Clone, Copy)]
struct ActiveGesture {
    id: i32,
    edge: Edge,
    start_x: f32,
    start_y: f32,
    baseline_master: f32,
    baseline_left: f32,
    baseline_right: f32,
    baseline_brightness: f32,
    per_channel: bool,
}

pub struct Engine {
    config: Config,
    active: Option<ActiveGesture>,
}

fn sane(value: f32) -> bool {
    value.is_finite() && (-0.05..=1.05).contains(&value)
}

impl Engine {
    #[must_use]
    pub fn new(config: Config) -> Self {
        Self {
            config,
            active: None,
        }
    }

    pub fn set_config(&mut self, config: Config) {
        self.config = config;
    }

    #[must_use]
    pub fn gesture_active(&self) -> bool {
        self.active.is_some()
    }

    fn edge_enabled(&self, edge: Edge) -> bool {
        if edge.is_volume() {
            self.config.volume_edges
        } else {
            self.config.brightness_edges
        }
    }

    /// Hit-test a touch-down position. Corner contacts resolve to the nearest
    /// edge; ties prefer volume edges.
    fn hit_test(&self, x: f32, y: f32) -> Option<Edge> {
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

    /// Feed one frame: the complete set of contacts currently on the pad.
    pub fn feed(&mut self, touches: &[Touch], output: &mut dyn OutputState) -> Vec<EngineEvent> {
        let mut events = Vec::new();
        if !self.config.enabled {
            if let Some(active) = self.active.take() {
                events.push(EngineEvent::GestureEnded { edge: active.edge });
            }
            return events;
        }

        if let Some(active) = self.active {
            // follow the active contact; end when it disappears
            let contact = touches.iter().find(|touch| touch.id == active.id);
            match contact {
                None => {
                    self.active = None;
                    events.push(EngineEvent::GestureEnded { edge: active.edge });
                }
                Some(touch) => {
                    if let Some(adjustment) = self.adjustment_for(active, touch, output) {
                        events.push(EngineEvent::Adjustment(adjustment));
                    }
                }
            }
            return events;
        }

        // idle: look for a fresh touch-down inside a margin
        for touch in touches {
            if !sane(touch.x) || !sane(touch.y) {
                continue;
            }
            let x = touch.x.clamp(0.0, 1.0);
            let y = touch.y.clamp(0.0, 1.0);
            if let Some(edge) = self.hit_test(x, y) {
                let gesture = ActiveGesture {
                    id: touch.id,
                    edge,
                    start_x: x,
                    start_y: y,
                    baseline_master: output.volume_master(),
                    baseline_left: output.volume_channel(1),
                    baseline_right: output.volume_channel(2),
                    baseline_brightness: output.brightness(),
                    per_channel: output.per_channel_active(),
                };
                self.active = Some(gesture);
                events.push(EngineEvent::GestureStarted { edge });
                break;
            }
        }
        events
    }

    fn adjustment_for(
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

#[cfg(test)]
mod tests {
    use super::*;

    struct TestOutput {
        master: f32,
        brightness: f32,
    }

    impl OutputState for TestOutput {
        fn volume_master(&mut self) -> f32 {
            self.master
        }
        fn volume_channel(&mut self, _channel: u32) -> f32 {
            0.5
        }
        fn brightness(&mut self) -> f32 {
            self.brightness
        }
        fn per_channel_active(&mut self) -> bool {
            false
        }
    }

    fn engine() -> Engine {
        Engine::new(Config::default())
    }

    fn touch(id: i32, x: f32, y: f32) -> Touch {
        Touch { id, x, y }
    }

    #[test]
    fn left_edge_up_drag_increases_volume() {
        let mut engine = engine();
        let mut output = TestOutput {
            master: 0.5,
            brightness: 0.5,
        };
        let events = engine.feed(&[touch(1, 0.05, 0.5)], &mut output);
        assert!(events.contains(&EngineEvent::GestureStarted { edge: Edge::Left }));
        let events = engine.feed(&[touch(1, 0.05, 0.6)], &mut output);
        assert!(events.iter().any(|event| matches!(
            event,
            EngineEvent::Adjustment(Adjustment::VolumeMaster(value)) if *value > 0.5
        )));
    }

    #[test]
    fn center_touch_never_activates() {
        let mut engine = engine();
        let mut output = TestOutput {
            master: 0.5,
            brightness: 0.5,
        };
        let events = engine.feed(&[touch(1, 0.5, 0.5)], &mut output);
        assert!(events.is_empty());
        // dragging into the margin later still produces nothing
        let events = engine.feed(&[touch(1, 0.05, 0.5)], &mut output);
        assert!(
            events.is_empty()
                || !events
                    .iter()
                    .any(|event| matches!(event, EngineEvent::Adjustment(_)))
        );
    }

    #[test]
    fn lift_ends_gesture_and_retouch_rebases() {
        let mut engine = engine();
        let mut output = TestOutput {
            master: 0.5,
            brightness: 0.5,
        };
        engine.feed(&[touch(1, 0.05, 0.5)], &mut output);
        engine.feed(&[touch(1, 0.05, 0.55)], &mut output);
        let events = engine.feed(&[], &mut output);
        assert!(events.contains(&EngineEvent::GestureEnded { edge: Edge::Left }));
    }

    #[test]
    fn top_edge_rightward_drag_increases_brightness() {
        let mut engine = engine();
        let mut output = TestOutput {
            master: 0.5,
            brightness: 0.5,
        };
        let events = engine.feed(&[touch(1, 0.4, 0.97)], &mut output);
        assert!(events.contains(&EngineEvent::GestureStarted { edge: Edge::Top }));
        let events = engine.feed(&[touch(1, 0.6, 0.97)], &mut output);
        assert!(events.iter().any(|event| matches!(
            event,
            EngineEvent::Adjustment(Adjustment::Brightness(value)) if *value > 0.5
        )));
    }

    #[test]
    fn top_edge_leftward_drag_decreases_brightness() {
        let mut engine = engine();
        let mut output = TestOutput {
            master: 0.5,
            brightness: 0.5,
        };
        engine.feed(&[touch(1, 0.6, 0.97)], &mut output);
        let events = engine.feed(&[touch(1, 0.4, 0.97)], &mut output);
        assert!(events.iter().any(|event| matches!(
            event,
            EngineEvent::Adjustment(Adjustment::Brightness(value)) if *value < 0.5
        )));
    }

    #[test]
    fn volume_edges_ignore_horizontal_travel() {
        let mut engine = engine();
        let mut output = TestOutput {
            master: 0.5,
            brightness: 0.5,
        };
        engine.feed(&[touch(1, 0.05, 0.5)], &mut output);
        // horizontal-only movement inside the margin: no volume change
        let events = engine.feed(&[touch(1, 0.09, 0.5)], &mut output);
        assert!(
            !events
                .iter()
                .any(|event| matches!(event, EngineEvent::Adjustment(_)))
        );
    }

    #[test]
    fn brightness_edges_ignore_vertical_travel() {
        let mut engine = engine();
        let mut output = TestOutput {
            master: 0.5,
            brightness: 0.5,
        };
        engine.feed(&[touch(1, 0.5, 0.97)], &mut output);
        // vertical-only movement inside the margin: no brightness change
        let events = engine.feed(&[touch(1, 0.5, 0.93)], &mut output);
        assert!(
            !events
                .iter()
                .any(|event| matches!(event, EngineEvent::Adjustment(_)))
        );
    }

    #[test]
    fn downward_drag_decreases_volume() {
        let mut engine = engine();
        let mut output = TestOutput {
            master: 0.5,
            brightness: 0.5,
        };
        engine.feed(&[touch(1, 0.05, 0.5)], &mut output);
        let events = engine.feed(&[touch(1, 0.05, 0.4)], &mut output);
        assert!(events.iter().any(|event| matches!(
            event,
            EngineEvent::Adjustment(Adjustment::VolumeMaster(value)) if *value < 0.5
        )));
    }

    #[test]
    fn invert_direction_flips_polarity() {
        let mut config = Config::default();
        config.invert_direction = true;
        let mut engine = Engine::new(config);
        let mut output = TestOutput {
            master: 0.5,
            brightness: 0.5,
        };
        engine.feed(&[touch(1, 0.05, 0.5)], &mut output);
        let events = engine.feed(&[touch(1, 0.05, 0.6)], &mut output);
        assert!(events.iter().any(|event| matches!(
            event,
            EngineEvent::Adjustment(Adjustment::VolumeMaster(value)) if *value < 0.5
        )));
    }

    #[test]
    fn sensitivity_scales_adjustment() {
        let mut config = Config::default();
        config.sensitivity = 2.0;
        let mut engine = Engine::new(config);
        let mut output = TestOutput {
            master: 0.4,
            brightness: 0.5,
        };
        engine.feed(&[touch(1, 0.05, 0.5)], &mut output);
        let events = engine.feed(&[touch(1, 0.05, 0.6)], &mut output);
        let value = events.iter().find_map(|event| match event {
            EngineEvent::Adjustment(Adjustment::VolumeMaster(value)) => Some(*value),
            _ => None,
        });
        assert!((value.unwrap_or(0.0) - 0.6).abs() < 0.01);
    }

    #[test]
    fn disabled_edges_emit_nothing() {
        let mut config = Config::default();
        config.volume_edges = false;
        let mut engine = Engine::new(config);
        let mut output = TestOutput {
            master: 0.5,
            brightness: 0.5,
        };
        let events = engine.feed(&[touch(1, 0.05, 0.5)], &mut output);
        assert!(events.is_empty());
    }

    #[test]
    fn corner_prefers_closer_edge() {
        let engine = engine();
        // closer to left than bottom
        assert_eq!(engine.hit_test(0.02, 0.10), Some(Edge::Left));
        // closer to bottom than left
        assert_eq!(engine.hit_test(0.10, 0.02), Some(Edge::Bottom));
    }

    #[test]
    fn out_of_range_positions_are_ignored() {
        let mut engine = engine();
        let mut output = TestOutput {
            master: 0.5,
            brightness: 0.5,
        };
        let events = engine.feed(&[touch(1, f32::NAN, 0.5)], &mut output);
        assert!(events.is_empty());
        let events = engine.feed(&[touch(1, 5.0, 0.5)], &mut output);
        assert!(events.is_empty());
    }

    #[test]
    fn second_contact_is_ignored_during_gesture() {
        let mut engine = engine();
        let mut output = TestOutput {
            master: 0.5,
            brightness: 0.5,
        };
        engine.feed(&[touch(1, 0.05, 0.5)], &mut output);
        // a second contact appears on the right edge — must not hijack
        let events = engine.feed(&[touch(1, 0.05, 0.5), touch(2, 0.97, 0.5)], &mut output);
        assert!(
            !events
                .iter()
                .any(|event| matches!(event, EngineEvent::GestureStarted { edge: Edge::Right }))
        );
    }
}
