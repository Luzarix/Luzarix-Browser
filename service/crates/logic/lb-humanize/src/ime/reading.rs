//! The sound of a Japanese phrase in hiragana: words of several characters by their borrowed readings, a single
//! character by its own one, without the ending the text writes after it (`食べる` → たべる).

use super::kana::is_hiragana;
use super::readings::japanese;

/// Kana whose sounds change into each other when a word is inflected (`書く`, `書いて`).
const ROWS: [&str; 9] = [
    "かきくけこい",
    "がぎぐげごい",
    "さしすせそ",
    "たちつてとっ",
    "なにぬねのん",
    "ばびぶべぼん",
    "まみむめもん",
    "らりるれろっ",
    "わいうえおっ",
];

/// The sound of `phrase`; nothing when a character has no known reading. Punctuation stays as it is.
pub(super) fn reading(phrase: &[char]) -> Option<Vec<char>> {
    let mut out: Vec<char> = Vec::new();
    let mut at = 0;
    while at < phrase.len() {
        let characters = phrase[at..]
            .iter()
            .take_while(|c| !japanese(**c).is_empty() || **c == '々')
            .count();
        let end = at + characters;
        match characters {
            0 => {
                out.push(sound_of(phrase[at])?);
                at += 1;
            }
            1 => {
                out.extend(single(phrase[at], &phrase[end..])?.chars());
                at = end;
            }
            _ => {
                let mut last = "";
                for c in &phrase[at..end] {
                    last = japanese(*c).first().copied().unwrap_or(last);
                    out.extend(last.chars());
                }
                at = end;
            }
        }
    }
    Some(out)
}

/// Hiragana and punctuation as they are, katakana as the hiragana it is typed with.
fn sound_of(c: char) -> Option<char> {
    match c {
        'ァ'..='ヴ' => char::from_u32(c as u32 - 0x60),
        'ー' => Some(c),
        _ if is_hiragana(c) || super::ascii_of(c, false).is_some() => Some(c),
        _ => None,
    }
}

/// How `character` sounds before `rest`, without the ending `rest` begins with.
fn single(character: char, rest: &[char]) -> Option<String> {
    let known = japanese(character);
    let own = known.get(1..).unwrap_or_default();
    let ending: String = rest.iter().take_while(|c| is_hiragana(**c)).collect();
    let whole_ending = own.iter().find_map(|word| {
        let mut starts = word.char_indices().skip(1).map(|(at, _)| at);
        let at = starts.find(|at| ending.starts_with(&word[*at..]))?;
        Some(word[..at].to_string())
    });
    let inflected = || {
        let next = ending.chars().next()?;
        own.iter().find_map(|word| {
            let last = word.chars().last()?;
            let stem = word.strip_suffix(last).filter(|stem| !stem.is_empty())?;
            let row = ROWS
                .iter()
                .any(|row| row.contains(last) && row.contains(next));
            row.then(|| stem.to_string())
        })
    };
    let alone = || own.first().or(known.first()).map(|word| word.to_string());
    whole_ending.or_else(inflected).or_else(alone)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phrases_sound_as_they_are_read() {
        for (phrase, expected) in [
            ("日本語", "にちほんご"),
            ("食べる", "たべる"),
            ("行きます。", "いきます。"),
            ("本", "もと"),
            ("カメラを", "かめらを"),
        ] {
            let characters: Vec<char> = phrase.chars().collect();
            let sound = reading(&characters).expect("a reading");
            assert_eq!(sound.into_iter().collect::<String>(), expected, "{phrase}");
        }
        assert!(reading(&['你']).is_none());
    }
}
