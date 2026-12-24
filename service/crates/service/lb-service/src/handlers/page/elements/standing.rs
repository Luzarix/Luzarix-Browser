//! How an element stands for an action: ready, out of view (and by how much), or out of reach and why. Pure: it reads
//! one answer of `element.locate`.

use lb_control::element::Located;
use lb_tracer_model::geometry::Rect;

/// What an action needs of the element.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Need {
    /// To be seen, whole when it fits.
    View,
    /// To be under the pointer.
    Pointer,
    /// To take a press.
    Press,
    /// To take a press and then text.
    Text,
}

/// How the element stands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Standing {
    /// The action can go on.
    Ready,
    /// The view has to be scrolled by so much first, CSS px.
    Away { x: f64, y: f64 },
    /// It cannot be acted on: it is …
    Blocked(&'static str),
}

/// Share of the view a covered element may be from its middle before scrolling is of no use (a header stays on top).
const NEAR_MIDDLE: f64 = 0.25;
/// Slack of "whole in view", px: layout is fractional, a wheel rolls whole notches.
const SLACK: f64 = 1.0;

/// How `found` stands for `need`.
pub(super) fn standing(found: &Located, need: Need) -> Standing {
    let state = &found.node.state;
    if state.disabled && matches!(need, Need::Press | Need::Text) {
        return Standing::Blocked("disabled");
    }
    if state.readonly && need == Need::Text {
        return Standing::Blocked("read-only");
    }
    let shown = found.node.geometry.as_ref().map(|g| g.viewport);
    let Some(place) = shown.filter(|r| r.width > 0.0 && r.height > 0.0) else {
        return Standing::Blocked("hidden");
    };
    let view = view_of(found);
    let across = Span::new(place.x, place.width, view.x, view.width);
    let down = Span::new(place.y, place.height, view.y, view.height);
    if need == Need::View {
        return away_unless(Span::whole, across, down).unwrap_or(Standing::Ready);
    }
    if found.press.is_some() {
        return Standing::Ready;
    }
    if let Some(away) = away_unless(Span::partly, across, down) {
        return away;
    }
    let y = down.to_middle();
    if y.abs() > NEAR_MIDDLE * view.height {
        return Standing::Away { x: 0.0, y };
    }
    Standing::Blocked("covered by another element")
}

/// The part of the viewport the element can be seen in: the scroller around it, or the whole viewport.
pub(super) fn view_of(found: &Located) -> Rect {
    found.scroller.unwrap_or(Rect {
        x: 0.0,
        y: 0.0,
        width: found.viewport.width,
        height: found.viewport.height,
    })
}

/// The part of `place` inside the viewport of `found`.
pub(super) fn in_viewport(place: Rect, found: &Located) -> Option<Rect> {
    let (x, y) = (place.x.max(0.0), place.y.max(0.0));
    let width = (place.x + place.width).min(found.viewport.width) - x;
    let height = (place.y + place.height).min(found.viewport.height) - y;
    (width > 0.0 && height > 0.0).then_some(Rect {
        x,
        y,
        width,
        height,
    })
}

/// The scroll that brings both axes to `enough`; `None` when they are.
fn away_unless(enough: fn(&Span) -> bool, across: Span, down: Span) -> Option<Standing> {
    let by = |span: Span| {
        if enough(&span) { 0.0 } else { span.to_middle() }
    };
    let (x, y) = (by(across), by(down));
    (x != 0.0 || y != 0.0).then_some(Standing::Away { x, y })
}

/// An element and its view along one axis.
#[derive(Debug, Clone, Copy)]
struct Span {
    from: f64,
    to: f64,
    view_from: f64,
    view_to: f64,
}

impl Span {
    fn new(start: f64, size: f64, view_start: f64, view_size: f64) -> Span {
        Span {
            from: start,
            to: start + size,
            view_from: view_start,
            view_to: view_start + view_size,
        }
    }

    fn partly(&self) -> bool {
        self.to > self.view_from + SLACK && self.from < self.view_to - SLACK
    }

    /// All of it is in view, or it fills the view.
    fn whole(&self) -> bool {
        let inside = self.from >= self.view_from - SLACK && self.to <= self.view_to + SLACK;
        let fills = self.from <= self.view_from + SLACK && self.to >= self.view_to - SLACK;
        inside || fills
    }

    /// How far to scroll for its middle to be in the middle of the view, or its start at the view's for a larger one.
    fn to_middle(self) -> f64 {
        if self.to - self.from > self.view_to - self.view_from {
            return self.from - self.view_from;
        }
        (self.from + self.to - self.view_from - self.view_to) / 2.0
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// A button at `y` (40 px high) of an 800 px view, pressable or not.
    fn button(y: f64, pressable: bool) -> Located {
        let place = json!({"x": 100, "y": y, "width": 200, "height": 40});
        let mut found = json!({
            "node": {"ref": "f0:n5", "role": "button",
                "geometry": {"viewport": place, "page": place, "visible_ratio": 1.0}},
            "viewport": {"width": 1200, "height": 800, "dpr": 1},
        });
        if pressable {
            found["press"] = json!({"x": 200, "y": y + 20.0, "area": place});
        }
        serde_json::from_value(found).expect("located")
    }

    #[test]
    fn a_reachable_element_is_ready() {
        assert_eq!(standing(&button(300.0, true), Need::Press), Standing::Ready);
        assert_eq!(standing(&button(300.0, true), Need::View), Standing::Ready);
    }

    #[test]
    fn elements_out_of_view_are_scrolled_to_the_middle() {
        let below = standing(&button(2000.0, false), Need::Press);
        assert_eq!(below, Standing::Away { x: 0.0, y: 1620.0 });
        let above = standing(&button(-500.0, false), Need::Pointer);
        assert_eq!(above, Standing::Away { x: 0.0, y: -880.0 });
        let cut = standing(&button(780.0, true), Need::View);
        assert_eq!(cut, Standing::Away { x: 0.0, y: 400.0 });
        assert_eq!(standing(&button(780.0, true), Need::Press), Standing::Ready);
    }

    #[test]
    fn a_scroller_is_the_view_of_what_is_inside() {
        let mut found = button(600.0, false);
        found.scroller = Some(Rect {
            x: 50.0,
            y: 100.0,
            width: 400.0,
            height: 200.0,
        });
        let away = standing(&found, Need::Press);
        assert_eq!(away, Standing::Away { x: 0.0, y: 420.0 });
    }

    #[test]
    fn a_covered_element_is_scrolled_away_from_the_edge_once() {
        let under_header = standing(&button(10.0, false), Need::Press);
        assert_eq!(under_header, Standing::Away { x: 0.0, y: -370.0 });
        let covered = standing(&button(400.0, false), Need::Press);
        assert_eq!(covered, Standing::Blocked("covered by another element"));
    }

    #[test]
    fn disabled_hidden_and_read_only_elements_are_blocked() {
        let mut found = button(300.0, true);
        found.node.state.readonly = true;
        assert_eq!(standing(&found, Need::Press), Standing::Ready);
        let text = standing(&found, Need::Text);
        assert_eq!(text, Standing::Blocked("read-only"));
        found.node.state.disabled = true;
        assert_eq!(standing(&found, Need::Pointer), Standing::Ready);
        let press = standing(&found, Need::Press);
        assert_eq!(press, Standing::Blocked("disabled"));
        found.node.geometry = None;
        let hidden = standing(&found, Need::Pointer);
        assert_eq!(hidden, Standing::Blocked("hidden"));
    }
}
