//! Typed text as key strokes: each character a key press with the [`rhythm`] of a typist, optional [`typos`]
//! corrected with Backspace. Characters a keyboard cannot type (emoji, CJK, …) are committed as text, the way an
//! IME commits them.

pub mod rhythm;
pub mod shift;
pub mod typos;

use crate::noise::Noise;
use crate::preset::Preset;
use rhythm::{Timing, timing};

/// What a stroke presses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Key {
    /// A character key; the profile's layout finds its code.
    Char(char),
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

/// Whether a keyboard types `c` directly (Latin, Cyrillic and Greek letters, digits, ASCII punctuation, spaces).
pub fn typable(c: char) -> bool {
    c.is_ascii_graphic()
        || c == ' '
        || matches!(c, '\n' | '\t')
        || (c.is_alphabetic() && matches!(c as u32, 0x00c0..=0x024f | 0x0370..=0x04ff))
}

/// The strokes of `text`; with `typos`, some letters slip and are corrected.
pub fn plan_text(text: &str, typos: bool, preset: &Preset, noise: &mut Noise) -> Vec<Stroke> {
    let chars: Vec<char> = text.chars().collect();
    let mut typist = Typist {
        preset,
        noise,
        out: Vec::new(),
        previous: None,
    };
    let mut at = 0;
    let mut checked = 0;
    while at < chars.len() {
        let c = chars[at];
        if typos && at >= checked && typos::slip(c, preset.typo_chance, typist.noise).is_some() {
            checked = typist.slip_and_correct(&chars, at);
            continue;
        }
        typist.press(c);
        at += 1;
    }
    typist.out
}

struct Typist<'a> {
    preset: &'a Preset,
    noise: &'a mut Noise,
    out: Vec<Stroke>,
    previous: Option<char>,
}

impl Typist<'_> {
    fn press(&mut self, c: char) {
        let key = match c {
            '\n' => Key::Named("Enter"),
            '\t' => Key::Named("Tab"),
            c if typable(c) => Key::Char(c),
            c => Key::Commit(c.to_string()),
        };
        let timing = timing(self.previous, c, self.preset, self.noise);
        self.out.push(Stroke { key, timing });
        self.previous = Some(c);
    }

    /// Types a neighbour of `chars[at]` and up to two more letters, notices, deletes them; returns the index up to
    /// which the retyped letters are not slipped again.
    fn slip_and_correct(&mut self, chars: &[char], at: usize) -> usize {
        let wrong = typos::slip(chars[at], 1.0, self.noise).unwrap_or(chars[at]);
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
        let strokes = plan_text("Hi ж\n😀", false, &Preset::natural(), &mut noise);
        let keys: Vec<Key> = strokes.into_iter().map(|s| s.key).collect();
        assert_eq!(
            keys,
            [
                Key::Char('H'),
                Key::Char('i'),
                Key::Char(' '),
                Key::Char('ж'),
                Key::Named("Enter"),
                Key::Commit("😀".into())
            ]
        );
    }
}
