//! Application state: config, worker wiring, and live telemetry.

use std::sync::mpsc::{Receiver, Sender};

use crate::config::{Config, config_path, load, save};
use crate::engine::{Edge, Touch};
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
    /// Light/dark override; `System` follows the OS appearance.
    pub theme: ThemeMode,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    System,
    Light,
    Dark,
}

impl ThemeMode {
    /// `RUNE_THEME=light|dark|system` overrides the OS appearance (used by e2e).
    pub fn from_env() -> Self {
        match std::env::var("RUNE_THEME").as_deref() {
            Ok("light") => Self::Light,
            Ok("dark") => Self::Dark,
            _ => Self::System,
        }
    }

    pub fn effective(self, system_dark: bool) -> bool {
        match self {
            Self::System => system_dark,
            Self::Light => false,
            Self::Dark => true,
        }
    }

    #[must_use]
    pub fn cycle(self) -> Self {
        match self {
            Self::System => Self::Light,
            Self::Light => Self::Dark,
            Self::Dark => Self::System,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::System => "Auto",
            Self::Light => "Light",
            Self::Dark => "Dark",
        }
    }
}

impl State {
    pub fn new(trays: Option<crate::tray::Trays>) -> Self {
        let config = load(&config_path());
        // `OPENPAD_MOCK=1` swaps the hardware worker for a synthetic one —
        // e2e/screenshots never touch the real trackpad or system volume.
        let worker = if std::env::var_os("OPENPAD_MOCK").is_some() {
            crate::worker::start_mock(config.clone())
        } else {
            start(config.clone(), trays)
        };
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
            theme: ThemeMode::from_env(),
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
