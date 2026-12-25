//! The worker: wires capture → engine → control and reports status to the UI.

use std::sync::mpsc::{self, Receiver, Sender};

use crate::config::Config;
use crate::engine::{Adjustment, OutputState, Touch};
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

/// Starts the worker thread. Returns channels for the UI.
pub fn start(config: Config, trays: Option<crate::tray::Trays>) -> WorkerHandle {
    let (event_tx, events) = mpsc::channel();
    let (commands, command_rx) = mpsc::channel();
    std::thread::spawn(move || run::run_worker(config, command_rx, event_tx, trays));
    WorkerHandle { events, commands }
}

/// Synthetic worker for e2e (`OPENPAD_MOCK=1`): emits plausible capture,
/// touch-frame and adjustment events without touching trackpad hardware or
/// system volume/brightness.
pub fn start_mock(_config: Config) -> WorkerHandle {
    let (event_tx, events) = mpsc::channel();
    let (commands, command_rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = event_tx.send(UiEvent::CaptureRunning {
            devices: 1,
            pad_ratio: crate::platform::DEFAULT_PAD_RATIO,
        });
        let _ = event_tx.send(UiEvent::OutputInfo {
            name: "Mock Output".into(),
            headphones: false,
        });
        let mut tick = 0u32;
        loop {
            // Drain commands so the channel never fills; config edits are
            // no-ops in mock mode.
            while command_rx.try_recv().is_ok() {}
            tick += 1;
            let phase = (tick as f32 * 0.04).sin();
            let touches = vec![
                Touch {
                    id: 1,
                    x: 0.93,
                    y: 0.5 + 0.28 * phase,
                },
                Touch {
                    id: 2,
                    x: 0.97,
                    y: 0.5 - 0.28 * phase,
                },
            ];
            let _ = event_tx.send(UiEvent::TouchFrame(touches));
            if tick.is_multiple_of(10) {
                let level = 0.5 + 0.2 * phase;
                let _ = event_tx.send(UiEvent::Adjusted {
                    label: format!("volume {:.0}%", level * 100.0),
                    adjustment: Adjustment::VolumeMaster(level),
                });
            }
            std::thread::sleep(std::time::Duration::from_millis(80));
        }
    });
    WorkerHandle { events, commands }
}
