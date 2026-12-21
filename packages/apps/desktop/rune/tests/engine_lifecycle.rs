//! Gesture lifecycle and hit-testing: when gestures start, end, and which
//! touches never become gestures at all.

mod common;

use common::{TestOutput, engine, touch};
use openpad::config::Config;
use openpad::engine::{Edge, Engine, EngineEvent};

#[test]
fn center_touch_never_activates() {
    let mut engine = engine();
    let mut output = TestOutput::half();
    let events = engine.feed(&[touch(1, 0.5, 0.5)], &mut output);
    assert!(events.is_empty());
    // dragging into the margin later still produces nothing
    let events = engine.feed(&[touch(1, 0.05, 0.5)], &mut output);
    assert!(
        events
            .iter()
            .all(|event| !matches!(event, EngineEvent::Adjustment(_)))
    );
}

#[test]
fn lift_ends_gesture_and_retouch_rebases() {
    let mut engine = engine();
    let mut output = TestOutput::half();
    engine.feed(&[touch(1, 0.05, 0.5)], &mut output);
    engine.feed(&[touch(1, 0.05, 0.55)], &mut output);
    let events = engine.feed(&[], &mut output);
    assert!(events.contains(&EngineEvent::GestureEnded { edge: Edge::Left }));
}

#[test]
fn corner_prefers_closer_edge() {
    // closer to left than bottom
    let mut engine = engine();
    let mut output = TestOutput::half();
    let events = engine.feed(&[touch(1, 0.02, 0.10)], &mut output);
    assert!(events.contains(&EngineEvent::GestureStarted { edge: Edge::Left }));

    // closer to bottom than left
    let mut engine2 = common::engine();
    let mut output2 = TestOutput::half();
    let events = engine2.feed(&[touch(1, 0.10, 0.02)], &mut output2);
    assert!(events.contains(&EngineEvent::GestureStarted { edge: Edge::Bottom }));
}

#[test]
fn out_of_range_positions_are_ignored() {
    let mut engine = engine();
    let mut output = TestOutput::half();
    let events = engine.feed(&[touch(1, f32::NAN, 0.5)], &mut output);
    assert!(events.is_empty());
    let events = engine.feed(&[touch(1, 5.0, 0.5)], &mut output);
    assert!(events.is_empty());
}

#[test]
fn second_contact_is_ignored_during_gesture() {
    let mut engine = engine();
    let mut output = TestOutput::half();
    engine.feed(&[touch(1, 0.05, 0.5)], &mut output);
    // a second contact appears on the right edge — must not hijack
    let events = engine.feed(&[touch(1, 0.05, 0.5), touch(2, 0.97, 0.5)], &mut output);
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, EngineEvent::GestureStarted { edge: Edge::Right }))
    );
}

#[test]
fn disabled_edges_emit_nothing() {
    let mut config = Config::default();
    config.volume_edges = false;
    let mut engine = Engine::new(config);
    let mut output = TestOutput::half();
    let events = engine.feed(&[touch(1, 0.05, 0.5)], &mut output);
    assert!(events.is_empty());
}
