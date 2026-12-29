//! Platform layer: capture (raw trackpad contacts) and control (volume,
//! brightness, output info). The gesture engine never sees these types —
//! `worker` adapts between them.

use crate::engine::Touch;

/// Fallback trackpad width/height ratio when a device does not report its
/// sensor surface dimensions (Magic Trackpad 2 is ~1.39, built-in `MacBook`
/// pads are ~1.5-1.6; 1.5 sits in the middle).
pub const DEFAULT_PAD_RATIO: f32 = 1.5;

#[derive(Debug, Clone)]
pub struct OutputInfo {
    pub name: String,
    pub headphones: bool,
    pub channels: u32,
}

#[derive(Debug)]
pub enum PlatformError {
    Unavailable(String),
    Failed(String),
}

impl std::fmt::Display for PlatformError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PlatformError::Unavailable(message) => write!(f, "unavailable: {message}"),
            PlatformError::Failed(message) => write!(f, "{message}"),
        }
    }
}

pub trait Control {
    fn volume_master(&mut self) -> Result<f32, PlatformError>;
    fn set_volume_master(&mut self, value: f32) -> Result<(), PlatformError>;
    fn volume_channel(&mut self, channel: u32) -> Result<f32, PlatformError>;
    fn set_volume_channel(&mut self, channel: u32, value: f32) -> Result<(), PlatformError>;
    fn brightness(&mut self) -> Result<f32, PlatformError>;
    fn set_brightness(&mut self, value: f32) -> Result<(), PlatformError>;
    fn output_info(&mut self) -> Result<OutputInfo, PlatformError>;
}

pub use implementation::{Capture, CaptureGuard, MacosControl as PlatformControl};

#[cfg(target_os = "macos")]
mod implementation {
    pub use super::macos::{Capture, CaptureGuard, MacosControl};
}

#[cfg(target_os = "windows")]
mod implementation {
    pub use super::windows::{Capture, CaptureGuard, WindowsControl as MacosControl};
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
mod implementation {
    pub use super::stub::{Capture, CaptureGuard, StubControl as MacosControl};
}

#[cfg(target_os = "macos")]
pub mod macos;
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub mod stub;
#[cfg(target_os = "windows")]
pub mod windows;

/// A batch of contacts from one capture frame.
pub type ContactBatch = Vec<Touch>;
