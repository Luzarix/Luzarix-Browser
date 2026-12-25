//! Presses: a hand presses as it arrives; one that had to wait moves a little first, and stays where it may press.

use lb_api::common::input::{InputEvent, MouseAction, MouseButton, MouseEvent};
use lb_humanize::noise::Noise;
use lb_humanize::{Point, Preset, Schedule};
use lb_profile_schema::Seed;

const HERE: Point = Point { x: 300.0, y: 200.0 };

fn hand(preset: Preset, index: u64, rest_ms: f64) -> Schedule {
    let noise = Noise::for_schedule(&Seed::from_bytes([4; Seed::LEN]), index);
    Schedule::new(preset, noise, HERE).after_rest(rest_ms)
}

/// The mouse events of a click where the pointer is, with their times.
fn pressed(mut schedule: Schedule, room: f64) -> Vec<(u32, MouseEvent)> {
    schedule.click_here(room, MouseButton::Left, 1, &[]);
    let events = schedule.finish().0;
    let mouse = |event: InputEvent| match event {
        InputEvent::Mouse(mouse) => mouse,
        other => panic!("{other:?}"),
    };
    events
        .into_iter()
        .map(|e| (e.at_ms, mouse(e.event)))
        .collect()
}

/// The time of the last move, and the press.
fn arrival(events: &[(u32, MouseEvent)]) -> (Option<u32>, &(u32, MouseEvent)) {
    let down = events
        .iter()
        .position(|(_, e)| e.action == MouseAction::Down)
        .expect("a press");
    let moves = &events[..down];
    assert!(moves.iter().all(|(_, e)| e.action == MouseAction::Move));
    (moves.last().map(|(at, _)| *at), &events[down])
}

#[test]
fn a_hand_that_waited_moves_before_it_presses() {
    for index in 0..200 {
        let events = pressed(hand(Preset::natural(), index, 6000.0), 10.0);
        let (moved, (at, press)) = arrival(&events);
        let pause = at - moved.expect("a move before the press");
        assert!(
            (20..700).contains(&pause),
            "{index}: pressed after {pause} ms"
        );
        let far = HERE.distance(Point::at(press.x, press.y));
        assert!((1.0..=4.1).contains(&far), "{index}: {far} px away");
    }
}

#[test]
fn without_room_it_presses_where_it_was() {
    for room in [0.0, 1.0] {
        let events = pressed(hand(Preset::natural(), 1, f64::INFINITY), room);
        let (moved, (_, press)) = arrival(&events);
        assert!(moved.is_some());
        assert_eq!((press.x, press.y), (HERE.x, HERE.y));
        assert!(events.iter().any(|(_, e)| e.x != HERE.x || e.y != HERE.y));
    }
}

#[test]
fn a_hand_that_just_arrived_and_direct_input_only_press() {
    let direct = Preset {
        natural: false,
        ..Preset::natural()
    };
    for schedule in [hand(Preset::natural(), 0, 100.0), hand(direct, 0, 6000.0)] {
        let events = pressed(schedule, 10.0);
        assert_eq!(events.len(), 2, "{events:?}");
    }
}

#[test]
fn a_mouse_that_does_not_move_reports_nothing() {
    let mut schedule = hand(Preset::natural(), 0, 0.0);
    schedule.move_to(HERE, 24.0);
    assert_eq!(schedule.duration_ms(), 0.0);
    assert!(schedule.finish().0.is_empty());
}
