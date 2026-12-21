use openpad::state::State;
use openpad::theme;
use rune::{App, AppSpec, Cx, El};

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
    let mut app = App::new(spec);
    let hud = app.overlay(openpad::hud::spec(), openpad::hud::Hud::new());
    let hud_for_cb = hud.clone();
    hud.update(move |h, _| h.handle = Some(hud_for_cb));
    // Debug/demo hook: ramp the bezel through a few values so the overlay can
    // be verified (and screenshotted — demo mode disables capture exclusion).
    if std::env::var_os("OPENPAD_HUD_DEMO").is_some() {
        let demo = hud.clone();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(1200));
            for step in 0..=8 {
                let value = step as f32 / 8.0;
                demo.update(move |h, _| {
                    h.adjust(openpad::engine::Adjustment::VolumeMaster(value));
                });
                demo.show();
                eprintln!(
                    "hud-demo step={step} availability={:?} window={:?}",
                    demo.availability(),
                    demo.window_number()
                );
                std::thread::sleep(std::time::Duration::from_millis(700));
            }
        });
    }
    app.init(move || State::new(Some(hud))).run();
}
