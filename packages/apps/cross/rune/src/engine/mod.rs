//! The gesture engine: pure, platform-independent, fully unit-tested.
//!
//! The engine consumes contact frames — the complete set of current trackpad
//! contacts per frame — and emits adjustment events. It never touches FFI,
//! threads, or the operating system.

use crate::config::{ChannelMode, Config};

mod types;

pub use types::{Adjustment, Edge, EngineEvent, OutputState, Touch};

mod gesture;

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
}
