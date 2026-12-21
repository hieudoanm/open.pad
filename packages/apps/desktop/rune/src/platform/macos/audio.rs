//! `CoreAudio` plumbing for `MacosControl`: default-output resolution and the
//! typed property getters/setters every control method builds on. Volume on
//! macOS is a HAL property write — public API, no dependencies.

use std::ffi::c_void;

use super::super::PlatformError;
use super::ffi::AudioObjectID;
use super::ffi::{
    self, K_AUDIO_OBJECT_PROPERTY_ELEMENT_MAIN, K_AUDIO_OBJECT_SYSTEM_OBJECT,
    K_CF_STRING_ENCODING_UTF8, PROP_DEFAULT_OUTPUT_DEVICE, PROP_DEVICE_UID, PROP_TRANSPORT_TYPE,
    SCOPE_GLOBAL, SCOPE_OUTPUT,
};

pub struct MacosControl {
    device: AudioObjectID,
}

impl Default for MacosControl {
    fn default() -> Self {
        Self::new()
    }
}

impl MacosControl {
    pub fn new() -> Self {
        Self { device: 0 }
    }

    pub(super) fn device(&mut self) -> Result<AudioObjectID, PlatformError> {
        let address = ffi::address(
            PROP_DEFAULT_OUTPUT_DEVICE,
            SCOPE_GLOBAL,
            K_AUDIO_OBJECT_PROPERTY_ELEMENT_MAIN,
        );
        let mut device: AudioObjectID = 0;
        let mut size = std::mem::size_of::<AudioObjectID>() as u32;
        let status = unsafe {
            ffi::AudioObjectGetPropertyData(
                K_AUDIO_OBJECT_SYSTEM_OBJECT,
                &address,
                0,
                std::ptr::null(),
                &mut size,
                (&raw mut device).cast(),
            )
        };
        ffi::os_status_ok(status)?;
        if device == 0 {
            return Err(PlatformError::Unavailable("no output device".to_string()));
        }
        self.device = device;
        Ok(device)
    }

    pub(super) fn get_float(&mut self, selector: u32, element: u32) -> Result<f32, PlatformError> {
        let device = self.device()?;
        let address = ffi::address(selector, SCOPE_OUTPUT, element);
        let mut value: f32 = 0.0;
        let mut size = std::mem::size_of::<f32>() as u32;
        let status = unsafe {
            ffi::AudioObjectGetPropertyData(
                device,
                &address,
                0,
                std::ptr::null(),
                &mut size,
                (&raw mut value).cast(),
            )
        };
        ffi::os_status_ok(status)?;
        Ok(value)
    }

    pub(super) fn set_float(
        &mut self,
        selector: u32,
        element: u32,
        value: f32,
    ) -> Result<(), PlatformError> {
        let device = self.device()?;
        let address = ffi::address(selector, SCOPE_OUTPUT, element);
        let size = std::mem::size_of::<f32>() as u32;
        let status = unsafe {
            ffi::AudioObjectSetPropertyData(
                device,
                &address,
                0,
                std::ptr::null(),
                size,
                (&raw const value).cast(),
            )
        };
        ffi::os_status_ok(status)
    }

    pub(super) fn device_uid(&mut self) -> Option<String> {
        let device = self.device().ok()?;
        let address = ffi::address(
            PROP_DEVICE_UID,
            SCOPE_GLOBAL,
            K_AUDIO_OBJECT_PROPERTY_ELEMENT_MAIN,
        );
        let mut string: *const c_void = std::ptr::null();
        let mut size = std::mem::size_of::<*const c_void>() as u32;
        let status = unsafe {
            ffi::AudioObjectGetPropertyData(
                device,
                &address,
                0,
                std::ptr::null(),
                &mut size,
                (&raw mut string).cast(),
            )
        };
        if status != 0 || string.is_null() {
            return None;
        }
        let mut buffer = [0_u8; 256];
        let ok = unsafe {
            ffi::CFStringGetCString(
                string,
                buffer.as_mut_ptr(),
                buffer.len(),
                K_CF_STRING_ENCODING_UTF8,
            )
        };
        unsafe { ffi::CFRelease(string) };
        if !ok {
            return None;
        }
        let end = buffer
            .iter()
            .position(|byte| *byte == 0)
            .unwrap_or(buffer.len());
        String::from_utf8(buffer[..end].to_vec()).ok()
    }

    pub(super) fn transport_type(&mut self) -> Option<u32> {
        let device = self.device().ok()?;
        let address = ffi::address(
            PROP_TRANSPORT_TYPE,
            SCOPE_GLOBAL,
            K_AUDIO_OBJECT_PROPERTY_ELEMENT_MAIN,
        );
        let mut value: u32 = 0;
        let mut size = std::mem::size_of::<u32>() as u32;
        let status = unsafe {
            ffi::AudioObjectGetPropertyData(
                device,
                &address,
                0,
                std::ptr::null(),
                &mut size,
                (&raw mut value).cast(),
            )
        };
        (status == 0).then_some(value)
    }
}
