# 06 — API specification

## Engine (pure Rust)

```rust
pub enum Edge { Left, Right, Top, Bottom }

pub struct Touch {
    pub id: i32,
    pub x: f32,   // normalized 0..1
    pub y: f32,   // normalized 0..1
}

pub enum Frame {
    /// One MultitouchSupport frame: the complete set of current contacts.
    Contacts { timestamp: f64, touches: Vec<Touch> },
}

pub enum Adjustment {
    VolumeMaster(f32),   // absolute target 0..1
    VolumeChannel { channel: u32, value: f32 },
    Brightness(f32),     // absolute target 0..1
}

pub enum EngineEvent {
    GestureStarted { edge: Edge },
    GestureEnded { edge: Edge },
    Adjustment(Adjustment),
}

pub struct Engine { /* config + state machine */ }

impl Engine {
    pub fn new(config: Config) -> Self;
    pub fn set_config(&mut self, config: Config);
    /// Feed one captured frame. Returns events emitted by this frame.
    pub fn feed(&mut self, frame: &Frame, state: &mut dyn OutputState) -> Vec<EngineEvent>;
}

pub trait OutputState {
    fn volume_master(&mut self) -> f32;
    fn volume_channel(&mut self, channel: u32) -> f32;
    fn brightness(&mut self) -> f32;
    fn per_channel_active(&mut self) -> bool;
}
```

Semantics: adjustments are **absolute targets** computed as
`clamp(current + delta)` where `delta = displacement_fraction × sensitivity`.
The engine owns accumulation; the platform owns reading current values.

## Platform trait

```rust
pub trait Capture {
    fn start(&mut self, sink: CaptureSink) -> Result<(), CaptureError>;
    fn stop(&mut self);
}
pub trait Control {
    fn set_volume_master(&mut self, value: f32) -> Result<(), ControlError>;
    fn set_volume_channel(&mut self, channel: u32, value: f32) -> Result<(), ControlError>;
    fn volume_master(&mut self) -> Result<f32, ControlError>;
    fn brightness(&mut self) -> Result<f32, ControlError>;
    fn set_brightness(&mut self, value: f32) -> Result<(), ControlError>;
    fn output_info(&mut self) -> Result<OutputInfo, ControlError>;
}
```

## UI events

The engine worker forwards `UiEvent` over an mpsc channel consumed by the
config screen: capture state changes, gesture starts/ends, adjustment
results, output device changes, and rate-limited errors.
