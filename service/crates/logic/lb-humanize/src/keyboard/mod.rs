//! Typed text as key strokes: each character the key presses its [`layout`] takes, with the [`rhythm`] of a typist,
//! optional [`typos`] corrected with Backspace. Chinese, Japanese and Korean go through an input method
//! ([`crate::ime`]); a character no keyboard has (an emoji) comes at once, as from Windows' emoji panel.

pub mod layout;
pub mod rhythm;
pub mod typos;

use lb_api::common::input::ImeStep;

use crate::ime::{self, Piece, Plan, Stage};
use crate::noise::Noise;
use crate::preset::Preset;
use layout::{KeyPress, Keyboard};
use rhythm::{Timing, timing};

/// How long a person looks at the characters an input method offers, ms.
const CHOICE_MS: f64 = 260.0;

/// What a stroke presses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Key {
    /// A writing key.
    Press(KeyPress),
    /// A named key (`Backspace`, `Enter`, `Tab`).
    Named(&'static str),
    /// Text that comes at once, without a key.
    Commit(String),
}

/// One stroke and its timing.
#[derive(Debug, Clone, PartialEq)]
pub struct Stroke {
    /// The key.
    pub key: Key,
    /// What an input method makes of it.
    pub ime: Option<ImeStep>,
    /// Flight from the previous press, and hold.
    pub timing: Timing,
}

/// The strokes of `text` on `keyboard`; with `typos`, some letters slip and are corrected.
pub fn plan_text(
    text: &str,
    typos: bool,
    keyboard: Keyboard,
    preset: &Preset,
    noise: &mut Noise,
) -> Vec<Stroke> {
    let chars: Vec<char> = text.chars().collect();
    let mut typist = Typist {
        keyboard,
        preset,
        noise,
        out: Vec::new(),
        previous: None,
        composed: String::new(),
    };
    let mut at = 0;
    let mut checked = 0;
    while at < chars.len() {
        if let Some(plan) = ime::plan(&chars[at..], keyboard.method(), typist.noise) {
            at += plan.length;
            typist.compose(plan);
            continue;
        }
        let c = chars[at];
        let chance = preset.typo_chance;
        if typos && at >= checked && typos::slip(c, chance, keyboard, typist.noise).is_some() {
            checked = typist.slip_and_correct(&chars, at);
            continue;
        }
        typist.press(c);
        at += 1;
    }
    typist.end_composition();
    typist.out
}

struct Typist<'a> {
    keyboard: Keyboard,
    preset: &'a Preset,
    noise: &'a mut Noise,
    out: Vec<Stroke>,
    previous: Option<char>,
    /// The Korean syllable the next key ends.
    composed: String,
}

impl Typist<'_> {
    fn press(&mut self, c: char) {
        let keys = match c {
            '\n' => vec![Key::Named("Enter")],
            '\t' => vec![Key::Named("Tab")],
            c => match self.keyboard.presses(c) {
                Some(presses) => presses.into_iter().map(Key::Press).collect(),
                None => vec![Key::Commit(c.to_string())],
            },
        };
        for key in keys {
            if matches!(key, Key::Commit(_)) {
                self.end_composition();
            }
            let ended = std::mem::take(&mut self.composed);
            let ime = (!ended.is_empty()).then_some(ImeStep {
                commit: Some(ended),
                composition: None,
                passes: true,
            });
            let timing = timing(self.previous, c, self.preset, self.noise);
            self.out.push(Stroke { key, ime, timing });
            self.previous = Some(c);
        }
    }

    /// Types what an input method makes: its letters like others, a choice after a look at the characters offered.
    fn compose(&mut self, plan: Plan) {
        self.end_composition();
        for piece in plan.pieces {
            let (key, c, ime, stage) = match piece {
                Piece::Text(text) => (Key::Commit(text), ' ', None, Stage::Choice),
                Piece::Key {
                    key,
                    american,
                    step,
                    stage,
                } => match self.keyboard.key(key, american) {
                    Some(press) => (Key::Press(press), key, Some(step), stage),
                    None => continue,
                },
            };
            let mut timing = timing(self.previous, c, self.preset, self.noise);
            if stage == Stage::Choice {
                timing.flight_ms += self.noise.lognormal(CHOICE_MS, 0.4);
            }
            self.out.push(Stroke { key, ime, timing });
            self.previous = Some(c);
        }
        self.composed = plan.composed;
    }

    /// Ends the composition without a key, as Windows does when the person goes on elsewhere.
    fn end_composition(&mut self) {
        let text = std::mem::take(&mut self.composed);
        if !text.is_empty() {
            let timing = timing(self.previous, ' ', self.preset, self.noise);
            self.out.push(Stroke {
                key: Key::Commit(text),
                ime: None,
                timing,
            });
        }
    }

    /// Types a neighbour of `chars[at]` and up to two more letters, notices, deletes them; returns the index up to
    /// which the retyped letters are not slipped again.
    fn slip_and_correct(&mut self, chars: &[char], at: usize) -> usize {
        let wrong = typos::slip(chars[at], 1.0, self.keyboard, self.noise).unwrap_or(chars[at]);
        let on_keys = chars[at + 1..].iter();
        let on_keys = on_keys.take_while(|c| self.keyboard.presses(**c).is_some());
        let more = ((self.noise.unit() * 3.0) as usize).min(on_keys.count());
        self.press(wrong);
        for &c in &chars[at + 1..=at + more] {
            self.press(c);
        }
        for index in 0..=more {
            // Noticing the slip takes a reaction time; the deletions come quickly.
            let median = if index == 0 { 350.0 } else { 110.0 };
            let timing = Timing {
                flight_ms: self.noise.lognormal(median, 0.3),
                hold_ms: self.noise.lognormal(self.preset.key_hold_ms * 0.8, 0.25),
            };
            self.out.push(Stroke {
                key: Key::Named("Backspace"),
                ime: None,
                timing,
            });
        }
        self.previous = None;
        at + more + 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lb_profile_schema::Seed;

    #[test]
    fn text_becomes_keys_and_commits() {
        let mut noise = Noise::from_seed(&Seed::from_bytes([2; Seed::LEN]));
        let keyboard = Keyboard::of("fr-FR");
        let strokes = plan_text("Hî ж\n😀", false, keyboard, &Preset::natural(), &mut noise);
        let keys: Vec<String> = strokes
            .into_iter()
            .map(|stroke| match stroke.key {
                Key::Press(press) => press.key,
                Key::Named(name) => name.to_string(),
                Key::Commit(text) => format!("commit {text}"),
            })
            .collect();
        let expected = ["H", "Dead", "i", " ", "ж", "Enter", "commit 😀"];
        assert_eq!(keys, expected);
    }
}
