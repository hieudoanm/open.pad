//! The worker: wires capture → engine → control and reports status to the UI.

use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Duration;

use rune::OverlayHandle;

use crate::config::{ChannelMode, Config};
use crate::engine::{Adjustment, Engine, EngineEvent, OutputState, Touch};
use crate::hud::Hud;
use crate::platform::{Capture, Control, PlatformControl, PlatformError};

#[derive(Debug, Clone)]
pub enum UiEvent {
    CaptureRunning {
        devices: usize,
        pad_ratio: f32,
    },
    CaptureFailed(String),
    TouchFrame(Vec<Touch>),
    GestureStarted {
        edge: crate::engine::Edge,
    },
    GestureEnded,
    Adjusted {
        label: String,
        adjustment: Adjustment,
    },
    ControlError(String),
    OutputInfo {
        name: String,
        headphones: bool,
    },
}

pub enum WorkerCommand {
    SetConfig(Config),
    Shutdown,
}

/// Output state adapter: reads live values through the platform control.
struct LiveOutput<'a> {
    control: &'a mut PlatformControl,
    per_channel: bool,
}

impl OutputState for LiveOutput<'_> {
    fn volume_master(&mut self) -> f32 {
        self.control.volume_master().unwrap_or(0.5)
    }
    fn volume_channel(&mut self, channel: u32) -> f32 {
        self.control.volume_channel(channel).unwrap_or(0.5)
    }
    fn brightness(&mut self) -> f32 {
        self.control.brightness().unwrap_or(0.5)
    }
    fn per_channel_active(&mut self) -> bool {
        self.per_channel
    }
}

pub struct WorkerHandle {
    pub events: Receiver<UiEvent>,
    pub commands: Sender<WorkerCommand>,
}

/// Starts the worker thread. Returns channels for the UI. The HUD handle is
/// driven straight from the worker thread — `OverlayHandle` is explicitly
/// cross-thread — so the bezel appears with the adjustment itself instead of
/// waiting on the main window's poll loop, which sleeps while idle.
pub fn start(config: Config, hud: Option<OverlayHandle<Hud>>) -> WorkerHandle {
    let (event_tx, events) = mpsc::channel();
    let (commands, command_rx) = mpsc::channel();
    std::thread::spawn(move || run_worker(config, command_rx, event_tx, hud));
    WorkerHandle { events, commands }
}

/// Contact-id multiset of a frame, for coalescing decisions. Frames with the
/// same signature are the same slide in progress; a changed signature is a
/// gesture boundary (lift or new touch) the engine must observe.
fn signature(frame: &[Touch]) -> Vec<i32> {
    let mut ids: Vec<i32> = frame.iter().map(|touch| touch.id).collect();
    ids.sort_unstable();
    ids
}

fn describe_adjustment(adjustment: Adjustment) -> String {
    match adjustment {
        Adjustment::VolumeMaster(value) => format!("volume {:.0}%", value * 100.0),
        Adjustment::VolumeChannel { channel, value } => format!(
            "{} channel {:.0}%",
            if channel == 1 { "left" } else { "right" },
            value * 100.0
        ),
        Adjustment::Brightness(value) => format!("brightness {:.0}%", value * 100.0),
    }
}

fn apply(control: &mut PlatformControl, adjustment: Adjustment) -> Result<(), PlatformError> {
    match adjustment {
        Adjustment::VolumeMaster(value) => control.set_volume_master(value),
        Adjustment::VolumeChannel { channel, value } => control.set_volume_channel(channel, value),
        Adjustment::Brightness(value) => control.set_brightness(value),
    }
}

// The worker loop is one linear pipeline (commands → capture retry → engine feed →
// reporting); extracting stages would only obscure the control flow.
#[allow(clippy::too_many_lines)]
fn run_worker(
    initial: Config,
    command_rx: Receiver<WorkerCommand>,
    events: Sender<UiEvent>,
    hud: Option<OverlayHandle<Hud>>,
) {
    let mut config = initial;
    let mut engine = Engine::new(config.clone());
    let mut control = PlatformControl::default();

    // report output info once at startup
    if let Ok(info) = control.output_info() {
        let _ = events.send(UiEvent::OutputInfo {
            name: info.name,
            headphones: info.headphones,
        });
    }

    let (contact_tx, contact_rx) = mpsc::channel::<Vec<Touch>>();
    let mut capture = match Capture::start(contact_tx) {
        Ok(guard) => {
            let _ = events.send(UiEvent::CaptureRunning {
                devices: guard.devices,
                pad_ratio: guard.aspect_ratio,
            });
            Some(guard)
        }
        Err(error) => {
            let _ = events.send(UiEvent::CaptureFailed(error.to_string()));
            None
        }
    };

    // Headphone/output detection is expensive (several CoreAudio property
    // round-trips); it changes only when devices do, so it is cached and
    // refreshed on the slow timer instead of being queried per frame.
    let mut headphones = control.output_info().is_ok_and(|info| info.headphones);
    let mut output_info_at = std::time::Instant::now();
    // Dedupe target writes: while a finger holds position the engine emits the
    // same absolute target every frame, and repeating that write is pure cost.
    let mut last_applied: Option<Adjustment> = None;
    let mut pending_frame: Option<Vec<Touch>> = None;
    loop {
        // commands first
        while let Ok(command) = command_rx.try_recv() {
            match command {
                WorkerCommand::SetConfig(new_config) => {
                    config = new_config;
                    engine.set_config(config.clone());
                    if let Ok(info) = control.output_info() {
                        headphones = info.headphones;
                        let _ = events.send(UiEvent::OutputInfo {
                            name: info.name,
                            headphones: info.headphones,
                        });
                    }
                }
                WorkerCommand::Shutdown => return,
            }
        }

        // lazily retry capture every 5 seconds when unavailable
        if capture.is_none() {
            let (retry_tx, retry_rx) = mpsc::channel::<Vec<Touch>>();
            match Capture::start(retry_tx) {
                Ok(guard) => {
                    let _ = events.send(UiEvent::CaptureRunning {
                        devices: guard.devices,
                        pad_ratio: guard.aspect_ratio,
                    });
                    capture = Some(guard);
                    // forwarder: merge retry stream into the main loop by
                    // leaking the receiver into a forwarding thread
                    let events_inner = events.clone();
                    std::thread::spawn(move || {
                        for frame in retry_rx {
                            let _ = events_inner.send(UiEvent::TouchFrame(frame));
                        }
                    });
                }
                Err(_) => std::thread::sleep(Duration::from_secs(5)),
            }
        }

        // engine feeding: take the newest available frame, coalescing queued
        // frames that share the same contact signature. The engine computes
        // absolute targets from the gesture baseline, so intermediate
        // positions of a slide are redundant — processing them only delays
        // the newest one, which is what lag feels like. Frames whose contact
        // signature changed are never coalesced away: a lift or a new touch
        // is a gesture boundary and is processed on the next iteration.
        let frame = match pending_frame.take() {
            Some(frame) => Some(frame),
            None => match contact_rx.recv_timeout(Duration::from_millis(100)) {
                Ok(frame) => Some(frame),
                Err(mpsc::RecvTimeoutError::Timeout) => None,
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    capture = None;
                    let _ = events.send(UiEvent::CaptureFailed("capture stream ended".to_string()));
                    None
                }
            },
        };
        if let Some(mut frame) = frame {
            while let Ok(newer) = contact_rx.try_recv() {
                if signature(&newer) == signature(&frame) {
                    frame = newer;
                } else {
                    pending_frame = Some(newer);
                    break;
                }
            }
            let _ = events.send(UiEvent::TouchFrame(frame.clone()));
            let per_channel = match config.channel_mode {
                ChannelMode::Always => true,
                ChannelMode::Never => false,
                ChannelMode::Auto => headphones,
            };
            let emitted = {
                let mut output = LiveOutput {
                    control: &mut control,
                    per_channel,
                };
                engine.feed(&frame, &mut output)
            };
            for event in emitted {
                match event {
                    EngineEvent::GestureStarted { edge } => {
                        last_applied = None;
                        let _ = events.send(UiEvent::GestureStarted { edge });
                    }
                    EngineEvent::GestureEnded { .. } => {
                        last_applied = None;
                        let _ = events.send(UiEvent::GestureEnded);
                    }
                    EngineEvent::Adjustment(adjustment) => {
                        let redundant = last_applied.is_some_and(|last| match (last, adjustment) {
                            (Adjustment::VolumeMaster(a), Adjustment::VolumeMaster(b))
                            | (Adjustment::Brightness(a), Adjustment::Brightness(b)) => {
                                (a - b).abs() < 0.002
                            }
                            (
                                Adjustment::VolumeChannel {
                                    channel: ca,
                                    value: a,
                                },
                                Adjustment::VolumeChannel {
                                    channel: cb,
                                    value: b,
                                },
                            ) => ca == cb && (a - b).abs() < 0.002,
                            _ => false,
                        });
                        if redundant {
                            continue;
                        }
                        last_applied = Some(adjustment);
                        let label = describe_adjustment(adjustment);
                        match apply(&mut control, adjustment) {
                            Ok(()) => {
                                if let Some(hud) = &hud {
                                    hud.update_urgent(move |h, _| h.adjust(adjustment));
                                    hud.show();
                                }
                                let _ = events.send(UiEvent::Adjusted { label, adjustment });
                            }
                            Err(error) => {
                                let _ = events.send(UiEvent::ControlError(error.to_string()));
                            }
                        }
                    }
                }
            }
        }

        if output_info_at.elapsed() > Duration::from_secs(10) {
            output_info_at = std::time::Instant::now();
            if let Ok(info) = control.output_info() {
                headphones = info.headphones;
                let _ = events.send(UiEvent::OutputInfo {
                    name: info.name,
                    headphones: info.headphones,
                });
            }
        }
    }
}

/// Headless platform validation: volume/brightness round-trips.
pub fn self_check() -> i32 {
    let mut failed = 0;
    let mut control = PlatformControl::default();

    let volume = control.volume_master();
    match volume {
        Ok(value) => {
            println!("[check] volume-read PASS {value:.2}");
            let restored = value;
            let probe = if value > 0.5 {
                value - 0.02
            } else {
                value + 0.02
            };
            let write = control
                .set_volume_master(probe)
                .and_then(|()| control.volume_master())
                .map(|after| (after - probe).abs() < 0.02);
            let _ = control.set_volume_master(restored);
            let ok = write.unwrap_or(false);
            println!(
                "[check] volume-write {} (restored)",
                if ok { "PASS" } else { "FAIL" }
            );
            if !ok {
                failed += 1;
            }
        }
        Err(error) => {
            println!("[check] volume-read FAIL {error}");
            failed += 1;
        }
    }

    match control.brightness() {
        Ok(value) => {
            println!("[check] brightness-read PASS {value:.2}");
            let probe = if value > 0.5 {
                value - 0.02
            } else {
                value + 0.02
            };
            let write = control
                .set_brightness(probe)
                .and_then(|()| control.brightness())
                .map(|after| (after - probe).abs() < 0.05);
            let _ = control.set_brightness(value);
            let ok = write.unwrap_or(false);
            println!(
                "[check] brightness-write {} (restored)",
                if ok { "PASS" } else { "FAIL" }
            );
            if !ok {
                failed += 1;
            }
        }
        Err(error) => {
            println!("[check] brightness-read FAIL {error}");
            failed += 1;
        }
    }

    match control.output_info() {
        Ok(info) => println!(
            "[check] output-info PASS {} headphones={}",
            info.name, info.headphones
        ),
        Err(error) => {
            println!("[check] output-info FAIL {error}");
            failed += 1;
        }
    }

    println!("[check] done, {failed} failed");
    i32::from(failed > 0)
}
