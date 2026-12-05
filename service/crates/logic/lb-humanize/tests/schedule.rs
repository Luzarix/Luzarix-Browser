//! Schedules: the same seed gives the same events, another schedule of the profile different ones; events are in
//! time order, a click is preceded by a move to its point; direct input adds nothing.

use lb_api::common::input::{InputEvent, KeyAction, MouseAction, MouseButton};
use lb_humanize::noise::Noise;
use lb_humanize::{Point, Preset, Schedule, ScrollDevice};
use lb_profile_schema::Seed;

fn build(
    seed: u8,
    index: u64,
    preset: Preset,
) -> Vec<lb_api::methods::input::schedule::ScheduledEvent> {
    let noise = Noise::for_schedule(&Seed::from_bytes([seed; Seed::LEN]), index);
    let mut schedule = Schedule::new(preset, noise, Point::at(10.0, 10.0));
    schedule.click(
        Point::at(640.0, 360.0),
        80.0,
        MouseButton::Left,
        1,
        false,
        &[],
    );
    schedule.type_text("Hello, world", false);
    schedule.scroll(400.0, ScrollDevice::WheelMouse);
    schedule.finish().0
}

#[test]
fn the_same_seed_gives_the_same_schedule() {
    let preset = Preset::natural();
    assert_eq!(build(1, 0, preset), build(1, 0, preset));
    assert_ne!(
        build(1, 0, preset),
        build(1, 1, preset),
        "the next schedule differs"
    );
    assert_ne!(
        build(1, 0, preset),
        build(2, 0, preset),
        "another profile differs"
    );
}

#[test]
fn events_are_ordered_and_a_click_follows_a_move() {
    let events = build(3, 0, Preset::natural());
    assert!(events.windows(2).all(|w| w[0].at_ms <= w[1].at_ms));
    let down = events
        .iter()
        .position(|e| matches!(&e.event, InputEvent::Mouse(m) if m.action == MouseAction::Down))
        .expect("a press");
    assert!(down > 10, "moves first");
    let InputEvent::Mouse(before) = &events[down - 1].event else {
        panic!("a move before the press");
    };
    assert_eq!(
        (before.action, before.x, before.y),
        (MouseAction::Move, 640.0, 360.0)
    );
    let shift = events
        .iter()
        .filter(|e| matches!(&e.event, InputEvent::Key(k) if k.key.as_deref() == Some("Shift")))
        .count();
    assert_eq!(shift, 2, "Shift around the capital H");
}

#[test]
fn direct_input_adds_no_movement_or_delays() {
    let direct = Preset {
        natural: false,
        ..Preset::natural()
    };
    let events = build(4, 0, direct);
    assert!(events.iter().all(|e| e.at_ms == 0));
    let kinds: Vec<&str> = events
        .iter()
        .map(|e| match &e.event {
            InputEvent::Mouse(m) if m.action == MouseAction::Move => "move",
            InputEvent::Mouse(_) => "button",
            InputEvent::Text(_) => "text",
            InputEvent::Wheel(_) => "wheel",
            InputEvent::Key(k) if k.action == KeyAction::Down => "key",
            _ => "other",
        })
        .collect();
    assert_eq!(kinds, ["move", "button", "button", "text", "wheel"]);
}
