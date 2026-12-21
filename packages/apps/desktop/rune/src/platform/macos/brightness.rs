//! Panel brightness via the private `DisplayServices` framework — three
//! small externs, documented in docs/13. Applies to the built-in panel;
//! external displays would need DDC/CI, which is out of scope.

use super::super::PlatformError;
use super::ffi;

pub(super) fn get() -> Result<f32, PlatformError> {
    let mut value: f32 = 0.0;
    let status = unsafe { ffi::DisplayServicesGetBrightness(ffi::CGMainDisplayID(), &mut value) };
    if status == 0 && value.is_finite() {
        Ok(value.clamp(0.0, 1.0))
    } else {
        Err(PlatformError::Failed(format!(
            "brightness read failed ({status})"
        )))
    }
}

pub(super) fn set(value: f32) -> Result<(), PlatformError> {
    let status =
        unsafe { ffi::DisplayServicesSetBrightness(ffi::CGMainDisplayID(), value.clamp(0.0, 1.0)) };
    if status == 0 {
        Ok(())
    } else {
        Err(PlatformError::Failed(format!(
            "brightness write failed ({status})"
        )))
    }
}
