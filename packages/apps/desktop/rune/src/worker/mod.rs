//! The worker: wires capture → engine → control and reports status to the UI.

use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};

use rune::{OverlayHandle, Tray};

use crate::config::Config;
use crate::engine::{Adjustment, OutputState, Touch};
use crate::hud::Hud;
use crate::platform::{Control, PlatformControl};

mod apply;
mod run;
mod selfcheck;

pub use selfcheck::self_check;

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
pub(super) struct LiveOutput<'a> {
    pub control: &'a mut PlatformControl,
    pub per_channel: bool,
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
pub fn start(
    config: Config,
    hud: Option<OverlayHandle<Hud>>,
    tray: Option<Arc<Tray>>,
) -> WorkerHandle {
    let (event_tx, events) = mpsc::channel();
    let (commands, command_rx) = mpsc::channel();
    std::thread::spawn(move || run::run_worker(config, command_rx, event_tx, hud, tray));
    WorkerHandle { events, commands }
}
