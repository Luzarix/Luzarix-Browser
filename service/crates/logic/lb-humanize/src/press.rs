//! Presses: where a hand presses in a box, and the click itself. People press as they arrive; a hand that had to wait
//! moves a little first.

use lb_api::common::input::{Modifier, MouseAction, MouseButton};

use crate::geometry::Point;
use crate::schedule::{Schedule, mouse};

/// A hand that has been still for longer moves a little before it presses, ms: people press as they arrive, and a press
/// out of complete rest is how programs do it.
const STILL_MS: f64 = 500.0;
/// How far it moves then, CSS px.
const STIR_PX: (f64, f64) = (1.5, 4.0);

impl Schedule {
    /// Where to press in a box: presses gather around its middle (direct input takes the middle).
    pub fn aim(&mut self, left: f64, top: f64, width: f64, height: f64) -> Point {
        let middle = Point::at(left + width / 2.0, top + height / 2.0);
        if !self.preset.natural {
            return middle;
        }
        let mut aside = |size: f64| {
            let off = self.noise.gaussian() * size / 5.0;
            off.clamp(-size / 2.0, size / 2.0)
        };
        let dx = aside(width);
        middle.offset(dx, aside(height))
    }

    /// Moves to `at`, a target `width` px wide, and clicks there as `click_here` does.
    pub fn click(
        &mut self,
        at: Point,
        width: f64,
        button: MouseButton,
        count: u8,
        modifiers: &[Modifier],
    ) {
        self.move_to(at, width);
        self.click_here(0.0, button, count, modifiers);
    }

    /// Clicks `button` `count` times where the pointer is, with the keys of `modifiers` held; up to `room` px around it
    /// the press reaches the same target.
    pub fn click_here(
        &mut self,
        room: f64,
        button: MouseButton,
        count: u8,
        modifiers: &[Modifier],
    ) {
        self.stir(room);
        let at = self.pointer;
        self.hold(modifiers);
        let natural = self.preset.natural;
        if natural {
            let pause = self.noise.lognormal(self.preset.aim_pause_ms, 0.35);
            self.wait(pause);
        }
        for press in 1..=count.max(1) {
            if press > 1 && natural {
                let gap = self.noise.lognormal(120.0, 0.25).min(300.0);
                self.wait(gap);
            }
            self.events.push((
                self.now_ms,
                mouse(MouseAction::Down, at, button, press, modifiers),
            ));
            if natural {
                let hold = self.noise.lognormal(self.preset.click_hold_ms, 0.2);
                self.wait(hold);
            }
            self.events.push((
                self.now_ms,
                mouse(MouseAction::Up, at, button, press, modifiers),
            ));
        }
        self.release(modifiers);
    }

    /// Moves the hand a little when it has been still for long: to a place at most `room` px away, or out and back when
    /// there is no room.
    pub fn stir(&mut self, room: f64) {
        if !self.preset.natural || self.rest_ms() < STILL_MS {
            return;
        }
        let (from, far) = (self.pointer, self.noise.between(STIR_PX.0, STIR_PX.1));
        let (sin, cos) = self.noise.between(0.0, std::f64::consts::TAU).sin_cos();
        let stays = room >= STIR_PX.0;
        let far = if stays { far.min(room) } else { far };
        self.move_to(from.offset(cos * far, sin * far), STIR_PX.1);
        if !stays {
            self.move_to(from, STIR_PX.1);
        }
    }
}
