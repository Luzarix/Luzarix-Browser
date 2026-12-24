//! The Pinyin input method: the letters of a word's syllables, an apostrophe between them in the composition, then the
//! word chosen from the list with the space bar or its number.

use super::readings::{mandarin, split_tone};
use super::{Keys, Stage};
use crate::noise::Noise;

/// How often the word is not the first of the list.
const FURTHER_CANDIDATE: f64 = 0.15;
/// Characters of a word typed at once, at most.
const LONGEST_WORD: usize = 3;

/// The keys that type the characters at the start of `text`, one word; nothing when the first has no known reading.
pub(super) fn typed(text: &[char], noise: &mut Noise) -> Option<(usize, Keys)> {
    let wanted = 1 + (noise.unit() * LONGEST_WORD as f64) as usize;
    let syllables: Vec<String> = text
        .iter()
        .take(wanted.min(LONGEST_WORD))
        .map_while(|c| mandarin(*c))
        .map(|syllable| split_tone(syllable).0.replace('ü', "v"))
        .collect();
    let length = syllables.len();
    if length == 0 {
        return None;
    }
    let mut out = Vec::new();
    let mut composition = String::new();
    for syllable in &syllables {
        if !composition.is_empty() {
            composition.push('\'');
        }
        for letter in syllable.chars() {
            composition.push(letter);
            out.push((letter, super::composes(&composition), Stage::Letter));
        }
    }
    let key = if noise.chance(FURTHER_CANDIDATE) {
        char::from(b'2' + (noise.unit() * 4.0) as u8)
    } else {
        ' '
    };
    let word: String = text[..length].iter().collect();
    out.push((key, super::commits(word), Stage::Choice));
    Some((length, out))
}
