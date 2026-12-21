//! Public types of the gesture engine: edges, contacts, adjustments, events,
//! and the `OutputState` bridge the platform implements against live system
//! state. The engine core never touches FFI, threads, or the OS.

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
