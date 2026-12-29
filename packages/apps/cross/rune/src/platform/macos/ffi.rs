//! Raw FFI surface for the macOS control backend: `CoreAudio` property access,
//! CoreFoundation string helpers, `DisplayServices` brightness, CoreGraphics
//! display ids. Selectors/scopes are the documented four-character codes from
//! `CoreAudioTypes.h`; `DisplayServices` is the private-brightness framework
//! documented in docs/13.

use std::ffi::c_void;

use super::super::PlatformError;

pub(super) type AudioObjectID = u32;

#[repr(C)]
pub(super) struct AudioObjectPropertyAddress {
    selector: u32,
    scope: u32,
    element: u32,
}

pub(super) const K_AUDIO_OBJECT_SYSTEM_OBJECT: AudioObjectID = 1;
pub(super) const K_AUDIO_OBJECT_PROPERTY_ELEMENT_MAIN: u32 = 0;

pub(super) const fn fourcc(bytes: [u8; 4]) -> u32 {
    (bytes[0] as u32) << 24 | (bytes[1] as u32) << 16 | (bytes[2] as u32) << 8 | bytes[3] as u32
}

pub(super) const PROP_DEFAULT_OUTPUT_DEVICE: u32 = fourcc(*b"dOut");
pub(super) const PROP_VIRTUAL_MASTER_VOLUME: u32 = fourcc(*b"vmvc");
pub(super) const PROP_VOLUME_SCALAR: u32 = fourcc(*b"volm");
pub(super) const PROP_DEVICE_UID: u32 = fourcc(*b"uid ");
pub(super) const PROP_TRANSPORT_TYPE: u32 = fourcc(*b"tran");
pub(super) const SCOPE_OUTPUT: u32 = fourcc(*b"outp");
pub(super) const SCOPE_GLOBAL: u32 = fourcc(*b"glob");
pub(super) const TRANSPORT_BLUETOOTH: u32 = fourcc(*b"blue");
pub(super) const TRANSPORT_BLUETOOTH_LE: u32 = fourcc(*b"blea");
pub(super) const K_CF_STRING_ENCODING_UTF8: u32 = 0x0800_0100;

#[link(name = "CoreAudio", kind = "framework")]
unsafe extern "C" {
    pub(super) fn AudioObjectGetPropertyData(
        object: AudioObjectID,
        address: *const AudioObjectPropertyAddress,
        qualifier_size: u32,
        qualifier: *const c_void,
        data_size: *mut u32,
        data: *mut c_void,
    ) -> i32;
    pub(super) fn AudioObjectSetPropertyData(
        object: AudioObjectID,
        address: *const AudioObjectPropertyAddress,
        qualifier_size: u32,
        qualifier: *const c_void,
        data_size: u32,
        data: *const c_void,
    ) -> i32;
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    pub(super) fn CFStringGetCString(
        string: *const c_void,
        buffer: *mut u8,
        size: usize,
        encoding: u32,
    ) -> bool;
    pub(super) fn CFRelease(value: *const c_void);
}

#[link(name = "DisplayServices", kind = "framework")]
unsafe extern "C" {
    pub(super) fn DisplayServicesGetBrightness(display: u32, brightness: *mut f32) -> i32;
    pub(super) fn DisplayServicesSetBrightness(display: u32, brightness: f32) -> i32;
}

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    pub(super) fn CGMainDisplayID() -> u32;
}

pub(super) fn address(selector: u32, scope: u32, element: u32) -> AudioObjectPropertyAddress {
    AudioObjectPropertyAddress {
        selector,
        scope,
        element,
    }
}

pub(super) fn os_status_ok(status: i32) -> Result<(), PlatformError> {
    if status == 0 {
        Ok(())
    } else {
        Err(PlatformError::Failed(format!("core audio error {status}")))
    }
}
