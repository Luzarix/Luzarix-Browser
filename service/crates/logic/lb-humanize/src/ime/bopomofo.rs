//! The Bopomofo input method (Taiwan): the sounds of a syllable, then its tone, which turns them into the character;
//! the sentence stays composed until Enter.

use super::readings::{mandarin, split_tone};
use super::{Keys, Stage};

/// Characters of one composition, at most.
const LONGEST: usize = 12;
/// Consonants and vowels as Pinyin writes them, their symbols and the symbols' keys.
const FIRST: [(&str, &str); 21] = [
    ("zh", "ㄓ"),
    ("ch", "ㄔ"),
    ("sh", "ㄕ"),
    ("b", "ㄅ"),
    ("p", "ㄆ"),
    ("m", "ㄇ"),
    ("f", "ㄈ"),
    ("d", "ㄉ"),
    ("t", "ㄊ"),
    ("n", "ㄋ"),
    ("l", "ㄌ"),
    ("g", "ㄍ"),
    ("k", "ㄎ"),
    ("h", "ㄏ"),
    ("j", "ㄐ"),
    ("q", "ㄑ"),
    ("x", "ㄒ"),
    ("r", "ㄖ"),
    ("z", "ㄗ"),
    ("c", "ㄘ"),
    ("s", "ㄙ"),
];
const REST: &str = "a ㄚ,o ㄛ,e ㄜ,ai ㄞ,ei ㄟ,ao ㄠ,ou ㄡ,an ㄢ,en ㄣ,ang ㄤ,eng ㄥ,er ㄦ,i ㄧ,ia ㄧㄚ,ie ㄧㄝ,iao ㄧㄠ,\
    iu ㄧㄡ,ian ㄧㄢ,in ㄧㄣ,iang ㄧㄤ,ing ㄧㄥ,iong ㄩㄥ,io ㄧㄛ,u ㄨ,ua ㄨㄚ,uo ㄨㄛ,uai ㄨㄞ,ui ㄨㄟ,uan ㄨㄢ,un ㄨㄣ,\
    uang ㄨㄤ,ong ㄨㄥ,ü ㄩ,üe ㄩㄝ,üan ㄩㄢ,ün ㄩㄣ";
/// Syllables written without a consonant that are not as they sound.
const ALONE: &str = "yi i,ya ia,yo io,ye ie,yao iao,you iu,yan ian,yin in,yang iang,ying ing,yong iong,yu ü,yue üe,\
    yuan üan,yun ün,wu u,wa ua,wo uo,wai uai,wei ui,wan uan,wen un,wang uang,weng ong";
const KEYS: &str = "ㄅ1ㄆqㄇaㄈzㄉ2ㄊwㄋsㄌxㄍeㄎdㄏcㄐrㄑfㄒvㄓ5ㄔtㄕgㄖbㄗyㄘhㄙnㄧuㄨjㄩmㄚ8ㄛiㄜkㄝ,ㄞ9ㄟoㄠlㄡ.ㄢ0ㄣpㄤ;ㄥ/ㄦ-";
/// Keys of the tones 1–4 and the light one.
const TONES: [char; 5] = [' ', '6', '3', '4', '7'];

/// The second of the pair of `table` that begins with `name`.
fn find(table: &'static str, name: &str) -> Option<&'static str> {
    let mut pairs = table
        .split(',')
        .filter_map(|pair| pair.trim().split_once(' '));
    pairs
        .find(|(first, _)| *first == name)
        .map(|(_, second)| second)
}

/// The symbols of a Pinyin syllable without its tone.
fn symbols(syllable: &str) -> Option<String> {
    if let Some(rest) = find(ALONE, syllable) {
        return find(REST, rest).map(String::from);
    }
    let Some((letters, first)) = FIRST.iter().find(|(l, _)| syllable.starts_with(l)) else {
        return find(REST, syllable).map(String::from);
    };
    let rest = &syllable[letters.len()..];
    if rest == "i" && ["zh", "ch", "sh", "r", "z", "c", "s"].contains(letters) {
        return Some(first.to_string());
    }
    let rounded = ["j", "q", "x"].contains(letters) && rest.starts_with('u');
    let rest = if rounded {
        rest.replacen('u', "ü", 1)
    } else {
        rest.to_string()
    };
    find(REST, &rest).map(|vowel| format!("{first}{vowel}"))
}

fn key_of(symbol: char) -> Option<char> {
    KEYS.chars().skip_while(|c| *c != symbol).nth(1)
}

/// The keys (of the American keyboard) that type the characters at the start of `text` as one composition; nothing
/// when the first has no known reading.
pub(super) fn typed(text: &[char]) -> Option<(usize, Keys)> {
    let mut out = Vec::new();
    let mut done = String::new();
    let mut length = 0;
    for &c in text.iter().take(LONGEST) {
        let Some((sounds, tone)) = mandarin(c).map(split_tone) else {
            break;
        };
        let Some(sounds) = symbols(&sounds) else {
            break;
        };
        let mut composition = done.clone();
        for symbol in sounds.chars() {
            composition.push(symbol);
            out.push((
                key_of(symbol)?,
                super::composes(&composition),
                Stage::Letter,
            ));
        }
        done.push(c);
        let tone = TONES[usize::from(tone.clamp(1, 5)) - 1];
        out.push((tone, super::composes(&done), Stage::Letter));
        length += 1;
    }
    if length == 0 {
        return None;
    }
    out.push(('\n', super::commits(done), Stage::Choice));
    Some((length, out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn syllables_become_symbols_and_keys() {
        for (syllable, expected) in [
            ("zhong", "ㄓㄨㄥ"),
            ("guo", "ㄍㄨㄛ"),
            ("xue", "ㄒㄩㄝ"),
            ("shi", "ㄕ"),
            ("yuan", "ㄩㄢ"),
            ("liu", "ㄌㄧㄡ"),
            ("lü", "ㄌㄩ"),
            ("er", "ㄦ"),
            ("wen", "ㄨㄣ"),
        ] {
            assert_eq!(symbols(syllable).as_deref(), Some(expected), "{syllable}");
        }
        let (length, steps) = typed(&['你', '好']).expect("typed");
        let keys: String = steps.iter().map(|(key, ..)| *key).collect();
        assert_eq!((length, keys.as_str()), (2, "su3cl3\n"));
    }
}
