//! The Korean input method (two-set keyboard): letters gather into syllables as they are typed, a final consonant moves
//! on to the next syllable when a vowel follows it. Nothing is chosen from a list; the last syllable stays composed
//! until another key ends it.

use lb_api::common::input::ImeStep;

/// Keys of the American keyboard and their letters, Shift for the capitals.
const KEYS: &str = "rㄱRㄲsㄴeㄷEㄸfㄹaㅁqㅂQㅃtㅅTㅆdㅇwㅈWㅉcㅊzㅋxㅌvㅍgㅎkㅏoㅐiㅑOㅒjㅓpㅔuㅕPㅖhㅗyㅛnㅜbㅠmㅡlㅣ";
/// Letters typed as two.
const PAIRS: [(char, [char; 2]); 18] = [
    ('ㅘ', ['ㅗ', 'ㅏ']),
    ('ㅙ', ['ㅗ', 'ㅐ']),
    ('ㅚ', ['ㅗ', 'ㅣ']),
    ('ㅝ', ['ㅜ', 'ㅓ']),
    ('ㅞ', ['ㅜ', 'ㅔ']),
    ('ㅟ', ['ㅜ', 'ㅣ']),
    ('ㅢ', ['ㅡ', 'ㅣ']),
    ('ㄳ', ['ㄱ', 'ㅅ']),
    ('ㄵ', ['ㄴ', 'ㅈ']),
    ('ㄶ', ['ㄴ', 'ㅎ']),
    ('ㄺ', ['ㄹ', 'ㄱ']),
    ('ㄻ', ['ㄹ', 'ㅁ']),
    ('ㄼ', ['ㄹ', 'ㅂ']),
    ('ㄽ', ['ㄹ', 'ㅅ']),
    ('ㄾ', ['ㄹ', 'ㅌ']),
    ('ㄿ', ['ㄹ', 'ㅍ']),
    ('ㅀ', ['ㄹ', 'ㅎ']),
    ('ㅄ', ['ㅂ', 'ㅅ']),
];
/// The letters of a syllable in Unicode's order: first consonants, vowels, last consonants (none first).
const FIRST: &str = "ㄱㄲㄴㄷㄸㄹㅁㅂㅃㅅㅆㅇㅈㅉㅊㅋㅌㅍㅎ";
const VOWELS: &str = "ㅏㅐㅑㅒㅓㅔㅕㅖㅗㅘㅙㅚㅛㅜㅝㅞㅟㅠㅡㅢㅣ";
const LAST: &str = "\u{0}ㄱㄲㄳㄴㄵㄶㄷㄹㄺㄻㄼㄽㄾㄿㅀㅁㅂㅄㅅㅆㅇㅈㅊㅋㅌㅍㅎ";
const SYLLABLES: u32 = 0xAC00;

/// Whether the method writes `c`: a syllable or a letter.
pub(super) fn writes(c: char) -> bool {
    ('가'..='힣').contains(&c) || ('ㄱ'..='ㅣ').contains(&c)
}

fn at(letters: &str, index: u32) -> Option<char> {
    letters.chars().nth(index as usize).filter(|c| *c != '\0')
}

fn index(letters: &str, c: char) -> Option<u32> {
    letters.chars().position(|l| l == c).map(|at| at as u32)
}

/// The letters `c` is typed with.
fn letters(c: char) -> Vec<char> {
    let parts = match (c as u32).checked_sub(SYLLABLES) {
        Some(n) if c <= '힣' => vec![
            at(FIRST, n / 588),
            at(VOWELS, n % 588 / 28),
            at(LAST, n % 28),
        ],
        _ => vec![Some(c)],
    };
    let split = |c: char| match PAIRS.iter().find(|(pair, _)| *pair == c) {
        Some((_, two)) => two.to_vec(),
        None => vec![c],
    };
    parts.into_iter().flatten().flat_map(split).collect()
}

fn pair(a: char, b: char) -> Option<char> {
    let mut pairs = PAIRS.iter();
    pairs.find(|(_, two)| *two == [a, b]).map(|(c, _)| *c)
}

/// The syllable being typed.
#[derive(Debug, Clone, Copy, Default)]
struct Syllable {
    first: Option<char>,
    vowel: Option<char>,
    last: Option<char>,
}

impl Syllable {
    fn shown(&self) -> String {
        let whole = |s: &Syllable| {
            let first = index(FIRST, s.first?)?;
            let vowel = index(VOWELS, s.vowel?)?;
            let last = s.last.map_or(Some(0), |c| index(LAST, c))?;
            char::from_u32(SYLLABLES + (first * 21 + vowel) * 28 + last)
        };
        let alone = self.first.or(self.vowel);
        whole(self).or(alone).map(String::from).unwrap_or_default()
    }

    /// Takes the next letter; gives the text that is finished by it.
    fn take(&mut self, letter: char) -> Option<String> {
        let before = *self;
        if index(VOWELS, letter).is_some() {
            return self.take_vowel(letter);
        }
        match before {
            Syllable {
                first: Some(_),
                vowel: Some(_),
                last: None,
            } if index(LAST, letter).is_some() => {
                self.last = Some(letter);
                return None;
            }
            Syllable {
                last: Some(last), ..
            } => {
                if let Some(both) = pair(last, letter) {
                    self.last = Some(both);
                    return None;
                }
            }
            _ => {}
        }
        *self = Syllable {
            first: Some(letter),
            ..Syllable::default()
        };
        Some(before.shown()).filter(|text| !text.is_empty())
    }

    fn take_vowel(&mut self, letter: char) -> Option<String> {
        let mut before = *self;
        let mut first = None;
        match before {
            Syllable { vowel: None, .. } => {
                self.vowel = Some(letter);
                return None;
            }
            Syllable {
                last: Some(last), ..
            } => {
                // The last consonant (or the second of two) belongs to this vowel.
                let two = PAIRS.iter().find(|(pair, _)| *pair == last);
                before.last = two.map(|(_, two)| two[0]);
                first = Some(two.map_or(last, |(_, two)| two[1]));
            }
            Syllable {
                vowel: Some(vowel), ..
            } => {
                if let Some(both) = pair(vowel, letter) {
                    self.vowel = Some(both);
                    return None;
                }
            }
        }
        *self = Syllable {
            first,
            vowel: Some(letter),
            last: None,
        };
        Some(before.shown())
    }
}

/// The keys (of the American keyboard) that type `text`, and the syllable that stays composed. Nothing when the
/// letters would gather otherwise.
pub(super) fn typed(text: &[char]) -> Option<(Vec<(char, ImeStep)>, String)> {
    let mut syllable = Syllable::default();
    let mut out = Vec::new();
    let mut written = String::new();
    for letter in text.iter().flat_map(|c| letters(*c)) {
        let key = KEYS
            .chars()
            .zip(KEYS.chars().skip(1))
            .find(|(_, l)| *l == letter)?
            .0;
        let commit = syllable.take(letter);
        written.extend(commit.as_deref());
        let step = ImeStep {
            commit,
            composition: Some(syllable.shown()),
            passes: false,
        };
        out.push((key, step));
    }
    let rest = syllable.shown();
    let same = written.chars().chain(rest.chars()).eq(text.iter().copied());
    same.then_some((out, rest))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_gather_into_syllables() {
        let text: Vec<char> = "하나 닭이".chars().filter(|c| *c != ' ').collect();
        let (steps, rest) = typed(&text).expect("typed");
        let shown: Vec<String> = steps
            .iter()
            .map(|(key, step)| {
                let commit = step.commit.as_deref().unwrap_or_default();
                let composed = step.composition.as_deref().unwrap_or_default();
                format!("{key}:{commit}|{composed}")
            })
            .collect();
        let expected = [
            "g:|ㅎ",
            "k:|하",
            "s:|한",
            "k:하|나",
            "e:|낟",
            "k:나|다",
            "f:|달",
            "r:|닭",
            "d:닭|ㅇ",
            "l:|이",
        ];
        assert_eq!(shown, expected);
        assert_eq!(rest, "이");
    }

    #[test]
    fn every_syllable_can_be_typed() {
        for c in ('가'..='힣').step_by(7) {
            let (_, rest) = typed(&[c]).unwrap_or_else(|| panic!("{c} is typed"));
            assert_eq!(rest, c.to_string());
        }
        assert!(typed(&['ㅋ', 'ㅋ', 'ㅋ']).is_some());
    }
}
