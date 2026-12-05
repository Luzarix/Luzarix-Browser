//! Actions in order → the events of an `input.schedule`. The schedule remembers where the pointer is, so a click
//! always comes after a move to its point (unless `raw`), and keeps one draw stream for all its actions.

use lb_api::common::input::{
    DeltaMode, InputEvent, KeyAction, KeyEvent, Modifier, MouseAction, MouseButton, MouseEvent,
    TextEvent, WheelEvent,
};
use lb_api::methods::input::schedule::ScheduledEvent;

use crate::geometry::Point;
use crate::keyboard::{Key, plan_text};
use crate::noise::Noise;
use crate::pointer::plan_move;
use crate::preset::Preset;
use crate::scroll::{ScrollDevice, plan_scroll};

/// A schedule being built.
#[derive(Debug, Clone)]
pub struct Schedule {
    preset: Preset,
    noise: Noise,
    pointer: Point,
    now_ms: f64,
    events: Vec<(f64, InputEvent)>,
}

impl Schedule {
    /// An empty schedule of a profile whose pointer is at `pointer`.
    pub fn new(preset: Preset, noise: Noise, pointer: Point) -> Schedule {
        Schedule {
            preset,
            noise,
            pointer,
            now_ms: 0.0,
            events: Vec::new(),
        }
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
        let begin = self.now_ms;
        for sample in plan_move(self.pointer, to, width, &self.preset, &mut self.noise) {
            self.now_ms = begin + sample.at_ms;
            let event = mouse(MouseAction::Move, sample.point, MouseButton::Left, 1, &[]);
            self.events.push((self.now_ms, event));
        }
        self.pointer = to;
    }

    /// Clicks `button` `count` times at `at` (a target `width` px wide), moving there first unless `raw`.
    pub fn click(
        &mut self,
        at: Point,
        width: f64,
        button: MouseButton,
        count: u8,
        raw: bool,
        modifiers: &[Modifier],
    ) {
        if !raw {
            self.move_to(at, width);
        }
        self.pointer = at;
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
    }

    /// Types `text` key by key (direct input commits it at once); `typos` lets some letters slip and be corrected.
    pub fn type_text(&mut self, text: &str, typos: bool) {
        if !self.preset.natural {
            self.events.push((
                self.now_ms,
                InputEvent::Text(TextEvent {
                    text: text.to_string(),
                }),
            ));
            return;
        }
        let strokes = plan_text(text, typos, &self.preset, &mut self.noise);
        for stroke in strokes {
            self.now_ms += stroke.timing.flight_ms;
            let release = self.now_ms + stroke.timing.hold_ms;
            match stroke.key {
                Key::Commit(text) => self
                    .events
                    .push((self.now_ms, InputEvent::Text(TextEvent { text }))),
                Key::Char(c) => self.key_pair(c.to_string(), c.is_uppercase(), release),
                Key::Named(name) => self.key_pair(name.to_string(), false, release),
            }
        }
    }

    /// Scrolls by `delta_y` px with the profile's scrolling device, the pointer where it is.
    pub fn scroll(&mut self, delta_y: f64, device: ScrollDevice) {
        let begin = self.now_ms;
        for (at, delta) in plan_scroll(delta_y, device, &self.preset, &mut self.noise) {
            self.now_ms = begin + at;
            let event = InputEvent::Wheel(WheelEvent {
                x: self.pointer.x,
                y: self.pointer.y,
                delta_x: 0.0,
                delta_y: delta,
                delta_mode: DeltaMode::Pixel,
                modifiers: Vec::new(),
            });
            self.events.push((self.now_ms, event));
        }
    }

    /// The events in time order (key releases may overlap the next press: a typist's rollover), and the draw stream
    /// for the next schedule of the profile.
    pub fn finish(self) -> (Vec<ScheduledEvent>, Noise) {
        let mut events = self.events;
        events.sort_by(|a, b| a.0.total_cmp(&b.0));
        let scheduled = events
            .into_iter()
            .map(|(at, event)| ScheduledEvent {
                at_ms: at.round().clamp(0.0, f64::from(u32::MAX)) as u32,
                event,
            })
            .collect();
        (scheduled, self.noise)
    }

    /// A key press now and its release at `release`; a capital is typed with Shift held around it.
    fn key_pair(&mut self, key: String, shifted: bool, release: f64) {
        let modifiers = if shifted {
            vec![Modifier::Shift]
        } else {
            Vec::new()
        };
        if shifted {
            let lead = self.noise.lognormal(70.0, 0.3);
            self.events
                .push((self.now_ms - lead, named_key(KeyAction::Down, "Shift", &[])));
            let lag = self.noise.lognormal(40.0, 0.3);
            self.events
                .push((release + lag, named_key(KeyAction::Up, "Shift", &[])));
        }
        self.events
            .push((self.now_ms, named_key(KeyAction::Down, &key, &modifiers)));
        self.events
            .push((release, named_key(KeyAction::Up, &key, &modifiers)));
    }
}

fn mouse(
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

fn named_key(action: KeyAction, key: &str, modifiers: &[Modifier]) -> InputEvent {
    InputEvent::Key(KeyEvent {
        action,
        code: None,
        key: Some(key.to_string()),
        modifiers: modifiers.to_vec(),
    })
}
