//! Dial semantics: axis mapping per edge, direction inversion and
//! sensitivity scaling.

mod common;

use common::{TestOutput, engine, touch};
use openpad::config::Config;
use openpad::engine::{Adjustment, Engine, EngineEvent};

#[test]
fn left_edge_up_drag_increases_volume() {
    let mut engine = engine();
    let mut output = TestOutput::half();
    engine.feed(&[touch(1, 0.05, 0.5)], &mut output);
    let events = engine.feed(&[touch(1, 0.05, 0.6)], &mut output);
    assert!(events.iter().any(|event| matches!(
        event,
        EngineEvent::Adjustment(Adjustment::VolumeMaster(value)) if *value > 0.5
    )));
}

#[test]
fn downward_drag_decreases_volume() {
    let mut engine = engine();
    let mut output = TestOutput::half();
    engine.feed(&[touch(1, 0.05, 0.5)], &mut output);
    let events = engine.feed(&[touch(1, 0.05, 0.4)], &mut output);
    assert!(events.iter().any(|event| matches!(
        event,
        EngineEvent::Adjustment(Adjustment::VolumeMaster(value)) if *value < 0.5
    )));
}

#[test]
fn top_edge_rightward_drag_increases_brightness() {
    let mut engine = engine();
    let mut output = TestOutput::half();
    engine.feed(&[touch(1, 0.4, 0.97)], &mut output);
    let events = engine.feed(&[touch(1, 0.6, 0.97)], &mut output);
    assert!(events.iter().any(|event| matches!(
        event,
        EngineEvent::Adjustment(Adjustment::Brightness(value)) if *value > 0.5
    )));
}

#[test]
fn top_edge_leftward_drag_decreases_brightness() {
    let mut engine = engine();
    let mut output = TestOutput::half();
    engine.feed(&[touch(1, 0.6, 0.97)], &mut output);
    let events = engine.feed(&[touch(1, 0.4, 0.97)], &mut output);
    assert!(events.iter().any(|event| matches!(
        event,
        EngineEvent::Adjustment(Adjustment::Brightness(value)) if *value < 0.5
    )));
}

#[test]
fn volume_edges_ignore_horizontal_travel() {
    let mut engine = engine();
    let mut output = TestOutput::half();
    engine.feed(&[touch(1, 0.05, 0.5)], &mut output);
    // horizontal-only movement inside the margin: no volume change
    let events = engine.feed(&[touch(1, 0.09, 0.5)], &mut output);
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, EngineEvent::Adjustment(_)))
    );
}

#[test]
fn brightness_edges_ignore_vertical_travel() {
    let mut engine = engine();
    let mut output = TestOutput::half();
    engine.feed(&[touch(1, 0.5, 0.97)], &mut output);
    // vertical-only movement inside the margin: no brightness change
    let events = engine.feed(&[touch(1, 0.5, 0.93)], &mut output);
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, EngineEvent::Adjustment(_)))
    );
}

#[test]
fn invert_direction_flips_polarity() {
    let mut config = Config::default();
    config.invert_direction = true;
    let mut engine = Engine::new(config);
    let mut output = TestOutput::half();
    engine.feed(&[touch(1, 0.05, 0.5)], &mut output);
    let events = engine.feed(&[touch(1, 0.05, 0.6)], &mut output);
    assert!(events.iter().any(|event| matches!(
        event,
        EngineEvent::Adjustment(Adjustment::VolumeMaster(value)) if *value < 0.5
    )));
}

#[test]
fn sensitivity_scales_adjustment() {
    let mut config = Config::default();
    config.sensitivity = 2.0;
    let mut engine = Engine::new(config);
    let mut output = TestOutput {
        master: 0.4,
        brightness: 0.5,
    };
    engine.feed(&[touch(1, 0.05, 0.5)], &mut output);
    let events = engine.feed(&[touch(1, 0.05, 0.6)], &mut output);
    let value = events.iter().find_map(|event| match event {
        EngineEvent::Adjustment(Adjustment::VolumeMaster(value)) => Some(*value),
        _ => None,
    });
    assert!((value.unwrap_or(0.0) - 0.6).abs() < 0.01);
}
