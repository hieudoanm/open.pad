//! Non-macOS stub: honest unavailability per docs/04 and docs/13.

use std::sync::mpsc::Sender;

use super::{Control, OutputInfo, PlatformError};
use crate::engine::Touch;

pub struct Capture;

pub struct CaptureGuard;

impl Capture {
    pub fn start(_sink: Sender<Vec<Touch>>) -> Result<CaptureGuard, PlatformError> {
        Err(PlatformError::Unavailable(
            "trackpad capture is not yet implemented on this platform — see docs/13".to_string(),
        ))
    }
}

pub struct StubControl;

impl Control for StubControl {
    fn volume_master(&mut self) -> Result<f32, PlatformError> {
        Err(PlatformError::Unavailable(
            "volume control is macOS-only so far".to_string(),
        ))
    }
    fn set_volume_master(&mut self, _value: f32) -> Result<(), PlatformError> {
        Err(PlatformError::Unavailable(
            "volume control is macOS-only so far".to_string(),
        ))
    }
    fn volume_channel(&mut self, _channel: u32) -> Result<f32, PlatformError> {
        Err(PlatformError::Unavailable(
            "volume control is macOS-only so far".to_string(),
        ))
    }
    fn set_volume_channel(&mut self, _channel: u32, _value: f32) -> Result<(), PlatformError> {
        Err(PlatformError::Unavailable(
            "volume control is macOS-only so far".to_string(),
        ))
    }
    fn brightness(&mut self) -> Result<f32, PlatformError> {
        Err(PlatformError::Unavailable(
            "brightness control is macOS-only so far".to_string(),
        ))
    }
    fn set_brightness(&mut self, _value: f32) -> Result<(), PlatformError> {
        Err(PlatformError::Unavailable(
            "brightness control is macOS-only so far".to_string(),
        ))
    }
    fn output_info(&mut self) -> Result<OutputInfo, PlatformError> {
        Err(PlatformError::Unavailable(
            "output info is macOS-only so far".to_string(),
        ))
    }
}
