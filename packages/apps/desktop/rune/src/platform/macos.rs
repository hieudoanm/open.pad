//! macOS platform implementation.
//!
//! Capture: the `multitouch` crate (`MultitouchSupport` private framework).
//! Volume: `CoreAudio` HAL property calls — public API, no dependencies.
//! Brightness: `DisplayServices` private framework — three small externs.

use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

use multitouch::{ContactState, Device};

use super::{Control, OutputInfo, PlatformError};
use crate::engine::Touch;

// ---------- capture ----------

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

// ---------- control ----------

type AudioObjectID = u32;

#[repr(C)]
struct AudioObjectPropertyAddress {
    selector: u32,
    scope: u32,
    element: u32,
}

const K_AUDIO_OBJECT_SYSTEM_OBJECT: AudioObjectID = 1;
const K_AUDIO_OBJECT_PROPERTY_ELEMENT_MAIN: u32 = 0;

const fn fourcc(bytes: [u8; 4]) -> u32 {
    (bytes[0] as u32) << 24 | (bytes[1] as u32) << 16 | (bytes[2] as u32) << 8 | bytes[3] as u32
}

const PROP_DEFAULT_OUTPUT_DEVICE: u32 = fourcc(*b"dOut");
const PROP_VIRTUAL_MASTER_VOLUME: u32 = fourcc(*b"vmvc");
const PROP_VOLUME_SCALAR: u32 = fourcc(*b"volm");
const PROP_DEVICE_UID: u32 = fourcc(*b"uid ");
const PROP_TRANSPORT_TYPE: u32 = fourcc(*b"tran");
const SCOPE_OUTPUT: u32 = fourcc(*b"outp");
const SCOPE_GLOBAL: u32 = fourcc(*b"glob");
const TRANSPORT_BLUETOOTH: u32 = fourcc(*b"blue");
const TRANSPORT_BLUETOOTH_LE: u32 = fourcc(*b"blea");
const K_CF_STRING_ENCODING_UTF8: u32 = 0x0800_0100;

#[link(name = "CoreAudio", kind = "framework")]
unsafe extern "C" {
    fn AudioObjectGetPropertyData(
        object: AudioObjectID,
        address: *const AudioObjectPropertyAddress,
        qualifier_size: u32,
        qualifier: *const c_void,
        data_size: *mut u32,
        data: *mut c_void,
    ) -> i32;
    fn AudioObjectSetPropertyData(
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
    fn CFStringGetCString(
        string: *const c_void,
        buffer: *mut u8,
        size: usize,
        encoding: u32,
    ) -> bool;
    fn CFRelease(value: *const c_void);
}

#[link(name = "DisplayServices", kind = "framework")]
unsafe extern "C" {
    fn DisplayServicesGetBrightness(display: u32, brightness: *mut f32) -> i32;
    fn DisplayServicesSetBrightness(display: u32, brightness: f32) -> i32;
}

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGMainDisplayID() -> u32;
}

fn address(selector: u32, scope: u32, element: u32) -> AudioObjectPropertyAddress {
    AudioObjectPropertyAddress {
        selector,
        scope,
        element,
    }
}

fn os_status_ok(status: i32) -> Result<(), PlatformError> {
    if status == 0 {
        Ok(())
    } else {
        Err(PlatformError::Failed(format!("core audio error {status}")))
    }
}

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

    fn device(&mut self) -> Result<AudioObjectID, PlatformError> {
        let address = address(
            PROP_DEFAULT_OUTPUT_DEVICE,
            SCOPE_GLOBAL,
            K_AUDIO_OBJECT_PROPERTY_ELEMENT_MAIN,
        );
        let mut device: AudioObjectID = 0;
        let mut size = std::mem::size_of::<AudioObjectID>() as u32;
        let status = unsafe {
            AudioObjectGetPropertyData(
                K_AUDIO_OBJECT_SYSTEM_OBJECT,
                &address,
                0,
                std::ptr::null(),
                &mut size,
                (&raw mut device).cast(),
            )
        };
        os_status_ok(status)?;
        if device == 0 {
            return Err(PlatformError::Unavailable("no output device".to_string()));
        }
        self.device = device;
        Ok(device)
    }

    fn get_float(&mut self, selector: u32, element: u32) -> Result<f32, PlatformError> {
        let device = self.device()?;
        let address = address(selector, SCOPE_OUTPUT, element);
        let mut value: f32 = 0.0;
        let mut size = std::mem::size_of::<f32>() as u32;
        let status = unsafe {
            AudioObjectGetPropertyData(
                device,
                &address,
                0,
                std::ptr::null(),
                &mut size,
                (&raw mut value).cast(),
            )
        };
        os_status_ok(status)?;
        Ok(value)
    }

    fn set_float(&mut self, selector: u32, element: u32, value: f32) -> Result<(), PlatformError> {
        let device = self.device()?;
        let address = address(selector, SCOPE_OUTPUT, element);
        let size = std::mem::size_of::<f32>() as u32;
        let status = unsafe {
            AudioObjectSetPropertyData(
                device,
                &address,
                0,
                std::ptr::null(),
                size,
                (&raw const value).cast(),
            )
        };
        os_status_ok(status)
    }

    fn device_uid(&mut self) -> Option<String> {
        let device = self.device().ok()?;
        let address = address(
            PROP_DEVICE_UID,
            SCOPE_GLOBAL,
            K_AUDIO_OBJECT_PROPERTY_ELEMENT_MAIN,
        );
        let mut string: *const c_void = std::ptr::null();
        let mut size = std::mem::size_of::<*const c_void>() as u32;
        let status = unsafe {
            AudioObjectGetPropertyData(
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
            CFStringGetCString(
                string,
                buffer.as_mut_ptr(),
                buffer.len(),
                K_CF_STRING_ENCODING_UTF8,
            )
        };
        unsafe { CFRelease(string) };
        if !ok {
            return None;
        }
        let end = buffer
            .iter()
            .position(|byte| *byte == 0)
            .unwrap_or(buffer.len());
        String::from_utf8(buffer[..end].to_vec()).ok()
    }

    fn transport_type(&mut self) -> Option<u32> {
        let device = self.device().ok()?;
        let address = address(
            PROP_TRANSPORT_TYPE,
            SCOPE_GLOBAL,
            K_AUDIO_OBJECT_PROPERTY_ELEMENT_MAIN,
        );
        let mut value: u32 = 0;
        let mut size = std::mem::size_of::<u32>() as u32;
        let status = unsafe {
            AudioObjectGetPropertyData(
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
        let mut value: f32 = 0.0;
        let status = unsafe { DisplayServicesGetBrightness(CGMainDisplayID(), &mut value) };
        if status == 0 && value.is_finite() {
            Ok(value.clamp(0.0, 1.0))
        } else {
            Err(PlatformError::Failed(format!(
                "brightness read failed ({status})"
            )))
        }
    }

    fn set_brightness(&mut self, value: f32) -> Result<(), PlatformError> {
        let status =
            unsafe { DisplayServicesSetBrightness(CGMainDisplayID(), value.clamp(0.0, 1.0)) };
        if status == 0 {
            Ok(())
        } else {
            Err(PlatformError::Failed(format!(
                "brightness write failed ({status})"
            )))
        }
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
