//! Dragging: a press, the way with the button held, a short rest over the target and the release.

use lb_api::common::input::{MouseAction, MouseButton};

use crate::geometry::Point;
use crate::schedule::{Schedule, mouse};

/// Steps of a direct drag, and the time of each, ms: a page needs more than one move to see a drag.
const STEPS: u32 = 10;
const STEP_MS: f64 = 16.0;
/// Least time the pointer rests over the target before the release, ms: the page answers whether it takes the drop.
const REST_MS: f64 = 120.0;

impl Schedule {
    /// The pointer comes into the window at `at`, without a way there.
    pub fn enter_at(&mut self, at: Point) {
        self.pointer = at;
    }

    /// Drags with `button` from `from` to `to`, a target `width` CSS px wide.
    pub fn drag(&mut self, from: Point, to: Point, width: f64, button: MouseButton) {
        self.move_to(from, width);
        self.stir(0.0);
        self.pause(self.preset.aim_pause_ms);
        let down = mouse(MouseAction::Down, from, button, 1, &[]);
        self.events.push((self.now_ms, down));
        self.pause(self.preset.click_hold_ms);
        self.drop_at(to, width, button);
    }

    /// Moves what the pointer holds with `button` to `to`, a target `width` CSS px wide, and lets it go there.
    pub fn drop_at(&mut self, to: Point, width: f64, button: MouseButton) {
        if self.preset.natural {
            self.move_to(to, width);
        } else {
            self.step_to(to);
        }
        let rest = self.now_ms + REST_MS;
        self.pause(2.0 * REST_MS);
        self.now_ms = self.now_ms.max(rest);
        let up = mouse(MouseAction::Up, to, button, 1, &[]);
        self.events.push((self.now_ms, up));
    }

    fn step_to(&mut self, to: Point) {
        let from = self.pointer;
        for step in 1..=STEPS {
            self.wait(STEP_MS);
            let part = f64::from(step) / f64::from(STEPS);
            let at = Point::at(
                from.x + (to.x - from.x) * part,
                from.y + (to.y - from.y) * part,
            );
            let event = mouse(MouseAction::Move, at, MouseButton::Left, 1, &[]);
            self.events.push((self.now_ms, event));
        }
        self.pointer = to;
    }
}
