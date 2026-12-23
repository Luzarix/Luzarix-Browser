//! What is typed to get a character: Mandarin syllables and Japanese readings of `data/readings/`
//! (`tools/collector/readings.py`).

use std::collections::{BTreeMap, HashMap};
use std::sync::OnceLock;

use serde::Deserialize;

#[derive(Deserialize)]
struct File {
    readings: BTreeMap<String, String>,
}

fn read(text: &str) -> BTreeMap<String, String> {
    serde_json::from_str::<File>(text)
        .map(|file| file.readings)
        .unwrap_or_default()
}

/// The Mandarin syllable of `c` with its tone mark (`zhōng`).
pub(super) fn mandarin(c: char) -> Option<&'static str> {
    static TABLE: OnceLock<HashMap<char, String>> = OnceLock::new();
    let table = TABLE.get_or_init(|| {
        let syllables = read(include_str!("../../data/readings/chinese.json"));
        let mut table = HashMap::new();
        for (syllable, characters) in syllables {
            table.extend(characters.chars().map(|c| (c, syllable.clone())));
        }
        table
    });
    table.get(&c).map(String::as_str)
}

/// The Japanese readings of the kanji `c` in hiragana, the borrowed one first.
pub(super) fn japanese(c: char) -> Vec<&'static str> {
    static TABLE: OnceLock<BTreeMap<String, String>> = OnceLock::new();
    let table = TABLE.get_or_init(|| read(include_str!("../../data/readings/japanese.json")));
    table
        .get(c.encode_utf8(&mut [0; 4]) as &str)
        .map(|readings| readings.split(' ').collect())
        .unwrap_or_default()
}

/// The letters of a syllable and its tone, 1–4, or 5 for the light one (`lǜ` → `lü`, 4).
pub(super) fn split_tone(syllable: &str) -> (String, u8) {
    const MARKS: [(char, &str); 7] = [
        ('a', "āáǎà"),
        ('e', "ēéěè"),
        ('i', "īíǐì"),
        ('o', "ōóǒò"),
        ('u', "ūúǔù"),
        ('ü', "ǖǘǚǜ"),
        ('n', "\u{0}ńňǹ"),
    ];
    let mut tone = 5;
    let letters = syllable.chars().map(|c| {
        MARKS
            .iter()
            .find_map(|(plain, marked)| {
                tone = marked.chars().position(|m| m == c)? as u8 + 1;
                Some(*plain)
            })
            .unwrap_or(c)
    });
    (letters.collect(), tone)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn characters_have_their_usual_readings() {
        assert_eq!(mandarin('中'), Some("zhōng"));
        assert_eq!(mandarin('們'), Some("men"));
        assert_eq!(mandarin('a'), None);
        assert_eq!(japanese('本'), ["ほん", "もと"]);
        assert!(japanese('你').is_empty());
        assert_eq!(split_tone("lǜ"), ("lü".to_string(), 4));
        assert_eq!(split_tone("de"), ("de".to_string(), 5));
    }
}
