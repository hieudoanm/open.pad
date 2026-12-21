//! The worker loop: one linear pipeline of commands → capture retry →
//! engine feed → apply/report. Runs on its own thread; the HUD handle is
//! driven straight from here because `OverlayHandle` is explicitly
//! cross-thread — the bezel appears with the adjustment itself instead of
//! waiting on the main window's poll loop, which sleeps while idle.

use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Duration;

use rune::{OverlayHandle, Tray};

use super::apply::{apply, describe, redundant};
use super::{LiveOutput, UiEvent, WorkerCommand};
use crate::config::{ChannelMode, Config};
use crate::engine::{Engine, EngineEvent, Touch};
use crate::hud::Hud;
use crate::platform::{Capture, Control, PlatformControl};

/// Contact-id multiset of a frame, for coalescing decisions. Frames with the
/// same signature are the same slide in progress; a changed signature is a
/// gesture boundary (lift or new touch) the engine must observe.
fn signature(frame: &[Touch]) -> Vec<i32> {
    let mut ids: Vec<i32> = frame.iter().map(|touch| touch.id).collect();
    ids.sort_unstable();
    ids
}

/// Starts capture and reports the outcome, one shared sender for every
/// (re)start so recovered capture feeds the same engine pipeline.
fn start_capture(
    contact_tx: &Sender<Vec<Touch>>,
    events: &Sender<UiEvent>,
) -> Option<crate::platform::CaptureGuard> {
    match Capture::start(contact_tx.clone()) {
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
    }
}

fn report_output(control: &mut PlatformControl, events: &Sender<UiEvent>) -> bool {
    match control.output_info() {
        Ok(info) => {
            let _ = events.send(UiEvent::OutputInfo {
                name: info.name,
                headphones: info.headphones,
            });
            info.headphones
        }
        Err(_) => false,
    }
}

// The worker loop is one linear pipeline (commands → capture retry → engine feed →
// reporting); extracting stages would only obscure the control flow.
#[allow(clippy::too_many_lines)]
pub(super) fn run_worker(
    initial: Config,
    command_rx: Receiver<WorkerCommand>,
    events: Sender<UiEvent>,
    hud: Option<OverlayHandle<Hud>>,
    tray: Option<Arc<Tray>>,
) {
    let mut config = initial;
    let mut engine = Engine::new(config.clone());
    let mut control = PlatformControl::default();

    // Menu-bar levels: tracked from live queries and adjustment values,
    // pushed to the tray only when the rendered title actually changes.
    let mut level_volume: Option<f32> = control.volume_master().ok();
    let mut level_brightness: Option<f32> = control.brightness().ok();
    let mut last_title = String::new();
    let push_tray = |tray: &Option<Arc<Tray>>,
                     volume: Option<f32>,
                     brightness: Option<f32>,
                     last: &mut String| {
        if let Some(tray) = tray {
            let title = crate::tray::levels_title(volume, brightness);
            if title != *last {
                tray.set_title(&title);
                *last = title;
            }
        }
    };
    push_tray(&tray, level_volume, level_brightness, &mut last_title);

    // Headphone/output detection is expensive (several property round-trips);
    // it changes only when devices do, so it is cached and refreshed on the
    // slow timer instead of being queried per frame.
    let mut headphones = report_output(&mut control, &events);
    let mut output_info_at = std::time::Instant::now();

    // One contact channel for the worker's lifetime: every capture (re)start
    // receives a clone of the sender, so capture recovered by the retry loop
    // feeds the engine through the very same path as the initial stream.
    let (contact_tx, contact_rx) = mpsc::channel::<Vec<Touch>>();
    let mut capture = start_capture(&contact_tx, &events);

    // Dedupe target writes: while a finger holds position the engine emits
    // the same absolute target every frame, and repeating that write is cost.
    let mut last_applied: Option<crate::engine::Adjustment> = None;
    let mut pending_frame: Option<Vec<Touch>> = None;
    loop {
        // commands first
        while let Ok(command) = command_rx.try_recv() {
            match command {
                WorkerCommand::SetConfig(new_config) => {
                    config = new_config;
                    engine.set_config(config.clone());
                    headphones = report_output(&mut control, &events);
                }
                WorkerCommand::Shutdown => return,
            }
        }

        // lazily retry capture every 5 seconds when unavailable
        if capture.is_none() {
            capture = start_capture(&contact_tx, &events);
            if capture.is_none() {
                std::thread::sleep(Duration::from_secs(5));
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
                        if redundant(last_applied, adjustment) {
                            continue;
                        }
                        last_applied = Some(adjustment);
                        let label = describe(adjustment);
                        match apply(&mut control, adjustment) {
                            Ok(()) => {
                                if let Some(hud) = &hud {
                                    hud.update_urgent(move |h, _| h.adjust(adjustment));
                                    hud.show();
                                }
                                match adjustment {
                                    crate::engine::Adjustment::Brightness(value) => {
                                        level_brightness = Some(value);
                                    }
                                    crate::engine::Adjustment::VolumeMaster(value)
                                    | crate::engine::Adjustment::VolumeChannel { value, .. } => {
                                        level_volume = Some(value);
                                    }
                                }
                                push_tray(&tray, level_volume, level_brightness, &mut last_title);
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
            headphones = report_output(&mut control, &events);
            if let Ok(value) = control.volume_master() {
                level_volume = Some(value);
            }
            if let Ok(value) = control.brightness() {
                level_brightness = Some(value);
            }
            push_tray(&tray, level_volume, level_brightness, &mut last_title);
        }
    }
}
