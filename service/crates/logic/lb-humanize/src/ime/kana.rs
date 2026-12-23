//! The Japanese input method: a phrase is typed by its sound in Latin letters, which turn into kana; the space bar turns
//! the kana into the characters of the phrase, and the next letter or Enter keeps them.

use super::reading::reading;
use super::{Keys, Stage};

/// Kana and the letters they are typed with; the two-character ones first.
const LETTERS: &str = "きゃ kya,きゅ kyu,きょ kyo,しゃ sha,しゅ shu,しぇ she,しょ sho,ちゃ cha,ちゅ chu,ちぇ che,ちょ cho,\
    にゃ nya,にゅ nyu,にょ nyo,ひゃ hya,ひゅ hyu,ひょ hyo,みゃ mya,みゅ myu,みょ myo,りゃ rya,りゅ ryu,りょ ryo,\
    ぎゃ gya,ぎゅ gyu,ぎょ gyo,じゃ ja,じゅ ju,じぇ je,じょ jo,びゃ bya,びゅ byu,びょ byo,ぴゃ pya,ぴゅ pyu,ぴょ pyo,\
    ふぁ fa,ふぃ fi,ふぇ fe,ふぉ fo,うぃ wi,うぇ we,てぃ thi,でぃ dhi,ゔぁ va,ゔぃ vi,ゔぇ ve,ゔぉ vo,\
    あ a,い i,う u,え e,お o,か ka,き ki,く ku,け ke,こ ko,が ga,ぎ gi,ぐ gu,げ ge,ご go,さ sa,し shi,す su,せ se,そ so,\
    ざ za,じ ji,ず zu,ぜ ze,ぞ zo,た ta,ち chi,つ tsu,て te,と to,だ da,ぢ di,づ du,で de,ど do,な na,に ni,ぬ nu,ね ne,の no,\
    は ha,ひ hi,ふ fu,へ he,ほ ho,ば ba,び bi,ぶ bu,べ be,ぼ bo,ぱ pa,ぴ pi,ぷ pu,ぺ pe,ぽ po,ま ma,み mi,む mu,め me,も mo,\
    や ya,ゆ yu,よ yo,ら ra,り ri,る ru,れ re,ろ ro,わ wa,ゐ wyi,ゑ wye,を wo,ゔ vu,ぁ xa,ぃ xi,ぅ xu,ぇ xe,ぉ xo,\
    ゃ xya,ゅ xyu,ょ xyo,っ xtu,ー -";

/// The keys that type the phrase at the start of `text`; nothing when it has a character without a known reading.
/// `before` is a phrase the first key keeps.
pub(super) fn typed(text: &[char], before: &mut Option<String>) -> Option<(usize, Keys)> {
    let length = phrase(text);
    let (phrase, sound) = (&text[..length], reading(&text[..length])?);
    let mut out: Keys = spelled(&sound)?
        .into_iter()
        .map(|(key, shown)| (key, super::composes(&shown), Stage::Letter))
        .collect();
    out.first_mut()?.1.commit = before.take();
    let written: String = phrase.iter().collect();
    if phrase == sound {
        out.push(('\n', super::commits(written), Stage::Choice));
    } else {
        out.push((' ', super::composes(&written), Stage::Choice));
        *before = Some(written);
    }
    Some((length, out))
}

/// The length of the first phrase of `text`: characters (or katakana), then the hiragana after them, up to and with a
/// punctuation mark.
fn phrase(text: &[char]) -> usize {
    let mut kana = false;
    for (at, &c) in text.iter().enumerate() {
        if super::ascii_of(c, false).is_some() {
            return at + 1;
        }
        let hiragana = is_hiragana(c);
        if kana && !hiragana && c != 'ー' {
            return at;
        }
        kana |= hiragana;
    }
    text.len()
}

pub(super) fn is_hiragana(c: char) -> bool {
    ('ぁ'..='ゖ').contains(&c)
}

/// The letters of `kana` and the composition after each: letters that are no kana yet are shown wide.
fn spelled(kana: &[char]) -> Option<Vec<(char, String)>> {
    let mut out = Vec::new();
    let mut done = String::new();
    let mut at = 0;
    while at < kana.len() {
        if let Some(key) = super::ascii_of(kana[at], false) {
            done.push(kana[at]);
            out.push((key, done.clone()));
            at += 1;
            continue;
        }
        let next = letters_at(kana, at + 1).and_then(|(_, letters)| letters.chars().next());
        match (kana[at], next) {
            ('ん', Some(first)) if !"aiueoyn".contains(first) => {
                out.push(('n', format!("{done}ｎ")));
                done.push('ん');
                at += 1;
            }
            ('ん', _) => {
                out.push(('n', format!("{done}ｎ")));
                done.push('ん');
                out.push(('n', done.clone()));
                at += 1;
            }
            ('っ', Some(first)) if !"aiueon-".contains(first) => {
                out.push((first, format!("{done}{}", wide(first))));
                done.push('っ');
                at += 1;
            }
            _ => {
                let (length, letters) = letters_at(kana, at)?;
                let mut waiting = String::new();
                for letter in letters.chars() {
                    waiting.push(wide(letter));
                    out.push((letter, format!("{done}{waiting}")));
                }
                done.extend(&kana[at..at + length]);
                out.last_mut()?.1 = done.clone();
                at += length;
            }
        }
    }
    Some(out)
}

/// How many kana at `at` are typed together, and with which letters.
fn letters_at(kana: &[char], at: usize) -> Option<(usize, &'static str)> {
    [2, 1].into_iter().find_map(|length| {
        let wanted: String = kana.get(at..at + length)?.iter().collect();
        let mut pairs = LETTERS
            .split(',')
            .filter_map(|pair| pair.trim().split_once(' '));
        let (_, letters) = pairs.find(|(kana, _)| *kana == wanted)?;
        Some((length, letters))
    })
}

fn wide(letter: char) -> char {
    char::from_u32(letter as u32 + 0xFEE0).unwrap_or(letter)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn steps(text: &str) -> String {
        let kana: Vec<char> = text.chars().collect();
        let spelled = spelled(&kana).expect("kana");
        let shown = spelled
            .into_iter()
            .map(|(key, shown)| format!("{key}{shown}"));
        shown.collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn letters_turn_into_kana() {
        assert_eq!(steps("きょう"), "kｋ yｋｙ oきょ uきょう");
        assert_eq!(
            steps("にほんご"),
            "nｎ iに hにｈ oにほ nにほｎ gにほんｇ oにほんご"
        );
        assert_eq!(steps("ほん"), "hｈ oほ nほｎ nほん");
        assert_eq!(
            steps("がっこう。"),
            "gｇ aが kがｋ kがっｋ oがっこ uがっこう .がっこう。"
        );
        assert!(spelled(&['字']).is_none());
    }

    #[test]
    fn a_phrase_ends_before_the_next_characters() {
        let length = |text: &str| phrase(&text.chars().collect::<Vec<_>>());
        assert_eq!(length("日本語を話す"), 4);
        assert_eq!(length("これは本"), 3);
        assert_eq!(length("です。今日"), 3);
        assert_eq!(length("コーヒーを"), 5);
    }
}
