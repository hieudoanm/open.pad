//! Internal-panel brightness via the documented display driver ioctls.
//!
//! `\\.\LCD` is the display driver's control device; the ioctls and the
//! `DISPLAY_BRIGHTNESS` struct are documented in the Windows driver kit
//! (`winioctl.h`). Levels are 0-100 percent. External displays are out of
//! scope — they would need DDC/CI, same posture as macOS.

use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows::Win32::System::IO::DeviceIoControl;
use windows::core::HSTRING;

use crate::platform::PlatformError;

// winioctl.h: CTL_CODE(FILE_DEVICE_VIDEO=0x23, fn, METHOD_BUFFERED=0, FILE_ANY_ACCESS=0)
//   => (0x23 << 16) | (fn << 2)
const IOCTL_VIDEO_QUERY_DISPLAY_BRIGHTNESS: u32 = 0x0023_0498; // fn 0x126
const IOCTL_VIDEO_SET_DISPLAY_BRIGHTNESS: u32 = 0x0023_049c; // fn 0x127
const DISPLAYPOLICY_BOTH: u8 = 0x03;

#[repr(C)]
struct DisplayBrightness {
    display_policy: u8,
    ac_brightness: u8,
    dc_brightness: u8,
}

fn open_panel() -> Result<HANDLE, PlatformError> {
    let handle = unsafe {
        CreateFileW(
            &HSTRING::from("\\\\.\\LCD"),
            0xC000_0000, // GENERIC_READ | GENERIC_WRITE
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            None,
            OPEN_EXISTING,
            FILE_FLAGS_AND_ATTRIBUTES(0),
            None,
        )
    }
    .map_err(|e| {
        PlatformError::Unavailable(format!(
            "no controllable internal display panel (\\\\.\\LCD): {e}"
        ))
    })?;
    if handle.is_invalid() {
        return Err(PlatformError::Unavailable(
            "internal display panel handle is invalid".to_string(),
        ));
    }
    Ok(handle)
}

fn ioctl(
    handle: HANDLE,
    code: u32,
    input: Option<&DisplayBrightness>,
    output: &mut DisplayBrightness,
) -> Result<(), PlatformError> {
    let mut returned = 0u32;
    let (input_ptr, input_len) = input.map_or((None, 0), |value| {
        (Some(std::ptr::from_ref(value).cast()), 3)
    });
    unsafe {
        DeviceIoControl(
            handle,
            code,
            input_ptr,
            input_len,
            Some(std::ptr::from_mut(output).cast()),
            3,
            Some(&mut returned),
            None,
        )
    }
    .map_err(|e| PlatformError::Failed(format!("display brightness ioctl {code:#x}: {e}")))
}

fn close(handle: HANDLE) {
    unsafe {
        let _ = CloseHandle(handle);
    }
}

pub fn query_brightness() -> Result<u8, PlatformError> {
    let handle = open_panel()?;
    let mut output = DisplayBrightness {
        display_policy: 0,
        ac_brightness: 0,
        dc_brightness: 0,
    };
    let result = ioctl(
        handle,
        IOCTL_VIDEO_QUERY_DISPLAY_BRIGHTNESS,
        None,
        &mut output,
    );
    close(handle);
    result?;
    Ok(output.ac_brightness)
}

pub fn set_brightness(level: u8) -> Result<(), PlatformError> {
    let handle = open_panel()?;
    let input = DisplayBrightness {
        display_policy: DISPLAYPOLICY_BOTH,
        ac_brightness: level.min(100),
        dc_brightness: level.min(100),
    };
    let mut output = DisplayBrightness {
        display_policy: 0,
        ac_brightness: 0,
        dc_brightness: 0,
    };
    let result = ioctl(
        handle,
        IOCTL_VIDEO_SET_DISPLAY_BRIGHTNESS,
        Some(&input),
        &mut output,
    );
    close(handle);
    result
}
