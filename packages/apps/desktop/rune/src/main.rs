use std::sync::Arc;

use openpad::state::State;
use openpad::theme;
use rune::{App, AppSpec, Cx, El, Tray, TrayEvent};

fn poll(s: &mut State, _t: f64, _tx: &mut rune::Tx) -> bool {
    s.drain_events()
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let dark = cx.system_dark();
    let kit = theme::linear_kit(dark);
    openpad::view::view(s, &kit)
}

fn main() {
    if std::env::var_os("OPENPAD_SELF_CHECK").is_some() {
        std::process::exit(openpad::worker::self_check());
    }
    let spec = AppSpec {
        poll: Some(poll),
        ..AppSpec::without_init("OpenPad", (940.0, 540.0), view)
    };
    // Background-first: closing the window keeps capture and the tray alive
    // (reopen via the tray menu), accessory mode keeps OpenPad out of the Dock
    // and Cmd-Tab like a menu-bar utility, and a closed window releases its
    // GPU device so idling in the background holds no UI memory.
    let app = App::new(spec)
        .keep_running()
        .accessory()
        .release_gpu_when_closed();
    // Menu-bar trays: two adjacent status items mirroring macOS's own Control
    // Center modules — a native speaker icon with the live volume percentage
    // and a native sun icon with the brightness percentage. The worker pushes
    // title updates directly — rune marshals them onto the main run loop —
    // and both menus offer Open/Quit.
    let make_tray = |spec: rune::TraySpec| {
        let app_handle = app.handle();
        Tray::new(spec, move |event| match event {
            TrayEvent::Activate { .. } => app_handle.open(),
            TrayEvent::Menu(id) => match id.as_str() {
                "open" => app_handle.open(),
                "quit" => app_handle.quit(),
                _ => {}
            },
            _ => {}
        })
    };
    let trays = match (
        make_tray(openpad::tray::volume_spec()),
        make_tray(openpad::tray::brightness_spec()),
    ) {
        (Ok(volume), Ok(brightness)) => Some(openpad::tray::Trays {
            volume: Arc::new(volume),
            brightness: Arc::new(brightness),
        }),
        (volume, brightness) => {
            if let Err(error) = volume {
                eprintln!("openpad: volume tray unavailable: {error}");
            }
            if let Err(error) = brightness {
                eprintln!("openpad: brightness tray unavailable: {error}");
            }
            None
        }
    };
    app.init(move || State::new(trays)).run();
}
