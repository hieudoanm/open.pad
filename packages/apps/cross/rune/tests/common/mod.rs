//! Shared helpers for the engine integration tests.

use openpad::config::Config;
use openpad::engine::{Engine, OutputState, Touch};

pub struct TestOutput {
    pub master: f32,
    pub brightness: f32,
}

impl TestOutput {
    pub fn half() -> Self {
        Self {
            master: 0.5,
            brightness: 0.5,
        }
    }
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

pub fn engine() -> Engine {
    Engine::new(Config::default())
}

pub fn touch(id: i32, x: f32, y: f32) -> Touch {
    Touch { id, x, y }
}
