//! Windows platform implementation.
//!
//! Capture: unavailable — precision touchpads expose contacts only through
//! HID reports consumed by the OS gesture stack; userland receives pointer
//! events, not contacts. Real capture is a driver project (docs/13).
//! Volume: Core Audio `IAudioEndpointVolume` — master and per-channel scalars.
//! Brightness: documented `IOCTL_VIDEO_*_DISPLAY_BRIGHTNESS` device ioctls
//! on the internal panel (`\\.\LCD`), the same path the Win32 brightness
//! APIs have used since Vista.

use std::sync::mpsc::Sender;

use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{IMMDeviceEnumerator, MMDeviceEnumerator, eMultimedia, eRender};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, STGM_READ,
};
use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
use windows::core::GUID;

use crate::engine::Touch;
use crate::platform::{Control, OutputInfo, PlatformError};

mod brightness;

use self::brightness::{query_brightness, set_brightness};

// ---------- capture ----------

pub struct Capture;

pub struct CaptureGuard {
    /// Number of capture devices found at start (unused: capture never starts).
    pub devices: usize,
    /// Physical width/height ratio of the trackpad surface (unused).
    pub aspect_ratio: f32,
}

impl Capture {
    pub fn start(_sink: Sender<Vec<Touch>>) -> Result<CaptureGuard, PlatformError> {
        Err(PlatformError::Unavailable(
            "trackpad capture on Windows requires a kernel filter driver — \
             precision touchpads never expose raw contacts to user-mode; \
             see docs/13-research-appendix.md"
                .to_string(),
        ))
    }
}

// ---------- control ----------

fn failed(context: &str, error: &windows::core::Error) -> PlatformError {
    PlatformError::Failed(format!("{context}: {error}"))
}

/// Lazily-resolved Core Audio endpoint plus panel brightness access.
/// `IAudioEndpointVolume` scalars are already normalized 0.0..=1.0, so the
/// engine semantics map one-to-one.
pub struct WindowsControl {
    endpoint: Option<IAudioEndpointVolume>,
    output_name: String,
    channels: u32,
}

impl Default for WindowsControl {
    fn default() -> Self {
        // COM must be initialized on every thread that touches it; the
        // worker is single-threaded so one init here covers all calls.
        // RPC_E_CHANGED_MODE is fine — something already initialized COM.
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        Self {
            endpoint: None,
            output_name: "Default output".to_string(),
            channels: 0,
        }
    }
}

impl WindowsControl {
    fn endpoint(&mut self) -> Result<&IAudioEndpointVolume, PlatformError> {
        if self.endpoint.is_none() {
            let (endpoint, name, channels) = resolve_endpoint()?;
            self.output_name = name;
            self.channels = channels;
            self.endpoint = Some(endpoint);
        }
        Ok(self.endpoint.as_ref().expect("endpoint just resolved"))
    }
}

/// Activates `IAudioEndpointVolume` on the default render endpoint and reads
/// the friendly device name and channel count.
fn resolve_endpoint() -> Result<(IAudioEndpointVolume, String, u32), PlatformError> {
    unsafe {
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                .map_err(|e| failed("CoCreateInstance(MMDeviceEnumerator)", &e))?;
        let device = enumerator
            .GetDefaultAudioEndpoint(eRender, eMultimedia)
            .map_err(|e| failed("GetDefaultAudioEndpoint", &e))?;
        let endpoint: IAudioEndpointVolume = device
            .Activate(CLSCTX_ALL, None)
            .map_err(|e| failed("IMMDevice::Activate(IAudioEndpointVolume)", &e))?;
        let channels = endpoint
            .GetChannelCount()
            .map_err(|e| failed("GetChannelCount", &e))?;
        let name = device
            .OpenPropertyStore(STGM_READ)
            .and_then(|store: IPropertyStore| {
                // PKEY_Device_FriendlyName: fmtid a45c254e-...-4645, pid 14.
                let key = windows::Win32::Foundation::PROPERTYKEY {
                    fmtid: GUID::from_u128(0xa45c254e_df1c_4efd_8020_67d146a850e0),
                    pid: 14,
                };
                store.GetValue(&key)
            })
            .ok()
            .and_then(|value| value.Anonymous.Anonymous.Anonymous.pwszVal.to_string().ok())
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| "Default output".to_string());
        Ok((endpoint, name, channels))
    }
}

impl Control for WindowsControl {
    fn volume_master(&mut self) -> Result<f32, PlatformError> {
        unsafe {
            self.endpoint()?
                .GetMasterVolumeLevelScalar()
                .map_err(|e| failed("GetMasterVolumeLevelScalar", &e))
        }
    }

    fn set_volume_master(&mut self, value: f32) -> Result<(), PlatformError> {
        unsafe {
            self.endpoint()?
                .SetMasterVolumeLevelScalar(value.clamp(0.0, 1.0), &GUID::zeroed())
                .map_err(|e| failed("SetMasterVolumeLevelScalar", &e))
        }
    }

    fn volume_channel(&mut self, channel: u32) -> Result<f32, PlatformError> {
        unsafe {
            self.endpoint()?
                .GetChannelVolumeLevelScalar(channel)
                .map_err(|e| failed("GetChannelVolumeLevelScalar", &e))
        }
    }

    fn set_volume_channel(&mut self, channel: u32, value: f32) -> Result<(), PlatformError> {
        unsafe {
            self.endpoint()?
                .SetChannelVolumeLevelScalar(channel, value.clamp(0.0, 1.0), &GUID::zeroed())
                .map_err(|e| failed("SetChannelVolumeLevelScalar", &e))
        }
    }

    fn brightness(&mut self) -> Result<f32, PlatformError> {
        query_brightness().map(|level| f32::from(level) / 100.0)
    }

    fn set_brightness(&mut self, value: f32) -> Result<(), PlatformError> {
        set_brightness((value.clamp(0.0, 1.0) * 100.0).round() as u8)
    }

    fn output_info(&mut self) -> Result<OutputInfo, PlatformError> {
        self.endpoint()?;
        // Windows exposes no reliable user-mode headphone/plug detection;
        // the common heuristic — endpoint friendly-name switching to
        // "Headphones" when one is plugged — is what we report on.
        let headphones = self.output_name.to_lowercase().contains("headphone");
        Ok(OutputInfo {
            name: self.output_name.clone(),
            headphones,
            channels: self.channels,
        })
    }
}
