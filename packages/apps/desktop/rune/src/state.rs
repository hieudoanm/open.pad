//! Application state: config, worker wiring, and live telemetry.

use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender};

use rune::{OverlayHandle, Tray};

use crate::config::{Config, config_path, load, save};
use crate::engine::{Edge, Touch};
use crate::hud::Hud;
use crate::worker::{UiEvent, WorkerCommand, start};

pub enum CaptureStatus {
    Starting,
    Running { devices: usize },
    Failed(String),
}

pub struct State {
    /// Physical width/height ratio of the trackpad surface.
    pub pad_ratio: f32,
    pub config: Config,
    pub capture: CaptureStatus,
    pub output_name: String,
    pub headphones: bool,
    pub last_action: String,
    pub control_error: String,
    pub save_error: String,
    pub gesture_edge: Option<Edge>,
    pub touches: Vec<Touch>,
    pub frame_count: u64,
    pub worker_commands: Sender<WorkerCommand>,
    pub worker_events: Receiver<UiEvent>,
}

impl State {
    pub fn new(hud: Option<OverlayHandle<Hud>>, tray: Option<Arc<Tray>>) -> Self {
        let config = load(&config_path());
        let worker = start(config.clone(), hud, tray);
        Self {
            pad_ratio: crate::platform::DEFAULT_PAD_RATIO,
            config,
            capture: CaptureStatus::Starting,
            output_name: String::new(),
            headphones: false,
            last_action: String::new(),
            control_error: String::new(),
            save_error: String::new(),
            gesture_edge: None,
            touches: Vec::new(),
            frame_count: 0,
            worker_commands: worker.commands,
            worker_events: worker.events,
        }
    }

    /// Drain pending worker events; returns true when anything changed.
    pub fn drain_events(&mut self) -> bool {
        let mut changed = false;
        while let Ok(event) = self.worker_events.try_recv() {
            changed = true;
            match event {
                UiEvent::CaptureRunning { devices, pad_ratio } => {
                    self.capture = CaptureStatus::Running { devices };
                    self.pad_ratio = pad_ratio;
                }
                UiEvent::CaptureFailed(reason) => {
                    self.capture = CaptureStatus::Failed(reason);
                }
                UiEvent::TouchFrame(frame) => {
                    self.touches = frame;
                    self.frame_count += 1;
                }
                UiEvent::GestureStarted { edge } => {
                    self.gesture_edge = Some(edge);
                }
                UiEvent::GestureEnded => {
                    self.gesture_edge = None;
                }
                UiEvent::Adjusted { label, .. } => {
                    self.last_action = label;
                    self.control_error.clear();
                }
                UiEvent::ControlError(error) => {
                    self.control_error = error;
                }
                UiEvent::OutputInfo { name, headphones } => {
                    self.output_name = name;
                    self.headphones = headphones;
                }
            }
        }
        changed
    }
}

/// Propagate the current config to the worker and persist it.
pub fn commit_config(state: &mut State, persist: bool) {
    state.config = state.config.clone().clamped();
    let _ = state
        .worker_commands
        .send(WorkerCommand::SetConfig(state.config.clone()));
    if persist {
        match save(&config_path(), &state.config) {
            Ok(()) => state.save_error.clear(),
            Err(error) => state.save_error = error,
        }
    }
}
