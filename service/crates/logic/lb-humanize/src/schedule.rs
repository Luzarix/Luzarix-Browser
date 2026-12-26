//! Actions in order → the events of an `input.schedule`. The schedule remembers where the pointer is, so a click
//! always comes after a move to its point (unless `raw`), and keeps one draw stream for all its actions.

use lb_api::common::input::{
    DeltaMode, InputEvent, Modifier, MouseAction, MouseButton, MouseEvent, WheelEvent,
};
use lb_api::methods::input::schedule::ScheduledEvent;

use crate::geometry::Point;
use crate::keyboard::layout::Keyboard;
use crate::noise::Noise;
use crate::pointer::plan_move;
use crate::preset::Preset;
use crate::scroll::{ScrollDevice, plan_scroll};
use crate::typing::{Held, held_modifiers};

/// A schedule being built.
#[derive(Debug, Clone)]
pub struct Schedule {
    pub(crate) preset: Preset,
    pub(crate) noise: Noise,
    pub(crate) keyboard: Keyboard,
    pub(crate) pointer: Point,
    pub(crate) now_ms: f64,
    /// When the pointer last moved; before the schedule began when negative.
    pub(crate) moved_ms: f64,
    pub(crate) events: Vec<(f64, InputEvent)>,
    /// Shift and AltGr, when a typed character left them down.
    pub(crate) held: [Option<Held>; 2],
}

impl Schedule {
    /// An empty schedule of a profile whose pointer is at `pointer`.
    pub fn new(preset: Preset, noise: Noise, pointer: Point) -> Schedule {
        Schedule {
            preset,
            noise,
            keyboard: Keyboard::of("en-US"),
            pointer,
            now_ms: 0.0,
            moved_ms: 0.0,
            events: Vec::new(),
            held: [None; 2],
        }
    }

    /// The same, typing on the keyboard layout `layout` (`en-US` without it).
    pub fn on_layout(mut self, layout: &str) -> Schedule {
        self.keyboard = Keyboard::of(layout);
        self
    }

    /// The same, the pointer still for `ms` before the schedule begins (moving until then without it).
    pub fn after_rest(mut self, ms: f64) -> Schedule {
        self.moved_ms = -ms;
        self
    }

    /// How long the pointer has been still after the actions so far, ms.
    pub fn rest_ms(&self) -> f64 {
        self.now_ms - self.moved_ms
    }

    /// Where the pointer is after the actions so far.
    pub fn pointer(&self) -> Point {
        self.pointer
    }

    /// Length of the schedule so far, ms.
    pub fn duration_ms(&self) -> f64 {
        self.now_ms
    }

    /// Does nothing for `ms`.
    pub fn wait(&mut self, ms: f64) {
        self.now_ms += ms.max(0.0);
    }

    /// Moves the pointer to `to`, a target `width` CSS px wide.
    pub fn move_to(&mut self, to: Point, width: f64) {
        if self.preset.natural && self.pointer.distance(to) < 0.5 {
            self.pointer = to;
            return; // a mouse that does not move reports nothing
        }
        let begin = self.now_ms;
        for sample in plan_move(self.pointer, to, width, &self.preset, &mut self.noise) {
            self.now_ms = begin + sample.at_ms;
            let event = mouse(MouseAction::Move, sample.point, MouseButton::Left, 1, &[]);
            self.events.push((self.now_ms, event));
        }
        self.pointer = to;
        self.moved_ms = self.now_ms;
    }

    /// Waits as long as a person does between two actions, `median_ms` in the middle; direct input goes on at once.
    pub fn pause(&mut self, median_ms: f64) {
        if self.preset.natural {
            let ms = self.noise.lognormal(median_ms, 0.3);
            self.wait(ms);
        }
    }

    /// Scrolls by `delta_y` px with the profile's scrolling device, the pointer where it is.
    pub fn scroll(&mut self, delta_y: f64, device: ScrollDevice) {
        self.wheel(delta_y, device, &[], |delta| (0.0, delta));
    }

    /// Scrolls sideways by `delta_x` px: a mouse does it with Shift held.
    pub fn scroll_sideways(&mut self, delta_x: f64, device: ScrollDevice) {
        let held: &[Modifier] = match device {
            ScrollDevice::WheelMouse => &[Modifier::Shift],
            ScrollDevice::Trackpad => &[],
        };
        self.hold(held);
        self.wheel(delta_x, device, held, |delta| (delta, 0.0));
        self.release(held);
    }

    fn wheel(
        &mut self,
        distance: f64,
        device: ScrollDevice,
        held: &[Modifier],
        axes: fn(f64) -> (f64, f64),
    ) {
        let begin = self.now_ms;
        for (at, delta) in plan_scroll(distance, device, &self.preset, &mut self.noise) {
            self.now_ms = begin + at;
            let (delta_x, delta_y) = axes(delta);
            let event = InputEvent::Wheel(WheelEvent {
                x: self.pointer.x,
                y: self.pointer.y,
                delta_x,
                delta_y,
                delta_mode: DeltaMode::Pixel,
                modifiers: held.to_vec(),
            });
            self.events.push((self.now_ms, event));
        }
    }

    /// The events in time order (key releases may overlap the next press: a typist's rollover), and the draw stream
    /// for the next schedule of the profile.
    pub fn finish(self) -> (Vec<ScheduledEvent>, Noise) {
        let mut events = self.events;
        events.sort_by(|a, b| a.0.total_cmp(&b.0));
        held_modifiers(&mut events);
        let scheduled = events
            .into_iter()
            .map(|(at, event)| ScheduledEvent {
                at_ms: at.round().clamp(0.0, f64::from(u32::MAX)) as u32,
                event,
            })
            .collect();
        (scheduled, self.noise)
    }
}

pub(crate) fn mouse(
    action: MouseAction,
    at: Point,
    button: MouseButton,
    count: u8,
    modifiers: &[Modifier],
) -> InputEvent {
    InputEvent::Mouse(MouseEvent {
        action,
        x: at.x,
        y: at.y,
        button,
        click_count: count,
        modifiers: modifiers.to_vec(),
    })
}
