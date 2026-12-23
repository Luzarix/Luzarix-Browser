//! The keys of a [`Schedule`]: text key by key and shortcuts. Shift and AltGr are keys of their own, held from before
//! the first character that needs them to after the last, and never into a key that is typed without them.

use lb_api::common::input::{ImeStep, InputEvent, KeyAction, KeyEvent, Modifier, TextEvent};

use crate::keyboard::layout::KeyPress;
use crate::keyboard::{Key, plan_text};
use crate::schedule::Schedule;

/// The modifiers characters are typed with, in the order of [`Schedule::held`].
const LEVELS: [Modifier; 2] = [Modifier::Shift, Modifier::AltGraph];

/// Shift or AltGr as the last character typed with it left it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Held {
    /// The event that releases it.
    release: usize,
    /// When that character was pressed, ms.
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
        let strokes = plan_text(text, typos, self.keyboard, &self.preset, &mut self.noise);
        for stroke in strokes {
            self.now_ms += stroke.timing.flight_ms;
            let release = self.now_ms + stroke.timing.hold_ms;
            match stroke.key {
                Key::Commit(text) => self
                    .events
                    .push((self.now_ms, InputEvent::Text(TextEvent { text }))),
                Key::Press(press) => self.key_pair(press, stroke.ime, release),
                Key::Named(name) => {
                    let plain = KeyPress {
                        code: None,
                        key: name.to_string(),
                        shift: false,
                        alt_graph: false,
                    };
                    self.key_pair(plain, stroke.ime, release);
                }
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

    /// A key press now and its release at `release`, with Shift and AltGr around it when it needs them. A key that
    /// leaves something composed is the input method's until its release.
    fn key_pair(&mut self, press: KeyPress, ime: Option<ImeStep>, release: f64) {
        let kept = ime.as_ref().is_some_and(|step| step.composition.is_some());
        let after = kept.then(ImeStep::default);
        for (level, needed) in [press.shift, press.alt_graph].into_iter().enumerate() {
            if needed {
                self.hold_level(level, release);
            } else if let Some(held) = self.held[level].take() {
                // Up before a key that is typed without it.
                let latest = held.pressed_ms + (self.now_ms - held.pressed_ms) * 0.6;
                let up = &mut self.events[held.release].0;
                *up = up.min(latest);
            }
        }
        for (at, action, ime) in [
            (self.now_ms, KeyAction::Down, ime),
            (release, KeyAction::Up, after),
        ] {
            let event = KeyEvent {
                action,
                code: press.code.clone(),
                key: Some(press.key.clone()),
                modifiers: Vec::new(),
                ime,
            };
            self.events.push((at, InputEvent::Key(event)));
        }
    }

    /// The modifier of `level` down before the key pressed now and up after `release`; one that is still held stays
    /// down.
    fn hold_level(&mut self, level: usize, release: f64) {
        let down = self.now_ms - self.noise.lognormal(70.0, 0.3);
        let up = release + self.noise.lognormal(40.0, 0.3);
        let held = self.held[level].filter(|h| self.events[h.release].0 >= down);
        let index = match held {
            Some(held) => {
                self.events[held.release].0 = up;
                held.release
            }
            None => {
                let name = modifier_name(LEVELS[level]);
                self.events
                    .push((down, named_key(KeyAction::Down, name, &[])));
                self.events.push((up, named_key(KeyAction::Up, name, &[])));
                self.events.len() - 1
            }
        };
        self.held[level] = Some(Held {
            release: index,
            pressed_ms: self.now_ms,
        });
    }
}

/// Gives the key events of a schedule in time order the Shift and AltGr that are held at that moment (their own press
/// included).
pub(crate) fn held_modifiers(events: &mut [(f64, InputEvent)]) {
    let mut held = [false; LEVELS.len()];
    for (_, event) in events {
        let InputEvent::Key(key) = event else {
            continue;
        };
        for (modifier, held) in LEVELS.into_iter().zip(&mut held) {
            if key.key.as_deref() == Some(modifier_name(modifier)) {
                *held = key.action == KeyAction::Down;
            }
            key.modifiers.retain(|m| *m != modifier);
            if *held {
                key.modifiers.push(modifier);
            }
        }
    }
}

/// `KeyboardEvent.key` of a modifier.
fn modifier_name(modifier: Modifier) -> &'static str {
    match modifier {
        Modifier::Alt => "Alt",
        Modifier::AltGraph => "AltGraph",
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
        ime: None,
    })
}
