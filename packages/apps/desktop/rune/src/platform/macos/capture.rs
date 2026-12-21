//! Multitouch capture via the `multitouch` crate (`MultitouchSupport`
//! private framework — the documented-in-docs/13 stable userland ABI).
//! Every device streams into a shared per-device contact map; each frame
//! replaces that device's entry and forwards the union, so the engine always
//! sees the complete contact set across all devices and an idle second device
//! never ends a gesture on the first.

use std::collections::HashMap;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

use multitouch::{ContactState, Device};

use super::super::PlatformError;
use crate::engine::Touch;

pub struct Capture;

impl Capture {
    /// Starts streaming contacts from every available multitouch device.
    /// Each frame is forwarded as a batch of engine touches on `sink`.
    /// Returns a handle that stops capture when dropped.
    pub fn start(sink: Sender<Vec<Touch>>) -> Result<CaptureGuard, PlatformError> {
        if !Device::is_available() {
            return Err(PlatformError::Unavailable(
                "no multitouch device is available on this Mac".to_string(),
            ));
        }
        let devices = Device::all();
        if devices.is_empty() {
            return Err(PlatformError::Unavailable(
                "multitouch device list is empty".to_string(),
            ));
        }
        let device_count = devices.len();
        // Physical aspect ratio (width/height) of the first device that
        // reports its sensor surface dimensions — used by the config UI to
        // draw the trackpad visual at the real proportions.
        let aspect_ratio = devices
            .iter()
            .filter_map(multitouch::Device::sensor_surface_dimensions)
            .filter(|(w, h)| *w > 0 && *h > 0)
            .map(|(w, h)| {
                #[allow(clippy::cast_precision_loss)]
                {
                    w as f32 / h as f32
                }
            })
            // Only plausible trackpad proportions: the device list can
            // include non-pad surfaces (e.g. a Touch Bar-like strip with a
            // ratio of ~29), which must not distort the visual.
            .find(|ratio| (1.1..2.0).contains(ratio))
            .unwrap_or(crate::platform::DEFAULT_PAD_RATIO);
        // Every device streams into a shared per-device contact map; each
        // frame replaces that device's entry and forwards the union. The
        // engine always sees the complete contact set across all devices,
        // so an idle second device never ends a gesture on the first.
        let slots: Arc<Mutex<HashMap<usize, Vec<Touch>>>> = Arc::new(Mutex::new(HashMap::new()));
        let mut guards = Vec::new();
        let mut started_any = false;
        let mut last_error = String::new();
        for (index, device) in devices.into_iter().enumerate() {
            let stream = device.contact_frames();
            if !device.start() {
                last_error = format!("could not start {device:?}");
                continue;
            }
            started_any = true;
            let sink = sink.clone();
            let slots = Arc::clone(&slots);
            let handle = std::thread::spawn(move || {
                for contacts in stream {
                    // No palm filtering: `is_palm()` is true whenever the
                    // framework has not classified the finger yet, which is
                    // exactly the case at touch-down and during light edge
                    // slides — filtering it discards genuine gestures. Only
                    // frames the hardware itself reports as gone are dropped.
                    let touches: Vec<Touch> = contacts
                        .iter()
                        .filter(|contact| {
                            !matches!(
                                contact.state(),
                                ContactState::NotTracking | ContactState::OutOfRange
                            )
                        })
                        .map(|contact| Touch {
                            // namespace ids per device so two devices can
                            // never collide on the same contact id
                            id: contact.id + i32::try_from(index).unwrap_or(0) * 1000,
                            x: contact.normalized.position.x,
                            y: contact.normalized.position.y,
                        })
                        .collect();
                    let union: Vec<Touch> = {
                        let mut slots = match slots.lock() {
                            Ok(slots) => slots,
                            Err(poisoned) => poisoned.into_inner(),
                        };
                        slots.insert(index, touches);
                        slots.values().flatten().copied().collect()
                    };
                    if sink.send(union).is_err() {
                        break;
                    }
                }
            });
            guards.push((device, handle));
        }
        if !started_any {
            return Err(PlatformError::Failed(if last_error.is_empty() {
                "no device could be started".to_string()
            } else {
                last_error
            }));
        }
        Ok(CaptureGuard {
            guards,
            devices: device_count,
            aspect_ratio,
        })
    }
}

pub struct CaptureGuard {
    guards: Vec<(Device, std::thread::JoinHandle<()>)>,
    /// Number of multitouch devices found at start (even if some failed).
    pub devices: usize,
    /// Physical width/height ratio of the trackpad surface.
    pub aspect_ratio: f32,
}

impl Drop for CaptureGuard {
    fn drop(&mut self) {
        for (device, _) in &self.guards {
            device.stop();
        }
    }
}
