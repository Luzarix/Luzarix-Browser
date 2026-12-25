//! Where in an element a press reaches it.

use lb_control::element::PressSpot;
use lb_humanize::Point;
use lb_tracer_model::geometry::Rect;

pub(super) fn holds(area: Rect, at: Point) -> bool {
    at.x > area.x && at.y > area.y && at.x < area.x + area.width && at.y < area.y + area.height
}

/// How far a point in `area` can move in any direction without leaving it; 0 outside.
pub(super) fn room_around(area: Rect, at: Point) -> f64 {
    let across = (at.x - area.x).min(area.x + area.width - at.x);
    let down = (at.y - area.y).min(area.y + area.height - at.y);
    across.min(down).max(0.0)
}

/// A press at `at` reaches the element.
pub(super) fn on_spot(press: PressSpot, at: Point) -> bool {
    holds(press.area, at) || at.distance(Point::at(press.x, press.y)) < 0.75
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_point_has_room_up_to_the_nearest_edge() {
        let area = Rect {
            x: 10.0,
            y: 20.0,
            width: 100.0,
            height: 30.0,
        };
        assert_eq!(room_around(area, Point::at(60.0, 40.0)), 10.0);
        assert_eq!(room_around(area, Point::at(12.0, 35.0)), 2.0);
        assert_eq!(room_around(area, Point::at(5.0, 35.0)), 0.0);
    }
}
