//! Schedules: the same seed gives the same events, another schedule of the profile different ones; events are in
//! time order, a click is preceded by a move to its point; direct input adds nothing.

use lb_api::common::input::{InputEvent, KeyAction, Modifier, MouseAction, MouseButton};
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

/// The key events of a schedule as `down Control`, `up a`, … with the modifiers held.
fn keys(schedule: Schedule) -> Vec<String> {
    let name = |key: &lb_api::common::input::KeyEvent| {
        let held = if key.modifiers.is_empty() { "" } else { "+" };
        let action = if key.action == KeyAction::Down {
            "down"
        } else {
            "up"
        };
        format!("{action} {held}{}", key.key.as_deref().unwrap_or("?"))
    };
    let events = schedule.finish().0;
    events
        .iter()
        .filter_map(|e| match &e.event {
            InputEvent::Key(key) => Some(name(key)),
            _ => None,
        })
        .collect()
}

#[test]
fn a_shortcut_holds_its_modifier_around_the_key() {
    let noise = Noise::for_schedule(&Seed::from_bytes([5; Seed::LEN]), 0);
    let mut schedule = Schedule::new(Preset::natural(), noise, Point::default());
    schedule.press_key("a", Some(Modifier::Control));
    assert!(schedule.duration_ms() > 60.0, "a person takes time");
    assert_eq!(
        keys(schedule),
        ["down +Control", "down +a", "up +a", "up Control"]
    );
}

#[test]
fn symbols_above_the_keys_are_typed_with_shift() {
    for (layout, shifts) in [("en-US", 1), ("ru-RU", 2)] {
        let noise = Noise::for_schedule(&Seed::from_bytes([6; Seed::LEN]), 0);
        let mut schedule =
            Schedule::new(Preset::natural(), noise, Point::default()).on_layout(layout);
        schedule.type_text(",!", false);
        let pressed = keys(schedule);
        let count = pressed.iter().filter(|key| *key == "down +Shift").count();
        assert_eq!(count, shifts, "{layout}: {pressed:?}");
    }
}

#[test]
fn alt_graph_and_dead_keys_type_what_the_layout_has_there() {
    for (layout, text, expected) in [
        (
            "de-DE",
            "@",
            vec!["down +AltGraph", "down +@", "up +@", "up AltGraph"],
        ),
        ("fr-FR", "ê", vec!["down Dead", "up Dead", "down e", "up e"]),
    ] {
        let noise = Noise::for_schedule(&Seed::from_bytes([9; Seed::LEN]), 0);
        let mut schedule =
            Schedule::new(Preset::natural(), noise, Point::default()).on_layout(layout);
        schedule.type_text(text, false);
        let mut pressed = keys(schedule);
        let mut expected: Vec<String> = expected.into_iter().map(String::from).collect();
        // A typist's next key may come before the last one is up.
        pressed.sort();
        expected.sort();
        assert_eq!(pressed, expected, "{layout}");
    }
}

#[test]
fn shift_stays_down_over_capitals_and_is_up_before_other_keys() {
    for index in 0..50 {
        let noise = Noise::for_schedule(&Seed::from_bytes([8; Seed::LEN]), index);
        let mut schedule = Schedule::new(Preset::natural(), noise, Point::default());
        schedule.type_text("ABc", false);
        let mut held = false;
        for key in keys(schedule) {
            match key.as_str() {
                "down +Shift" => assert!(!std::mem::replace(&mut held, true), "pressed twice"),
                "up Shift" => assert!(std::mem::replace(&mut held, false), "released twice"),
                "down +A" | "down +B" => assert!(held, "{key}"),
                "down c" => assert!(!held, "{key}"),
                other => assert_eq!(other.contains('+'), held, "{other}"),
            }
        }
        assert!(!held, "Shift is up at the end");
    }
}

#[test]
fn presses_gather_around_the_middle_of_a_box() {
    let mut points = Vec::new();
    for index in 0..200 {
        let noise = Noise::for_schedule(&Seed::from_bytes([7; Seed::LEN]), index);
        let mut schedule = Schedule::new(Preset::natural(), noise, Point::default());
        points.push(schedule.aim(100.0, 200.0, 80.0, 20.0));
    }
    assert!(
        points
            .iter()
            .all(|p| (100.0..=180.0).contains(&p.x) && (200.0..=220.0).contains(&p.y))
    );
    let mean = points.iter().map(|p| p.x).sum::<f64>() / points.len() as f64;
    assert!((mean - 140.0).abs() < 5.0, "mean {mean}");
    let direct = Preset {
        natural: false,
        ..Preset::natural()
    };
    let noise = Noise::for_schedule(&Seed::from_bytes([7; Seed::LEN]), 0);
    let middle = Schedule::new(direct, noise, Point::default()).aim(100.0, 200.0, 80.0, 20.0);
    assert_eq!(middle, Point::at(140.0, 210.0));
}
