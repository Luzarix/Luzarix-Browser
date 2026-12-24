//! Drags: the button goes down on the start point, stays down on the way and comes up on the target after a rest.

use lb_api::common::input::{InputEvent, MouseAction, MouseButton, MouseEvent};
use lb_humanize::noise::Noise;
use lb_humanize::{Point, Preset, Schedule};
use lb_profile_schema::Seed;

const FROM: Point = Point { x: 40.0, y: 50.0 };
const TO: Point = Point { x: 640.0, y: 360.0 };

fn direct() -> Preset {
    Preset {
        natural: false,
        ..Preset::natural()
    }
}

fn schedule(preset: Preset) -> Schedule {
    let noise = Noise::for_schedule(&Seed::from_bytes([7; Seed::LEN]), 0);
    Schedule::new(preset, noise, Point::at(10.0, 10.0))
}

fn mouse_events(schedule: Schedule) -> Vec<(u32, MouseEvent)> {
    let (events, _) = schedule.finish();
    let mouse = events.into_iter().filter_map(|event| match event.event {
        InputEvent::Mouse(mouse) => Some((event.at_ms, mouse)),
        _ => None,
    });
    mouse.collect()
}

fn position(events: &[(u32, MouseEvent)], action: MouseAction) -> usize {
    let found = events.iter().position(|(_, event)| event.action == action);
    found.expect("the action is played")
}

#[test]
fn a_drag_holds_the_button_on_the_way() {
    for preset in [Preset::natural(), direct()] {
        let mut drag = schedule(preset);
        drag.drag(FROM, TO, 24.0, MouseButton::Left);
        assert_eq!(drag.pointer(), TO);
        let events = mouse_events(drag);
        let (down, up) = (
            position(&events, MouseAction::Down),
            position(&events, MouseAction::Up),
        );
        assert_eq!((events[down].1.x, events[down].1.y), (FROM.x, FROM.y));
        assert_eq!((events[up].1.x, events[up].1.y), (TO.x, TO.y));
        assert_eq!(up, events.len() - 1);
        assert!(up - down > 5, "a page needs moves to see a drag");
        let rest = events[up].0 - events[up - 1].0;
        assert!(rest >= 119, "the pointer rests over the target: {rest} ms");
    }
}

#[test]
fn what_comes_with_the_pointer_is_only_let_go() {
    let mut drop = schedule(direct());
    drop.enter_at(FROM);
    drop.drop_at(TO, 24.0, MouseButton::Left);
    let events = mouse_events(drop);
    let pressed = events
        .iter()
        .any(|(_, event)| event.action == MouseAction::Down);
    assert!(!pressed, "the button was down already");
    let first = &events[0].1;
    assert!(first.x < 200.0, "the way starts at the edge: {first:?}");
}
