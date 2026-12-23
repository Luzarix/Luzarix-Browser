//! Typed text as key strokes: each character the key presses its [`layout`] takes, with the [`rhythm`] of a typist,
//! optional [`typos`] corrected with Backspace. Characters the keyboard cannot type (emoji, CJK, …) are committed as
//! text, the way an IME commits them.

pub mod layout;
pub mod rhythm;
pub mod typos;

use crate::noise::Noise;
use crate::preset::Preset;
use layout::{KeyPress, Keyboard};
use rhythm::{Timing, timing};

/// What a stroke presses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Key {
    /// A writing key.
    Press(KeyPress),
    /// A named key (`Backspace`, `Enter`, `Tab`).
    Named(&'static str),
    /// Text committed at once (IME).
    Commit(String),
}

/// One stroke and its timing.
#[derive(Debug, Clone, PartialEq)]
pub struct Stroke {
    /// The key.
    pub key: Key,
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
    };
    let mut at = 0;
    let mut checked = 0;
    while at < chars.len() {
        let c = chars[at];
        let chance = preset.typo_chance;
        if typos && at >= checked && typos::slip(c, chance, keyboard, typist.noise).is_some() {
            checked = typist.slip_and_correct(&chars, at);
            continue;
        }
        typist.press(c);
        at += 1;
    }
    typist.out
}

struct Typist<'a> {
    keyboard: Keyboard,
    preset: &'a Preset,
    noise: &'a mut Noise,
    out: Vec<Stroke>,
    previous: Option<char>,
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
            let timing = timing(self.previous, c, self.preset, self.noise);
            self.out.push(Stroke { key, timing });
            self.previous = Some(c);
        }
    }

    /// Types a neighbour of `chars[at]` and up to two more letters, notices, deletes them; returns the index up to
    /// which the retyped letters are not slipped again.
    fn slip_and_correct(&mut self, chars: &[char], at: usize) -> usize {
        let wrong = typos::slip(chars[at], 1.0, self.keyboard, self.noise).unwrap_or(chars[at]);
        let more = ((self.noise.unit() * 3.0) as usize).min(chars.len() - at - 1);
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
        let expected = ["H", "Dead", "i", " ", "commit ж", "Enter", "commit 😀"];
        assert_eq!(keys, expected);
    }
}
