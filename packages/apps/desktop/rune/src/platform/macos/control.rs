//! The `Control` trait implementation for macOS: volume as `CoreAudio` HAL
//! scalar properties (master or per-channel), brightness through
//! `DisplayServices`, and headphone detection from the output device's
//! transport type and UID.

use super::super::{Control, OutputInfo, PlatformError};
use super::audio::MacosControl;
use super::brightness;
use super::ffi::{
    K_AUDIO_OBJECT_PROPERTY_ELEMENT_MAIN, PROP_VIRTUAL_MASTER_VOLUME, PROP_VOLUME_SCALAR,
    TRANSPORT_BLUETOOTH, TRANSPORT_BLUETOOTH_LE,
};

impl Control for MacosControl {
    fn volume_master(&mut self) -> Result<f32, PlatformError> {
        self.get_float(
            PROP_VIRTUAL_MASTER_VOLUME,
            K_AUDIO_OBJECT_PROPERTY_ELEMENT_MAIN,
        )
    }

    fn set_volume_master(&mut self, value: f32) -> Result<(), PlatformError> {
        self.set_float(
            PROP_VIRTUAL_MASTER_VOLUME,
            K_AUDIO_OBJECT_PROPERTY_ELEMENT_MAIN,
            value.clamp(0.0, 1.0),
        )
    }

    fn volume_channel(&mut self, channel: u32) -> Result<f32, PlatformError> {
        self.get_float(PROP_VOLUME_SCALAR, channel)
    }

    fn set_volume_channel(&mut self, channel: u32, value: f32) -> Result<(), PlatformError> {
        self.set_float(PROP_VOLUME_SCALAR, channel, value.clamp(0.0, 1.0))
    }

    fn brightness(&mut self) -> Result<f32, PlatformError> {
        brightness::get()
    }

    fn set_brightness(&mut self, value: f32) -> Result<(), PlatformError> {
        brightness::set(value)
    }

    fn output_info(&mut self) -> Result<OutputInfo, PlatformError> {
        let uid = self.device_uid().unwrap_or_default();
        let transport = self.transport_type().unwrap_or(0);
        let lower = uid.to_lowercase();
        let headphones = transport == TRANSPORT_BLUETOOTH
            || transport == TRANSPORT_BLUETOOTH_LE
            || lower.contains("headphone")
            || lower.contains("airpods")
            || lower.contains("headset");
        let name = if uid.is_empty() {
            "output device".to_string()
        } else {
            uid
        };
        Ok(OutputInfo {
            name,
            headphones,
            channels: 2,
        })
    }
}
