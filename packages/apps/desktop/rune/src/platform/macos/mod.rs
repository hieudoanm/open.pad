//! macOS platform implementation.
//!
//! Capture: the `multitouch` crate (`MultitouchSupport` private framework).
//! Volume: `CoreAudio` HAL property calls — public API, no dependencies.
//! Brightness: `DisplayServices` private framework — three small externs.

mod audio;
mod brightness;
mod capture;
mod control;
mod ffi;

pub use audio::MacosControl;
pub use capture::{Capture, CaptureGuard};
