//! The keys of a [`Schedule`]: text key by key and shortcuts. Shift is a key of its own, held from before the first
//! capital of a word to after its last, and never into a key that is typed without it.

use lb_api::common::input::{InputEvent, KeyAction, KeyEvent, Modifier, TextEvent};

use crate::keyboard::shift::needs_shift;
use crate::keyboard::{Key, plan_text};
use crate::schedule::Schedule;

/// Shift as the last typed capital left it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct HeldShift {
    /// The event that releases it.
    release: usize,
    /// When the capital was pressed, ms.
    pressed_ms: f64,
}

impl Schedule {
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
                Key::Char(c) => {
                    let shifted = needs_shift(c, &self.layout);
                    self.key_pair(c.to_string(), shifted, release);
                }
                Key::Named(name) => self.key_pair(name.to_string(), false, release),
            }
        }
    }

    /// Presses and releases the key `name` (`Enter`, `a`), with `held` pressed around it.
    pub fn press_key(&mut self, name: &str, held: Option<Modifier>) {
        let modifiers: Vec<Modifier> = held.into_iter().collect();
        self.hold(&modifiers);
        self.key(KeyAction::Down, name, &modifiers);
        self.pause(70.0);
        self.key(KeyAction::Up, name, &modifiers);
        self.release(&modifiers);
    }

    /// Presses the keys of `modifiers` and keeps them down.
    pub fn hold(&mut self, modifiers: &[Modifier]) {
        for (index, modifier) in modifiers.iter().enumerate() {
            let down = &modifiers[..=index];
            self.key(KeyAction::Down, modifier_name(*modifier), down);
            self.pause(90.0);
        }
    }

    /// Releases the keys of `modifiers`, the last one first.
    pub fn release(&mut self, modifiers: &[Modifier]) {
        for (index, modifier) in modifiers.iter().enumerate().rev() {
            self.pause(45.0);
            let down = &modifiers[..index];
            self.key(KeyAction::Up, modifier_name(*modifier), down);
        }
    }

    fn key(&mut self, action: KeyAction, name: &str, modifiers: &[Modifier]) {
        self.events
            .push((self.now_ms, named_key(action, name, modifiers)));
    }

    /// A key press now and its release at `release`, with Shift around it when `shifted`.
    fn key_pair(&mut self, key: String, shifted: bool, release: f64) {
        if shifted {
            self.hold_shift(release);
        } else if let Some(shift) = self.shift.take() {
            // Shift is up before a key that is typed without it.
            let latest = shift.pressed_ms + (self.now_ms - shift.pressed_ms) * 0.6;
            let up = &mut self.events[shift.release].0;
            *up = up.min(latest);
        }
        self.events
            .push((self.now_ms, named_key(KeyAction::Down, &key, &[])));
        self.events
            .push((release, named_key(KeyAction::Up, &key, &[])));
    }

    /// Shift down before the key pressed now and up after `release`; one that is still held stays down.
    fn hold_shift(&mut self, release: f64) {
        let down = self.now_ms - self.noise.lognormal(70.0, 0.3);
        let up = release + self.noise.lognormal(40.0, 0.3);
        let held = self.shift.filter(|s| self.events[s.release].0 >= down);
        let index = match held {
            Some(shift) => {
                self.events[shift.release].0 = up;
                shift.release
            }
            None => {
                self.events
                    .push((down, named_key(KeyAction::Down, "Shift", &[])));
                self.events
                    .push((up, named_key(KeyAction::Up, "Shift", &[])));
                self.events.len() - 1
            }
        };
        self.shift = Some(HeldShift {
            release: index,
            pressed_ms: self.now_ms,
        });
    }
}

/// Gives the key events of a schedule in time order the Shift that is held at that moment (their own press included).
pub(crate) fn held_modifiers(events: &mut [(f64, InputEvent)]) {
    let mut shift = false;
    for (_, event) in events {
        let InputEvent::Key(key) = event else {
            continue;
        };
        if key.key.as_deref() == Some("Shift") {
            shift = key.action == KeyAction::Down;
        }
        key.modifiers.retain(|m| *m != Modifier::Shift);
        if shift {
            key.modifiers.push(Modifier::Shift);
        }
    }
}

/// `KeyboardEvent.key` of a modifier.
fn modifier_name(modifier: Modifier) -> &'static str {
    match modifier {
        Modifier::Alt => "Alt",
        Modifier::Control => "Control",
        Modifier::Meta => "Meta",
        Modifier::Shift => "Shift",
    }
}

fn named_key(action: KeyAction, key: &str, modifiers: &[Modifier]) -> InputEvent {
    InputEvent::Key(KeyEvent {
        action,
        code: None,
        key: Some(key.to_string()),
        modifiers: modifiers.to_vec(),
    })
}
